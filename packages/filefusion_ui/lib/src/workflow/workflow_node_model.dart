import 'dart:convert';
import 'package:flutter/material.dart';

/// The 10 typed workflow actions matching `crates/job-manager/src/workflow.rs`.
enum WorkflowActionType {
  filter(
    id: 'filter',
    label: 'Filter',
    category: 'Ingest',
    description: 'Filter files by MIME type, extensions, or byte size bounds',
    icon: Icons.filter_alt_rounded,
    defaultParams: {'extensions': 'png,jpg,jpeg', 'max_size_mb': '50'},
  ),
  inspect(
    id: 'inspect',
    label: 'Inspect & Probe',
    category: 'Ingest',
    description: 'Deep container probing, magic-byte check, and BLAKE3 hashing',
    icon: Icons.search_rounded,
    defaultParams: {'deep_probe': 'true', 'compute_hash': 'blake3'},
  ),
  metadataScrub(
    id: 'metadata_scrub',
    label: 'Metadata Scrub',
    category: 'Transform',
    description:
        'Privacy scrubbing: strip GPS, camera EXIF, authors, and history',
    icon: Icons.cleaning_services_rounded,
    defaultParams: {'strip_gps': 'true', 'strip_exif': 'true'},
  ),
  compress(
    id: 'compress',
    label: 'Compress & Optimize',
    category: 'Transform',
    description: 'Adaptive compression with SSIM/PSNR perceptual constraint',
    icon: Icons.compress_rounded,
    defaultParams: {'preset': 'balanced', 'quality': '85'},
  ),
  convert(
    id: 'convert',
    label: 'Convert Format',
    category: 'Transform',
    description:
        'Cross-format document or image transcoding with fidelity check',
    icon: Icons.transform_rounded,
    defaultParams: {'target_format': 'webp'},
  ),
  archivePack(
    id: 'archive_pack',
    label: 'Archive Pack',
    category: 'Package',
    description:
        'Pack intermediate results into ZIP, TAR, or Zstandard archive',
    icon: Icons.archive_rounded,
    defaultParams: {'format': 'tar.zst', 'compression_level': '3'},
  ),
  pdfWatermark(
    id: 'pdf_watermark',
    label: 'PDF Watermark',
    category: 'Security',
    description:
        'Stamp diagonal text or image watermark with configurable opacity',
    icon: Icons.water_drop_rounded,
    defaultParams: {'text': 'CONFIDENTIAL', 'opacity': '0.3'},
  ),
  pdfProtect(
    id: 'pdf_protect',
    label: 'PDF Protect',
    category: 'Security',
    description: 'Encrypt PDF with AES-256 and restrict copy/print permissions',
    icon: Icons.lock_rounded,
    defaultParams: {'algorithm': 'aes256', 'permissions': 'print_only'},
  ),
  encryptFfenc(
    id: 'encrypt_ffenc',
    label: 'Encrypt (.ffenc)',
    category: 'Security',
    description: 'Standalone authenticated AES-256-GCM container encryption',
    icon: Icons.security_rounded,
    defaultParams: {'cipher': 'aes256_gcm', 'kdf': 'argon2id'},
  ),
  dedupQuarantine(
    id: 'dedup_quarantine',
    label: 'Dedup Quarantine',
    category: 'Package',
    description:
        'Safe content-defined chunk deduplication and quarantine isolation',
    icon: Icons.content_copy_rounded,
    defaultParams: {'policy': 'quarantine_duplicate'},
  );

  const WorkflowActionType({
    required this.id,
    required this.label,
    required this.category,
    required this.description,
    required this.icon,
    required this.defaultParams,
  });

  final String id;
  final String label;
  final String category;
  final String description;
  final IconData icon;
  final Map<String, String> defaultParams;
}

/// A single step/node in a directed acyclic graph (DAG) workflow.
class WorkflowNodeModel {
  WorkflowNodeModel({
    required this.id,
    required this.name,
    required this.actionType,
    Map<String, String>? parameters,
    List<String>? parents,
    this.condition,
  })  : parameters = parameters ?? Map.from(actionType.defaultParams),
        parents = parents ?? [];

  final String id;
  String name;
  WorkflowActionType actionType;
  Map<String, String> parameters;
  List<String> parents;
  String? condition;

  WorkflowNodeModel copyWith({
    String? id,
    String? name,
    WorkflowActionType? actionType,
    Map<String, String>? parameters,
    List<String>? parents,
    String? condition,
  }) {
    return WorkflowNodeModel(
      id: id ?? this.id,
      name: name ?? this.name,
      actionType: actionType ?? this.actionType,
      parameters: parameters ?? Map.from(this.parameters),
      parents: parents ?? List.from(this.parents),
      condition: condition ?? this.condition,
    );
  }

  Map<String, dynamic> toJson() {
    return {
      'id': id,
      'name': name,
      'action': actionType.id,
      'parents': parents,
      'parameters': parameters,
      if (condition != null) 'condition': condition,
    };
  }

  factory WorkflowNodeModel.fromJson(Map<String, dynamic> json) {
    final actionId = json['action'] as String? ?? 'filter';
    final actionType = WorkflowActionType.values.firstWhere(
      (a) => a.id == actionId,
      orElse: () => WorkflowActionType.filter,
    );
    return WorkflowNodeModel(
      id: json['id'] as String? ??
          'node_${DateTime.now().millisecondsSinceEpoch}',
      name: json['name'] as String? ?? 'Unnamed Step',
      actionType: actionType,
      parameters: (json['parameters'] as Map<String, dynamic>?)?.map(
            (k, v) => MapEntry(k, v.toString()),
          ) ??
          Map.from(actionType.defaultParams),
      parents: (json['parents'] as List<dynamic>?)
              ?.map((e) => e.toString())
              .toList() ??
          [],
      condition: json['condition'] as String?,
    );
  }
}

/// Structured validation report for a DAG workflow pipeline.
class WorkflowValidationResult {
  const WorkflowValidationResult({
    required this.isValid,
    required this.errors,
    required this.warnings,
    required this.nodeCount,
  });

  final bool isValid;
  final List<String> errors;
  final List<String> warnings;
  final int nodeCount;

  String get summary {
    if (!isValid) {
      return 'Validation Failed: ${errors.join("; ")}';
    }
    if (warnings.isNotEmpty) {
      return 'Valid DAG ($nodeCount nodes) with ${warnings.length} warning(s)';
    }
    return 'Valid DAG ($nodeCount nodes, 0 cycles)';
  }
}

/// A complete multi-step declarative DAG workflow pipeline (`FR-WFL-001`, `FR-WFL-002`).
class WorkflowPipelineModel {
  WorkflowPipelineModel({
    required this.id,
    required this.title,
    this.description = '',
    List<WorkflowNodeModel>? nodes,
  }) : nodes = nodes ?? [];

  final String id;
  String title;
  String description;
  final List<WorkflowNodeModel> nodes;

  /// Validates the DAG for cycles, non-empty node lists, and valid parent references.
  WorkflowValidationResult validate() {
    final errors = <String>[];
    final warnings = <String>[];

    if (nodes.isEmpty) {
      errors.add('Pipeline must contain at least one node');
      return WorkflowValidationResult(
        isValid: false,
        errors: errors,
        warnings: warnings,
        nodeCount: 0,
      );
    }

    final nodeIds = <String>{};
    for (final node in nodes) {
      if (!nodeIds.add(node.id)) {
        errors.add('Duplicate node ID: "${node.id}"');
      }
    }

    // Check parent references
    for (final node in nodes) {
      for (final parent in node.parents) {
        if (!nodeIds.contains(parent)) {
          errors.add(
              'Node "${node.name}" references non-existent parent "$parent"');
        }
        if (parent == node.id) {
          errors.add('Self-referencing cycle detected in node "${node.name}"');
        }
      }
    }

    // Topological cycle detection (Kahn's algorithm)
    if (errors.isEmpty) {
      final inDegree = <String, int>{for (final node in nodes) node.id: 0};
      final adjList = <String, List<String>>{
        for (final node in nodes) node.id: []
      };

      for (final node in nodes) {
        for (final parent in node.parents) {
          adjList[parent]!.add(node.id);
          inDegree[node.id] = (inDegree[node.id] ?? 0) + 1;
        }
      }

      final queue = <String>[];
      inDegree.forEach((id, degree) {
        if (degree == 0) queue.add(id);
      });

      int visited = 0;
      while (queue.isNotEmpty) {
        final current = queue.removeAt(0);
        visited++;
        for (final child in adjList[current]!) {
          inDegree[child] = inDegree[child]! - 1;
          if (inDegree[child] == 0) {
            queue.add(child);
          }
        }
      }

      if (visited != nodes.length) {
        errors.add(
            'Cycle detected in workflow DAG. Graph must be strictly acyclic.');
      }
    }

    // Quality warnings
    if (nodes.length == 1) {
      warnings.add(
          'Single-node pipeline. Multi-step workflows typically chain 2+ actions.');
    }

    return WorkflowValidationResult(
      isValid: errors.isEmpty,
      errors: errors,
      warnings: warnings,
      nodeCount: nodes.length,
    );
  }

  /// Serializes the pipeline to a clean portable YAML representation.
  String toYamlString() {
    final buffer = StringBuffer();
    buffer.writeln('version: "1.0"');
    buffer.writeln('id: "$id"');
    buffer.writeln('title: "$title"');
    if (description.isNotEmpty) {
      buffer.writeln('description: "$description"');
    }
    buffer.writeln('nodes:');
    for (final node in nodes) {
      buffer.writeln('  - id: "${node.id}"');
      buffer.writeln('    name: "${node.name}"');
      buffer.writeln('    action: "${node.actionType.id}"');
      if (node.parents.isNotEmpty) {
        buffer.writeln(
            '    parents: [${node.parents.map((p) => '"$p"').join(', ')}]');
      } else {
        buffer.writeln('    parents: []');
      }
      buffer.writeln('    parameters:');
      node.parameters.forEach((k, v) {
        buffer.writeln('      $k: "$v"');
      });
      if (node.condition != null) {
        buffer.writeln('    condition: "${node.condition}"');
      }
    }
    return buffer.toString();
  }

  /// Serializes the pipeline to standard JSON string.
  String toJsonString() {
    return const JsonEncoder.withIndent('  ').convert({
      'version': '1.0',
      'id': id,
      'title': title,
      'description': description,
      'nodes': nodes.map((n) => n.toJson()).toList(),
    });
  }

  // --- Built-in Pre-configured Workflow Templates ---

  /// Linear preset: Watch Media -> Filter -> Scrub -> WebP -> Archive
  static WorkflowPipelineModel linearMediaPreset() {
    return WorkflowPipelineModel(
      id: 'watch-media-scrub-webp-archive',
      title: 'Media Optimization & Archival Pipeline',
      description:
          'Filter images, strip EXIF metadata, compress to WebP, and pack into .tar.zst',
      nodes: [
        WorkflowNodeModel(
          id: 'step_filter',
          name: 'Filter Images',
          actionType: WorkflowActionType.filter,
          parameters: {'extensions': 'png,jpg,jpeg', 'max_size_mb': '100'},
        ),
        WorkflowNodeModel(
          id: 'step_scrub',
          name: 'Privacy Metadata Scrub',
          actionType: WorkflowActionType.metadataScrub,
          parents: ['step_filter'],
          parameters: {'strip_gps': 'true', 'strip_exif': 'true'},
        ),
        WorkflowNodeModel(
          id: 'step_convert',
          name: 'Transcode to WebP',
          actionType: WorkflowActionType.convert,
          parents: ['step_scrub'],
          parameters: {'target_format': 'webp', 'quality': '85'},
        ),
        WorkflowNodeModel(
          id: 'step_archive',
          name: 'Pack into .tar.zst',
          actionType: WorkflowActionType.archivePack,
          parents: ['step_convert'],
          parameters: {'format': 'tar.zst', 'compression_level': '3'},
        ),
      ],
    );
  }

  /// Diamond preset: Office Input -> PDF Watermark & HTML Convert -> Archive -> Encrypt
  static WorkflowPipelineModel diamondOfficePreset() {
    return WorkflowPipelineModel(
      id: 'office-pdf-archive-encrypt',
      title: 'Confidential Document Hardening & Encryption',
      description:
          'Diamond fan-out: PDF watermark and HTML conversion, fan-in to encrypted archive',
      nodes: [
        WorkflowNodeModel(
          id: 'step_input',
          name: 'Inspect Office Documents',
          actionType: WorkflowActionType.inspect,
          parameters: {'deep_probe': 'true'},
        ),
        WorkflowNodeModel(
          id: 'step_watermark',
          name: 'Stamp Confidential Watermark',
          actionType: WorkflowActionType.pdfWatermark,
          parents: ['step_input'],
          parameters: {'text': 'RESTRICTED / INTERNAL', 'opacity': '0.35'},
        ),
        WorkflowNodeModel(
          id: 'step_html',
          name: 'Export HTML Preview',
          actionType: WorkflowActionType.convert,
          parents: ['step_input'],
          parameters: {'target_format': 'html'},
        ),
        WorkflowNodeModel(
          id: 'step_pack',
          name: 'Converge & Pack ZIP',
          actionType: WorkflowActionType.archivePack,
          parents: ['step_watermark', 'step_html'],
          parameters: {'format': 'zip'},
        ),
        WorkflowNodeModel(
          id: 'step_encrypt',
          name: 'Encrypt Archive Container',
          actionType: WorkflowActionType.encryptFfenc,
          parents: ['step_pack'],
          parameters: {'cipher': 'aes256_gcm', 'kdf': 'argon2id'},
        ),
      ],
    );
  }

  /// Empty starting pipeline
  static WorkflowPipelineModel blankPreset() {
    return WorkflowPipelineModel(
      id: 'custom-pipeline',
      title: 'Custom Workflow Pipeline',
      description: 'Build your own DAG automation pipeline step-by-step',
      nodes: [
        WorkflowNodeModel(
          id: 'step_start',
          name: 'Initial Input Filter',
          actionType: WorkflowActionType.filter,
        ),
      ],
    );
  }
}
