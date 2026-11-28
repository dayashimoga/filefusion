import 'package:flutter/material.dart';
import '../theme/color_palette.dart';
import '../theme/theme_tokens.dart';

/// Universal Drag-and-Drop intake dropzone widget per `UXJ-01`.
class FileDropZone extends StatefulWidget {
  const FileDropZone({
    super.key,
    required this.onFilesDropped,
    required this.onBrowseFiles,
    this.acceptedExtensions = const [],
    this.subtitle = 'Drop files here or browse to inspect & transform offline',
  });

  final ValueChanged<List<String>> onFilesDropped;
  final VoidCallback onBrowseFiles;
  final List<String> acceptedExtensions;
  final String subtitle;

  @override
  State<FileDropZone> createState() => _FileDropZoneState();
}

class _FileDropZoneState extends State<FileDropZone> {
  bool _isHovered = false;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final primaryColor = theme.colorScheme.primary;
    final textMuted = isDark
        ? FileFusionColors.darkTextSecondary
        : FileFusionColors.lightTextSecondary;

    final borderColor = _isHovered
        ? primaryColor
        : (isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder);

    final fillColor = _isHovered
        ? primaryColor.withValues(alpha: 0.08)
        : (isDark
            ? FileFusionColors.darkSurfaceCard
            : FileFusionColors.lightSurfaceCard);

    return DragTarget<List<String>>(
      onWillAcceptWithDetails: (_) {
        setState(() => _isHovered = true);
        return true;
      },
      onLeave: (_) {
        setState(() => _isHovered = false);
      },
      onAcceptWithDetails: (details) {
        setState(() => _isHovered = false);
        widget.onFilesDropped(details.data);
      },
      builder: (context, candidateData, rejectedData) {
        return MouseRegion(
          onEnter: (_) => setState(() => _isHovered = true),
          onExit: (_) => setState(() => _isHovered = false),
          child: AnimatedContainer(
            duration: FileFusionDurations.fast,
            padding: const EdgeInsets.all(FileFusionSpacing.xl),
            decoration: BoxDecoration(
              color: fillColor,
              borderRadius: FileFusionRadii.radiusMd,
              border: Border.all(
                color: borderColor,
                width: _isHovered ? 2.0 : 1.5,
              ),
              boxShadow: _isHovered
                  ? [
                      BoxShadow(
                        color: primaryColor.withValues(alpha: 0.15),
                        blurRadius: 16,
                        spreadRadius: 2,
                      ),
                    ]
                  : null,
            ),
            child: Column(
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                // Glowing Intake Icon
                Container(
                  width: 56,
                  height: 56,
                  decoration: BoxDecoration(
                    color: primaryColor.withValues(alpha: 0.12),
                    shape: BoxShape.circle,
                    border: Border.all(
                      color: primaryColor.withValues(alpha: 0.5),
                      width: 1.5,
                    ),
                  ),
                  child: Center(
                    child: Icon(
                      Icons.cloud_upload_outlined,
                      size: 28,
                      color: primaryColor,
                    ),
                  ),
                ),
                const SizedBox(height: FileFusionSpacing.md),
                Text(
                  'Drop files here to inspect & process',
                  style: theme.textTheme.titleMedium?.copyWith(
                    fontWeight: FontWeight.w600,
                  ),
                ),
                const SizedBox(height: FileFusionSpacing.xs),
                Text(
                  widget.subtitle,
                  style: theme.textTheme.bodyMedium?.copyWith(color: textMuted),
                  textAlign: TextAlign.center,
                ),
                const SizedBox(height: FileFusionSpacing.lg),
                // Action Buttons
                ElevatedButton.icon(
                  onPressed: widget.onBrowseFiles,
                  icon: const Icon(Icons.folder_open_rounded, size: 18),
                  label: const Text('Browse Files'),
                ),
                const SizedBox(height: FileFusionSpacing.md),
                // Offline Assurance Tag
                Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Icon(
                      Icons.lock_outline_rounded,
                      size: 13,
                      color: textMuted,
                    ),
                    const SizedBox(width: FileFusionSpacing.xs),
                    Flexible(
                      child: Text(
                        '100% Offline • Memory-Safe Rust Core • Zero Cloud Uploads',
                        style: theme.textTheme.bodySmall?.copyWith(
                          color: textMuted,
                          fontSize: 11,
                        ),
                        textAlign: TextAlign.center,
                      ),
                    ),
                  ],
                ),
              ],
            ),
          ),
        );
      },
    );
  }
}
