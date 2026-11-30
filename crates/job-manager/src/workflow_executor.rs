//! Stage 6 L5 DAG workflow execution engine (`FR-WFL-001`, `FR-BAT-002`).
//!
//! Executes verified topological workflow plans produced by [`plan_workflow`] across multi-step
//! pipelines, conditional routing branches, parallel fan-out, and converging fan-in nodes using
//! `FileFusion`'s L5 `JobManager` engines, atomic `StagedPath` promotion, and `< 500 ms` cancellation.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use file_core::{
    BatchDefaults, CORE_SCHEMA_VERSION, CollisionPolicy, CompressionProfile, CompressionRequest,
    CompressionStatus, ConversionRequest, ErrorCode, FileFusionError, FileFusionResult, FormatId,
    JobContext, ProcessingDomain, StagedPath, inspect_path, redact_path_for_log,
    resolve_mirrored_output_destination,
};
use optimization_engine::{
    DuplicateScanOptions, FfencCipherSuite, FfencKdfParams, PdfEncryptionAlgorithm, PdfPermissions,
    PdfProtectionOptions, PdfWatermarkOptions, ReclamationStrategy, collect_archive_input_entries,
    create_archive_from_entries,
};
use serde::{Deserialize, Serialize};

use crate::{
    ActiveJobGuard, JobManager, PlannedWorkflowNode, WorkflowAction, WorkflowDefinition,
    WorkflowExecutionPlan, inspect_file, parse_workflow_str, plan_workflow,
};

static WORKFLOW_STAGE_SEQ: AtomicU64 = AtomicU64::new(1);

/// Runtime configuration controlling [`JobManager::execute_workflow`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowExecutionOptions {
    /// Destination directory where terminal leaf outputs are promoted.
    pub output_dir: PathBuf,
    /// Optional input root directory used to mirror relative folder trees when enabled.
    pub mirror_root: Option<PathBuf>,
    /// Evaluate routing conditions and execution counts without modifying disk files.
    pub dry_run: bool,
    /// Retain intermediate per-node staging artifacts instead of cleaning them on exit.
    pub retain_intermediate_outputs: bool,
    /// Explicit runtime secret map keyed by `passphrase_env` (falls back to process env).
    pub passphrase_overrides: BTreeMap<String, String>,
    /// Abort remaining layers/branches on first node failure instead of continuing siblings.
    pub fail_fast: bool,
}

impl Default for WorkflowExecutionOptions {
    fn default() -> Self {
        Self {
            output_dir: PathBuf::from("."),
            mirror_root: None,
            dry_run: false,
            retain_intermediate_outputs: false,
            passphrase_overrides: BTreeMap::new(),
            fail_fast: false,
        }
    }
}

/// Execution outcome status of a workflow node or single item trace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkflowNodeStatus {
    /// Node or item executed cleanly.
    Succeeded,
    /// Node or item was skipped because routing conditions or parent status did not qualify.
    SkippedCondition,
    /// Node or item encountered an error during dispatch.
    Failed,
    /// Dry-run simulation evaluated eligibility without writing disk artifacts.
    DryRun,
}

/// Per-item routing and output trace recorded inside [`WorkflowNodeExecutionResult`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowItemTrace {
    /// Candidate path inspected by this node.
    pub input_path: PathBuf,
    /// Output path produced (or planned under `dry_run`), if any.
    pub output_path: Option<PathBuf>,
    /// Per-item execution status.
    pub status: WorkflowNodeStatus,
    /// Concise summary explaining routing decision or action result.
    pub detail: String,
}

/// Aggregate execution summary for one DAG node in a [`WorkflowExecutionReport`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowNodeExecutionResult {
    /// Executed node slug identifier.
    pub node_id: String,
    /// 0-based topological layer index.
    pub layer: usize,
    /// Human-readable step label.
    pub label: String,
    /// Overall node status across its candidate items.
    pub status: WorkflowNodeStatus,
    /// Number of candidate inputs satisfying the node's routing predicate.
    pub matched_items: usize,
    /// Number of candidate items that succeeded.
    pub succeeded_items: usize,
    /// Number of candidate items skipped by condition or collision policy.
    pub skipped_items: usize,
    /// Number of candidate items that failed.
    pub failed_items: usize,
    /// Output paths produced by this node (passed downstream or promoted as final outputs).
    pub outputs: Vec<PathBuf>,
    /// Detailed per-item routing and execution traces.
    pub item_traces: Vec<WorkflowItemTrace>,
    /// Primary error diagnostic if `status == WorkflowNodeStatus::Failed`.
    pub error: Option<String>,
}

/// Complete L5 audit and artifact receipt returned by [`JobManager::execute_workflow`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorkflowExecutionReport {
    /// Contract schema version (`CORE_SCHEMA_VERSION`).
    pub schema_version: u32,
    /// Executed workflow identifier.
    pub workflow_id: String,
    /// Human-readable workflow title.
    pub workflow_name: String,
    /// Verified layered topological execution plan followed by this run.
    pub plan: WorkflowExecutionPlan,
    /// `true` when executed in non-destructive dry-run simulation mode.
    pub dry_run: bool,
    /// Results in topological execution order across every planned node.
    pub node_results: Vec<WorkflowNodeExecutionResult>,
    /// Terminal artifacts promoted into `opts.output_dir` by active leaf nodes.
    pub final_outputs: Vec<PathBuf>,
    /// Count of nodes whose status is `Succeeded` or `DryRun`.
    pub succeeded_nodes: usize,
    /// Count of nodes skipped due to unmet conditions or gated upstream parents.
    pub skipped_nodes: usize,
    /// Count of nodes that ended in `Failed`.
    pub failed_nodes: usize,
    /// `true` if cooperative job cancellation interrupted execution.
    pub cancelled: bool,
}

#[derive(Debug, Clone)]
struct ArtifactEntry {
    original_source: PathBuf,
    current_path: PathBuf,
    parent_succeeded: bool,
    simulated_format: Option<FormatId>,
    simulated_size: u64,
}

struct TempStageGuard {
    root: PathBuf,
    keep: bool,
}

impl Drop for TempStageGuard {
    fn drop(&mut self) {
        if !self.keep && self.root.exists() {
            let _ = fs::remove_dir_all(&self.root);
        }
    }
}

struct RuntimeEnv<'a> {
    workflow: &'a WorkflowDefinition,
    opts: &'a WorkflowExecutionOptions,
    stage_root: &'a Path,
    ctx: &'a JobContext,
    leaf_ids: &'a BTreeSet<String>,
}

impl JobManager {
    /// Executes a validated declarative [`WorkflowDefinition`] DAG over `inputs` (`FR-WFL-001`).
    ///
    /// Performs conditional routing at each node, stages intermediate outputs cleanly across
    /// linear, parallel fan-out, and converging fan-in edges, honors `naming_template` and
    /// `mirror_directories` on terminal leaf nodes, and supports cooperative cancellation.
    ///
    /// # Errors
    /// Returns [`FileFusionError`] if `inputs` is empty, `workflow` fails validation, cooperative
    /// cancellation triggers (`JobCancelled`), or a node fails under `opts.fail_fast`.
    pub fn execute_workflow(
        &self,
        workflow: &WorkflowDefinition,
        inputs: &[PathBuf],
        opts: &WorkflowExecutionOptions,
        ctx: &JobContext,
    ) -> FileFusionResult<WorkflowExecutionReport> {
        ctx.check_cancelled()?;
        if inputs.is_empty() {
            return Err(FileFusionError::new(
                ErrorCode::IoNotFound,
                "workflow execution requires at least one input path",
            ));
        }
        let plan = plan_workflow(workflow)?;
        if !opts.dry_run {
            fs::create_dir_all(&opts.output_dir)?;
        }

        let _active = ActiveJobGuard::register(
            &self.active_jobs,
            &ctx.job_id,
            ctx.cancellation.clone(),
            None,
        );
        let span = tracing::info_span!(
            "execute_workflow",
            workflow_id = %workflow.workflow_id,
            layers = plan.total_layers,
            inputs = inputs.len(),
            dry_run = opts.dry_run
        );
        let _guard = span.enter();

        let stage_dir = allocate_workflow_stage_dir(&workflow.workflow_id, opts)?;
        let stage_guard = TempStageGuard {
            root: stage_dir.clone(),
            keep: opts.retain_intermediate_outputs || opts.dry_run,
        };

        let leaf_ids = collect_leaf_node_ids(&plan);
        let env = RuntimeEnv {
            workflow,
            opts,
            stage_root: &stage_guard.root,
            ctx,
            leaf_ids: &leaf_ids,
        };

        let initial_entries: Vec<ArtifactEntry> = inputs
            .iter()
            .map(|p| ArtifactEntry {
                original_source: p.clone(),
                current_path: p.clone(),
                parent_succeeded: true,
                simulated_format: None,
                simulated_size: 0,
            })
            .collect();

        execute_planned_nodes(self, &plan, &initial_entries, &env)
    }

    /// Parses a JSON or YAML workflow file from `workflow_path` and executes it via
    /// [`JobManager::execute_workflow`].
    ///
    /// # Errors
    /// Returns [`FileFusionError`] on file read errors, malformed JSON/YAML, validation failures,
    /// or workflow execution errors.
    pub fn execute_workflow_file(
        &self,
        workflow_path: &Path,
        inputs: &[PathBuf],
        opts: &WorkflowExecutionOptions,
        ctx: &JobContext,
    ) -> FileFusionResult<WorkflowExecutionReport> {
        ctx.check_cancelled()?;
        let raw = fs::read_to_string(workflow_path)?;
        let workflow = parse_workflow_str(&raw)?;
        self.execute_workflow(&workflow, inputs, opts, ctx)
    }
}

fn allocate_workflow_stage_dir(
    workflow_id: &str,
    opts: &WorkflowExecutionOptions,
) -> FileFusionResult<PathBuf> {
    let seq = WORKFLOW_STAGE_SEQ.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let base = if opts.retain_intermediate_outputs {
        opts.output_dir
            .join(format!(".ff_stage_{workflow_id}_{nanos}_{seq}"))
    } else {
        std::env::temp_dir().join(format!("ff_wfl_{workflow_id}_{nanos}_{seq}"))
    };
    if !opts.dry_run {
        fs::create_dir_all(&base)?;
    }
    Ok(base)
}

fn collect_leaf_node_ids(plan: &WorkflowExecutionPlan) -> BTreeSet<String> {
    let mut parents = BTreeSet::new();
    for node in &plan.ordered_nodes {
        for dep in &node.depends_on {
            parents.insert(dep.clone());
        }
    }
    plan.ordered_nodes
        .iter()
        .filter(|node| !parents.contains(&node.node_id))
        .map(|node| node.node_id.clone())
        .collect()
}

fn execute_planned_nodes(
    manager: &JobManager,
    plan: &WorkflowExecutionPlan,
    initial_entries: &[ArtifactEntry],
    env: &RuntimeEnv<'_>,
) -> FileFusionResult<WorkflowExecutionReport> {
    let mut produced_by_node: BTreeMap<String, Vec<ArtifactEntry>> = BTreeMap::new();
    let mut status_by_node: BTreeMap<String, WorkflowNodeStatus> = BTreeMap::new();
    let mut node_results = Vec::with_capacity(plan.ordered_nodes.len());
    let mut final_outputs = Vec::new();

    for node in &plan.ordered_nodes {
        if env.ctx.cancellation.is_cancelled() {
            return Err(FileFusionError::new(
                ErrorCode::JobCancelled,
                format!(
                    "workflow `{}` cancelled prior to node `{}`",
                    env.workflow.workflow_id, node.node_id
                ),
            ));
        }

        let candidates =
            gather_node_candidates(node, initial_entries, &produced_by_node, &status_by_node);
        let is_leaf = env.leaf_ids.contains(&node.node_id);
        let (result, emitted) = run_single_node(manager, node, &candidates, is_leaf, env)?;

        if result.status == WorkflowNodeStatus::Failed && env.opts.fail_fast {
            let reason = result
                .error
                .clone()
                .unwrap_or_else(|| String::from("workflow node failed"));
            return Err(FileFusionError::new(
                ErrorCode::IntInvariant,
                format!("node `{}` aborted under fail_fast: {reason}", node.node_id),
            ));
        }

        if is_leaf {
            for out_path in &result.outputs {
                if !final_outputs.contains(out_path) {
                    final_outputs.push(out_path.clone());
                }
            }
        }
        status_by_node.insert(node.node_id.clone(), result.status);
        produced_by_node.insert(node.node_id.clone(), emitted);
        node_results.push(result);
    }

    let succeeded_nodes = node_results
        .iter()
        .filter(|r| {
            matches!(
                r.status,
                WorkflowNodeStatus::Succeeded | WorkflowNodeStatus::DryRun
            )
        })
        .count();
    let skipped_nodes = node_results
        .iter()
        .filter(|r| r.status == WorkflowNodeStatus::SkippedCondition)
        .count();
    let failed_nodes = node_results
        .iter()
        .filter(|r| r.status == WorkflowNodeStatus::Failed)
        .count();

    Ok(WorkflowExecutionReport {
        schema_version: CORE_SCHEMA_VERSION,
        workflow_id: env.workflow.workflow_id.clone(),
        workflow_name: env.workflow.name.clone(),
        plan: plan.clone(),
        dry_run: env.opts.dry_run,
        node_results,
        final_outputs,
        succeeded_nodes,
        skipped_nodes,
        failed_nodes,
        cancelled: false,
    })
}

fn gather_node_candidates(
    node: &PlannedWorkflowNode,
    initial_entries: &[ArtifactEntry],
    produced_by_node: &BTreeMap<String, Vec<ArtifactEntry>>,
    status_by_node: &BTreeMap<String, WorkflowNodeStatus>,
) -> Vec<ArtifactEntry> {
    if node.depends_on.is_empty() {
        return initial_entries.to_vec();
    }

    let mut collected = Vec::new();
    let mut seen_paths = BTreeSet::new();
    let mut any_parent_failed = false;

    for dep in &node.depends_on {
        if matches!(status_by_node.get(dep), Some(WorkflowNodeStatus::Failed)) {
            any_parent_failed = true;
            continue;
        }
        if let Some(entries) = produced_by_node.get(dep) {
            for entry in entries {
                if seen_paths.insert(entry.current_path.clone()) {
                    collected.push(entry.clone());
                }
            }
        }
    }

    if collected.is_empty() && !node.condition.require_parent_success {
        return initial_entries
            .iter()
            .map(|entry| ArtifactEntry {
                original_source: entry.original_source.clone(),
                current_path: entry.current_path.clone(),
                parent_succeeded: !any_parent_failed,
                simulated_format: None,
                simulated_size: 0,
            })
            .collect();
    }

    collected
}

fn run_single_node(
    manager: &JobManager,
    node: &PlannedWorkflowNode,
    candidates: &[ArtifactEntry],
    is_leaf: bool,
    env: &RuntimeEnv<'_>,
) -> FileFusionResult<(WorkflowNodeExecutionResult, Vec<ArtifactEntry>)> {
    if candidates.is_empty() {
        return Ok((empty_skipped_node_result(node), Vec::new()));
    }

    if matches!(
        node.action,
        WorkflowAction::ArchivePack { .. } | WorkflowAction::DedupQuarantine { .. }
    ) {
        return run_fan_in_node(manager, node, candidates, is_leaf, env);
    }

    run_per_item_node(manager, node, candidates, is_leaf, env)
}

fn empty_skipped_node_result(node: &PlannedWorkflowNode) -> WorkflowNodeExecutionResult {
    WorkflowNodeExecutionResult {
        node_id: node.node_id.clone(),
        layer: node.layer,
        label: node.label.clone(),
        status: WorkflowNodeStatus::SkippedCondition,
        matched_items: 0,
        succeeded_items: 0,
        skipped_items: 0,
        failed_items: 0,
        outputs: Vec::new(),
        item_traces: Vec::new(),
        error: None,
    }
}

fn run_per_item_node(
    manager: &JobManager,
    node: &PlannedWorkflowNode,
    candidates: &[ArtifactEntry],
    is_leaf: bool,
    env: &RuntimeEnv<'_>,
) -> FileFusionResult<(WorkflowNodeExecutionResult, Vec<ArtifactEntry>)> {
    let mut traces = Vec::with_capacity(candidates.len());
    let mut emitted = Vec::new();
    let mut outputs = Vec::new();
    let mut matched = 0usize;
    let mut succeeded = 0usize;
    let mut skipped = 0usize;
    let mut failed = 0usize;
    let mut first_error = None;

    for (idx, item) in candidates.iter().enumerate() {
        env.ctx.check_cancelled()?;
        let inspected = inspect_candidate(item, env.opts.dry_run)?;
        if !matches_condition(node, item, &inspected) {
            skipped += 1;
            traces.push(WorkflowItemTrace {
                input_path: item.current_path.clone(),
                output_path: None,
                status: WorkflowNodeStatus::SkippedCondition,
                detail: String::from("excluded by node routing condition"),
            });
            continue;
        }
        matched += 1;

        match dispatch_item_action(manager, node, item, &inspected, idx, is_leaf, env) {
            Ok(Some(out_path)) => {
                let status = if env.opts.dry_run {
                    WorkflowNodeStatus::DryRun
                } else {
                    WorkflowNodeStatus::Succeeded
                };
                let (sim_fmt, sim_sz) = if env.opts.dry_run {
                    (
                        Some(expected_output_format(&node.action, inspected.format)),
                        inspected.byte_size,
                    )
                } else {
                    (None, 0)
                };
                succeeded += 1;
                outputs.push(out_path.clone());
                emitted.push(ArtifactEntry {
                    original_source: item.original_source.clone(),
                    current_path: out_path.clone(),
                    parent_succeeded: true,
                    simulated_format: sim_fmt,
                    simulated_size: sim_sz,
                });
                traces.push(WorkflowItemTrace {
                    input_path: item.current_path.clone(),
                    output_path: Some(out_path),
                    status,
                    detail: format!("node `{}` completed item", node.node_id),
                });
            }
            Ok(None) => {
                skipped += 1;
                traces.push(WorkflowItemTrace {
                    input_path: item.current_path.clone(),
                    output_path: None,
                    status: WorkflowNodeStatus::SkippedCondition,
                    detail: String::from("skipped due to collision_policy::skip"),
                });
            }
            Err(err) if err.diagnostic.code == ErrorCode::JobCancelled => return Err(err),
            Err(err) => {
                failed += 1;
                let msg = err.to_string();
                if first_error.is_none() {
                    first_error = Some(msg.clone());
                }
                traces.push(WorkflowItemTrace {
                    input_path: item.current_path.clone(),
                    output_path: None,
                    status: WorkflowNodeStatus::Failed,
                    detail: msg,
                });
            }
        }
    }

    let status = summarize_node_status(matched, succeeded, failed, env.opts.dry_run);
    Ok((
        WorkflowNodeExecutionResult {
            node_id: node.node_id.clone(),
            layer: node.layer,
            label: node.label.clone(),
            status,
            matched_items: matched,
            succeeded_items: succeeded,
            skipped_items: skipped,
            failed_items: failed,
            outputs,
            item_traces: traces,
            error: first_error,
        },
        emitted,
    ))
}

fn run_fan_in_node(
    manager: &JobManager,
    node: &PlannedWorkflowNode,
    candidates: &[ArtifactEntry],
    is_leaf: bool,
    env: &RuntimeEnv<'_>,
) -> FileFusionResult<(WorkflowNodeExecutionResult, Vec<ArtifactEntry>)> {
    let mut matched_items = Vec::new();
    let mut traces = Vec::with_capacity(candidates.len());
    let mut skipped = 0usize;

    for item in candidates {
        env.ctx.check_cancelled()?;
        let inspected = inspect_candidate(item, env.opts.dry_run)?;
        if matches_condition(node, item, &inspected) {
            matched_items.push(item.clone());
        } else {
            skipped += 1;
            traces.push(WorkflowItemTrace {
                input_path: item.current_path.clone(),
                output_path: None,
                status: WorkflowNodeStatus::SkippedCondition,
                detail: String::from("excluded by node routing condition"),
            });
        }
    }

    if matched_items.is_empty() {
        return Ok((
            WorkflowNodeExecutionResult {
                node_id: node.node_id.clone(),
                layer: node.layer,
                label: node.label.clone(),
                status: WorkflowNodeStatus::SkippedCondition,
                matched_items: 0,
                succeeded_items: 0,
                skipped_items: skipped,
                failed_items: 0,
                outputs: Vec::new(),
                item_traces: traces,
                error: None,
            },
            Vec::new(),
        ));
    }

    match &node.action {
        WorkflowAction::ArchivePack {
            container,
            archive_name,
            strip_metadata: _,
        } => execute_archive_fan_in_node(
            node,
            &matched_items,
            skipped,
            traces,
            *container,
            archive_name,
            is_leaf,
            env,
        ),
        WorkflowAction::DedupQuarantine { dry_run } => execute_dedup_fan_in_node(
            manager,
            node,
            &matched_items,
            skipped,
            traces,
            *dry_run || env.opts.dry_run,
            env,
        ),
        _ => Err(FileFusionError::new(
            ErrorCode::IntInvariant,
            format!(
                "unexpected action passed to fan-in executor for `{}`",
                node.node_id
            ),
        )),
    }
}

#[allow(clippy::too_many_arguments)]
fn execute_archive_fan_in_node(
    node: &PlannedWorkflowNode,
    matched_items: &[ArtifactEntry],
    skipped: usize,
    mut traces: Vec<WorkflowItemTrace>,
    container: optimization_engine::ArchiveContainerKind,
    archive_name: &str,
    is_leaf: bool,
    env: &RuntimeEnv<'_>,
) -> FileFusionResult<(WorkflowNodeExecutionResult, Vec<ArtifactEntry>)> {
    let matched_count = matched_items.len();
    let dest_path = if is_leaf {
        env.opts.output_dir.join(archive_name)
    } else {
        env.stage_root.join(&node.node_id).join(archive_name)
    };
    if env.opts.dry_run {
        return Ok(dry_run_archive_fan_in(
            node,
            matched_items,
            skipped,
            traces,
            container,
            dest_path,
        ));
    }

    let pack_paths: Vec<PathBuf> = matched_items
        .iter()
        .map(|m| m.current_path.clone())
        .collect();
    match execute_archive_pack(
        &pack_paths,
        &dest_path,
        container,
        env.workflow.collision_policy,
        env.ctx,
    ) {
        Ok(final_archive) => {
            for m in matched_items {
                traces.push(WorkflowItemTrace {
                    input_path: m.current_path.clone(),
                    output_path: Some(final_archive.clone()),
                    status: WorkflowNodeStatus::Succeeded,
                    detail: String::from("packed into archive container"),
                });
            }
            let emitted = vec![ArtifactEntry {
                original_source: matched_items[0].original_source.clone(),
                current_path: final_archive.clone(),
                parent_succeeded: true,
                simulated_format: None,
                simulated_size: 0,
            }];
            Ok((
                WorkflowNodeExecutionResult {
                    node_id: node.node_id.clone(),
                    layer: node.layer,
                    label: node.label.clone(),
                    status: WorkflowNodeStatus::Succeeded,
                    matched_items: matched_count,
                    succeeded_items: matched_count,
                    skipped_items: skipped,
                    failed_items: 0,
                    outputs: vec![final_archive],
                    item_traces: traces,
                    error: None,
                },
                emitted,
            ))
        }
        Err(err) if err.diagnostic.code == ErrorCode::JobCancelled => Err(err),
        Err(err) => Ok((
            WorkflowNodeExecutionResult {
                node_id: node.node_id.clone(),
                layer: node.layer,
                label: node.label.clone(),
                status: WorkflowNodeStatus::Failed,
                matched_items: matched_count,
                succeeded_items: 0,
                skipped_items: skipped,
                failed_items: matched_count,
                outputs: Vec::new(),
                item_traces: traces,
                error: Some(err.to_string()),
            },
            Vec::new(),
        )),
    }
}

fn dry_run_archive_fan_in(
    node: &PlannedWorkflowNode,
    matched_items: &[ArtifactEntry],
    skipped: usize,
    mut traces: Vec<WorkflowItemTrace>,
    container: optimization_engine::ArchiveContainerKind,
    dest_path: PathBuf,
) -> (WorkflowNodeExecutionResult, Vec<ArtifactEntry>) {
    let matched_count = matched_items.len();
    traces.push(WorkflowItemTrace {
        input_path: matched_items[0].current_path.clone(),
        output_path: Some(dest_path.clone()),
        status: WorkflowNodeStatus::DryRun,
        detail: format!(
            "dry-run archive_pack ({matched_count} inputs -> {})",
            redact_path_for_log(&dest_path.to_string_lossy())
        ),
    });
    let emitted = vec![ArtifactEntry {
        original_source: matched_items[0].original_source.clone(),
        current_path: dest_path.clone(),
        parent_succeeded: true,
        simulated_format: Some(container.outer_format_id()),
        simulated_size: matched_items.iter().map(|m| m.simulated_size.max(1)).sum(),
    }];
    (
        WorkflowNodeExecutionResult {
            node_id: node.node_id.clone(),
            layer: node.layer,
            label: node.label.clone(),
            status: WorkflowNodeStatus::DryRun,
            matched_items: matched_count,
            succeeded_items: matched_count,
            skipped_items: skipped,
            failed_items: 0,
            outputs: vec![dest_path],
            item_traces: traces,
            error: None,
        },
        emitted,
    )
}

fn execute_archive_pack(
    inputs: &[PathBuf],
    dest_path: &Path,
    container: optimization_engine::ArchiveContainerKind,
    collision_policy: CollisionPolicy,
    ctx: &JobContext,
) -> FileFusionResult<PathBuf> {
    if dest_path.exists() && collision_policy == CollisionPolicy::Skip {
        return Ok(dest_path.to_path_buf());
    }
    if let Some(parent) = dest_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let entries = collect_archive_input_entries(inputs, ctx)?;
    let staged = StagedPath::create_sibling(dest_path)?;
    let _summary = create_archive_from_entries(
        &entries,
        staged.staged_path(),
        container,
        CompressionProfile::BalancedOptimal,
        ctx,
    )?;
    staged.promote(collision_policy)
}

fn execute_dedup_fan_in_node(
    manager: &JobManager,
    node: &PlannedWorkflowNode,
    matched_items: &[ArtifactEntry],
    skipped: usize,
    mut traces: Vec<WorkflowItemTrace>,
    effective_dry_run: bool,
    env: &RuntimeEnv<'_>,
) -> FileFusionResult<(WorkflowNodeExecutionResult, Vec<ArtifactEntry>)> {
    let mut scan_roots = Vec::new();
    let mut seen_parents = BTreeSet::new();
    for item in matched_items {
        if let Some(parent) = item.current_path.parent() {
            let dir = if parent.as_os_str().is_empty() {
                Path::new(".")
            } else {
                parent
            };
            if seen_parents.insert(dir.to_path_buf()) {
                scan_roots.push(dir.to_path_buf());
            }
        }
    }

    let quarantine_root = env.opts.output_dir.join(".quarantine");
    let report = manager.cleanup_duplicates(
        &scan_roots,
        &DuplicateScanOptions::default(),
        ReclamationStrategy::Quarantine,
        Some(&quarantine_root),
        effective_dry_run,
        false,
        env.ctx,
    )?;

    let status = if effective_dry_run {
        WorkflowNodeStatus::DryRun
    } else {
        WorkflowNodeStatus::Succeeded
    };
    let mut survivors = Vec::new();
    let mut outputs = Vec::new();
    for item in matched_items {
        if item.current_path.exists() {
            survivors.push(item.clone());
            outputs.push(item.current_path.clone());
            traces.push(WorkflowItemTrace {
                input_path: item.current_path.clone(),
                output_path: Some(item.current_path.clone()),
                status,
                detail: format!(
                    "dedup scan completed ({} duplicate actions planned)",
                    report.plan.actions.len()
                ),
            });
        }
    }

    Ok((
        WorkflowNodeExecutionResult {
            node_id: node.node_id.clone(),
            layer: node.layer,
            label: node.label.clone(),
            status,
            matched_items: matched_items.len(),
            succeeded_items: matched_items.len(),
            skipped_items: skipped,
            failed_items: 0,
            outputs,
            item_traces: traces,
            error: None,
        },
        survivors,
    ))
}

struct InspectedCandidate {
    domain: ProcessingDomain,
    format: FormatId,
    byte_size: u64,
    hash8: String,
    extension: Option<String>,
}

fn inspect_candidate(item: &ArtifactEntry, dry_run: bool) -> FileFusionResult<InspectedCandidate> {
    if dry_run
        && !item.current_path.exists()
        && let Some(format) = item.simulated_format
    {
        let domain =
            file_core::classify_processing_domain(format, false, format == FormatId::Ffenc);
        let extension = item
            .current_path
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_owned);
        return Ok(InspectedCandidate {
            domain,
            format,
            byte_size: item.simulated_size.max(1),
            hash8: String::from("00000000"),
            extension,
        });
    }
    let report = inspect_path(&item.current_path, false)?;
    let domain = report.classification.map_or_else(
        || {
            file_core::classify_processing_domain(
                report.detected_format,
                report.spoofing_mismatch,
                report.metadata_summary.is_encrypted,
            )
        },
        |c| c.domain,
    );
    let hash8 = report
        .digests
        .blake3
        .get(..8)
        .unwrap_or("00000000")
        .to_owned();
    let extension = item
        .current_path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_owned);
    Ok(InspectedCandidate {
        domain,
        format: report.detected_format,
        byte_size: report.byte_size,
        hash8,
        extension,
    })
}

const fn expected_output_format(action: &WorkflowAction, input_format: FormatId) -> FormatId {
    match action {
        WorkflowAction::Compress { target_format, .. } => match target_format {
            Some(fmt) => *fmt,
            None => input_format,
        },
        WorkflowAction::Convert { target_format, .. } => *target_format,
        WorkflowAction::ArchivePack { container, .. } => container.outer_format_id(),
        WorkflowAction::PdfWatermark { .. } | WorkflowAction::PdfProtect { .. } => FormatId::Pdf,
        WorkflowAction::EncryptFfenc { .. } => FormatId::Ffenc,
        WorkflowAction::Filter {}
        | WorkflowAction::Inspect { .. }
        | WorkflowAction::MetadataScrub { .. }
        | WorkflowAction::DedupQuarantine { .. } => input_format,
    }
}

fn matches_condition(
    node: &PlannedWorkflowNode,
    item: &ArtifactEntry,
    inspected: &InspectedCandidate,
) -> bool {
    node.condition.matches(
        inspected.domain,
        inspected.format,
        inspected.extension.as_deref(),
        inspected.byte_size,
        item.parent_succeeded,
    )
}

fn summarize_node_status(
    matched: usize,
    succeeded: usize,
    failed: usize,
    dry_run: bool,
) -> WorkflowNodeStatus {
    if matched == 0 {
        WorkflowNodeStatus::SkippedCondition
    } else if failed > 0 {
        WorkflowNodeStatus::Failed
    } else if succeeded == 0 {
        WorkflowNodeStatus::SkippedCondition
    } else if dry_run {
        WorkflowNodeStatus::DryRun
    } else {
        WorkflowNodeStatus::Succeeded
    }
}

fn dispatch_item_action(
    manager: &JobManager,
    node: &PlannedWorkflowNode,
    item: &ArtifactEntry,
    inspected: &InspectedCandidate,
    item_index: usize,
    is_leaf: bool,
    env: &RuntimeEnv<'_>,
) -> FileFusionResult<Option<PathBuf>> {
    let ctx = ItemExecContext {
        node,
        item,
        inspected,
        item_index,
        is_leaf,
        env,
    };
    match &node.action {
        WorkflowAction::Filter {} => Ok(Some(item.current_path.clone())),
        WorkflowAction::Inspect { deep } => {
            let _rep = inspect_file(&item.current_path, *deep)?;
            Ok(Some(item.current_path.clone()))
        }
        WorkflowAction::MetadataScrub { .. } => run_metadata_scrub_item(manager, &ctx),
        WorkflowAction::Compress {
            profile,
            target_format,
            strip_metadata,
            no_op_if_larger,
            target_max_bytes,
            min_ssim,
        } => run_compress_item(
            manager,
            &ctx,
            *profile,
            *target_format,
            *strip_metadata,
            *no_op_if_larger,
            *target_max_bytes,
            *min_ssim,
        ),
        WorkflowAction::Convert {
            target_format,
            strip_metadata,
        } => run_convert_item(manager, &ctx, *target_format, *strip_metadata),
        WorkflowAction::PdfWatermark {
            text,
            opacity,
            font_size,
            rotation_deg,
        } => run_pdf_watermark_item(manager, &ctx, text, *opacity, *font_size, *rotation_deg),
        WorkflowAction::PdfProtect {
            passphrase_env,
            allow_print,
            allow_copy,
        } => run_pdf_protect_item(
            manager,
            &ctx,
            passphrase_env.as_deref(),
            *allow_print,
            *allow_copy,
        ),
        WorkflowAction::EncryptFfenc {
            passphrase_env,
            strip_metadata,
        } => run_encrypt_ffenc_item(manager, &ctx, passphrase_env, *strip_metadata),
        WorkflowAction::ArchivePack { .. } | WorkflowAction::DedupQuarantine { .. } => {
            Err(FileFusionError::new(
                ErrorCode::IntInvariant,
                "fan-in action routed incorrectly to per-item dispatcher",
            ))
        }
    }
}

struct ItemExecContext<'a> {
    node: &'a PlannedWorkflowNode,
    item: &'a ArtifactEntry,
    inspected: &'a InspectedCandidate,
    item_index: usize,
    is_leaf: bool,
    env: &'a RuntimeEnv<'a>,
}

fn prepare_item_dest(
    ctx: &ItemExecContext<'_>,
    target_ext: Option<&str>,
    profile: CompressionProfile,
) -> FileFusionResult<Option<PathBuf>> {
    let dest = resolve_node_item_dest(
        ctx.node,
        ctx.item,
        ctx.inspected,
        ctx.item_index,
        ctx.is_leaf,
        target_ext,
        profile,
        ctx.env,
    )?;
    let Some(dest_path) = dest else {
        return Ok(None);
    };
    if ctx.env.opts.dry_run {
        return Ok(Some(dest_path));
    }
    ensure_parent_dir(&dest_path)?;
    Ok(Some(dest_path))
}

fn run_metadata_scrub_item(
    manager: &JobManager,
    ctx: &ItemExecContext<'_>,
) -> FileFusionResult<Option<PathBuf>> {
    let Some(dest_path) = prepare_item_dest(ctx, None, CompressionProfile::BalancedOptimal)? else {
        return Ok(None);
    };
    if ctx.env.opts.dry_run {
        return Ok(Some(dest_path));
    }
    let res = manager.sanitize_and_edit_metadata(
        &ctx.item.current_path,
        &dest_path,
        true,
        None,
        ctx.env.workflow.collision_policy,
        ctx.env.ctx,
    )?;
    Ok(Some(PathBuf::from(res.output_path)))
}

#[allow(clippy::too_many_arguments)]
fn run_compress_item(
    manager: &JobManager,
    ctx: &ItemExecContext<'_>,
    profile: CompressionProfile,
    target_format: Option<FormatId>,
    strip_metadata: bool,
    no_op_if_larger: bool,
    target_max_bytes: Option<u64>,
    min_ssim: Option<f64>,
) -> FileFusionResult<Option<PathBuf>> {
    let target_ext = target_format.and_then(|fmt| fmt.canonical_extensions().first().copied());
    let Some(dest_path) = prepare_item_dest(ctx, target_ext, profile)? else {
        return Ok(None);
    };
    if ctx.env.opts.dry_run {
        return Ok(Some(dest_path));
    }
    let req = CompressionRequest {
        profile,
        target_format,
        target_max_bytes,
        min_ssim,
        strip_metadata,
        no_op_if_larger,
    };
    let report = manager.compress_file(
        &ctx.item.current_path,
        &dest_path,
        &req,
        min_ssim.is_some() || target_max_bytes.is_some(),
        ctx.env.workflow.collision_policy,
        ctx.env.ctx,
    )?;
    match (report.status, report.output_path) {
        (CompressionStatus::Optimized, Some(out)) => Ok(Some(PathBuf::from(out))),
        _ => Ok(Some(ctx.item.current_path.clone())),
    }
}

fn run_convert_item(
    manager: &JobManager,
    ctx: &ItemExecContext<'_>,
    target_format: FormatId,
    strip_metadata: bool,
) -> FileFusionResult<Option<PathBuf>> {
    let target_ext = target_format.canonical_extensions().first().copied();
    let Some(dest_path) = prepare_item_dest(ctx, target_ext, CompressionProfile::BalancedOptimal)?
    else {
        return Ok(None);
    };
    if ctx.env.opts.dry_run {
        return Ok(Some(dest_path));
    }
    let req = ConversionRequest {
        target_format,
        strip_metadata,
        preserve_structure: true,
        fail_on_breaking_loss: true,
        page_range: None,
    };
    let res = manager.convert_file(
        &ctx.item.current_path,
        &dest_path,
        &req,
        ctx.env.workflow.collision_policy,
        ctx.env.ctx,
    )?;
    Ok(Some(PathBuf::from(res.output_path)))
}

fn run_pdf_watermark_item(
    manager: &JobManager,
    ctx: &ItemExecContext<'_>,
    text: &str,
    opacity: f32,
    font_size: f32,
    rotation_deg: f32,
) -> FileFusionResult<Option<PathBuf>> {
    let Some(dest_path) = prepare_item_dest(ctx, Some("pdf"), CompressionProfile::BalancedOptimal)?
    else {
        return Ok(None);
    };
    if ctx.env.opts.dry_run {
        return Ok(Some(dest_path));
    }
    let wm_opts = PdfWatermarkOptions {
        text: text.to_owned(),
        font_size_pt: font_size,
        opacity,
        angle_deg: rotation_deg,
        pages: None,
    };
    let res = manager.pdf_watermark(
        &ctx.item.current_path,
        None,
        &wm_opts,
        &dest_path,
        ctx.env.workflow.collision_policy,
        ctx.env.ctx,
    )?;
    Ok(res.output_paths.into_iter().next().map(PathBuf::from))
}

fn run_pdf_protect_item(
    manager: &JobManager,
    ctx: &ItemExecContext<'_>,
    passphrase_env: Option<&str>,
    allow_print: bool,
    allow_copy: bool,
) -> FileFusionResult<Option<PathBuf>> {
    let pass = resolve_workflow_secret(passphrase_env, &ctx.node.node_id, ctx.env.opts)?;
    let Some(dest_path) = prepare_item_dest(ctx, Some("pdf"), CompressionProfile::BalancedOptimal)?
    else {
        return Ok(None);
    };
    if ctx.env.opts.dry_run {
        return Ok(Some(dest_path));
    }
    let prot = PdfProtectionOptions {
        user_password: Some(pass.clone()),
        owner_password: pass,
        algorithm: PdfEncryptionAlgorithm::Aes256,
        permissions: PdfPermissions {
            allow_print,
            allow_print_high_quality: allow_print,
            allow_modify: false,
            allow_copy,
            allow_annotate: false,
            allow_fill_forms: false,
            allow_accessibility_extract: allow_copy,
            allow_assemble: false,
        },
        encrypt_metadata: true,
    };
    let res = manager.encrypt_pdf(
        &ctx.item.current_path,
        &dest_path,
        &prot,
        ctx.env.workflow.collision_policy,
        ctx.env.ctx,
    )?;
    Ok(Some(PathBuf::from(res.output_path)))
}

fn run_encrypt_ffenc_item(
    manager: &JobManager,
    ctx: &ItemExecContext<'_>,
    passphrase_env: &str,
    strip_metadata: bool,
) -> FileFusionResult<Option<PathBuf>> {
    let pass = resolve_workflow_secret(Some(passphrase_env), &ctx.node.node_id, ctx.env.opts)?;
    let ext_override = format!(
        "{}.ffenc",
        ctx.inspected
            .extension
            .as_deref()
            .filter(|e| !e.is_empty())
            .unwrap_or("bin")
    );
    let Some(dest_path) = prepare_item_dest(
        ctx,
        Some(&ext_override),
        CompressionProfile::BalancedOptimal,
    )?
    else {
        return Ok(None);
    };
    if ctx.env.opts.dry_run {
        return Ok(Some(dest_path));
    }
    let encrypt_input = maybe_scrub_before_ffenc(
        manager,
        ctx.node,
        ctx.item,
        ctx.inspected,
        ctx.item_index,
        strip_metadata,
        ctx.env,
    )?;
    let res = manager.encrypt_ffenc(
        &encrypt_input,
        &dest_path,
        pass.as_bytes(),
        FfencCipherSuite::ChaCha20Poly1305,
        FfencKdfParams::default(),
        ctx.env.workflow.collision_policy,
        ctx.env.ctx,
    )?;
    Ok(Some(PathBuf::from(res.output_path)))
}

fn maybe_scrub_before_ffenc(
    manager: &JobManager,
    node: &PlannedWorkflowNode,
    item: &ArtifactEntry,
    inspected: &InspectedCandidate,
    item_index: usize,
    strip_metadata: bool,
    env: &RuntimeEnv<'_>,
) -> FileFusionResult<PathBuf> {
    if !strip_metadata || !is_metadata_editable_format(inspected.format) {
        return Ok(item.current_path.clone());
    }
    let file_name = item
        .current_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("payload");
    let pre_scrub_path = env
        .stage_root
        .join(format!("{}_prescrub", node.node_id))
        .join(format!("{item_index:04}"))
        .join(file_name);
    ensure_parent_dir(&pre_scrub_path)?;
    let res = manager.sanitize_and_edit_metadata(
        &item.current_path,
        &pre_scrub_path,
        true,
        None,
        CollisionPolicy::OverwriteWithBackup,
        env.ctx,
    )?;
    Ok(PathBuf::from(res.output_path))
}

const fn is_metadata_editable_format(format: FormatId) -> bool {
    matches!(
        format,
        FormatId::Jpeg
            | FormatId::Png
            | FormatId::Webp
            | FormatId::Tiff
            | FormatId::Pdf
            | FormatId::Docx
            | FormatId::Mp3
            | FormatId::Flac
            | FormatId::Wav
    )
}

#[allow(clippy::too_many_arguments)]
fn resolve_node_item_dest(
    node: &PlannedWorkflowNode,
    item: &ArtifactEntry,
    inspected: &InspectedCandidate,
    item_index: usize,
    is_leaf: bool,
    target_ext: Option<&str>,
    profile: CompressionProfile,
    env: &RuntimeEnv<'_>,
) -> FileFusionResult<Option<PathBuf>> {
    if is_leaf {
        let defaults = BatchDefaults {
            collision_policy: env.workflow.collision_policy,
            naming_template: env.workflow.naming_template.clone(),
            preserve_timestamps: true,
            no_op_if_larger: true,
        };
        let mirror_root = env
            .workflow
            .mirror_directories
            .then_some(env.opts.mirror_root.as_deref())
            .flatten();
        return resolve_mirrored_output_destination(
            &item.original_source,
            Some(&env.opts.output_dir),
            mirror_root,
            &inspected.hash8,
            profile.slug(),
            item_index,
            target_ext,
            &defaults,
        );
    }

    let stem = item
        .original_source
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("item");
    let ext = target_ext
        .or(inspected.extension.as_deref())
        .unwrap_or("bin");
    let rendered_name = if ext.is_empty() {
        stem.to_owned()
    } else {
        format!("{stem}.{ext}")
    };
    Ok(Some(
        env.stage_root
            .join(&node.node_id)
            .join(format!("{item_index:04}"))
            .join(rendered_name),
    ))
}

fn ensure_parent_dir(dest_path: &Path) -> FileFusionResult<()> {
    if let Some(parent) = dest_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    Ok(())
}

fn resolve_workflow_secret(
    passphrase_env: Option<&str>,
    node_id: &str,
    opts: &WorkflowExecutionOptions,
) -> FileFusionResult<String> {
    let Some(env_name) = passphrase_env else {
        return Err(FileFusionError::new(
            ErrorCode::FmtDrm,
            format!("node `{node_id}` requires `passphrase_env` for non-interactive execution"),
        ));
    };
    if let Some(secret) = opts.passphrase_overrides.get(env_name)
        && !secret.is_empty()
    {
        return Ok(secret.clone());
    }
    if let Ok(secret) = std::env::var(env_name)
        && !secret.is_empty()
    {
        return Ok(secret);
    }
    Err(FileFusionError::new(
        ErrorCode::FmtDrm,
        format!(
            "missing non-empty passphrase in override map or env var `{env_name}` for node `{node_id}`"
        ),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        ArchiveContainerKind, WorkflowCondition, WorkflowNode, build_simple_text_pdf_bytes,
        builtin_sample_workflows,
    };

    fn make_uncompressed_bmp_bytes(width: u32, height: u32) -> Vec<u8> {
        let row_stride = (width * 3).div_ceil(4) * 4;
        let pixel_bytes = row_stride * height;
        let file_size = 54 + pixel_bytes;
        let mut bmp = Vec::with_capacity(file_size as usize);
        bmp.extend_from_slice(b"BM");
        bmp.extend_from_slice(&file_size.to_le_bytes());
        bmp.extend_from_slice(&0u32.to_le_bytes());
        bmp.extend_from_slice(&54u32.to_le_bytes());
        bmp.extend_from_slice(&40u32.to_le_bytes());
        bmp.extend_from_slice(&width.to_le_bytes());
        bmp.extend_from_slice(&height.to_le_bytes());
        bmp.extend_from_slice(&1u16.to_le_bytes());
        bmp.extend_from_slice(&24u16.to_le_bytes());
        bmp.extend_from_slice(&0u32.to_le_bytes());
        bmp.extend_from_slice(&pixel_bytes.to_le_bytes());
        bmp.extend_from_slice(&[0u8; 16]);
        let mut rng: u32 = 0x9E37_79B9;
        for _y in 0..height {
            for _x in 0..width {
                rng ^= rng << 13;
                rng ^= rng >> 17;
                rng ^= rng << 5;
                bmp.push(u8::try_from(rng & 0xFF).unwrap_or(0));
                bmp.push(u8::try_from((rng >> 8) & 0xFF).unwrap_or(0));
                bmp.push(u8::try_from((rng >> 16) & 0xFF).unwrap_or(0));
            }
            let pad = (row_stride as usize).saturating_sub((width as usize) * 3);
            bmp.resize(bmp.len() + pad, 0);
        }
        bmp
    }

    #[test]
    fn executes_linear_image_pipeline_end_to_end_and_packs_tar_zst()
    -> Result<(), Box<dyn std::error::Error>> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir = std::env::temp_dir().join(format!("ff_jm_wfl_exec_linear_{nanos}"));
        let in_dir = dir.join("watch");
        let out_dir = dir.join("out");
        fs::create_dir_all(&in_dir)?;

        let manager = JobManager::default();
        let ctx = manager.create_context("wfl_linear");

        // Build a real noisy >= 4 KiB PNG via BMP -> PNG plus 1 small file excluded by condition.
        let tmp_bmp = dir.join("seed.bmp");
        fs::write(&tmp_bmp, make_uncompressed_bmp_bytes(128, 128))?;
        let png_path = in_dir.join("hero.png");
        let _ = manager.convert_file(
            &tmp_bmp,
            &png_path,
            &ConversionRequest {
                target_format: FormatId::Png,
                strip_metadata: false,
                preserve_structure: true,
                fail_on_breaking_loss: false,
                page_range: None,
            },
            CollisionPolicy::OverwriteWithBackup,
            &ctx,
        )?;
        assert!(fs::metadata(&png_path)?.len() >= 4_096);
        let small_txt = in_dir.join("ignored.txt");
        fs::write(&small_txt, b"small note")?;

        let wf = builtin_sample_workflows()[0].clone();
        let opts = WorkflowExecutionOptions {
            output_dir: out_dir.clone(),
            mirror_root: Some(in_dir),
            ..WorkflowExecutionOptions::default()
        };

        let report = manager.execute_workflow(&wf, &[png_path, small_txt], &opts, &ctx)?;
        assert_eq!(report.succeeded_nodes, 4);
        assert_eq!(report.failed_nodes, 0);
        assert_eq!(report.node_results[0].matched_items, 1);
        assert_eq!(report.node_results[0].skipped_items, 1);
        assert_eq!(report.final_outputs.len(), 1);
        let archive_path = &report.final_outputs[0];
        assert!(archive_path.exists());

        let members = manager.list_archive(archive_path, &ctx)?;
        assert_eq!(members.len(), 1);
        assert!(
            Path::new(&members[0].path)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("webp"))
        );

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    fn build_diamond_fanout_workflow() -> WorkflowDefinition {
        WorkflowDefinition {
            schema_version: CORE_SCHEMA_VERSION,
            workflow_id: String::from("diamond-fanout-test"),
            name: String::from("Diamond Fan-Out & Fan-In Test"),
            description: String::new(),
            naming_template: String::from("{stem}.{ext}"),
            mirror_directories: false,
            collision_policy: CollisionPolicy::OverwriteWithBackup,
            nodes: vec![
                WorkflowNode {
                    node_id: String::from("inspect-all"),
                    label: String::from("Inspect Inputs"),
                    depends_on: Vec::new(),
                    condition: WorkflowCondition::default(),
                    action: WorkflowAction::Inspect { deep: true },
                    enabled: true,
                },
                WorkflowNode {
                    node_id: String::from("watermark-pdfs"),
                    label: String::from("Watermark PDF Branch"),
                    depends_on: vec![String::from("inspect-all")],
                    condition: WorkflowCondition {
                        formats: vec![FormatId::Pdf],
                        ..WorkflowCondition::default()
                    },
                    action: WorkflowAction::PdfWatermark {
                        text: String::from("CONFIDENTIAL"),
                        opacity: 0.25,
                        font_size: 28.0,
                        rotation_deg: 45.0,
                    },
                    enabled: true,
                },
                WorkflowNode {
                    node_id: String::from("md-to-html"),
                    label: String::from("Markdown to HTML Branch"),
                    depends_on: vec![String::from("inspect-all")],
                    condition: WorkflowCondition {
                        extensions: vec![String::from("md")],
                        ..WorkflowCondition::default()
                    },
                    action: WorkflowAction::Convert {
                        target_format: FormatId::Html,
                        strip_metadata: true,
                    },
                    enabled: true,
                },
                WorkflowNode {
                    node_id: String::from("pack-zip"),
                    label: String::from("Fan-In Pack ZIP"),
                    depends_on: vec![String::from("watermark-pdfs"), String::from("md-to-html")],
                    condition: WorkflowCondition::default(),
                    action: WorkflowAction::ArchivePack {
                        container: ArchiveContainerKind::Zip,
                        archive_name: String::from("sealed-bundle.zip"),
                        strip_metadata: true,
                    },
                    enabled: true,
                },
                WorkflowNode {
                    node_id: String::from("seal-ffenc"),
                    label: String::from("Encrypt Final ZIP"),
                    depends_on: vec![String::from("pack-zip")],
                    condition: WorkflowCondition::default(),
                    action: WorkflowAction::EncryptFfenc {
                        passphrase_env: String::from("TEST_DAG_SECRET"),
                        strip_metadata: true,
                    },
                    enabled: true,
                },
            ],
        }
    }

    #[test]
    fn executes_diamond_fan_out_fan_in_watermark_convert_zip_and_ffenc()
    -> Result<(), Box<dyn std::error::Error>> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir = std::env::temp_dir().join(format!("ff_jm_wfl_exec_diamond_{nanos}"));
        fs::create_dir_all(&dir)?;
        let out_dir = dir.join("out");

        let pdf_path = dir.join("brief.pdf");
        fs::write(
            &pdf_path,
            build_simple_text_pdf_bytes(&["Stage 6 DAG Executive Brief"]),
        )?;
        let md_path = dir.join("notes.md");
        fs::write(&md_path, "# Summary\n\n- Confidential bullet\n")?;

        let wf = build_diamond_fanout_workflow();

        let mut secrets = BTreeMap::new();
        secrets.insert(
            String::from("TEST_DAG_SECRET"),
            String::from("hunter2-dag-key"),
        );
        let opts = WorkflowExecutionOptions {
            output_dir: out_dir.clone(),
            mirror_root: None,
            dry_run: false,
            retain_intermediate_outputs: false,
            passphrase_overrides: secrets,
            fail_fast: true,
        };

        let manager = JobManager::default();
        let ctx = manager.create_context("wfl_diamond");
        let report = manager.execute_workflow(&wf, &[pdf_path, md_path], &opts, &ctx)?;
        assert_eq!(report.succeeded_nodes, 5);
        assert_eq!(report.failed_nodes, 0);
        assert_eq!(report.final_outputs.len(), 1);

        let ffenc_path = &report.final_outputs[0];
        let restored_zip_path = dir.join("restored.zip");
        let _ = manager.decrypt_ffenc(
            ffenc_path,
            &restored_zip_path,
            b"hunter2-dag-key",
            CollisionPolicy::OverwriteWithBackup,
            &ctx,
        )?;
        let members = manager.list_archive(&restored_zip_path, &ctx)?;
        assert_eq!(members.len(), 2);
        let member_names: BTreeSet<&str> = members.iter().map(|m| m.path.as_str()).collect();
        assert!(member_names.contains("brief.pdf"));
        assert!(member_names.contains("notes.html"));

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn mirrors_nested_directories_supports_dry_run_and_honors_cancellation()
    -> Result<(), Box<dyn std::error::Error>> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir = std::env::temp_dir().join(format!("ff_jm_wfl_mirror_{nanos}"));
        let root_in = dir.join("src_tree");
        let nested = root_in.join("team").join("q4");
        let out_dir = dir.join("mirrored_out");
        fs::create_dir_all(&nested)?;
        let md_file = nested.join("agenda.md");
        fs::write(&md_file, "# Agenda\n\n1. Review\n")?;

        let wf = WorkflowDefinition {
            schema_version: CORE_SCHEMA_VERSION,
            workflow_id: String::from("mirror-md-to-html"),
            name: String::from("Mirror Markdown -> HTML"),
            description: String::new(),
            naming_template: String::from("{stem}.{ext}"),
            mirror_directories: true,
            collision_policy: CollisionPolicy::RenameWithSuffix,
            nodes: vec![WorkflowNode {
                node_id: String::from("convert-html"),
                label: String::from("Convert Markdown to HTML"),
                depends_on: Vec::new(),
                condition: WorkflowCondition {
                    extensions: vec![String::from("md")],
                    ..WorkflowCondition::default()
                },
                action: WorkflowAction::Convert {
                    target_format: FormatId::Html,
                    strip_metadata: true,
                },
                enabled: true,
            }],
        };

        let manager = JobManager::default();
        let ctx_dry = manager.create_context("wfl_dry");
        let dry_opts = WorkflowExecutionOptions {
            output_dir: out_dir.clone(),
            mirror_root: Some(root_in.clone()),
            dry_run: true,
            ..WorkflowExecutionOptions::default()
        };
        let dry_rep =
            manager.execute_workflow(&wf, std::slice::from_ref(&md_file), &dry_opts, &ctx_dry)?;
        assert_eq!(dry_rep.node_results[0].status, WorkflowNodeStatus::DryRun);
        assert!(!out_dir.join("team").join("q4").join("agenda.html").exists());

        let live_opts = WorkflowExecutionOptions {
            dry_run: false,
            ..dry_opts
        };
        let ctx_live = manager.create_context("wfl_live");
        let live_rep =
            manager.execute_workflow(&wf, std::slice::from_ref(&md_file), &live_opts, &ctx_live)?;
        assert_eq!(live_rep.succeeded_nodes, 1);
        assert!(out_dir.join("team").join("q4").join("agenda.html").exists());

        let ctx_cancel = manager.create_context("wfl_cancel");
        ctx_cancel.cancellation.cancel();
        let cancelled = manager.execute_workflow(&wf, &[md_file], &live_opts, &ctx_cancel);
        assert_eq!(
            cancelled.err().map(|e| e.diagnostic.code),
            Some(ErrorCode::JobCancelled)
        );

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }
}
