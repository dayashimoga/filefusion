import 'dart:convert';
import 'dart:io';
import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import '../bridge/frb_models.dart';
import '../theme/color_palette.dart';
import '../theme/theme_tokens.dart';
import '../theme/typography.dart';

/// Supported preview modalities across document, ebook, and media formats.
enum PreviewType {
  image,
  epub,
  pdf,
  text,
  media,
  archive,
  binary,
}

/// A chapter in an EPUB book.
class EpubChapter {
  const EpubChapter({
    required this.id,
    required this.title,
    required this.content,
    required this.wordCount,
  });

  final String id;
  final String title;
  final String content;
  final int wordCount;
}

/// Integrated full-featured file preview & reader modal for EPUB, PDF, images,
/// markup, and structured data.
class FilePreviewModal extends StatefulWidget {
  const FilePreviewModal({
    super.key,
    required this.filePath,
    this.initialTitle,
    this.inspection,
    this.onOpenFile,
    this.onShowInFolder,
  });

  final String filePath;
  final String? initialTitle;
  final FrbInspectionReport? inspection;
  final VoidCallback? onOpenFile;
  final VoidCallback? onShowInFolder;

  /// Displays the preview modal as a responsive dialog.
  static Future<void> show(
    BuildContext context, {
    required String filePath,
    String? initialTitle,
    FrbInspectionReport? inspection,
    VoidCallback? onOpenFile,
    VoidCallback? onShowInFolder,
  }) {
    return showDialog<void>(
      context: context,
      barrierDismissible: true,
      builder: (ctx) => FilePreviewModal(
        filePath: filePath,
        initialTitle: initialTitle,
        inspection: inspection,
        onOpenFile: onOpenFile,
        onShowInFolder: onShowInFolder,
      ),
    );
  }

  @override
  State<FilePreviewModal> createState() => _FilePreviewModalState();
}

class _FilePreviewModalState extends State<FilePreviewModal> {
  late PreviewType _previewType;
  bool _loading = false;
  String? _errorMessage;

  // File metadata
  int _byteSize = 0;
  String _fileExtension = '';
  String _fileName = '';

  // Text / Code viewer state
  String _textContent = '';
  List<String> _textLines = [];
  bool _wrapLines = false;
  final TextEditingController _searchController = TextEditingController();
  String _searchFilter = '';

  // EPUB Reader state
  List<EpubChapter> _epubChapters = [];
  int _currentEpubChapter = 0;
  double _epubFontSize = 16.0;
  String _epubTheme = 'dark'; // 'light', 'sepia', 'dark', 'black'
  final bool _epubSerif = false;
  bool _showToc = false;

  // PDF Inspector state
  String _pdfVersion = '1.4';
  bool _isLinearized = false;
  bool _isEncrypted = false;
  int _pdfEstimatedPages = 1;
  String _pdfExtractedText = '';
  int _pdfImageCount = 0;

  // Image viewer state
  final TransformationController _transformController = TransformationController();
  double _currentScale = 1.0;

  @override
  void initState() {
    super.initState();
    _fileName = widget.filePath.split(RegExp(r'[/\\]')).last;
    final dotIdx = _fileName.lastIndexOf('.');
    _fileExtension = dotIdx >= 0 ? _fileName.substring(dotIdx + 1).toLowerCase() : '';
    _previewType = _detectPreviewType(_fileExtension);
    _loadFile();
  }

  @override
  void dispose() {
    _searchController.dispose();
    _transformController.dispose();
    super.dispose();
  }

  PreviewType _detectPreviewType(String ext) {
    if (['jpg', 'jpeg', 'png', 'webp', 'gif', 'bmp', 'ico', 'svg'].contains(ext)) {
      return PreviewType.image;
    }
    if (ext == 'epub') {
      return PreviewType.epub;
    }
    if (ext == 'pdf') {
      return PreviewType.pdf;
    }
    if ([
      'txt',
      'md',
      'markdown',
      'json',
      'csv',
      'xml',
      'yaml',
      'yml',
      'html',
      'htm',
      'css',
      'js',
      'dart',
      'rs',
      'toml',
      'sql',
      'log',
      'sh',
      'bat',
      'ps1'
    ].contains(ext)) {
      return PreviewType.text;
    }
    if (['mp4', 'mov', 'mkv', 'webm', 'avi', 'mp3', 'wav', 'flac', 'ogg', 'opus', 'm4a'].contains(ext)) {
      return PreviewType.media;
    }
    if (['zip', 'tar', 'gz', 'zst', '7z', 'xz', 'bz2'].contains(ext)) {
      return PreviewType.archive;
    }
    return PreviewType.binary;
  }

  void _loadFile() {
    _loading = false;
    _errorMessage = null;

    try {
      final file = File(widget.filePath);
      if (!file.existsSync()) {
        _errorMessage = 'File not found at specified path:\n${widget.filePath}';
        return;
      }

      _byteSize = file.lengthSync();

      switch (_previewType) {
        case PreviewType.image:
          // Loaded natively by Image.file
          break;

        case PreviewType.epub:
          _parseEpub(file);
          break;

        case PreviewType.pdf:
          _parsePdf(file);
          break;

        case PreviewType.text:
          _parseText(file);
          break;

        case PreviewType.media:
        case PreviewType.archive:
        case PreviewType.binary:
          // Metadata read
          break;
      }
    } catch (e) {
      _errorMessage = 'Failed to load file preview: $e';
    }
  }

  void _parseText(File file) {
    // Read up to 2 MB of text to prevent memory/UI freezes
    final maxBytes = math.min(_byteSize, 2 * 1024 * 1024);
    final raf = file.openSync(mode: FileMode.read);
    final Uint8List bytes;
    try {
      bytes = raf.readSync(maxBytes);
    } finally {
      raf.closeSync();
    }
    _textContent = utf8.decode(bytes, allowMalformed: true);
    _textLines = _textContent.split('\n');
  }

  void _parsePdf(File file) {
    final maxBytes = math.min(_byteSize, 4 * 1024 * 1024);
    final raf = file.openSync(mode: FileMode.read);
    final Uint8List bytes;
    try {
      bytes = raf.readSync(maxBytes);
    } finally {
      raf.closeSync();
    }
    final header = utf8.decode(bytes.take(1024).toList(), allowMalformed: true);

    // Version
    final verMatch = RegExp(r'%PDF-(\d+\.\d+)').firstMatch(header);
    if (verMatch != null) {
      _pdfVersion = verMatch.group(1) ?? '1.4';
    }

    final rawStr = String.fromCharCodes(bytes);
    _isLinearized = rawStr.contains('/Linearized');
    _isEncrypted = rawStr.contains('/Encrypt');

    // Count pages & images
    final pageMatches = RegExp(r'/Type\s*/Page\b').allMatches(rawStr);
    _pdfEstimatedPages = math.max(1, pageMatches.length);

    final imageMatches = RegExp(r'/Subtype\s*/Image\b').allMatches(rawStr);
    _pdfImageCount = imageMatches.length;

    // Scan for readable text stream snippets
    final textBuffer = StringBuffer();
    final streamRegex = RegExp(r'stream\r?\n([\s\S]*?)\r?\nendstream');
    for (final match in streamRegex.allMatches(rawStr).take(15)) {
      final streamBody = match.group(1) ?? '';
      try {
        final decomp = zlib.decode(streamBody.codeUnits);
        final decoded = String.fromCharCodes(decomp);
        // Extract BT ... ET text runs
        final textRuns = RegExp(r'\((.*?)\)\s*Tj').allMatches(decoded);
        for (final run in textRuns.take(20)) {
          final t = run.group(1);
          if (t != null && t.trim().isNotEmpty) {
            textBuffer.writeln(t.trim());
          }
        }
      } catch (_) {
        // Uncompressed stream text
        final textRuns = RegExp(r'\((.*?)\)\s*Tj').allMatches(streamBody);
        for (final run in textRuns.take(20)) {
          final t = run.group(1);
          if (t != null && t.trim().isNotEmpty) {
            textBuffer.writeln(t.trim());
          }
        }
      }
    }
    _pdfExtractedText = textBuffer.toString().trim();
  }

  void _parseEpub(File file) {
    final bytes = file.readAsBytesSync();
    final chapters = <EpubChapter>[];

    // Lightweight pure-Dart zip extractor
    var offset = 0;
    final fileEntries = <String, Uint8List>{};

    while (offset < bytes.length - 30) {
      if (bytes[offset] == 0x50 &&
          bytes[offset + 1] == 0x4b &&
          bytes[offset + 2] == 0x03 &&
          bytes[offset + 3] == 0x04) {
        final method = bytes[offset + 8] | (bytes[offset + 9] << 8);
        final compSize = bytes[offset + 18] |
            (bytes[offset + 19] << 8) |
            (bytes[offset + 20] << 16) |
            (bytes[offset + 21] << 24);
        final nameLen = bytes[offset + 26] | (bytes[offset + 27] << 8);
        final extraLen = bytes[offset + 28] | (bytes[offset + 29] << 8);

        if (offset + 30 + nameLen <= bytes.length) {
          final name = String.fromCharCodes(
              bytes.sublist(offset + 30, offset + 30 + nameLen));
          final dataStart = offset + 30 + nameLen + extraLen;

          if (dataStart + compSize <= bytes.length) {
            final compData = bytes.sublist(dataStart, dataStart + compSize);
            if (method == 0) {
              fileEntries[name] = compData;
            } else if (method == 8) {
              try {
                fileEntries[name] = Uint8List.fromList(
                    ZLibDecoder(raw: true).convert(compData));
              } catch (_) {}
            }
          }
          offset += 30 + nameLen + extraLen + compSize;
        } else {
          offset++;
        }
      } else {
        offset++;
      }
    }

    // Sort chapter entries
    final chapterNames = fileEntries.keys
        .where((k) =>
            (k.endsWith('.xhtml') || k.endsWith('.html')) &&
            !k.endsWith('nav.xhtml'))
        .toList()
      ..sort();

    var chapterIdx = 1;
    for (final chName in chapterNames) {
      final rawBytes = fileEntries[chName];
      if (rawBytes == null) continue;
      final rawXhtml = utf8.decode(rawBytes, allowMalformed: true);

      // Clean HTML tags into readable prose with paragraphs
      final titleMatch = RegExp(r'<title>(.*?)</title>', caseSensitive: false)
          .firstMatch(rawXhtml);
      final headingMatch =
          RegExp(r'<h[1-3][^>]*>(.*?)</h[1-3]>', caseSensitive: false)
              .firstMatch(rawXhtml);

      String title = titleMatch?.group(1) ??
          headingMatch?.group(1) ??
          'Chapter $chapterIdx';
      title = _stripTags(title).trim();
      if (title.isEmpty || title == 'book title') {
        title = 'Chapter $chapterIdx';
      }

      final body = _extractReadableProse(rawXhtml);
      final wordCount = body.split(RegExp(r'\s+')).where((w) => w.isNotEmpty).length;

      if (body.trim().isNotEmpty) {
        chapters.add(EpubChapter(
          id: chName,
          title: title,
          content: body,
          wordCount: wordCount,
        ));
        chapterIdx++;
      }
    }

    _epubChapters = chapters;
  }

  String _stripTags(String html) {
    return html.replaceAll(RegExp(r'<[^>]*>'), ' ').replaceAll('&nbsp;', ' ');
  }

  String _extractReadableProse(String xhtml) {
    var text = xhtml;
    // Replace block elements with line breaks
    text = text.replaceAll(RegExp(r'</?(?:p|div|h[1-6]|li|blockquote)[^>]*>', caseSensitive: false), '\n\n');
    text = text.replaceAll(RegExp(r'<br\s*/?>', caseSensitive: false), '\n');
    text = _stripTags(text);
    // Normalize extra line breaks
    text = text.replaceAll(RegExp(r'\n{3,}'), '\n\n');
    return text.trim();
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final primaryColor = theme.colorScheme.primary;
    final surfaceColor = isDark
        ? FileFusionColors.darkSurfaceCard
        : FileFusionColors.lightSurfaceCard;
    final borderColor = isDark
        ? FileFusionColors.darkBorder
        : FileFusionColors.lightBorder;

    return Dialog(
      backgroundColor: surfaceColor,
      shape: RoundedRectangleBorder(
        borderRadius: FileFusionRadii.radiusLg,
        side: BorderSide(color: borderColor),
      ),
      insetPadding: const EdgeInsets.symmetric(horizontal: 40, vertical: 30),
      child: ConstrainedBox(
        constraints: const BoxConstraints(
          maxWidth: 1100,
          maxHeight: 850,
          minWidth: 700,
          minHeight: 500,
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            // Modal Header
            _buildHeader(context, isDark, primaryColor, borderColor),
            const Divider(height: 1),
            // Modal Body
            Expanded(
              child: _loading
                  ? const Center(child: CircularProgressIndicator())
                  : _errorMessage != null
                      ? _buildErrorView(isDark)
                      : _buildContentView(context, isDark, primaryColor),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildHeader(
      BuildContext context, bool isDark, Color primaryColor, Color borderColor) {
    final sizeStr = _byteSize > 1024 * 1024
        ? '${(_byteSize / (1024 * 1024)).toStringAsFixed(2)} MB'
        : '${(_byteSize / 1024).toStringAsFixed(1)} KB';

    return Container(
      padding: const EdgeInsets.symmetric(
        horizontal: FileFusionSpacing.lg,
        vertical: FileFusionSpacing.md,
      ),
      child: Row(
        children: [
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
            decoration: BoxDecoration(
              color: primaryColor.withValues(alpha: 0.15),
              borderRadius: BorderRadius.circular(FileFusionRadii.sm),
              border: Border.all(color: primaryColor.withValues(alpha: 0.4)),
            ),
            child: Text(
              _fileExtension.toUpperCase(),
              style: FileFusionTypography.monoStyle(
                color: primaryColor,
                fontWeight: FontWeight.w700,
                fontSize: 11,
              ),
            ),
          ),
          const SizedBox(width: FileFusionSpacing.md),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              mainAxisSize: MainAxisSize.min,
              children: [
                Text(
                  widget.initialTitle ?? _fileName,
                  style: Theme.of(context).textTheme.titleMedium?.copyWith(
                        fontWeight: FontWeight.w700,
                      ),
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                ),
                Text(
                  '${widget.filePath} • $sizeStr',
                  style: Theme.of(context).textTheme.bodySmall?.copyWith(
                        color: isDark
                            ? FileFusionColors.darkTextSecondary
                            : FileFusionColors.lightTextSecondary,
                        fontSize: 11,
                      ),
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                ),
              ],
            ),
          ),
          if (widget.onOpenFile != null) ...[
            IconButton(
              onPressed: widget.onOpenFile,
              icon: const Icon(Icons.open_in_new_rounded, size: 18),
              tooltip: 'Open in Default System Application',
            ),
          ],
          if (widget.onShowInFolder != null) ...[
            IconButton(
              onPressed: widget.onShowInFolder,
              icon: const Icon(Icons.folder_open_rounded, size: 18),
              tooltip: 'Reveal in File Explorer',
            ),
          ],
          IconButton(
            onPressed: () => Navigator.of(context).pop(),
            icon: const Icon(Icons.close_rounded, size: 20),
            tooltip: 'Close Preview',
          ),
        ],
      ),
    );
  }

  Widget _buildContentView(
      BuildContext context, bool isDark, Color primaryColor) {
    switch (_previewType) {
      case PreviewType.image:
        return _buildImageView(isDark);
      case PreviewType.epub:
        return _buildEpubReader(context, isDark, primaryColor);
      case PreviewType.pdf:
        return _buildPdfInspector(context, isDark, primaryColor);
      case PreviewType.text:
        return _buildTextView(context, isDark, primaryColor);
      case PreviewType.media:
        return _buildMediaInspector(context, isDark, primaryColor);
      case PreviewType.archive:
      case PreviewType.binary:
        return _buildBinaryInspector(context, isDark, primaryColor);
    }
  }

  // ==========================================================================
  // IMAGE PREVIEW
  // ==========================================================================
  Widget _buildImageView(bool isDark) {
    return Column(
      children: [
        Expanded(
          child: Container(
            color: isDark ? const Color(0xFF0F1117) : const Color(0xFFEEEEEE),
            child: InteractiveViewer(
              transformationController: _transformController,
              minScale: 0.2,
              maxScale: 6.0,
              onInteractionUpdate: (_) {
                setState(() {
                  _currentScale = _transformController.value.getMaxScaleOnAxis();
                });
              },
              child: Center(
                child: Image.file(
                  File(widget.filePath),
                  fit: BoxFit.contain,
                  errorBuilder: (_, err, __) => Center(
                    child: Text('Failed to render image: $err'),
                  ),
                ),
              ),
            ),
          ),
        ),
        Container(
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
          color: isDark ? const Color(0xFF161A23) : const Color(0xFFF5F5F5),
          child: Row(
            children: [
              Text(
                'Zoom: ${(_currentScale * 100).toInt()}%',
                style: FileFusionTypography.monoStyle(
                  color: isDark ? Colors.white70 : Colors.black87,
                  fontSize: 12,
                ),
              ),
              const Spacer(),
              IconButton(
                onPressed: () {
                  _transformController.value = Matrix4.identity();
                  setState(() => _currentScale = 1.0);
                },
                icon: const Icon(Icons.refresh_rounded, size: 16),
                tooltip: 'Reset Zoom (1:1)',
              ),
            ],
          ),
        ),
      ],
    );
  }

  // ==========================================================================
  // EPUB READER VIEW
  // ==========================================================================
  Widget _buildEpubReader(
      BuildContext context, bool isDark, Color primaryColor) {
    if (_epubChapters.isEmpty) {
      return Center(
        child: Text(
          'No readable chapters detected in EPUB package.',
          style: TextStyle(color: isDark ? Colors.white70 : Colors.black87),
        ),
      );
    }

    final chapter = _epubChapters[_currentEpubChapter];

    Color readerBg;
    Color readerText;
    switch (_epubTheme) {
      case 'light':
        readerBg = const Color(0xFFFAF8F5);
        readerText = const Color(0xFF2C2C2C);
        break;
      case 'sepia':
        readerBg = const Color(0xFFF4ECD8);
        readerText = const Color(0xFF4A3B2C);
        break;
      case 'black':
        readerBg = Colors.black;
        readerText = const Color(0xFFD0D0D0);
        break;
      case 'dark':
      default:
        readerBg = const Color(0xFF131720);
        readerText = const Color(0xFFE2E8F0);
        break;
    }

    return Row(
      children: [
        // Optional Table of Contents Sidebar
        if (_showToc)
          Container(
            width: 260,
            decoration: BoxDecoration(
              color: isDark ? const Color(0xFF161B26) : const Color(0xFFF0F4F8),
              border: Border(
                right: BorderSide(
                  color: isDark
                      ? FileFusionColors.darkBorder
                      : FileFusionColors.lightBorder,
                ),
              ),
            ),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Padding(
                  padding: const EdgeInsets.all(12),
                  child: Row(
                    children: [
                      const Icon(Icons.menu_book_rounded, size: 16),
                      const SizedBox(width: 8),
                      const Text(
                        'Table of Contents',
                        style: TextStyle(fontWeight: FontWeight.bold, fontSize: 13),
                      ),
                      const Spacer(),
                      IconButton(
                        onPressed: () => setState(() => _showToc = false),
                        icon: const Icon(Icons.close_rounded, size: 16),
                        padding: EdgeInsets.zero,
                        constraints: const BoxConstraints(),
                      ),
                    ],
                  ),
                ),
                const Divider(height: 1),
                Expanded(
                  child: ListView.builder(
                    itemCount: _epubChapters.length,
                    itemBuilder: (ctx, i) {
                      final ch = _epubChapters[i];
                      final isSelected = i == _currentEpubChapter;
                      return ListTile(
                        dense: true,
                        selected: isSelected,
                        selectedTileColor: primaryColor.withValues(alpha: 0.15),
                        title: Text(
                          ch.title,
                          style: TextStyle(
                            fontSize: 12,
                            fontWeight: isSelected ? FontWeight.w700 : FontWeight.w500,
                            color: isSelected ? primaryColor : null,
                          ),
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                        ),
                        subtitle: Text(
                          '${ch.wordCount} words',
                          style: const TextStyle(fontSize: 10),
                        ),
                        onTap: () {
                          setState(() => _currentEpubChapter = i);
                        },
                      );
                    },
                  ),
                ),
              ],
            ),
          ),
        // Main Reading Canvas
        Expanded(
          child: Column(
            children: [
              // Reader Toolbar
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
                color: isDark ? const Color(0xFF161A24) : const Color(0xFFF1F5F9),
                child: Row(
                  children: [
                    IconButton(
                      onPressed: () => setState(() => _showToc = !_showToc),
                      icon: Icon(
                        _showToc ? Icons.menu_open_rounded : Icons.toc_rounded,
                        size: 20,
                      ),
                      tooltip: 'Toggle Table of Contents',
                    ),
                    const SizedBox(width: 8),
                    Expanded(
                      child: Text(
                        '${_currentEpubChapter + 1} / ${_epubChapters.length} • ${chapter.title}',
                        style: const TextStyle(
                          fontWeight: FontWeight.w600,
                          fontSize: 13,
                        ),
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                      ),
                    ),
                    // Font size adjustments
                    IconButton(
                      onPressed: _epubFontSize > 12
                          ? () => setState(() => _epubFontSize -= 2)
                          : null,
                      icon: const Icon(Icons.text_decrease_rounded, size: 18),
                      tooltip: 'Decrease Font Size',
                    ),
                    Text(
                      '${_epubFontSize.toInt()}px',
                      style: FileFusionTypography.monoStyle(
                        color: isDark ? Colors.white70 : Colors.black87,
                        fontSize: 12,
                      ),
                    ),
                    IconButton(
                      onPressed: _epubFontSize < 28
                          ? () => setState(() => _epubFontSize += 2)
                          : null,
                      icon: const Icon(Icons.text_increase_rounded, size: 18),
                      tooltip: 'Increase Font Size',
                    ),
                    const SizedBox(width: 8),
                    // Reading Theme Selector
                    DropdownButton<String>(
                      value: _epubTheme,
                      underline: const SizedBox(),
                      items: const [
                        DropdownMenuItem(value: 'dark', child: Text('Dark')),
                        DropdownMenuItem(value: 'light', child: Text('Light')),
                        DropdownMenuItem(value: 'sepia', child: Text('Sepia')),
                        DropdownMenuItem(value: 'black', child: Text('Black')),
                      ],
                      onChanged: (val) {
                        if (val != null) setState(() => _epubTheme = val);
                      },
                    ),
                  ],
                ),
              ),
              // Chapter Prose View
              Expanded(
                child: Container(
                  color: readerBg,
                  child: SingleChildScrollView(
                    padding: const EdgeInsets.symmetric(
                      horizontal: 48,
                      vertical: 36,
                    ),
                    child: Center(
                      child: ConstrainedBox(
                        constraints: const BoxConstraints(maxWidth: 750),
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(
                              chapter.title,
                              style: TextStyle(
                                fontSize: _epubFontSize + 8,
                                fontWeight: FontWeight.bold,
                                color: readerText,
                                fontFamily: _epubSerif ? 'Georgia' : null,
                              ),
                            ),
                            const SizedBox(height: 24),
                            SelectableText(
                              chapter.content,
                              style: TextStyle(
                                fontSize: _epubFontSize,
                                height: 1.7,
                                color: readerText,
                                fontFamily: _epubSerif ? 'Georgia' : null,
                              ),
                            ),
                          ],
                        ),
                      ),
                    ),
                  ),
                ),
              ),
              // Reader Bottom Navigation
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
                color: isDark ? const Color(0xFF161A24) : const Color(0xFFF1F5F9),
                child: Row(
                  children: [
                    OutlinedButton.icon(
                      onPressed: _currentEpubChapter > 0
                          ? () => setState(() => _currentEpubChapter--)
                          : null,
                      icon: const Icon(Icons.arrow_back_rounded, size: 16),
                      label: const Text('Previous Chapter'),
                    ),
                    const Spacer(),
                    Text(
                      '${((_currentEpubChapter + 1) / _epubChapters.length * 100).toInt()}% of book',
                      style: FileFusionTypography.monoStyle(
                        color: isDark ? Colors.white70 : Colors.black87,
                        fontSize: 12,
                      ),
                    ),
                    const Spacer(),
                    ElevatedButton.icon(
                      onPressed: _currentEpubChapter < _epubChapters.length - 1
                          ? () => setState(() => _currentEpubChapter++)
                          : null,
                      icon: const Icon(Icons.arrow_forward_rounded, size: 16),
                      label: const Text('Next Chapter'),
                    ),
                  ],
                ),
              ),
            ],
          ),
        ),
      ],
    );
  }

  // ==========================================================================
  // PDF INSPECTOR & VIEWER
  // ==========================================================================
  Widget _buildPdfInspector(
      BuildContext context, bool isDark, Color primaryColor) {
    return SingleChildScrollView(
      padding: const EdgeInsets.all(FileFusionSpacing.xl),
      child: Center(
        child: ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: 800),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              // PDF Document Card
              Container(
                padding: const EdgeInsets.all(FileFusionSpacing.lg),
                decoration: BoxDecoration(
                  color: isDark
                      ? const Color(0xFF151922)
                      : const Color(0xFFF8FAFC),
                  borderRadius: BorderRadius.circular(FileFusionRadii.md),
                  border: Border.all(
                    color: isDark
                        ? FileFusionColors.darkBorder
                        : FileFusionColors.lightBorder,
                  ),
                ),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      children: [
                        const Icon(
                          Icons.picture_as_pdf_rounded,
                          color: Colors.redAccent,
                          size: 28,
                        ),
                        const SizedBox(width: FileFusionSpacing.md),
                        Expanded(
                          child: Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Text(
                                _fileName,
                                style: const TextStyle(
                                  fontWeight: FontWeight.bold,
                                  fontSize: 16,
                                ),
                              ),
                              Text(
                                'PDF $_pdfVersion • Estimated ~$_pdfEstimatedPages Page(s) • $_pdfImageCount Embedded Image(s)',
                                style: TextStyle(
                                  color: isDark ? Colors.white60 : Colors.black54,
                                  fontSize: 12,
                                ),
                              ),
                            ],
                          ),
                        ),
                        if (widget.onOpenFile != null)
                          ElevatedButton.icon(
                            onPressed: widget.onOpenFile,
                            icon: const Icon(Icons.open_in_browser_rounded, size: 16),
                            label: const Text('Open in System PDF Viewer'),
                          ),
                      ],
                    ),
                    const SizedBox(height: FileFusionSpacing.lg),
                    // Attributes grid
                    Wrap(
                      spacing: 16,
                      runSpacing: 10,
                      children: [
                        _buildBadge(
                          'Fast Web View (Linearized)',
                          _isLinearized ? 'Enabled (Optimized)' : 'Standard Non-Linear',
                          _isLinearized ? Colors.greenAccent : Colors.amberAccent,
                        ),
                        _buildBadge(
                          'Security & Encryption',
                          _isEncrypted ? 'Password Encrypted' : 'Unencrypted (Open Access)',
                          _isEncrypted ? Colors.redAccent : Colors.tealAccent,
                        ),
                      ],
                    ),
                  ],
                ),
              ),
              const SizedBox(height: FileFusionSpacing.xl),
              // Extracted Text Sample Header
              Text(
                'Extracted Text Structure & Content Sample',
                style: Theme.of(context).textTheme.titleSmall?.copyWith(
                      fontWeight: FontWeight.bold,
                    ),
              ),
              const SizedBox(height: FileFusionSpacing.sm),
              Container(
                height: 380,
                padding: const EdgeInsets.all(FileFusionSpacing.md),
                decoration: BoxDecoration(
                  color: isDark ? const Color(0xFF0F1218) : const Color(0xFFF1F5F9),
                  borderRadius: BorderRadius.circular(FileFusionRadii.sm),
                  border: Border.all(
                    color: isDark
                        ? FileFusionColors.darkBorder
                        : FileFusionColors.lightBorder,
                  ),
                ),
                child: _pdfExtractedText.isNotEmpty
                    ? SingleChildScrollView(
                        child: SelectableText(
                          _pdfExtractedText,
                          style: FileFusionTypography.monoStyle(
                            color: isDark
                                ? const Color(0xFFE6EDF3)
                                : const Color(0xFF24292F),
                            fontSize: 12,
                          ),
                        ),
                      )
                    : Center(
                        child: Column(
                          mainAxisAlignment: MainAxisAlignment.center,
                          children: [
                            const Icon(Icons.menu_book_rounded, size: 36, color: Colors.grey),
                            const SizedBox(height: 8),
                            const Text(
                              'Visual or scanned PDF layout.',
                              style: TextStyle(fontWeight: FontWeight.w600),
                            ),
                            const SizedBox(height: 4),
                            Text(
                              'Click "Open in System PDF Viewer" above to view all vector and image pages.',
                              style: TextStyle(
                                fontSize: 12,
                                color: isDark ? Colors.white60 : Colors.black54,
                              ),
                            ),
                          ],
                        ),
                      ),
              ),
            ],
          ),
        ),
      ),
    );
  }

  Widget _buildBadge(String title, String value, Color color) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
      decoration: BoxDecoration(
        color: color.withValues(alpha: 0.1),
        borderRadius: BorderRadius.circular(FileFusionRadii.sm),
        border: Border.all(color: color.withValues(alpha: 0.3)),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            title,
            style: const TextStyle(fontSize: 10, fontWeight: FontWeight.w600),
          ),
          Text(
            value,
            style: TextStyle(
              fontSize: 12,
              fontWeight: FontWeight.bold,
              color: color,
            ),
          ),
        ],
      ),
    );
  }

  // ==========================================================================
  // TEXT & CODE VIEWER
  // ==========================================================================
  Widget _buildTextView(
      BuildContext context, bool isDark, Color primaryColor) {
    final filteredLines = _searchFilter.isEmpty
        ? _textLines
        : _textLines.where((l) => l.toLowerCase().contains(_searchFilter.toLowerCase())).toList();

    return Column(
      children: [
        // Search & Controls Bar
        Container(
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
          color: isDark ? const Color(0xFF151922) : const Color(0xFFF1F5F9),
          child: Row(
            children: [
              SizedBox(
                width: 240,
                height: 34,
                child: TextField(
                  controller: _searchController,
                  style: const TextStyle(fontSize: 12),
                  decoration: InputDecoration(
                    hintText: 'Search in text...',
                    prefixIcon: const Icon(Icons.search_rounded, size: 16),
                    contentPadding: EdgeInsets.zero,
                    border: OutlineInputBorder(
                      borderRadius: BorderRadius.circular(FileFusionRadii.sm),
                    ),
                  ),
                  onChanged: (val) => setState(() => _searchFilter = val),
                ),
              ),
              const SizedBox(width: 12),
              Text(
                '${_textLines.length} lines • ${_textContent.length} chars',
                style: FileFusionTypography.monoStyle(
                  color: isDark
                      ? FileFusionColors.darkTextSecondary
                      : FileFusionColors.lightTextSecondary,
                  fontSize: 11,
                ),
              ),
              const Spacer(),
              IconButton(
                onPressed: () {
                  Clipboard.setData(ClipboardData(text: _textContent));
                  ScaffoldMessenger.of(context).showSnackBar(
                    const SnackBar(
                      content: Text('Content copied to clipboard'),
                      duration: Duration(seconds: 2),
                    ),
                  );
                },
                icon: const Icon(Icons.copy_rounded, size: 16),
                tooltip: 'Copy All Text',
              ),
              IconButton(
                onPressed: () => setState(() => _wrapLines = !_wrapLines),
                icon: Icon(
                  _wrapLines ? Icons.wrap_text_rounded : Icons.segment_rounded,
                  size: 16,
                ),
                tooltip: _wrapLines ? 'Disable Line Wrap' : 'Enable Line Wrap',
              ),
            ],
          ),
        ),
        // Monospace Code Editor View
        Expanded(
          child: Container(
            color: isDark ? const Color(0xFF0D1017) : Colors.white,
            child: ListView.builder(
              padding: const EdgeInsets.symmetric(vertical: 8),
              itemCount: filteredLines.length,
              itemBuilder: (ctx, i) {
                final line = filteredLines[i];
                return Padding(
                  padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 1),
                  child: Row(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      SizedBox(
                        width: 44,
                        child: Text(
                          '${i + 1}',
                          style: FileFusionTypography.monoStyle(
                            fontSize: 11,
                            color: isDark ? Colors.white30 : Colors.black38,
                          ),
                          textAlign: TextAlign.right,
                        ),
                      ),
                      const SizedBox(width: 16),
                      Expanded(
                        child: SelectableText(
                          line,
                          style: FileFusionTypography.monoStyle(
                            fontSize: 12,
                            color: isDark
                                ? const Color(0xFFE6EDF3)
                                : const Color(0xFF24292F),
                          ),
                          maxLines: _wrapLines ? null : 1,
                        ),
                      ),
                    ],
                  ),
                );
              },
            ),
          ),
        ),
      ],
    );
  }

  // ==========================================================================
  // MEDIA INSPECTOR
  // ==========================================================================
  Widget _buildMediaInspector(
      BuildContext context, bool isDark, Color primaryColor) {
    return Center(
      child: Column(
        mainAxisAlignment: MainAxisAlignment.center,
        children: [
          Icon(
            Icons.play_circle_outline_rounded,
            size: 64,
            color: primaryColor,
          ),
          const SizedBox(height: 16),
          Text(
            _fileName,
            style: const TextStyle(fontSize: 16, fontWeight: FontWeight.bold),
          ),
          const SizedBox(height: 8),
          Text(
            'Media Container • ${(_byteSize / (1024 * 1024)).toStringAsFixed(2)} MB',
            style: const TextStyle(fontSize: 12, color: Colors.grey),
          ),
          const SizedBox(height: 24),
          if (widget.onOpenFile != null)
            ElevatedButton.icon(
              onPressed: widget.onOpenFile,
              icon: const Icon(Icons.open_in_new_rounded, size: 16),
              label: const Text('Play with System Media Player'),
            ),
        ],
      ),
    );
  }

  // ==========================================================================
  // BINARY / ARCHIVE INSPECTOR
  // ==========================================================================
  Widget _buildBinaryInspector(
      BuildContext context, bool isDark, Color primaryColor) {
    return Center(
      child: Column(
        mainAxisAlignment: MainAxisAlignment.center,
        children: [
          const Icon(
            Icons.inventory_2_rounded,
            size: 64,
            color: Colors.amberAccent,
          ),
          const SizedBox(height: 16),
          Text(
            _fileName,
            style: const TextStyle(fontSize: 16, fontWeight: FontWeight.bold),
          ),
          const SizedBox(height: 8),
          Text(
            '${_fileExtension.toUpperCase()} Archive / Container • ${(_byteSize / (1024 * 1024)).toStringAsFixed(2)} MB',
            style: const TextStyle(fontSize: 12, color: Colors.grey),
          ),
          const SizedBox(height: 24),
          if (widget.onOpenFile != null)
            ElevatedButton.icon(
              onPressed: widget.onOpenFile,
              icon: const Icon(Icons.open_in_new_rounded, size: 16),
              label: const Text('Open Archive in File Explorer'),
            ),
        ],
      ),
    );
  }

  Widget _buildErrorView(bool isDark) {
    return Center(
      child: Padding(
        padding: const EdgeInsets.all(24),
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            const Icon(Icons.error_outline_rounded, size: 48, color: Colors.redAccent),
            const SizedBox(height: 16),
            Text(
              _errorMessage ?? 'Unknown preview error',
              style: const TextStyle(fontSize: 13),
              textAlign: TextAlign.center,
            ),
          ],
        ),
      ),
    );
  }
}
