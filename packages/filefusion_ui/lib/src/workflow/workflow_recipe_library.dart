import 'package:flutter/material.dart';
import '../theme/color_palette.dart';
import '../theme/theme_tokens.dart';
import 'workflow_node_model.dart';

/// Metadata describing a 1-click multi-step DAG workflow preset (`17.2.3`).
class WorkflowRecipe {
  const WorkflowRecipe({
    required this.id,
    required this.title,
    required this.domain,
    required this.summary,
    required this.icon,
    required this.stepBadges,
    required this.buildPipeline,
  });

  final String id;
  final String title;
  final String domain;
  final String summary;
  final IconData icon;
  final List<String> stepBadges;
  final WorkflowPipelineModel Function() buildPipeline;
}

/// Curated Visual Workflow Recipe Library offering 1-click validated DAG presets.
class WorkflowRecipeLibrary extends StatelessWidget {
  const WorkflowRecipeLibrary({
    super.key,
    required this.onApplyRecipe,
  });

  final ValueChanged<WorkflowPipelineModel> onApplyRecipe;

  static final List<WorkflowRecipe> recipes = [
    WorkflowRecipe(
      id: 'web_ready_media_pack',
      title: 'Web-Ready Media Pack',
      domain: 'Media',
      summary: 'Inspects images, strips EXIF/GPS metadata, converts to WebP Q82 (<= 1920px), and bundles a clean ZIP.',
      icon: Icons.web_rounded,
      stepBadges: const ['Inspect', 'EXIF Scrub', 'WebP Q82', 'ZIP Pack'],
      buildPipeline: () => WorkflowPipelineModel(
        id: 'recipe_web_media',
        title: 'Web-Ready Media Pack',
        description: 'Strip metadata, transcode to WebP, and package for web delivery.',
        nodes: [
          WorkflowNodeModel(
            id: 'wm_inspect',
            name: 'Inspect & Probe',
            actionType: WorkflowActionType.inspect,
            parameters: const {'deep_probe': 'true', 'compute_hash': 'blake3'},
          ),
          WorkflowNodeModel(
            id: 'wm_scrub',
            name: 'Strip EXIF / GPS',
            actionType: WorkflowActionType.metadataScrub,
            parameters: const {'strip_gps': 'true', 'strip_exif': 'true'},
            parents: const ['wm_inspect'],
          ),
          WorkflowNodeModel(
            id: 'wm_convert',
            name: 'Convert to WebP',
            actionType: WorkflowActionType.convert,
            parameters: const {'target_format': 'webp', 'quality': '82', 'max_dimension': '1920'},
            parents: const ['wm_scrub'],
          ),
          WorkflowNodeModel(
            id: 'wm_zip',
            name: 'Bundle ZIP',
            actionType: WorkflowActionType.archivePack,
            parameters: const {'format': 'zip', 'compression_level': '6'},
            parents: const ['wm_convert'],
          ),
        ],
      ),
    ),
    WorkflowRecipe(
      id: 'sanitize_and_lock',
      title: 'Security Sanitize & Lock',
      domain: 'Vault',
      summary: 'Validates magic bytes, quarantines suspicious duplicates, scrubs metadata, and locks into `.ffenc`.',
      icon: Icons.shield_rounded,
      stepBadges: const ['Inspect', 'Quarantine', 'Scrub', '.ffenc Lock'],
      buildPipeline: () => WorkflowPipelineModel(
        id: 'recipe_sanitize_lock',
        title: 'Security Sanitize & Lock',
        description: 'Privacy scrubbing, bomb/duplicate quarantine, and Argon2id AES-256-GCM encryption.',
        nodes: [
          WorkflowNodeModel(
            id: 'sl_inspect',
            name: 'Spoof & Header Check',
            actionType: WorkflowActionType.inspect,
            parameters: const {'deep_probe': 'true', 'compute_hash': 'sha256'},
          ),
          WorkflowNodeModel(
            id: 'sl_quarantine',
            name: 'Quarantine Anomalies',
            actionType: WorkflowActionType.dedupQuarantine,
            parameters: const {'policy': 'quarantine_duplicate'},
            parents: const ['sl_inspect'],
          ),
          WorkflowNodeModel(
            id: 'sl_scrub',
            name: 'Scrub Metadata',
            actionType: WorkflowActionType.metadataScrub,
            parameters: const {'strip_gps': 'true', 'strip_exif': 'true'},
            parents: const ['sl_quarantine'],
          ),
          WorkflowNodeModel(
            id: 'sl_encrypt',
            name: 'Encrypt (.ffenc)',
            actionType: WorkflowActionType.encryptFfenc,
            parameters: const {'cipher': 'aes256_gcm', 'kdf': 'argon2id'},
            parents: const ['sl_scrub'],
          ),
        ],
      ),
    ),
    WorkflowRecipe(
      id: 'email_size_crusher',
      title: 'Email Size Crusher',
      domain: 'Office',
      summary: 'Compresses PDFs and attachments aggressively with no-op guard and packs a portable archive.',
      icon: Icons.mark_email_read_rounded,
      stepBadges: const ['Filter', 'Compress', 'PDF Protect', 'ZIP'],
      buildPipeline: () => WorkflowPipelineModel(
        id: 'recipe_email_crusher',
        title: 'Email Size Crusher',
        description: 'Optimize documents for email attachment ceilings without silent expansion.',
        nodes: [
          WorkflowNodeModel(
            id: 'ec_filter',
            name: 'Filter Attachments',
            actionType: WorkflowActionType.filter,
            parameters: const {'extensions': 'pdf,docx,png,jpg', 'max_size_mb': '25'},
          ),
          WorkflowNodeModel(
            id: 'ec_compress',
            name: 'Balanced Compress',
            actionType: WorkflowActionType.compress,
            parameters: const {'preset': 'max_compression', 'quality': '72'},
            parents: const ['ec_filter'],
          ),
          WorkflowNodeModel(
            id: 'ec_pack',
            name: 'Pack ZIP',
            actionType: WorkflowActionType.archivePack,
            parameters: const {'format': 'zip'},
            parents: const ['ec_compress'],
          ),
        ],
      ),
    ),
    WorkflowRecipe(
      id: 'archival_bundle',
      title: 'Archival Compliance Bundle',
      domain: 'Archive',
      summary: 'Applies confidential watermarks, locks PDF permissions, and builds an encrypted Zstd archive.',
      icon: Icons.verified_user_rounded,
      stepBadges: const ['Inspect', 'Watermark', 'AES PDF', 'Zstd'],
      buildPipeline: () => WorkflowPipelineModel(
        id: 'recipe_archival_bundle',
        title: 'Archival Compliance Bundle',
        description: 'Watermark, lock permissions, and seal long-term compliance archives.',
        nodes: [
          WorkflowNodeModel(
            id: 'ab_inspect',
            name: 'Inspect & Hash',
            actionType: WorkflowActionType.inspect,
            parameters: const {'deep_probe': 'true', 'compute_hash': 'blake3'},
          ),
          WorkflowNodeModel(
            id: 'ab_watermark',
            name: 'Stamp Watermark',
            actionType: WorkflowActionType.pdfWatermark,
            parameters: const {'text': 'ARCHIVED', 'opacity': '0.25'},
            parents: const ['ab_inspect'],
          ),
          WorkflowNodeModel(
            id: 'ab_protect',
            name: 'Protect PDF',
            actionType: WorkflowActionType.pdfProtect,
            parameters: const {'algorithm': 'aes256', 'permissions': 'print_only'},
            parents: const ['ab_watermark'],
          ),
          WorkflowNodeModel(
            id: 'ab_archive',
            name: 'Archive (tar.zst)',
            actionType: WorkflowActionType.archivePack,
            parameters: const {'format': 'tar.zst', 'compression_level': '9'},
            parents: const ['ab_protect'],
          ),
        ],
      ),
    ),
  ];

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final primary = theme.colorScheme.primary;
    final border = isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder;
    final cardBg = isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard;
    final muted = isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Text(
          'Workflow Recipe Library',
          style: theme.textTheme.titleMedium?.copyWith(fontWeight: FontWeight.w700),
        ),
        const SizedBox(height: 4),
        Text(
          'Apply a 1-click multi-step DAG preset directly into your offline workflow runner.',
          style: theme.textTheme.bodySmall?.copyWith(color: muted),
        ),
        const SizedBox(height: 12),
        Wrap(
          spacing: 12,
          runSpacing: 12,
          children: [
            for (final recipe in recipes)
              SizedBox(
                width: 310,
                child: Container(
                  padding: const EdgeInsets.all(14),
                  decoration: BoxDecoration(
                    color: cardBg,
                    borderRadius: FileFusionRadii.radiusMd,
                    border: Border.all(color: border),
                  ),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Row(
                        children: [
                          Icon(recipe.icon, size: 18, color: primary),
                          const SizedBox(width: 8),
                          Expanded(
                            child: Text(
                              recipe.title,
                              style: const TextStyle(fontSize: 13, fontWeight: FontWeight.w700),
                              maxLines: 1,
                              overflow: TextOverflow.ellipsis,
                            ),
                          ),
                          Container(
                            padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                            decoration: BoxDecoration(
                              color: primary.withValues(alpha: 0.14),
                              borderRadius: FileFusionRadii.radiusPill,
                            ),
                            child: Text(
                              recipe.domain,
                              style: TextStyle(fontSize: 10, fontWeight: FontWeight.w700, color: primary),
                            ),
                          ),
                        ],
                      ),
                      const SizedBox(height: 8),
                      Text(
                        recipe.summary,
                        style: TextStyle(fontSize: 12, color: muted, height: 1.35),
                      ),
                      const SizedBox(height: 10),
                      Wrap(
                        spacing: 4,
                        runSpacing: 4,
                        children: [
                          for (final step in recipe.stepBadges)
                            Container(
                              padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                              decoration: BoxDecoration(
                                border: Border.all(color: border),
                                borderRadius: FileFusionRadii.radiusSm,
                              ),
                              child: Text(step, style: const TextStyle(fontSize: 10, fontWeight: FontWeight.w600)),
                            ),
                        ],
                      ),
                      const SizedBox(height: 12),
                      SizedBox(
                        width: double.infinity,
                        child: FilledButton.icon(
                          key: Key('apply_recipe_${recipe.id}'),
                          onPressed: () => onApplyRecipe(recipe.buildPipeline()),
                          icon: const Icon(Icons.play_arrow_rounded, size: 16),
                          label: const Text('Apply Recipe', style: TextStyle(fontSize: 12)),
                        ),
                      ),
                    ],
                  ),
                ),
              ),
          ],
        ),
      ],
    );
  }
}
