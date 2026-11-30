//! Stage 6 CLI subcommands (`workflow`, `batch`) delegated cleanly
//! through L5 `JobManager` (`MOD-RULE-03`, `FR-WFL-001`, `FR-BAT-002`).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use clap::{Args, Subcommand, ValueEnum};
use file_core::{
    BatchDefaults, CORE_SCHEMA_VERSION, CliExitCode, CollisionPolicy, CompressionProfile,
    CompressionRequest, CompressionStatus, ConversionRequest, ErrorCode, FileFusionConfig,
    FileFusionError, FileFusionResult, FormatId, StagedPath, resolve_mirrored_output_destination,
};
use job_manager::{
    JobManager, WorkflowExecutionOptions, WorkflowExecutionPlan, WorkflowExecutionReport,
    WorkflowValidationReport, inspect_file,
};
use serde::Serialize;

use crate::{
    CliProfile, CliTargetFormat, collision_policy, emit_json_stdout, emit_text_stdout,
    report_cli_error,
};

/// Output serialization format selector for `filefusion workflow export`.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub(crate) enum CliWorkflowFormat {
    Yaml,
    Json,
}

/// Subcommands under `filefusion workflow`.
#[derive(Debug, Subcommand)]
pub(crate) enum WorkflowAction {
    /// List built-in sample workflows and persisted workflows under `--store-dir`.
    Samples {
        /// Optional custom workflow store directory.
        #[arg(long, value_name = "DIR")]
        store_dir: Option<PathBuf>,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// List built-in optimization presets and custom presets under `--store-dir`.
    Presets {
        /// Optional custom preset store directory.
        #[arg(long, value_name = "DIR")]
        store_dir: Option<PathBuf>,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Export a built-in or stored workflow definition to canonical YAML or JSON.
    Export {
        /// Workflow slug identifier to export.
        #[arg(value_name = "WORKFLOW_ID")]
        workflow_id: String,
        /// Target serialization format.
        #[arg(long, value_enum, default_value = "yaml")]
        format: CliWorkflowFormat,
        /// Optional output file path (prints to stdout when omitted).
        #[arg(short, long, value_name = "PATH")]
        output: Option<PathBuf>,
        /// Optional custom workflow store directory.
        #[arg(long, value_name = "DIR")]
        store_dir: Option<PathBuf>,
        /// Emit machine-readable JSON wrapper when writing to `--output`.
        #[arg(long)]
        json: bool,
    },
    /// Validate a JSON or YAML workflow DAG definition without executing it (`FR-WFL-001`).
    Validate {
        /// Path to JSON or YAML workflow file.
        #[arg(value_name = "WORKFLOW_FILE")]
        workflow_file: PathBuf,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Validate and print deterministic topological wave stages for a workflow (`FR-WFL-001`).
    Plan {
        /// Path to JSON or YAML workflow file.
        #[arg(value_name = "WORKFLOW_FILE")]
        workflow_file: PathBuf,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Execute a declarative JSON/YAML DAG workflow over input files or directories (`FR-WFL-001`).
    Run {
        /// Path to JSON or YAML workflow file.
        #[arg(value_name = "WORKFLOW_FILE")]
        workflow_file: PathBuf,
        /// Input files or directories fed into workflow root nodes.
        #[arg(value_name = "INPUTS", required = true)]
        inputs: Vec<PathBuf>,
        /// Destination output directory for terminal leaf workflow artifacts.
        #[arg(short = 'o', long, value_name = "DIR")]
        output_dir: PathBuf,
        /// Optional input root directory used when `mirror_directories: true` is enabled.
        #[arg(long, value_name = "DIR")]
        mirror_root: Option<PathBuf>,
        /// Simulate routing conditions and step counts without modifying disk files.
        #[arg(long)]
        dry_run: bool,
        /// Keep intermediate staging artifacts under `--output-dir` instead of cleaning on finish.
        #[arg(long)]
        retain_intermediates: bool,
        /// Abort remaining DAG layers immediately on first node error.
        #[arg(long)]
        fail_fast: bool,
        /// Provide runtime secret `KEY=PATH` (reads trimmed passphrase from file, never logged).
        #[arg(long, value_name = "KEY=PATH")]
        secret_file: Vec<String>,
        /// Traverse dot-prefixed hidden files and folders when expanding directory inputs.
        #[arg(long)]
        include_hidden: bool,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
}

/// Arguments for `filefusion batch` mirrored template processing (`FR-BAT-002`).
#[derive(Debug, Args)]
#[allow(clippy::struct_excessive_bools)]
pub(crate) struct BatchArgs {
    /// Input files or directories to process.
    #[arg(value_name = "INPUTS", required = true)]
    pub(crate) inputs: Vec<PathBuf>,
    /// Destination root directory for batch outputs.
    #[arg(short = 'o', long, value_name = "DIR")]
    pub(crate) output_dir: PathBuf,
    /// Input root directory whose relative subdirectory tree is mirrored under `--output-dir`.
    #[arg(long, value_name = "DIR")]
    pub(crate) mirror_root: Option<PathBuf>,
    /// Filename template (`{stem}`, `{ext}`, `{date}`, `{hash8}`, `{profile}`, `{index}`).
    #[arg(long, default_value = "{stem}.{ext}")]
    pub(crate) template: String,
    /// Target format for batch conversion mode (omit to run compression mode).
    #[arg(long = "to", value_enum)]
    pub(crate) target_format: Option<CliTargetFormat>,
    /// Preset optimization profile when compressing batch items.
    #[arg(long, value_enum, default_value = "balanced")]
    pub(crate) profile: CliProfile,
    /// Strip non-essential EXIF/XMP/document privacy metadata.
    #[arg(long)]
    pub(crate) strip_metadata: bool,
    /// Allow conversion even when pre-flight warns of breaking structural loss.
    #[arg(long)]
    pub(crate) force_loss: bool,
    /// Allow same-format compression output even if it does not shrink.
    #[arg(long)]
    pub(crate) no_noop_guard: bool,
    /// Overwrite existing destination files instead of renaming/skipping.
    #[arg(long)]
    pub(crate) overwrite: bool,
    /// Skip files whose resolved destination already exists.
    #[arg(long)]
    pub(crate) skip_existing: bool,
    /// Preview resolved destination paths without writing output files.
    #[arg(long)]
    pub(crate) dry_run: bool,
    /// Traverse dot-prefixed hidden files and folders when walking directories.
    #[arg(long)]
    pub(crate) include_hidden: bool,
    /// Emit machine-readable JSON output.
    #[arg(long)]
    pub(crate) json: bool,
}

#[derive(Debug, Serialize)]
struct WorkflowExportReceipt {
    schema_version: u32,
    workflow_id: String,
    format: &'static str,
    output_path: PathBuf,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
enum BatchItemOutcomeStatus {
    Succeeded,
    Skipped,
    DryRun,
    Failed,
}

#[derive(Debug, Serialize)]
struct BatchItemReceipt {
    input_path: PathBuf,
    output_path: Option<PathBuf>,
    status: BatchItemOutcomeStatus,
    detail: String,
}

#[derive(Debug, Serialize)]
struct BatchExecutionReport {
    schema_version: u32,
    mode: &'static str,
    output_dir: PathBuf,
    mirror_root: Option<PathBuf>,
    naming_template: String,
    dry_run: bool,
    total_inputs: usize,
    succeeded: usize,
    skipped: usize,
    failed: usize,
    items: Vec<BatchItemReceipt>,
}

pub(crate) const fn workflow_action_wants_json(action: &WorkflowAction) -> bool {
    match action {
        WorkflowAction::Samples { json, .. }
        | WorkflowAction::Presets { json, .. }
        | WorkflowAction::Export { json, .. }
        | WorkflowAction::Validate { json, .. }
        | WorkflowAction::Plan { json, .. }
        | WorkflowAction::Run { json, .. } => *json,
    }
}

pub(crate) fn handle_workflow_command(
    action: &WorkflowAction,
    config: &FileFusionConfig,
    log_json: bool,
) -> CliExitCode {
    let mgr = JobManager::from_config(config);
    match action {
        WorkflowAction::Samples { store_dir, json } => {
            match mgr.list_workflows(store_dir.as_deref()) {
                Ok(workflows) => {
                    if *json {
                        emit_json_stdout(&workflows)
                    } else {
                        let mut out = format!("Workflows ({}):\n", workflows.len());
                        for wf in &workflows {
                            let _ = writeln!(
                                out,
                                "  - {} ({} nodes): {}",
                                wf.workflow_id,
                                wf.nodes.len(),
                                wf.name
                            );
                        }
                        emit_text_stdout(&out, false)
                    }
                }
                Err(err) => report_cli_error(&err, *json || log_json),
            }
        }
        WorkflowAction::Presets { store_dir, json } => match mgr.list_presets(store_dir.as_deref())
        {
            Ok(presets) => {
                if *json {
                    emit_json_stdout(&presets)
                } else {
                    let mut out = format!("Optimization Presets ({}):\n", presets.len());
                    for p in &presets {
                        let _ = writeln!(out, "  - {} [{:?}]: {}", p.preset_id, p.domain, p.name);
                    }
                    emit_text_stdout(&out, false)
                }
            }
            Err(err) => report_cli_error(&err, *json || log_json),
        },
        WorkflowAction::Export {
            workflow_id,
            format,
            output,
            store_dir,
            json,
        } => handle_workflow_export(
            &mgr,
            workflow_id,
            *format,
            output.as_deref(),
            store_dir.as_deref(),
            *json,
            log_json,
        ),
        WorkflowAction::Validate {
            workflow_file,
            json,
        } => handle_workflow_validate(&mgr, workflow_file, *json, log_json),
        WorkflowAction::Plan {
            workflow_file,
            json,
        } => handle_workflow_plan(&mgr, workflow_file, *json, log_json),
        WorkflowAction::Run { .. } => handle_workflow_run(&mgr, action, log_json),
    }
}

fn handle_workflow_export(
    mgr: &JobManager,
    workflow_id: &str,
    format: CliWorkflowFormat,
    output: Option<&Path>,
    store_dir: Option<&Path>,
    json: bool,
    log_json: bool,
) -> CliExitCode {
    let wf = match mgr.load_workflow(store_dir, workflow_id) {
        Ok(wf) => wf,
        Err(err) => return report_cli_error(&err, json || log_json),
    };
    let (format_label, rendered) = match format {
        CliWorkflowFormat::Yaml => ("yaml", mgr.export_workflow_yaml(&wf)),
        CliWorkflowFormat::Json => ("json", mgr.export_workflow_json(&wf)),
    };
    let rendered = match rendered {
        Ok(s) => s,
        Err(err) => return report_cli_error(&err, json || log_json),
    };
    if let Some(out_path) = output {
        if let Some(parent) = out_path.parent()
            && !parent.as_os_str().is_empty()
            && let Err(err) = fs::create_dir_all(parent)
        {
            return report_cli_error(&FileFusionError::from(err), json || log_json);
        }
        let write_res = (|| -> FileFusionResult<PathBuf> {
            let staged = StagedPath::create_sibling(out_path)?;
            fs::write(staged.staged_path(), rendered)?;
            staged.promote(CollisionPolicy::OverwriteWithBackup)
        })();
        return match write_res {
            Ok(promoted) => {
                if json {
                    emit_json_stdout(&WorkflowExportReceipt {
                        schema_version: CORE_SCHEMA_VERSION,
                        workflow_id: wf.workflow_id,
                        format: format_label,
                        output_path: promoted,
                    })
                } else {
                    emit_text_stdout(
                        &format!(
                            "Exported workflow `{}` ({format_label}) to {}",
                            wf.workflow_id,
                            promoted.display()
                        ),
                        false,
                    )
                }
            }
            Err(err) => report_cli_error(&err, json || log_json),
        };
    }
    emit_text_stdout(&rendered, false)
}

fn handle_workflow_validate(
    mgr: &JobManager,
    workflow_file: &Path,
    json: bool,
    log_json: bool,
) -> CliExitCode {
    let wf = match fs::read_to_string(workflow_file)
        .map_err(FileFusionError::from)
        .and_then(|raw| mgr.parse_workflow_str(&raw))
    {
        Ok(wf) => wf,
        Err(err) => return report_cli_error(&err, json || log_json),
    };
    let report = mgr.validate_workflow(&wf);
    let code = if json {
        emit_json_stdout(&report)
    } else {
        emit_text_stdout(&format_validation_human(&report), false)
    };
    if !report.valid && code == CliExitCode::Success {
        CliExitCode::InvalidUsage
    } else {
        code
    }
}

fn handle_workflow_plan(
    mgr: &JobManager,
    workflow_file: &Path,
    json: bool,
    log_json: bool,
) -> CliExitCode {
    let wf = match fs::read_to_string(workflow_file)
        .map_err(FileFusionError::from)
        .and_then(|raw| mgr.parse_workflow_str(&raw))
    {
        Ok(wf) => wf,
        Err(err) => return report_cli_error(&err, json || log_json),
    };
    match mgr.plan_workflow(&wf) {
        Ok(plan) => {
            if json {
                emit_json_stdout(&plan)
            } else {
                emit_text_stdout(&format_plan_human(&plan), false)
            }
        }
        Err(err) => report_cli_error(&err, json || log_json),
    }
}

fn handle_workflow_run(mgr: &JobManager, action: &WorkflowAction, log_json: bool) -> CliExitCode {
    let WorkflowAction::Run {
        workflow_file,
        inputs,
        output_dir,
        mirror_root,
        dry_run,
        retain_intermediates,
        fail_fast,
        secret_file,
        include_hidden,
        json,
    } = action
    else {
        return CliExitCode::InvalidUsage;
    };
    let secrets = match load_secret_file_map(secret_file) {
        Ok(map) => map,
        Err(err) => return report_cli_error(&err, *json || log_json),
    };
    let expanded_inputs = match collect_input_files(inputs, *include_hidden) {
        Ok(files) => files,
        Err(err) => return report_cli_error(&err, *json || log_json),
    };
    let opts = WorkflowExecutionOptions {
        output_dir: output_dir.clone(),
        mirror_root: mirror_root.clone(),
        dry_run: *dry_run,
        retain_intermediate_outputs: *retain_intermediates,
        passphrase_overrides: secrets,
        fail_fast: *fail_fast,
    };
    let ctx = mgr.create_context("cli-workflow-run");
    match mgr.execute_workflow_file(workflow_file, &expanded_inputs, &opts, &ctx) {
        Ok(report) => {
            let emit_code = if *json {
                emit_json_stdout(&report)
            } else {
                emit_text_stdout(&format_execution_human(&report), false)
            };
            if report.failed_nodes > 0 && emit_code == CliExitCode::Success {
                CliExitCode::OperationalFailure
            } else {
                emit_code
            }
        }
        Err(err) => report_cli_error(&err, *json || log_json),
    }
}

pub(crate) fn handle_batch_command(
    args: &BatchArgs,
    config: &FileFusionConfig,
    log_json: bool,
) -> CliExitCode {
    let policy = if args.skip_existing {
        CollisionPolicy::Skip
    } else {
        collision_policy(args.overwrite)
    };
    let mgr = JobManager::from_config(config);
    let ctx = mgr.create_context("cli-batch");
    let files = match collect_input_files(&args.inputs, args.include_hidden) {
        Ok(files) => files,
        Err(err) => return report_cli_error(&err, args.json || log_json),
    };
    let target_fmt = args.target_format.map(FormatId::from);
    let profile = CompressionProfile::from(args.profile);

    let mut receipts = Vec::with_capacity(files.len());
    let mut succeeded = 0usize;
    let mut skipped = 0usize;
    let mut failed = 0usize;

    for (idx, input) in files.iter().enumerate() {
        let receipt =
            match process_batch_item(&mgr, &ctx, args, input, idx, target_fmt, profile, policy) {
                Ok(receipt) => receipt,
                Err(err) => return report_cli_error(&err, args.json || log_json),
            };
        match receipt.status {
            BatchItemOutcomeStatus::Succeeded | BatchItemOutcomeStatus::DryRun => succeeded += 1,
            BatchItemOutcomeStatus::Skipped => skipped += 1,
            BatchItemOutcomeStatus::Failed => failed += 1,
        }
        receipts.push(receipt);
    }

    let report = BatchExecutionReport {
        schema_version: CORE_SCHEMA_VERSION,
        mode: if target_fmt.is_some() {
            "convert"
        } else {
            "compress"
        },
        output_dir: args.output_dir.clone(),
        mirror_root: args.mirror_root.clone(),
        naming_template: args.template.clone(),
        dry_run: args.dry_run,
        total_inputs: files.len(),
        succeeded,
        skipped,
        failed,
        items: receipts,
    };

    let code = if args.json {
        emit_json_stdout(&report)
    } else {
        emit_text_stdout(&format_batch_human(&report), false)
    };
    if failed > 0 && code == CliExitCode::Success {
        CliExitCode::OperationalFailure
    } else {
        code
    }
}

#[allow(clippy::too_many_arguments)]
fn process_batch_item(
    mgr: &JobManager,
    ctx: &file_core::JobContext,
    args: &BatchArgs,
    input: &Path,
    idx: usize,
    target_fmt: Option<FormatId>,
    profile: CompressionProfile,
    policy: CollisionPolicy,
) -> FileFusionResult<BatchItemReceipt> {
    let target_ext = target_fmt.and_then(|fmt| fmt.canonical_extensions().first().copied());
    let Some(dest) = resolve_cli_mirrored_destination(
        input,
        Some(&args.output_dir),
        args.mirror_root.as_deref(),
        &args.template,
        target_ext,
        profile,
        idx,
        policy,
    )?
    else {
        return Ok(BatchItemReceipt {
            input_path: input.to_path_buf(),
            output_path: None,
            status: BatchItemOutcomeStatus::Skipped,
            detail: String::from("skipped due to collision_policy::skip"),
        });
    };

    if args.dry_run {
        return Ok(BatchItemReceipt {
            input_path: input.to_path_buf(),
            output_path: Some(dest),
            status: BatchItemOutcomeStatus::DryRun,
            detail: String::from("dry-run resolved destination"),
        });
    }

    if let Some(parent) = dest.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }

    if let Some(fmt) = target_fmt {
        let req = ConversionRequest {
            target_format: fmt,
            strip_metadata: args.strip_metadata,
            preserve_structure: true,
            fail_on_breaking_loss: !args.force_loss,
            page_range: None,
        };
        return Ok(match mgr.convert_file(input, &dest, &req, policy, ctx) {
            Ok(rep) => BatchItemReceipt {
                input_path: input.to_path_buf(),
                output_path: Some(PathBuf::from(rep.output_path)),
                status: BatchItemOutcomeStatus::Succeeded,
                detail: format!("converted to {:?}", rep.target_format),
            },
            Err(err) => BatchItemReceipt {
                input_path: input.to_path_buf(),
                output_path: None,
                status: BatchItemOutcomeStatus::Failed,
                detail: err.to_string(),
            },
        });
    }

    let req = CompressionRequest {
        profile,
        target_format: None,
        target_max_bytes: None,
        min_ssim: None,
        strip_metadata: args.strip_metadata,
        no_op_if_larger: !args.no_noop_guard,
    };
    Ok(
        match mgr.compress_file(input, &dest, &req, false, policy, ctx) {
            Ok(rep) => {
                let detail = match rep.status {
                    CompressionStatus::Optimized => {
                        format!("compressed {} -> {} bytes", rep.bytes_in, rep.bytes_out)
                    }
                    CompressionStatus::NoOpRetainedOriginal => {
                        String::from("retained original (no-op guard)")
                    }
                };
                BatchItemReceipt {
                    input_path: input.to_path_buf(),
                    output_path: rep.output_path.map(PathBuf::from),
                    status: BatchItemOutcomeStatus::Succeeded,
                    detail,
                }
            }
            Err(err) => BatchItemReceipt {
                input_path: input.to_path_buf(),
                output_path: None,
                status: BatchItemOutcomeStatus::Failed,
                detail: err.to_string(),
            },
        },
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn resolve_cli_mirrored_destination(
    input: &Path,
    output_dir: Option<&Path>,
    mirror_root: Option<&Path>,
    naming_template: &str,
    target_ext: Option<&str>,
    profile: CompressionProfile,
    index: usize,
    policy: CollisionPolicy,
) -> FileFusionResult<Option<PathBuf>> {
    let report = inspect_file(input, false)?;
    let hash8 = report
        .digests
        .blake3
        .get(..8)
        .unwrap_or("00000000")
        .to_owned();
    let defaults = BatchDefaults {
        collision_policy: policy,
        naming_template: naming_template.to_owned(),
        preserve_timestamps: true,
        no_op_if_larger: true,
    };
    resolve_mirrored_output_destination(
        input,
        output_dir,
        mirror_root,
        &hash8,
        profile.slug(),
        index,
        target_ext,
        &defaults,
    )
}

fn load_secret_file_map(specs: &[String]) -> FileFusionResult<BTreeMap<String, String>> {
    let mut map = BTreeMap::new();
    for spec in specs {
        let Some((key, path_str)) = spec.split_once('=') else {
            return Err(FileFusionError::new(
                ErrorCode::IoNotFound,
                format!("invalid `--secret-file` `{spec}` (expected `KEY=PATH`)"),
            ));
        };
        let key = key.trim();
        if key.is_empty() || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            return Err(FileFusionError::new(
                ErrorCode::SecTraversal,
                format!("invalid secret key `{key}` in `--secret-file`"),
            ));
        }
        let secret = fs::read_to_string(path_str.trim())?;
        let trimmed = secret.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            return Err(FileFusionError::new(
                ErrorCode::FmtDrm,
                format!("secret file for `{key}` must not be empty"),
            ));
        }
        map.insert(key.to_owned(), trimmed.to_owned());
    }
    Ok(map)
}

fn collect_input_files(inputs: &[PathBuf], include_hidden: bool) -> FileFusionResult<Vec<PathBuf>> {
    let mut collected = Vec::new();
    for path in inputs {
        let meta = fs::symlink_metadata(path)?;
        if meta.file_type().is_symlink() {
            return Err(FileFusionError::new(
                ErrorCode::SecTraversal,
                format!(
                    "symlink inputs are blocked by security policy: {}",
                    path.display()
                ),
            ));
        }
        if meta.is_file() {
            collected.push(path.clone());
        } else if meta.is_dir() {
            walk_dir_files(path, include_hidden, &mut collected)?;
        }
    }
    collected.sort();
    collected.dedup();
    if collected.is_empty() {
        return Err(FileFusionError::new(
            ErrorCode::IoNotFound,
            "no regular input files found for batch/workflow processing",
        ));
    }
    Ok(collected)
}

fn walk_dir_files(
    dir: &Path,
    include_hidden: bool,
    out: &mut Vec<PathBuf>,
) -> FileFusionResult<()> {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .collect();
    entries.sort();
    for entry in entries {
        let meta = fs::symlink_metadata(&entry)?;
        if meta.file_type().is_symlink() {
            continue;
        }
        let name = entry.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if !include_hidden && name.starts_with('.') {
            continue;
        }
        if meta.is_file() {
            out.push(entry);
        } else if meta.is_dir() {
            walk_dir_files(&entry, include_hidden, out)?;
        }
    }
    Ok(())
}

fn format_validation_human(report: &WorkflowValidationReport) -> String {
    let mut out = format!(
        "Workflow `{}` valid={} (roots={}, leaves={})\n",
        report.workflow_id,
        report.valid,
        report.root_nodes.join(","),
        report.leaf_nodes.join(","),
    );
    for issue in &report.issues {
        let node = issue.node_id.as_deref().unwrap_or("<workflow>");
        let _ = writeln!(
            out,
            "  - [{:?} / {}] ({node}): {}",
            issue.severity, issue.code, issue.message
        );
    }
    out
}

fn format_plan_human(plan: &WorkflowExecutionPlan) -> String {
    let mut out = format!(
        "Workflow Plan `{}` ({}) — {} wave layers, {} active nodes:\n",
        plan.workflow_id,
        plan.workflow_name,
        plan.total_layers,
        plan.ordered_nodes.len(),
    );
    for stage in &plan.stages {
        let _ = writeln!(
            out,
            "  Layer {}: [{}]",
            stage.layer,
            stage.node_ids.join(", ")
        );
    }
    out
}

fn format_execution_human(report: &WorkflowExecutionReport) -> String {
    let mut out = format!(
        "Workflow Run `{}` (dry_run={}): succeeded={}, skipped={}, failed={}\n",
        report.workflow_id,
        report.dry_run,
        report.succeeded_nodes,
        report.skipped_nodes,
        report.failed_nodes,
    );
    for node in &report.node_results {
        let _ = writeln!(
            out,
            "  - [L{}] {} ({:?}): matched={}, succeeded={}, skipped={}, failed={}",
            node.layer,
            node.node_id,
            node.status,
            node.matched_items,
            node.succeeded_items,
            node.skipped_items,
            node.failed_items,
        );
    }
    for out_path in &report.final_outputs {
        let _ = writeln!(out, "  Output: {}", out_path.display());
    }
    out
}

fn format_batch_human(report: &BatchExecutionReport) -> String {
    format!(
        "Batch ({}, dry_run={}): {} total -> succeeded={}, skipped={}, failed={}",
        report.mode,
        report.dry_run,
        report.total_inputs,
        report.succeeded,
        report.skipped,
        report.failed,
    )
}
