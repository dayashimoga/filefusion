import 'dart:math' as math;
import 'package:flutter/material.dart';
import '../theme/color_palette.dart';
import '../theme/theme_tokens.dart';
import '../theme/typography.dart';

/// Telemetry snapshot rendered by [SplitCurtainDiffViewer].
class SplitCurtainMetrics {
  const SplitCurtainMetrics({
    required this.beforeLabel,
    required this.afterLabel,
    required this.beforeBytes,
    required this.afterBytes,
    this.ssim,
    this.psnrDb,
    this.beforeDpi,
    this.afterDpi,
  });

  final String beforeLabel;
  final String afterLabel;
  final int beforeBytes;
  final int afterBytes;
  final double? ssim;
  final double? psnrDb;
  final int? beforeDpi;
  final int? afterDpi;

  /// Exact byte savings (`before - after`). Negative values indicate expansion.
  int get savedBytes => beforeBytes - afterBytes;

  /// Percentage size reduction (`0..100`, or negative if expanded).
  double get savingsPercent => beforeBytes > 0 ? ((beforeBytes - afterBytes) / beforeBytes) * 100.0 : 0.0;

  /// Human-friendly byte formatter.
  static String formatBytes(int bytes) {
    final abs = bytes.abs();
    final sign = bytes < 0 ? '-' : '';
    if (abs < 1024) return '$sign$abs B';
    if (abs < 1024 * 1024) return '$sign${(abs / 1024).toStringAsFixed(1)} KB';
    return '$sign${(abs / (1024 * 1024)).toStringAsFixed(2)} MB';
  }
}

/// Interactive draggable Before / After Split-Curtain Diff Viewer (`17.2.1`)
/// for image compression and PDF DPI downscaling with live SSIM/PSNR badges
/// and exact byte-reduction telemetry.
class SplitCurtainDiffViewer extends StatefulWidget {
  const SplitCurtainDiffViewer({
    super.key,
    required this.beforeChild,
    required this.afterChild,
    required this.metrics,
    this.initialSplit = 0.5,
    this.height = 360,
  });

  final Widget beforeChild;
  final Widget afterChild;
  final SplitCurtainMetrics metrics;
  final double initialSplit;
  final double height;

  @override
  State<SplitCurtainDiffViewer> createState() => _SplitCurtainDiffViewerState();
}

class _SplitCurtainDiffViewerState extends State<SplitCurtainDiffViewer> {
  late double _split;

  @override
  void initState() {
    super.initState();
    _split = widget.initialSplit.clamp(0.0, 1.0);
  }

  void _updateSplit(double dx, double totalWidth) {
    if (totalWidth <= 0) return;
    setState(() {
      _split = (dx / totalWidth).clamp(0.0, 1.0);
    });
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final primary = theme.colorScheme.primary;
    final border = isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder;
    final surfaceCard = isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard;
    final muted = isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary;
    final saved = widget.metrics.savedBytes;
    final pct = widget.metrics.savingsPercent;
    final savingsColor = saved >= 0
        ? (isDark ? FileFusionColors.darkSuccess : FileFusionColors.lightSuccess)
        : (isDark ? FileFusionColors.darkWarning : FileFusionColors.lightWarning);

    return Container(
      decoration: BoxDecoration(
        color: surfaceCard,
        borderRadius: FileFusionRadii.radiusMd,
        border: Border.all(color: border),
      ),
      clipBehavior: Clip.antiAlias,
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          // Telemetry Header Bar
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
            decoration: BoxDecoration(border: Border(bottom: BorderSide(color: border))),
            child: Wrap(
              spacing: 8,
              runSpacing: 6,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: [
                Text(
                  '${SplitCurtainMetrics.formatBytes(widget.metrics.beforeBytes)} → ${SplitCurtainMetrics.formatBytes(widget.metrics.afterBytes)}',
                  style: FileFusionTypography.monoStyle(
                    color: isDark ? FileFusionColors.darkTextPrimary : FileFusionColors.lightTextPrimary,
                    fontSize: 12,
                    fontWeight: FontWeight.w700,
                  ),
                ),
                _badge(
                  saved >= 0
                      ? '-${pct.toStringAsFixed(1)}% (${SplitCurtainMetrics.formatBytes(saved)} saved)'
                      : '+${pct.abs().toStringAsFixed(1)}%',
                  savingsColor,
                ),
                if (widget.metrics.ssim != null)
                  _badge('SSIM ${widget.metrics.ssim!.clamp(0.0, 1.0).toStringAsFixed(4)}', primary),
                if (widget.metrics.psnrDb != null)
                  _badge(
                    widget.metrics.psnrDb!.isInfinite
                        ? 'PSNR ∞ dB'
                        : 'PSNR ${math.max(0.0, widget.metrics.psnrDb!).toStringAsFixed(1)} dB',
                    isDark ? FileFusionColors.darkSecondary : FileFusionColors.lightSecondary,
                  ),
                if (widget.metrics.beforeDpi != null && widget.metrics.afterDpi != null)
                  _badge('${widget.metrics.beforeDpi} → ${widget.metrics.afterDpi} DPI', muted),
              ],
            ),
          ),

          // Interactive Split Curtain Stage
          SizedBox(
            height: widget.height,
            child: LayoutBuilder(
              builder: (context, constraints) {
                final w = constraints.maxWidth;
                final dividerX = w * _split;

                return GestureDetector(
                  key: const Key('split_curtain_gesture'),
                  behavior: HitTestBehavior.opaque,
                  onHorizontalDragUpdate: (d) => _updateSplit(d.localPosition.dx, w),
                  onTapDown: (d) => _updateSplit(d.localPosition.dx, w),
                  child: Stack(
                    fit: StackFit.expand,
                    children: [
                      // Bottom Layer: After (compressed/downscaled)
                      Positioned.fill(child: widget.afterChild),

                      // Top Clipped Layer: Before (original)
                      Positioned.fill(
                        child: ClipRect(
                          clipper: _LeftClipper(dividerX),
                          child: widget.beforeChild,
                        ),
                      ),

                      // Corner Labels
                      Positioned(
                        top: 10,
                        left: 10,
                        child: _cornerLabel(widget.metrics.beforeLabel, isDark),
                      ),
                      Positioned(
                        top: 10,
                        right: 10,
                        child: _cornerLabel(widget.metrics.afterLabel, isDark),
                      ),

                      // Vertical Divider & Handle
                      Positioned(
                        top: 0,
                        bottom: 0,
                        left: (dividerX - 1).clamp(0.0, math.max(0.0, w - 2)),
                        child: Container(width: 2, color: primary),
                      ),
                      Positioned(
                        left: (dividerX - 16).clamp(0.0, math.max(0.0, w - 32)),
                        top: (widget.height / 2) - 16,
                        child: Container(
                          key: const Key('split_curtain_handle'),
                          width: 32,
                          height: 32,
                          decoration: BoxDecoration(
                            color: primary,
                            shape: BoxShape.circle,
                            boxShadow: [BoxShadow(color: Colors.black.withValues(alpha: 0.35), blurRadius: 8)],
                          ),
                          child: const Icon(Icons.compare_arrows_rounded, size: 18, color: Color(0xFF020617)),
                        ),
                      ),
                    ],
                  ),
                );
              },
            ),
          ),

          // Accessible Keyboard / Pointer Slider
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
            child: Row(
              children: [
                Text('Before', style: TextStyle(fontSize: 11, color: muted)),
                Expanded(
                  child: Slider(
                    key: const Key('split_curtain_slider'),
                    value: _split,
                    onChanged: (v) => setState(() => _split = v),
                  ),
                ),
                Text('After', style: TextStyle(fontSize: 11, color: muted)),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _badge(String text, Color color) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
      decoration: BoxDecoration(
        color: color.withValues(alpha: 0.14),
        borderRadius: FileFusionRadii.radiusPill,
        border: Border.all(color: color.withValues(alpha: 0.45)),
      ),
      child: Text(
        text,
        style: TextStyle(fontSize: 11, fontWeight: FontWeight.w700, color: color),
      ),
    );
  }

  Widget _cornerLabel(String text, bool isDark) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
      decoration: BoxDecoration(
        color: (isDark ? Colors.black : Colors.white).withValues(alpha: 0.72),
        borderRadius: FileFusionRadii.radiusSm,
      ),
      child: Text(
        text,
        style: TextStyle(
          fontSize: 11,
          fontWeight: FontWeight.w700,
          color: isDark ? Colors.white : const Color(0xFF0F172A),
        ),
      ),
    );
  }
}

class _LeftClipper extends CustomClipper<Rect> {
  const _LeftClipper(this.width);

  final double width;

  @override
  Rect getClip(Size size) => Rect.fromLTWH(0, 0, width.clamp(0.0, size.width), size.height);

  @override
  bool shouldReclip(_LeftClipper oldClipper) => oldClipper.width != width;
}
