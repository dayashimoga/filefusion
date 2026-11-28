//! Stage 6 declarative JSON/YAML DAG workflow schema, validator, and topological planner
//! (`FR-WFL-001`, `FR-BAT-002`, `docs/CONTRACTS.md` §4.2).
//!
//! Parses portable JSON and YAML workflow DAG definitions, validates structural integrity,
//! slug identifiers, routing expressions, parameter bounds, and acyclicity via deterministic
//! Kahn topological sorting, and produces layered execution plans for live multi-step DAG
//! orchestration (`6.2.1`) and CLI execution (`6.2.2`).

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};

use conversion_core::tabular::{convert_structured_data, parse_structured_value};
use file_core::{
    CORE_SCHEMA_VERSION, CollisionPolicy, CompressionProfile, ErrorCode, FileFusionError,
    FileFusionResult, FormatId, ProcessingDomain,
};
use optimization_engine::ArchiveContainerKind;
use serde::{Deserialize, Serialize};

use crate::JobManager;
use crate::presets::{validate_slug_id, write_json_atomic};

const fn default_schema_version() -> u32 {
    CORE_SCHEMA_VERSION
}

const fn default_true() -> bool {
    true
}

fn default_naming_template() -> String {
    String::from("{stem}.{ext}")
}

const fn default_profile() -> CompressionProfile {
    CompressionProfile::BalancedOptimal
}

const fn default_opacity() -> f32 {
    0.25
}

const fn default_font_size() -> f32 {
    24.0
}

/// Conditional routing predicate evaluated before executing a [`WorkflowNode`] (`FR-WFL-001`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkflowCondition {
    /// Accepted high-level processing domains (empty matches any domain).
    pub domains: Vec<ProcessingDomain>,
    /// Accepted canonical formats (empty matches any format).
    pub formats: Vec<FormatId>,
    /// Accepted lowercase file extensions without leading dot (empty matches any extension).
    pub extensions: Vec<String>,
    /// Inclusive lower bound on item byte length.
    pub min_size_bytes: Option<u64>,
    /// Inclusive upper bound on item byte length.
    pub max_size_bytes: Option<u64>,
    /// Skip this node if any enabled upstream parent failed or filtered out the item.
    #[serde(default = "default_true")]
    pub require_parent_success: bool,
}

impl Default for WorkflowCondition {
    fn default() -> Self {
        Self {
            domains: Vec::new(),
            formats: Vec::new(),
            extensions: Vec::new(),
            min_size_bytes: None,
            max_size_bytes: None,
            require_parent_success: true,
        }
    }
}

impl WorkflowCondition {
    /// Evaluates whether a candidate file matches all configured routing constraints.
    #[must_use]
    pub fn matches(
        &self,
        domain: ProcessingDomain,
        format: FormatId,
        extension: Option<&str>,
        size_bytes: u64,
        parent_succeeded: bool,
    ) -> bool {
        if self.require_parent_success && !parent_succeeded {
            return false;
        }
        if !self.domains.is_empty() && !self.domains.contains(&domain) {
            return false;
        }
        if !self.formats.is_empty() && !self.formats.contains(&format) {
            return false;
        }
        if !self.extensions.is_empty() {
            let ext_norm = extension
                .unwrap_or_default()
                .trim_start_matches('.')
                .to_ascii_lowercase();
            let matched = self.extensions.iter().any(|allowed| {
                allowed
                    .trim_start_matches('.')
                    .eq_ignore_ascii_case(&ext_norm)
            });
            if !matched {
                return false;
            }
        }
        if self.min_size_bytes.is_some_and(|min| size_bytes < min) {
            return false;
        }
        if self.max_size_bytes.is_some_and(|max| size_bytes > max) {
            return false;
        }
        true
    }
}

/// Typed operation executed by a single node inside a declarative `FileFusion` workflow DAG.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WorkflowAction {
    /// Gates/routes items matching `node.condition` without modifying payloads.
    Filter {},
    /// Inspects signatures, streams, and structural health metadata (`FR-FILE-001`).
    Inspect {
        /// Perform extended structural inspection when supported by the format.
        #[serde(default)]
        deep: bool,
    },
    /// Strips EXIF/XMP/IPTC/document metadata for privacy compliance (`FR-META-001`).
    MetadataScrub {
        /// Strip only geolocation tags while retaining general descriptive fields.
        #[serde(default)]
        strip_gps_only: bool,
    },
    /// Compresses or transcodes media/archive streams (`FR-CMP-001`, `FR-CMP-002`).
    Compress {
        /// Target compression tradeoff tier.
        #[serde(default = "default_profile")]
        profile: CompressionProfile,
        /// Optional target format override (e.g. `Png` -> `Webp`).
        #[serde(default)]
        target_format: Option<FormatId>,
        /// Strip non-essential metadata during recompression.
        #[serde(default)]
        strip_metadata: bool,
        /// Keep original payload if compressed candidate does not shrink (`FR-CMP-002`).
        #[serde(default = "default_true")]
        no_op_if_larger: bool,
        /// Optional strict maximum output size target in bytes.
        #[serde(default)]
        target_max_bytes: Option<u64>,
        /// Optional minimum perceptual SSIM floor (`0.0..=1.0`).
        #[serde(default)]
        min_ssim: Option<f64>,
    },
    /// Converts files across supported document, tabular, ebook, or media formats (`FR-DOC-001`).
    Convert {
        /// Target output format.
        target_format: FormatId,
        /// Strip non-essential metadata on export.
        #[serde(default)]
        strip_metadata: bool,
    },
    /// Packs upstream artifacts into a portable compressed archive (`FR-ARC-001`, `FR-WFL-001`).
    ArchivePack {
        /// Target archive container format (e.g. `tar_zst`, `zip`, `seven_z`).
        container: ArchiveContainerKind,
        /// Output archive filename (relative filename only; traversal segments forbidden).
        archive_name: String,
        /// Strip archive member ownership/timestamps metadata when supported.
        #[serde(default)]
        strip_metadata: bool,
    },
    /// Applies a diagonal or corner vector watermark across PDF pages (`FR-PDF-001`).
    PdfWatermark {
        /// Non-empty visible watermark text.
        text: String,
        /// Watermark opacity within `0.0..=1.0`.
        #[serde(default = "default_opacity")]
        opacity: f32,
        /// Font size in PDF points (`> 0.0`).
        #[serde(default = "default_font_size")]
        font_size: f32,
        /// Rotation angle in degrees.
        #[serde(default)]
        rotation_deg: f32,
    },
    /// Configures PDF encryption and viewer permission flags (`FR-PDF-002`).
    PdfProtect {
        /// Optional environment variable name providing runtime passphrase (never stored inline).
        #[serde(default)]
        passphrase_env: Option<String>,
        /// Permit printing in conforming PDF viewers.
        #[serde(default = "default_true")]
        allow_print: bool,
        /// Permit text/graphics copy in conforming PDF viewers.
        #[serde(default = "default_true")]
        allow_copy: bool,
    },
    /// Encrypts outputs into `.ffenc` authenticated XChaCha20-Poly1305 containers (`FR-ENC-001`).
    EncryptFfenc {
        /// Environment variable name holding runtime encryption passphrase (`NFR-SEC-002`).
        passphrase_env: String,
        /// Scrub plaintext metadata before encryption.
        #[serde(default)]
        strip_metadata: bool,
    },
    /// Scans upstream outputs for duplicates and plans/executes reversible quarantine (`FR-DEDUP-001`).
    DedupQuarantine {
        /// Run dry-run reclamation planning without moving files.
        #[serde(default = "default_true")]
        dry_run: bool,
    },
}

/// Single step in a declarative `FileFusion` workflow DAG (`FR-WFL-001`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorkflowNode {
    /// Stable node identifier within the workflow (ASCII slug).
    pub node_id: String,
    /// Human-readable step label displayed in pipeline graphs.
    pub label: String,
    /// Upstream `node_id` values that must complete prior to evaluating this node.
    #[serde(default)]
    pub depends_on: Vec<String>,
    /// Conditional filter evaluated prior to executing `action`.
    #[serde(default)]
    pub condition: WorkflowCondition,
    /// Typed processing action for this node.
    pub action: WorkflowAction,
    /// Disabled nodes remain visible in definitions while validation ensures active chains stay valid.
    #[serde(default = "default_true")]
    pub enabled: bool,
}

/// Portable declarative workflow DAG definition serialized as JSON or YAML (`FR-WFL-001`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorkflowDefinition {
    /// Machine-readable schema version matching [`CORE_SCHEMA_VERSION`].
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    /// Stable workflow slug identifier.
    pub workflow_id: String,
    /// Human-readable workflow title.
    pub name: String,
    /// Concise summary of workflow behavior and intent.
    #[serde(default)]
    pub description: String,
    /// Default batch output naming template (`{stem}`, `{ext}`, `{date}`, etc.).
    #[serde(default = "default_naming_template")]
    pub naming_template: String,
    /// Preserve source subdirectories relative to batch input root (`FR-BAT-002`).
    #[serde(default)]
    pub mirror_directories: bool,
    /// Default output file collision policy.
    #[serde(default)]
    pub collision_policy: CollisionPolicy,
    /// Directed acyclic graph steps.
    pub nodes: Vec<WorkflowNode>,
}

/// Severity classification emitted by [`validate_workflow`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkflowIssueSeverity {
    /// Blocks planning and execution until resolved.
    Error,
    /// Non-fatal advisory note surfaced to authors.
    Warning,
}

/// Single diagnostic issue discovered while validating a [`WorkflowDefinition`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowValidationIssue {
    /// Stable machine-readable diagnostic code (e.g. `"WFL_CYCLE"`).
    pub code: String,
    /// Optional offending `node_id` associated with the diagnostic.
    pub node_id: Option<String>,
    /// Severity level (`Error` blocks topological planning).
    pub severity: WorkflowIssueSeverity,
    /// Human-readable explanation and remediation guidance.
    pub message: String,
}

/// Structural, security, and DAG acyclicity validation summary returned by [`validate_workflow`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowValidationReport {
    /// Validated `workflow_id`.
    pub workflow_id: String,
    /// `true` when zero [`WorkflowIssueSeverity::Error`] issues were found.
    pub valid: bool,
    /// Entry-point `node_id`s with zero declared dependencies.
    pub root_nodes: Vec<String>,
    /// Terminal `node_id`s having zero downstream dependents.
    pub leaf_nodes: Vec<String>,
    /// Collected validation errors and warnings.
    pub issues: Vec<WorkflowValidationIssue>,
}

impl WorkflowValidationReport {
    /// Returns `true` if any issue carries [`WorkflowIssueSeverity::Error`].
    #[must_use]
    pub fn has_errors(&self) -> bool {
        self.issues
            .iter()
            .any(|issue| issue.severity == WorkflowIssueSeverity::Error)
    }
}

/// Planned step entry in deterministic topological execution order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlannedWorkflowNode {
    /// 0-based sequential execution index across all planned nodes.
    pub step_index: usize,
    /// 0-based DAG wave depth (nodes sharing a `layer` have no inter-dependencies).
    pub layer: usize,
    /// Node slug identifier.
    pub node_id: String,
    /// Node display label.
    pub label: String,
    /// Sorted list of upstream `node_id` dependencies.
    pub depends_on: Vec<String>,
    /// Node routing condition copied from the definition.
    pub condition: WorkflowCondition,
    /// Action specification copied from the definition.
    pub action: WorkflowAction,
}

/// Group of independent DAG nodes belonging to the same parallel execution wave.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowExecutionStage {
    /// 0-based wave depth.
    pub layer: usize,
    /// Lexically ordered node IDs runnable in parallel within this wave.
    pub node_ids: Vec<String>,
}

/// Verified, topologically sorted execution plan produced by [`plan_workflow`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorkflowExecutionPlan {
    /// Schema version copied from [`WorkflowDefinition`].
    pub schema_version: u32,
    /// Workflow identifier.
    pub workflow_id: String,
    /// Human-readable workflow name.
    pub workflow_name: String,
    /// Batch output naming template carried from the definition.
    pub naming_template: String,
    /// Preserve subdirectory hierarchy under batch root (`FR-BAT-002`).
    pub mirror_directories: bool,
    /// Default output file collision policy.
    pub collision_policy: CollisionPolicy,
    /// Parallelizable topological stages (`layer = 0..total_layers`).
    pub stages: Vec<WorkflowExecutionStage>,
    /// Deterministic flattened topological execution order across all active nodes.
    pub ordered_nodes: Vec<PlannedWorkflowNode>,
    /// Total number of topological waves.
    pub total_layers: usize,
}

/// Exports a [`WorkflowDefinition`] to canonical portable YAML (`FR-WFL-001`).
///
/// # Errors
/// Returns [`FileFusionError`] if JSON serialization or YAML rendering fails.
pub fn export_workflow_yaml(workflow: &WorkflowDefinition) -> FileFusionResult<String> {
    let json = serde_json::to_string(workflow).map_err(|err| {
        FileFusionError::new(
            ErrorCode::IntInvariant,
            format!(
                "failed to serialize workflow `{}`: {err}",
                workflow.workflow_id
            ),
        )
    })?;
    convert_structured_data(&json, FormatId::Json, FormatId::Yaml, false)
}

/// Exports a [`WorkflowDefinition`] to pretty-printed portable JSON (`FR-WFL-001`).
///
/// # Errors
/// Returns [`FileFusionError`] if serialization fails.
pub fn export_workflow_json(workflow: &WorkflowDefinition) -> FileFusionResult<String> {
    serde_json::to_string_pretty(workflow).map_err(|err| {
        FileFusionError::new(
            ErrorCode::IntInvariant,
            format!(
                "failed to serialize workflow `{}` as JSON: {err}",
                workflow.workflow_id
            ),
        )
    })
}

/// Parses a [`WorkflowDefinition`] from either JSON or YAML text without validating graph edges.
///
/// Use [`validate_workflow`] or [`plan_workflow`] afterward to check cycles, missing nodes, and
/// action constraints.
///
/// # Errors
/// Returns [`FileFusionError`] on malformed JSON/YAML syntax, invalid `workflow_id` slug, or
/// schema type mismatches.
pub fn parse_workflow_str(raw: &str) -> FileFusionResult<WorkflowDefinition> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(FileFusionError::new(
            ErrorCode::FmtCorrupt,
            "workflow definition input is empty",
        ));
    }
    let workflow: WorkflowDefinition = if trimmed.starts_with('{') {
        serde_json::from_str(trimmed).map_err(|err| {
            FileFusionError::new(
                ErrorCode::FmtCorrupt,
                format!("invalid workflow JSON: {err}"),
            )
        })?
    } else {
        let val = parse_structured_value(raw, FormatId::Yaml)?;
        serde_json::from_value(val).map_err(|err| {
            FileFusionError::new(
                ErrorCode::FmtCorrupt,
                format!("invalid workflow YAML: {err}"),
            )
        })?
    };
    validate_slug_id(&workflow.workflow_id, "workflow_id")?;
    Ok(workflow)
}

/// Validates workflow schema metadata, security constraints, node parameters, and DAG acyclicity.
#[must_use]
pub fn validate_workflow(workflow: &WorkflowDefinition) -> WorkflowValidationReport {
    let mut issues = Vec::new();
    validate_header(workflow, &mut issues);

    let (node_map, enabled_ids) = collect_and_validate_nodes(workflow, &mut issues);
    let (root_nodes, leaf_nodes) =
        compute_roots_leaves_and_check_cycles(workflow, &node_map, &enabled_ids, &mut issues);

    let valid = !issues
        .iter()
        .any(|issue| issue.severity == WorkflowIssueSeverity::Error);

    WorkflowValidationReport {
        workflow_id: workflow.workflow_id.clone(),
        valid,
        root_nodes,
        leaf_nodes,
        issues,
    }
}

/// Validates and builds a deterministic layered topological execution plan for `workflow`.
///
/// # Errors
/// Returns [`FileFusionError`] (`ErrorCode::FmtCorrupt` or `ErrorCode::SecTraversal`) if
/// validation fails, cycles exist, or no enabled nodes remain to schedule.
pub fn plan_workflow(workflow: &WorkflowDefinition) -> FileFusionResult<WorkflowExecutionPlan> {
    let report = validate_workflow(workflow);
    if !report.valid {
        let summary = report
            .issues
            .iter()
            .filter(|issue| issue.severity == WorkflowIssueSeverity::Error)
            .map(|issue| format!("[{}] {}", issue.code, issue.message))
            .collect::<Vec<_>>()
            .join("; ");
        let err_code = if report
            .issues
            .iter()
            .any(|issue| issue.code == "WFL_PATH_TRAVERSAL")
        {
            ErrorCode::SecTraversal
        } else {
            ErrorCode::FmtCorrupt
        };
        return Err(FileFusionError::new(
            err_code,
            format!(
                "workflow `{}` failed validation: {summary}",
                workflow.workflow_id
            ),
        ));
    }

    let enabled_nodes: BTreeMap<String, &WorkflowNode> = workflow
        .nodes
        .iter()
        .filter(|node| node.enabled)
        .map(|node| (node.node_id.clone(), node))
        .collect();

    if enabled_nodes.is_empty() {
        return Err(FileFusionError::new(
            ErrorCode::FmtCorrupt,
            format!(
                "workflow `{}` has no enabled nodes to plan",
                workflow.workflow_id
            ),
        ));
    }

    let kahn = run_kahn_layers(&enabled_nodes)?;
    let mut stages_map: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    let mut ordered_nodes = Vec::with_capacity(kahn.len());

    for (step_index, (node_id, layer)) in kahn.into_iter().enumerate() {
        let Some(node) = enabled_nodes.get(&node_id) else {
            return Err(FileFusionError::new(
                ErrorCode::IntInvariant,
                format!("planned node `{node_id}` vanished from map"),
            ));
        };
        let mut deps: Vec<String> = node.depends_on.clone();
        deps.sort();
        deps.dedup();

        stages_map.entry(layer).or_default().push(node_id.clone());
        ordered_nodes.push(PlannedWorkflowNode {
            step_index,
            layer,
            node_id,
            label: node.label.clone(),
            depends_on: deps,
            condition: node.condition.clone(),
            action: node.action.clone(),
        });
    }

    let stages: Vec<WorkflowExecutionStage> = stages_map
        .into_iter()
        .map(|(layer, node_ids)| WorkflowExecutionStage { layer, node_ids })
        .collect();
    let total_layers = stages.len();

    Ok(WorkflowExecutionPlan {
        schema_version: workflow.schema_version,
        workflow_id: workflow.workflow_id.clone(),
        workflow_name: workflow.name.clone(),
        naming_template: workflow.naming_template.clone(),
        mirror_directories: workflow.mirror_directories,
        collision_policy: workflow.collision_policy,
        stages,
        ordered_nodes,
        total_layers,
    })
}

/// Returns built-in reference DAG workflow definitions shipped with `FileFusion` (`FR-WFL-001`).
#[must_use]
pub fn builtin_sample_workflows() -> Vec<WorkflowDefinition> {
    vec![
        sample_media_scrub_webp_workflow(),
        sample_office_pdf_encrypt_workflow(),
    ]
}

fn sample_media_scrub_webp_workflow() -> WorkflowDefinition {
    WorkflowDefinition {
        schema_version: CORE_SCHEMA_VERSION,
        workflow_id: String::from("watch-media-scrub-webp-archive"),
        name: String::from("Watch Media -> Scrub EXIF -> WebP -> .tar.zst"),
        description: String::from(
            "Canonical FR-WFL-001 pipeline: filter raster images, strip EXIF metadata, compress to WebP, and pack into a Zstandard tar archive.",
        ),
        naming_template: String::from("{stem}-{profile}.{ext}"),
        mirror_directories: true,
        collision_policy: CollisionPolicy::RenameWithSuffix,
        nodes: vec![
            WorkflowNode {
                node_id: String::from("filter-images"),
                label: String::from("Filter Raster Images >= 4 KiB"),
                depends_on: Vec::new(),
                condition: WorkflowCondition {
                    domains: vec![ProcessingDomain::RasterImage],
                    min_size_bytes: Some(4_096),
                    ..WorkflowCondition::default()
                },
                action: WorkflowAction::Filter {},
                enabled: true,
            },
            WorkflowNode {
                node_id: String::from("scrub-exif"),
                label: String::from("Strip Camera & GPS Metadata"),
                depends_on: vec![String::from("filter-images")],
                condition: WorkflowCondition::default(),
                action: WorkflowAction::MetadataScrub {
                    strip_gps_only: false,
                },
                enabled: true,
            },
            WorkflowNode {
                node_id: String::from("compress-webp"),
                label: String::from("Transcode to Balanced WebP"),
                depends_on: vec![String::from("scrub-exif")],
                condition: WorkflowCondition::default(),
                action: WorkflowAction::Compress {
                    profile: CompressionProfile::BalancedOptimal,
                    target_format: Some(FormatId::Webp),
                    strip_metadata: true,
                    no_op_if_larger: true,
                    target_max_bytes: None,
                    min_ssim: Some(0.95),
                },
                enabled: true,
            },
            WorkflowNode {
                node_id: String::from("pack-tar-zst"),
                label: String::from("Pack Optimized Bundle (.tar.zst)"),
                depends_on: vec![String::from("compress-webp")],
                condition: WorkflowCondition::default(),
                action: WorkflowAction::ArchivePack {
                    container: ArchiveContainerKind::TarZst,
                    archive_name: String::from("media-bundle.tar.zst"),
                    strip_metadata: true,
                },
                enabled: true,
            },
        ],
    }
}

fn sample_office_pdf_encrypt_workflow() -> WorkflowDefinition {
    WorkflowDefinition {
        schema_version: CORE_SCHEMA_VERSION,
        workflow_id: String::from("office-pdf-archive-encrypt"),
        name: String::from("Confidential Brief Fan-Out -> Watermark & ZIP -> Encrypt"),
        description: String::from(
            "Parallel fan-out/fan-in diamond DAG: inspect source documents, watermark PDFs in parallel with ZIP archival, then seal final package with .ffenc.",
        ),
        naming_template: String::from("{date}-{stem}.{ext}"),
        mirror_directories: false,
        collision_policy: CollisionPolicy::RenameWithSuffix,
        nodes: vec![
            WorkflowNode {
                node_id: String::from("inspect-input"),
                label: String::from("Inspect Input Signatures"),
                depends_on: Vec::new(),
                condition: WorkflowCondition {
                    domains: vec![ProcessingDomain::DocumentOrEbook],
                    ..WorkflowCondition::default()
                },
                action: WorkflowAction::Inspect { deep: true },
                enabled: true,
            },
            WorkflowNode {
                node_id: String::from("watermark-pdf"),
                label: String::from("Stamp Confidential Watermark"),
                depends_on: vec![String::from("inspect-input")],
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
                node_id: String::from("compress-doc-assets"),
                label: String::from("Compress Non-PDF Document Assets"),
                depends_on: vec![String::from("inspect-input")],
                condition: WorkflowCondition {
                    extensions: vec![String::from("docx"), String::from("xlsx")],
                    ..WorkflowCondition::default()
                },
                action: WorkflowAction::Compress {
                    profile: CompressionProfile::LosslessMaximum,
                    target_format: None,
                    strip_metadata: true,
                    no_op_if_larger: true,
                    target_max_bytes: None,
                    min_ssim: None,
                },
                enabled: true,
            },
            WorkflowNode {
                node_id: String::from("pack-zip"),
                label: String::from("Pack Combined ZIP Bundle"),
                depends_on: vec![
                    String::from("watermark-pdf"),
                    String::from("compress-doc-assets"),
                ],
                condition: WorkflowCondition::default(),
                action: WorkflowAction::ArchivePack {
                    container: ArchiveContainerKind::Zip,
                    archive_name: String::from("briefing-package.zip"),
                    strip_metadata: true,
                },
                enabled: true,
            },
            WorkflowNode {
                node_id: String::from("seal-ffenc"),
                label: String::from("Seal Bundle into .ffenc"),
                depends_on: vec![String::from("pack-zip")],
                condition: WorkflowCondition::default(),
                action: WorkflowAction::EncryptFfenc {
                    passphrase_env: String::from("FILEFUSION_WORKFLOW_PASSPHRASE"),
                    strip_metadata: true,
                },
                enabled: true,
            },
        ],
    }
}

impl JobManager {
    /// Returns `FileFusion`'s built-in sample DAG workflows.
    #[must_use]
    pub fn builtin_sample_workflows(&self) -> Vec<WorkflowDefinition> {
        let _ = &self.defaults;
        builtin_sample_workflows()
    }

    /// Parses a JSON or YAML workflow string into a [`WorkflowDefinition`].
    ///
    /// # Errors
    /// Returns [`FileFusionError`] on invalid JSON/YAML syntax or invalid `workflow_id`.
    pub fn parse_workflow_str(&self, raw: &str) -> FileFusionResult<WorkflowDefinition> {
        let _ = &self.defaults;
        parse_workflow_str(raw)
    }

    /// Exports a [`WorkflowDefinition`] as canonical YAML (`FR-WFL-001`).
    ///
    /// # Errors
    /// Returns [`FileFusionError`] on serialization errors.
    pub fn export_workflow_yaml(&self, workflow: &WorkflowDefinition) -> FileFusionResult<String> {
        let _ = &self.defaults;
        export_workflow_yaml(workflow)
    }

    /// Exports a [`WorkflowDefinition`] as pretty-printed JSON (`FR-WFL-001`).
    ///
    /// # Errors
    /// Returns [`FileFusionError`] on serialization errors.
    pub fn export_workflow_json(&self, workflow: &WorkflowDefinition) -> FileFusionResult<String> {
        let _ = &self.defaults;
        export_workflow_json(workflow)
    }

    /// Validates a [`WorkflowDefinition`] without altering disk state.
    #[must_use]
    pub fn validate_workflow(&self, workflow: &WorkflowDefinition) -> WorkflowValidationReport {
        let _ = &self.defaults;
        validate_workflow(workflow)
    }

    /// Validates and builds a deterministic topological execution plan (`6.1.2`).
    ///
    /// # Errors
    /// Returns [`FileFusionError`] if validation fails or cycles exist.
    pub fn plan_workflow(
        &self,
        workflow: &WorkflowDefinition,
    ) -> FileFusionResult<WorkflowExecutionPlan> {
        let _ = &self.defaults;
        plan_workflow(workflow)
    }

    /// Validates and persists a custom [`WorkflowDefinition`] atomically into
    /// `store_dir/<workflow_id>.json`.
    ///
    /// # Errors
    /// Returns [`FileFusionError`] if validation fails or filesystem staging fails.
    pub fn save_workflow(
        &self,
        store_dir: &Path,
        workflow: &WorkflowDefinition,
    ) -> FileFusionResult<PathBuf> {
        let _ = &self.defaults;
        let _plan = plan_workflow(workflow)?;
        fs::create_dir_all(store_dir)?;
        let path = store_dir.join(format!("{}.json", workflow.workflow_id));
        write_json_atomic(&path, workflow)?;
        Ok(path)
    }

    /// Loads a [`WorkflowDefinition`] by `workflow_id` from `store_dir` or falls back to
    /// [`builtin_sample_workflows`].
    ///
    /// # Errors
    /// Returns [`FileFusionError`] (`IoNotFound`) if missing or `FmtCorrupt` on invalid data.
    pub fn load_workflow(
        &self,
        store_dir: Option<&Path>,
        workflow_id: &str,
    ) -> FileFusionResult<WorkflowDefinition> {
        let _ = &self.defaults;
        validate_slug_id(workflow_id, "workflow_id")?;
        if let Some(dir) = store_dir {
            for ext in ["json", "yaml", "yml"] {
                let candidate = dir.join(format!("{workflow_id}.{ext}"));
                if candidate.exists() {
                    let raw = fs::read_to_string(&candidate)?;
                    return parse_workflow_str(&raw);
                }
            }
        }
        builtin_sample_workflows()
            .into_iter()
            .find(|wf| wf.workflow_id == workflow_id)
            .ok_or_else(|| {
                FileFusionError::new(
                    ErrorCode::IoNotFound,
                    format!("workflow `{workflow_id}` was not found"),
                )
            })
    }

    /// Lists all sample workflows combined with persisted workflows in `store_dir`.
    ///
    /// # Errors
    /// Returns [`FileFusionError`] on directory read or malformed JSON/YAML workflow definitions.
    pub fn list_workflows(
        &self,
        store_dir: Option<&Path>,
    ) -> FileFusionResult<Vec<WorkflowDefinition>> {
        let _ = &self.defaults;
        let mut workflows = builtin_sample_workflows();
        if let Some(dir) = store_dir
            && dir.exists()
        {
            for entry in fs::read_dir(dir)? {
                let entry = entry?;
                let path = entry.path();
                if !path.is_file() {
                    continue;
                }
                let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
                if !matches!(ext, "json" | "yaml" | "yml") {
                    continue;
                }
                let raw = fs::read_to_string(&path)?;
                let parsed = parse_workflow_str(&raw)?;
                if let Some(slot) = workflows
                    .iter_mut()
                    .find(|wf| wf.workflow_id == parsed.workflow_id)
                {
                    *slot = parsed;
                } else {
                    workflows.push(parsed);
                }
            }
        }
        workflows.sort_by(|a, b| a.workflow_id.cmp(&b.workflow_id));
        Ok(workflows)
    }

    /// Deletes persisted `<workflow_id>.json/yaml/yml` files from `store_dir` (`true` if removed).
    ///
    /// # Errors
    /// Returns [`FileFusionError`] if `workflow_id` violates slug rules or unlink fails.
    pub fn delete_workflow(&self, store_dir: &Path, workflow_id: &str) -> FileFusionResult<bool> {
        let _ = &self.defaults;
        validate_slug_id(workflow_id, "workflow_id")?;
        let mut removed = false;
        for ext in ["json", "yaml", "yml"] {
            let candidate = store_dir.join(format!("{workflow_id}.{ext}"));
            if candidate.exists() {
                fs::remove_file(candidate)?;
                removed = true;
            }
        }
        Ok(removed)
    }
}

fn push_issue(
    issues: &mut Vec<WorkflowValidationIssue>,
    code: &str,
    node_id: Option<&str>,
    severity: WorkflowIssueSeverity,
    message: String,
) {
    issues.push(WorkflowValidationIssue {
        code: String::from(code),
        node_id: node_id.map(str::to_owned),
        severity,
        message,
    });
}

fn validate_header(workflow: &WorkflowDefinition, issues: &mut Vec<WorkflowValidationIssue>) {
    if workflow.schema_version == 0 || workflow.schema_version > CORE_SCHEMA_VERSION {
        push_issue(
            issues,
            "WFL_SCHEMA_VERSION",
            None,
            WorkflowIssueSeverity::Error,
            format!(
                "unsupported schema_version {} (expected 1..={CORE_SCHEMA_VERSION})",
                workflow.schema_version
            ),
        );
    }
    if let Err(err) = validate_slug_id(&workflow.workflow_id, "workflow_id") {
        push_issue(
            issues,
            "WFL_INVALID_ID",
            None,
            WorkflowIssueSeverity::Error,
            err.to_string(),
        );
    }
    if workflow.name.trim().is_empty() {
        push_issue(
            issues,
            "WFL_EMPTY_NAME",
            None,
            WorkflowIssueSeverity::Error,
            String::from("workflow `name` must not be empty"),
        );
    }
    if workflow.naming_template.trim().is_empty() {
        push_issue(
            issues,
            "WFL_EMPTY_TEMPLATE",
            None,
            WorkflowIssueSeverity::Error,
            String::from("`naming_template` must not be empty"),
        );
    } else if has_unsafe_path_segment(&workflow.naming_template) {
        push_issue(
            issues,
            "WFL_PATH_TRAVERSAL",
            None,
            WorkflowIssueSeverity::Error,
            format!(
                "`naming_template` `{}` must be a plain filename pattern without directory separators, drive prefixes, or `..`",
                workflow.naming_template
            ),
        );
    }
    if workflow.nodes.is_empty() {
        push_issue(
            issues,
            "WFL_EMPTY_GRAPH",
            None,
            WorkflowIssueSeverity::Error,
            String::from("workflow must declare at least one DAG node"),
        );
    }
}

fn collect_and_validate_nodes<'a>(
    workflow: &'a WorkflowDefinition,
    issues: &mut Vec<WorkflowValidationIssue>,
) -> (BTreeMap<String, &'a WorkflowNode>, BTreeSet<String>) {
    let mut node_map = BTreeMap::new();
    let mut enabled_ids = BTreeSet::new();

    for node in &workflow.nodes {
        if let Err(err) = validate_slug_id(&node.node_id, "node_id") {
            push_issue(
                issues,
                "WFL_INVALID_NODE_ID",
                Some(&node.node_id),
                WorkflowIssueSeverity::Error,
                err.to_string(),
            );
        }
        if node_map.insert(node.node_id.clone(), node).is_some() {
            push_issue(
                issues,
                "WFL_DUPLICATE_NODE",
                Some(&node.node_id),
                WorkflowIssueSeverity::Error,
                format!("duplicate node_id `{}` in workflow DAG", node.node_id),
            );
        } else if node.enabled {
            enabled_ids.insert(node.node_id.clone());
        }
        if node.label.trim().is_empty() {
            push_issue(
                issues,
                "WFL_EMPTY_LABEL",
                Some(&node.node_id),
                WorkflowIssueSeverity::Warning,
                format!("node `{}` has an empty display label", node.node_id),
            );
        }
        if let (Some(min), Some(max)) =
            (node.condition.min_size_bytes, node.condition.max_size_bytes)
            && min > max
        {
            push_issue(
                issues,
                "WFL_INVALID_CONDITION",
                Some(&node.node_id),
                WorkflowIssueSeverity::Error,
                format!("condition min_size_bytes ({min}) exceeds max_size_bytes ({max})"),
            );
        }
        validate_node_action(node, issues);
    }

    for node in &workflow.nodes {
        for dep in &node.depends_on {
            if dep == &node.node_id {
                push_issue(
                    issues,
                    "WFL_SELF_DEPENDENCY",
                    Some(&node.node_id),
                    WorkflowIssueSeverity::Error,
                    format!("node `{}` cannot depend on itself", node.node_id),
                );
                continue;
            }
            match node_map.get(dep) {
                None => {
                    push_issue(
                        issues,
                        "WFL_MISSING_DEPENDENCY",
                        Some(&node.node_id),
                        WorkflowIssueSeverity::Error,
                        format!("node `{}` depends on unknown node `{dep}`", node.node_id),
                    );
                }
                Some(parent) if node.enabled && !parent.enabled => {
                    push_issue(
                        issues,
                        "WFL_DISABLED_DEPENDENCY",
                        Some(&node.node_id),
                        WorkflowIssueSeverity::Error,
                        format!(
                            "enabled node `{}` depends on disabled node `{dep}`",
                            node.node_id
                        ),
                    );
                }
                Some(_) => {}
            }
        }
    }

    (node_map, enabled_ids)
}

fn validate_node_action(node: &WorkflowNode, issues: &mut Vec<WorkflowValidationIssue>) {
    match &node.action {
        WorkflowAction::Compress {
            target_max_bytes,
            min_ssim,
            ..
        } => {
            if *target_max_bytes == Some(0) {
                push_issue(
                    issues,
                    "WFL_INVALID_TARGET_BYTES",
                    Some(&node.node_id),
                    WorkflowIssueSeverity::Error,
                    String::from("compress target_max_bytes must be >= 1 byte"),
                );
            }
            if let Some(ssim) = min_ssim
                && (!ssim.is_finite() || *ssim < 0.0 || *ssim > 1.0)
            {
                push_issue(
                    issues,
                    "WFL_INVALID_SSIM",
                    Some(&node.node_id),
                    WorkflowIssueSeverity::Error,
                    format!("compress min_ssim `{ssim}` must be within 0.0..=1.0"),
                );
            }
        }
        WorkflowAction::ArchivePack { archive_name, .. } => {
            let trimmed = archive_name.trim();
            if trimmed.is_empty() || has_unsafe_path_segment(trimmed) {
                push_issue(
                    issues,
                    "WFL_PATH_TRAVERSAL",
                    Some(&node.node_id),
                    WorkflowIssueSeverity::Error,
                    format!(
                        "archive_name `{archive_name}` must be a plain relative filename without directory separators, drive prefixes, or `..`"
                    ),
                );
            }
        }
        WorkflowAction::PdfWatermark {
            text,
            opacity,
            font_size,
            rotation_deg,
        } => {
            validate_pdf_watermark_action(
                &node.node_id,
                text,
                *opacity,
                *font_size,
                *rotation_deg,
                issues,
            );
        }
        WorkflowAction::PdfProtect {
            passphrase_env: Some(env_name),
            ..
        } => {
            validate_env_var_name(env_name, &node.node_id, issues);
        }
        WorkflowAction::EncryptFfenc { passphrase_env, .. } => {
            validate_env_var_name(passphrase_env, &node.node_id, issues);
        }
        WorkflowAction::Filter {}
        | WorkflowAction::Inspect { .. }
        | WorkflowAction::MetadataScrub { .. }
        | WorkflowAction::Convert { .. }
        | WorkflowAction::PdfProtect {
            passphrase_env: None,
            ..
        }
        | WorkflowAction::DedupQuarantine { .. } => {}
    }
}

fn validate_pdf_watermark_action(
    node_id: &str,
    text: &str,
    opacity: f32,
    font_size: f32,
    rotation_deg: f32,
    issues: &mut Vec<WorkflowValidationIssue>,
) {
    if text.trim().is_empty() {
        push_issue(
            issues,
            "WFL_EMPTY_WATERMARK",
            Some(node_id),
            WorkflowIssueSeverity::Error,
            String::from("pdf_watermark `text` must not be empty"),
        );
    }
    if !opacity.is_finite() || !(0.0..=1.0).contains(&opacity) {
        push_issue(
            issues,
            "WFL_INVALID_OPACITY",
            Some(node_id),
            WorkflowIssueSeverity::Error,
            format!("pdf_watermark opacity `{opacity}` must be within 0.0..=1.0"),
        );
    }
    if !font_size.is_finite() || font_size <= 0.0 {
        push_issue(
            issues,
            "WFL_INVALID_FONT_SIZE",
            Some(node_id),
            WorkflowIssueSeverity::Error,
            format!("pdf_watermark font_size `{font_size}` must be > 0.0"),
        );
    }
    if !rotation_deg.is_finite() {
        push_issue(
            issues,
            "WFL_INVALID_ROTATION",
            Some(node_id),
            WorkflowIssueSeverity::Error,
            String::from("pdf_watermark rotation_deg must be finite"),
        );
    }
}

fn validate_env_var_name(env_name: &str, node_id: &str, issues: &mut Vec<WorkflowValidationIssue>) {
    let valid = !env_name.is_empty()
        && env_name.len() <= 64
        && env_name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_');
    if !valid {
        push_issue(
            issues,
            "WFL_INVALID_ENV_VAR",
            Some(node_id),
            WorkflowIssueSeverity::Error,
            format!(
                "`passphrase_env` `{env_name}` must name an ASCII environment variable (`[A-Za-z0-9_]`)"
            ),
        );
    }
}

fn has_unsafe_path_segment(value: &str) -> bool {
    let trimmed = value.trim();
    trimmed.contains('\0')
        || trimmed.contains(['/', '\\', ':'])
        || trimmed.contains("..")
        || matches!(trimmed, "." | "..")
        || Path::new(trimmed).is_absolute()
}

fn compute_roots_leaves_and_check_cycles(
    workflow: &WorkflowDefinition,
    node_map: &BTreeMap<String, &WorkflowNode>,
    enabled_ids: &BTreeSet<String>,
    issues: &mut Vec<WorkflowValidationIssue>,
) -> (Vec<String>, Vec<String>) {
    let mut root_nodes = Vec::new();
    let mut has_dependent = BTreeSet::new();
    let mut in_degree: BTreeMap<String, usize> = BTreeMap::new();
    let mut dependents: BTreeMap<String, Vec<String>> = BTreeMap::new();

    for id in node_map.keys() {
        in_degree.insert(id.clone(), 0);
    }

    for node in &workflow.nodes {
        let mut unique_deps = BTreeSet::new();
        for dep in &node.depends_on {
            if dep != &node.node_id && node_map.contains_key(dep) && unique_deps.insert(dep.clone())
            {
                has_dependent.insert(dep.clone());
                dependents
                    .entry(dep.clone())
                    .or_default()
                    .push(node.node_id.clone());
                if let Some(deg) = in_degree.get_mut(&node.node_id) {
                    *deg += 1;
                }
            }
        }
        if unique_deps.is_empty() && node_map.contains_key(&node.node_id) {
            root_nodes.push(node.node_id.clone());
        }
    }

    root_nodes.sort();
    root_nodes.dedup();

    let mut leaf_nodes: Vec<String> = node_map
        .keys()
        .filter(|id| !has_dependent.contains(*id))
        .cloned()
        .collect();
    leaf_nodes.sort();

    if enabled_ids.is_empty() && !workflow.nodes.is_empty() {
        push_issue(
            issues,
            "WFL_NO_ENABLED_NODES",
            None,
            WorkflowIssueSeverity::Warning,
            String::from("all workflow nodes are currently disabled"),
        );
    }

    let mut queue: VecDeque<String> = in_degree
        .iter()
        .filter(|&(_, deg)| *deg == 0)
        .map(|(id, _)| id.clone())
        .collect();
    let mut visited = 0usize;

    while let Some(id) = queue.pop_front() {
        visited += 1;
        if let Some(children) = dependents.get(&id) {
            for child in children {
                if let Some(deg) = in_degree.get_mut(child) {
                    *deg = deg.saturating_sub(1);
                    if *deg == 0 {
                        queue.push_back(child.clone());
                    }
                }
            }
        }
    }

    if visited < node_map.len() {
        let mut cycle_nodes: Vec<String> = in_degree
            .into_iter()
            .filter_map(|(id, deg)| (deg > 0).then_some(id))
            .collect();
        cycle_nodes.sort();
        push_issue(
            issues,
            "WFL_CYCLE",
            cycle_nodes.first().map(String::as_str),
            WorkflowIssueSeverity::Error,
            format!(
                "cyclic dependency detected involving nodes: {}",
                cycle_nodes.join(", ")
            ),
        );
    }

    (root_nodes, leaf_nodes)
}

fn run_kahn_layers(
    nodes: &BTreeMap<String, &WorkflowNode>,
) -> FileFusionResult<Vec<(String, usize)>> {
    let mut in_degree: BTreeMap<String, usize> = BTreeMap::new();
    let mut layer_of: BTreeMap<String, usize> = BTreeMap::new();
    let mut dependents: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

    for (id, node) in nodes {
        let mut unique_deps = BTreeSet::new();
        for dep in &node.depends_on {
            if nodes.contains_key(dep) && unique_deps.insert(dep.clone()) {
                dependents
                    .entry(dep.clone())
                    .or_default()
                    .insert(id.clone());
            }
        }
        in_degree.insert(id.clone(), unique_deps.len());
        layer_of.insert(id.clone(), 0);
    }

    let mut frontier: Vec<String> = in_degree
        .iter()
        .filter(|&(_, deg)| *deg == 0)
        .map(|(id, _)| id.clone())
        .collect();
    frontier.sort();

    let mut ordered = Vec::with_capacity(nodes.len());
    while !frontier.is_empty() {
        let current_wave = std::mem::take(&mut frontier);
        let mut next_wave = Vec::new();
        for id in current_wave {
            let layer = *layer_of.get(&id).unwrap_or(&0);
            ordered.push((id.clone(), layer));
            if let Some(children) = dependents.get(&id) {
                for child in children {
                    if let Some(child_layer) = layer_of.get_mut(child) {
                        *child_layer = (*child_layer).max(layer + 1);
                    }
                    if let Some(deg) = in_degree.get_mut(child) {
                        *deg = deg.saturating_sub(1);
                        if *deg == 0 {
                            next_wave.push(child.clone());
                        }
                    }
                }
            }
        }
        next_wave.sort();
        frontier = next_wave;
    }

    if ordered.len() != nodes.len() {
        return Err(FileFusionError::new(
            ErrorCode::FmtCorrupt,
            "cannot build topological plan: cyclic dependencies remain",
        ));
    }

    Ok(ordered)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_workflows_roundtrip_yaml_and_json_and_plan_layers()
    -> Result<(), Box<dyn std::error::Error>> {
        let manager = JobManager::default();
        let samples = manager.builtin_sample_workflows();
        assert!(samples.len() >= 2);

        for sample in &samples {
            let report = manager.validate_workflow(sample);
            assert!(
                report.valid,
                "sample `{}` issues: {:?}",
                sample.workflow_id, report.issues
            );

            let yaml = manager.export_workflow_yaml(sample)?;
            let parsed_yaml = manager.parse_workflow_str(&yaml)?;
            assert_eq!(parsed_yaml.workflow_id, sample.workflow_id);
            assert_eq!(parsed_yaml.nodes.len(), sample.nodes.len());

            let json = manager.export_workflow_json(sample)?;
            let parsed_json = manager.parse_workflow_str(&json)?;
            assert_eq!(parsed_json.nodes.len(), sample.nodes.len());

            let plan = manager.plan_workflow(&parsed_yaml)?;
            assert_eq!(plan.ordered_nodes.len(), sample.nodes.len());
        }

        // Check diamond fan-out/fan-in wave assignment on sample #2.
        let diamond = &samples[1];
        let plan = manager.plan_workflow(diamond)?;
        assert_eq!(plan.total_layers, 4);
        assert_eq!(plan.stages[0].node_ids, vec!["inspect-input"]);
        assert_eq!(
            plan.stages[1].node_ids,
            vec!["compress-doc-assets", "watermark-pdf"]
        );
        assert_eq!(plan.stages[2].node_ids, vec!["pack-zip"]);
        assert_eq!(plan.stages[3].node_ids, vec!["seal-ffenc"]);

        Ok(())
    }

    #[test]
    fn validator_detects_cycles_self_loops_missing_deps_and_path_traversal() {
        let mut cyclic = builtin_sample_workflows()[0].clone();
        cyclic.nodes[0].depends_on = vec![String::from("pack-tar-zst")];
        let report = validate_workflow(&cyclic);
        assert!(!report.valid);
        assert!(report.has_errors());
        assert!(report.issues.iter().any(|i| i.code == "WFL_CYCLE"));
        assert!(plan_workflow(&cyclic).is_err());

        let mut bad = WorkflowDefinition {
            schema_version: CORE_SCHEMA_VERSION,
            workflow_id: String::from("bad-wf"),
            name: String::from("Broken workflow"),
            description: String::new(),
            naming_template: String::from("../{stem}.{ext}"),
            mirror_directories: false,
            collision_policy: CollisionPolicy::Skip,
            nodes: vec![
                WorkflowNode {
                    node_id: String::from("a"),
                    label: String::from("Self + missing"),
                    depends_on: vec![String::from("a"), String::from("ghost")],
                    condition: WorkflowCondition {
                        min_size_bytes: Some(500),
                        max_size_bytes: Some(100),
                        ..WorkflowCondition::default()
                    },
                    action: WorkflowAction::ArchivePack {
                        container: ArchiveContainerKind::Zip,
                        archive_name: String::from("../evil.zip"),
                        strip_metadata: true,
                    },
                    enabled: true,
                },
                WorkflowNode {
                    node_id: String::from("a"),
                    label: String::from("Duplicate id"),
                    depends_on: Vec::new(),
                    condition: WorkflowCondition::default(),
                    action: WorkflowAction::PdfWatermark {
                        text: String::from("  "),
                        opacity: 1.5,
                        font_size: 0.0,
                        rotation_deg: 0.0,
                    },
                    enabled: true,
                },
            ],
        };
        let bad_report = validate_workflow(&bad);
        assert!(!bad_report.valid);
        let codes: BTreeSet<&str> = bad_report.issues.iter().map(|i| i.code.as_str()).collect();
        for expected in [
            "WFL_PATH_TRAVERSAL",
            "WFL_DUPLICATE_NODE",
            "WFL_SELF_DEPENDENCY",
            "WFL_MISSING_DEPENDENCY",
            "WFL_INVALID_CONDITION",
            "WFL_EMPTY_WATERMARK",
            "WFL_INVALID_OPACITY",
            "WFL_INVALID_FONT_SIZE",
        ] {
            assert!(
                codes.contains(expected),
                "missing expected issue code `{expected}` in {codes:?}"
            );
        }

        // Verify disabled dependency blocks execution planning cleanly.
        bad.naming_template = String::from("{stem}.{ext}");
        bad.nodes = vec![
            WorkflowNode {
                node_id: String::from("root"),
                label: String::from("Root"),
                depends_on: Vec::new(),
                condition: WorkflowCondition::default(),
                action: WorkflowAction::Filter {},
                enabled: false,
            },
            WorkflowNode {
                node_id: String::from("child"),
                label: String::from("Child"),
                depends_on: vec![String::from("root")],
                condition: WorkflowCondition::default(),
                action: WorkflowAction::Filter {},
                enabled: true,
            },
        ];
        let dis_report = validate_workflow(&bad);
        assert!(
            dis_report
                .issues
                .iter()
                .any(|i| i.code == "WFL_DISABLED_DEPENDENCY")
        );
    }

    #[test]
    fn condition_routing_matches_domains_extensions_and_size_bounds() {
        let cond = WorkflowCondition {
            domains: vec![ProcessingDomain::RasterImage],
            formats: vec![FormatId::Png, FormatId::Jpeg],
            extensions: vec![String::from(".PNG"), String::from("jpg")],
            min_size_bytes: Some(1_024),
            max_size_bytes: Some(10_000),
            require_parent_success: true,
        };

        assert!(cond.matches(
            ProcessingDomain::RasterImage,
            FormatId::Png,
            Some("png"),
            2_048,
            true
        ));
        assert!(!cond.matches(
            ProcessingDomain::RasterImage,
            FormatId::Png,
            Some("png"),
            2_048,
            false
        ));
        assert!(!cond.matches(
            ProcessingDomain::DocumentOrEbook,
            FormatId::Pdf,
            Some("pdf"),
            2_048,
            true
        ));
        assert!(!cond.matches(
            ProcessingDomain::RasterImage,
            FormatId::Png,
            Some("png"),
            512,
            true
        ));
        assert!(!cond.matches(
            ProcessingDomain::RasterImage,
            FormatId::Png,
            Some("png"),
            20_000,
            true
        ));
        assert!(!cond.matches(
            ProcessingDomain::RasterImage,
            FormatId::Webp,
            Some("webp"),
            2_048,
            true
        ));
    }

    #[test]
    fn persists_and_lists_custom_workflows_atomically() -> Result<(), Box<dyn std::error::Error>> {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir = std::env::temp_dir().join(format!("ff_jm_s6_workflows_{nanos}"));
        let manager = JobManager::default();

        let mut custom = manager.load_workflow(None, "watch-media-scrub-webp-archive")?;
        custom.workflow_id = String::from("custom-image-pipeline");
        let saved_path = manager.save_workflow(&dir, &custom)?;
        assert!(saved_path.exists());

        let loaded = manager.load_workflow(Some(&dir), "custom-image-pipeline")?;
        assert_eq!(loaded.nodes.len(), 4);

        let all = manager.list_workflows(Some(&dir))?;
        assert!(
            all.iter()
                .any(|wf| wf.workflow_id == "custom-image-pipeline")
        );
        assert!(manager.delete_workflow(&dir, "custom-image-pipeline")?);
        assert!(manager.load_workflow(Some(&dir), "../evil").is_err());

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }
}
