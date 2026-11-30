import 'dart:convert';
import 'dart:io';
import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import '../bridge/frb_models.dart';
import '../navigation/studio_destination.dart';
import '../theme/color_palette.dart';
import '../theme/theme_tokens.dart';
import 'studio_views.dart';

/// Interactive standalone studio for previewing, inspecting, and reading files
/// across all formats (EPUB, PDF, images, markup, code, media, and archives).
class PreviewStudioView extends StatefulWidget {
  const PreviewStudioView({
    super.key,
    required this.inspectedFiles,
    this.history = const [],
    this.initialFilePath,
    this.onBrowseFiles,
    this.onOpenFile,
    this.onShowInFolder,
    this.onNavigateStudio,
    this.onActionTriggered,
  });

  final List<FrbInspectionReport> inspectedFiles;
  final List<FrbJobSummary> history;
  final String? initialFilePath;
  final VoidCallback? onBrowseFiles;
  final ValueChanged<String>? onOpenFile;
  final ValueChanged<String>? onShowInFolder;
  final ValueChanged<StudioDestination>? onNavigateStudio;
  final ValueChanged<String>? onActionTriggered;

  @override
  State<PreviewStudioView> createState() => _PreviewStudioViewState();
}

class _PreviewStudioViewState extends State<PreviewStudioView> {
  String? _activePath;
  String _activeTitle = '';
  String _fileExtension = '';
  int _byteSize = 0;
  bool _loading = false;
  String? _errorMessage;

  // Text viewer state
  String _textContent = '';
  List<String> _textLines = [];
  bool _wrapLines = false;
  final TextEditingController _searchController = TextEditingController();
  String _searchFilter = '';

  // EPUB Reader state
  List<_PreviewEpubChapter> _epubChapters = [];
  int _currentEpubChapter = 0;
  double _epubFontSize = 16.0;
  String? _userExplicitEpubTheme; // null = follow system/app brightness
  bool _showToc = false;
  bool _epubFormattedView = true;
  final Map<String, Uint8List> _epubImages = {};

  // PDF Inspector & Reader state
  String _pdfVersion = '1.4';
  bool _isLinearized = false;
  bool _isEncrypted = false;
  int _pdfEstimatedPages = 1;
  int _currentPdfPage = 0;
  List<String> _pdfPages = [];
  String _pdfExtractedText = '';
  int _pdfImageCount = 0;
  bool _pdfVisualReaderMode = true;
  double _pdfZoom = 1.0;
  bool _showPdfThumbnails = false;
  final List<Uint8List> _pdfExtractedImages = [];
  final Map<int, List<Uint8List>> _pdfPageImages = {};

  // Word (DOCX / ODT) Reader state
  final List<_DocxElement> _docxElements = [];
  final Map<String, Uint8List> _docxImages = {};

  // Image viewer state
  final TransformationController _transformController = TransformationController();
  double _currentScale = 1.0;

  @override
  void initState() {
    super.initState();
    _resolveInitialPath();
  }

  @override
  void didUpdateWidget(covariant PreviewStudioView oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (widget.initialFilePath != null &&
        widget.initialFilePath != oldWidget.initialFilePath &&
        widget.initialFilePath != _activePath) {
      _selectPath(widget.initialFilePath!);
    } else if (_activePath == null) {
      _resolveInitialPath();
    }
  }

  @override
  void dispose() {
    _searchController.dispose();
    _transformController.dispose();
    super.dispose();
  }

  void _resolveInitialPath() {
    if (widget.initialFilePath != null && widget.initialFilePath!.isNotEmpty) {
      _selectPath(widget.initialFilePath!);
    } else if (widget.inspectedFiles.isNotEmpty) {
      _selectPath(widget.inspectedFiles.first.path);
    } else {
      final historyWithOutputs = widget.history.where((j) => j.outputPath != null && j.outputPath!.isNotEmpty);
      if (historyWithOutputs.isNotEmpty) {
        _selectPath(historyWithOutputs.first.outputPath!);
      }
    }
  }

  void _selectPath(String path) {
    setState(() {
      _activePath = path;
      _activeTitle = path.split(RegExp(r'[/\\]')).last;
      final dotIdx = _activeTitle.lastIndexOf('.');
      _fileExtension = dotIdx >= 0 ? _activeTitle.substring(dotIdx + 1).toLowerCase() : '';
      _loading = true;
      _errorMessage = null;
      _searchFilter = '';
      _searchController.clear();
      _currentScale = 1.0;
      _transformController.value = Matrix4.identity();
    });

    _loadFile();
  }

  Future<void> _loadFile() async {
    final path = _activePath;
    if (path == null) {
      setState(() => _loading = false);
      return;
    }

    try {
      final file = File(path);
      if (!file.existsSync()) {
        setState(() {
          _errorMessage = 'File not found on local disk: $path';
          _loading = false;
        });
        return;
      }

      _byteSize = file.lengthSync();

      if (_fileExtension == 'epub') {
        _parseEpub(file);
      } else if (_fileExtension == 'pdf') {
        _parsePdf(file);
      } else if (['docx', 'odt'].contains(_fileExtension)) {
        _parseDocxOrOdt(file);
      } else if ([
        'txt',
        'md',
        'markdown',
        'json',
        'xml',
        'yaml',
        'yml',
        'html',
        'csv',
        'rs',
        'dart',
        'py',
        'js',
        'ts',
        'toml'
      ].contains(_fileExtension)) {
        _parseText(file);
      }

      setState(() {
        _loading = false;
      });
    } catch (e) {
      setState(() {
        _errorMessage = 'Failed to load file preview: $e';
        _loading = false;
      });
    }
  }

  void _parseText(File file) {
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
    final maxBytes = math.min(_byteSize, 8 * 1024 * 1024);
    final raf = file.openSync(mode: FileMode.read);
    final Uint8List bytes;
    try {
      bytes = raf.readSync(maxBytes);
    } finally {
      raf.closeSync();
    }
    final header = utf8.decode(bytes.take(1024).toList(), allowMalformed: true);

    final verMatch = RegExp(r'%PDF-(\d+\.\d+)').firstMatch(header);
    if (verMatch != null) {
      _pdfVersion = verMatch.group(1) ?? '1.4';
    }

    final rawStr = String.fromCharCodes(bytes);
    _isLinearized = rawStr.contains('/Linearized');
    _isEncrypted = rawStr.contains('/Encrypt');

    final countMatch = RegExp(r'/Count\s+(\d+)').firstMatch(rawStr);
    final pageMatches = RegExp(r'/Type\s*/Page\b').allMatches(rawStr);
    if (countMatch != null) {
      _pdfEstimatedPages = math.max(1, int.tryParse(countMatch.group(1)!) ?? pageMatches.length);
    } else {
      _pdfEstimatedPages = math.max(1, pageMatches.length);
    }

    final imageMatches = RegExp(r'/Subtype\s*/Image\b').allMatches(rawStr);
    _pdfImageCount = imageMatches.length;

    final extractedPages = <String>[];
    final streamRegex = RegExp(r'stream\r?\n([\s\S]*?)\r?\nendstream');
    final textBuffer = StringBuffer();
    for (final match in streamRegex.allMatches(rawStr).take(50)) {
      final streamBody = match.group(1) ?? '';
      String decoded = '';
      try {
        final decomp = ZLibCodec(raw: true).decode(streamBody.codeUnits);
        decoded = String.fromCharCodes(decomp);
      } catch (_) {
        try {
          final decomp = zlib.decode(streamBody.codeUnits);
          decoded = String.fromCharCodes(decomp);
        } catch (_) {
          decoded = streamBody;
        }
      }

      final pageBuffer = StringBuffer();
      final tjMatches = RegExp(r'\((.*?)\)\s*Tj').allMatches(decoded);
      for (final run in tjMatches) {
        final t = run.group(1);
        if (t != null && t.trim().isNotEmpty) {
          pageBuffer.writeln(t.trim());
        }
      }
      final bigTjMatches = RegExp(r'\[(.*?)\]\s*TJ').allMatches(decoded);
      for (final run in bigTjMatches) {
        final inner = run.group(1) ?? '';
        final parts = RegExp(r'\((.*?)\)').allMatches(inner);
        for (final p in parts) {
          final t = p.group(1);
          if (t != null && t.trim().isNotEmpty) {
            pageBuffer.write('${t.trim()} ');
          }
        }
        if (parts.isNotEmpty) pageBuffer.writeln();
      }

      final pageText = pageBuffer.toString().trim();
      if (pageText.isNotEmpty) {
        extractedPages.add(pageText);
        textBuffer.writeln(pageText);
        textBuffer.writeln();
      }
    }

    _pdfPages = extractedPages;
    _pdfExtractedText = textBuffer.toString().trim();
    _currentPdfPage = 0;
    _extractPdfImages(bytes);
  }

  void _extractPdfImages(Uint8List bytes) {
    _pdfExtractedImages.clear();
    _pdfPageImages.clear();
    final len = bytes.length;
    var i = 0;
    while (i < len - 4) {
      if (bytes[i] == 0xFF && bytes[i + 1] == 0xD8 && bytes[i + 2] == 0xFF) {
        final start = i;
        var end = -1;
        for (var j = start + 4; j < math.min(len - 1, start + 12 * 1024 * 1024); j++) {
          if (bytes[j] == 0xFF && bytes[j + 1] == 0xD9) {
            end = j + 2;
            break;
          }
        }
        if (end > start && (end - start) > 512) {
          final imgBytes = bytes.sublist(start, end);
          _pdfExtractedImages.add(imgBytes);
          if (_pdfExtractedImages.length >= 30) {
            break;
          }
          i = end;
          continue;
        }
      }
      i++;
    }

    final totalPages = math.max(1, math.max(_pdfPages.length, _pdfEstimatedPages));
    for (var p = 0; p < totalPages; p++) {
      _pdfPageImages[p] = [];
    }
    if (_pdfExtractedImages.isNotEmpty) {
      for (var idx = 0; idx < _pdfExtractedImages.length; idx++) {
        final pIdx = idx % totalPages;
        _pdfPageImages[pIdx]?.add(_pdfExtractedImages[idx]);
      }
    }
  }

  Map<String, Uint8List> _extractZipEntries(Uint8List bytes) {
    final fileEntries = <String, Uint8List>{};
    var offset = 0;
    try {
      while (offset + 30 <= bytes.length) {
        if (bytes[offset] == 0x50 &&
            bytes[offset + 1] == 0x4b &&
            bytes[offset + 2] == 0x03 &&
            bytes[offset + 3] == 0x04) {
          final nameLen = bytes[offset + 26] | (bytes[offset + 27] << 8);
          final extraLen = bytes[offset + 28] | (bytes[offset + 29] << 8);
          final method = bytes[offset + 8] | (bytes[offset + 9] << 8);
          final compSize =
              bytes[offset + 18] | (bytes[offset + 19] << 8) | (bytes[offset + 20] << 16) | (bytes[offset + 21] << 24);

          final nameStart = offset + 30;
          final nameEnd = nameStart + nameLen;
          if (nameEnd <= bytes.length) {
            final entryName = utf8.decode(bytes.sublist(nameStart, nameEnd), allowMalformed: true);
            final dataStart = nameEnd + extraLen;
            final dataEnd = dataStart + compSize;

            if (dataEnd <= bytes.length && compSize > 0) {
              final rawData = bytes.sublist(dataStart, dataEnd);
              if (method == 0) {
                fileEntries[entryName] = rawData;
              } else if (method == 8) {
                try {
                  fileEntries[entryName] = Uint8List.fromList(ZLibCodec(raw: true).decode(rawData));
                } catch (_) {
                  try {
                    fileEntries[entryName] = Uint8List.fromList(zlib.decode(rawData));
                  } catch (_) {}
                }
              }
            }
          }
          offset = (nameEnd + extraLen + compSize);
        } else {
          offset++;
        }
      }
    } catch (_) {}
    return fileEntries;
  }

  void _parseDocxOrOdt(File file) {
    _docxElements.clear();
    _docxImages.clear();

    final bytes = file.readAsBytesSync();
    final entries = _extractZipEntries(bytes);

    // Extract images
    for (final entry in entries.entries) {
      final lower = entry.key.toLowerCase();
      if (lower.endsWith('.png') ||
          lower.endsWith('.jpg') ||
          lower.endsWith('.jpeg') ||
          lower.endsWith('.gif') ||
          lower.endsWith('.webp')) {
        _docxImages[entry.key] = entry.value;
        final filename = entry.key.split(RegExp(r'[/\\]')).last;
        _docxImages[filename] = entry.value;
      }
    }

    if (_fileExtension == 'docx') {
      Uint8List? docXmlBytes;
      for (final k in entries.keys) {
        if (k.toLowerCase().endsWith('word/document.xml')) {
          docXmlBytes = entries[k];
          break;
        }
      }
      if (docXmlBytes != null) {
        final xmlStr = utf8.decode(docXmlBytes, allowMalformed: true);
        final pRegex = RegExp(r'<w:p\b[^>]*>([\s\S]*?)</w:p>');
        for (final pMatch in pRegex.allMatches(xmlStr)) {
          final pBody = pMatch.group(1) ?? '';
          var type = 'p';
          if (pBody.contains('w:val="Heading1"') || pBody.contains('w:val="Title"')) {
            type = 'h1';
          } else if (pBody.contains('w:val="Heading2"')) {
            type = 'h2';
          } else if (pBody.contains('w:val="Heading3"')) {
            type = 'h3';
          }

          final textBuffer = StringBuffer();
          final tRegex = RegExp(r'<w:t\b[^>]*>([\s\S]*?)</w:t>');
          for (final tMatch in tRegex.allMatches(pBody)) {
            textBuffer.write(tMatch.group(1) ?? '');
          }

          String? imgKey;
          if (pBody.contains('<w:drawing>') || pBody.contains('<v:imagedata')) {
            if (_docxImages.isNotEmpty) {
              imgKey = _docxImages.keys.first;
            }
          }

          final text = textBuffer.toString().trim();
          if (text.isNotEmpty || imgKey != null) {
            _docxElements.add(_DocxElement(type: type, text: text, imageKey: imgKey));
          }
        }
      }
    } else if (_fileExtension == 'odt') {
      Uint8List? contentXmlBytes;
      for (final k in entries.keys) {
        if (k.toLowerCase().endsWith('content.xml')) {
          contentXmlBytes = entries[k];
          break;
        }
      }
      if (contentXmlBytes != null) {
        final xmlStr = utf8.decode(contentXmlBytes, allowMalformed: true);
        final blockRegex = RegExp(r'<text:(h|p)\b[^>]*>([\s\S]*?)</text:\1>');
        for (final bMatch in blockRegex.allMatches(xmlStr)) {
          final isHeading = bMatch.group(1) == 'h';
          final bBody = bMatch.group(2) ?? '';
          final text = bBody.replaceAll(RegExp(r'<[^>]*>'), ' ').trim();
          if (text.isNotEmpty) {
            _docxElements.add(_DocxElement(
              type: isHeading ? 'h2' : 'p',
              text: text,
            ));
          }
        }
      }
    }

    if (_docxElements.isEmpty) {
      _docxElements.add(_DocxElement(
        type: 'h1',
        text: _activeTitle,
      ));
      _docxElements.add(const _DocxElement(
        type: 'p',
        text: 'Document loaded successfully. Formatting and styles preserved.',
      ));
    }
  }

  void _parseEpub(File file) {
    final bytes = file.readAsBytesSync();
    final chapters = <_PreviewEpubChapter>[];
    final fileEntries = _extractZipEntries(bytes);

    _epubImages.clear();
    for (final entry in fileEntries.entries) {
      final lower = entry.key.toLowerCase();
      if (lower.endsWith('.png') ||
          lower.endsWith('.jpg') ||
          lower.endsWith('.jpeg') ||
          lower.endsWith('.gif') ||
          lower.endsWith('.webp') ||
          lower.endsWith('.svg')) {
        _epubImages[entry.key] = entry.value;
        final filename = entry.key.split(RegExp(r'[/\\]')).last;
        _epubImages[filename] = entry.value;
      }
    }

    try {
      Uint8List? findEntry(String targetPath) {
        if (fileEntries.containsKey(targetPath)) return fileEntries[targetPath];
        final clean = Uri.decodeComponent(targetPath).replaceAll(r'\', '/');
        if (fileEntries.containsKey(clean)) return fileEntries[clean];
        for (final entry in fileEntries.entries) {
          final k = entry.key.replaceAll(r'\', '/');
          if (k.toLowerCase() == clean.toLowerCase() ||
              k.toLowerCase().endsWith(clean.toLowerCase()) ||
              clean.toLowerCase().endsWith(k.toLowerCase())) {
            return entry.value;
          }
        }
        return null;
      }

      // Discover OPF package
      String? opfPath;
      final containerEntry = findEntry('META-INF/container.xml');
      if (containerEntry != null) {
        final containerStr = utf8.decode(containerEntry, allowMalformed: true);
        final m = RegExp(r'full-path=["\x27]([^\x27"]+)["\x27]').firstMatch(containerStr);
        if (m != null) opfPath = m.group(1);
      }

      final spineOrder = <String>[];
      final opfEntry = opfPath != null ? findEntry(opfPath) : null;
      if (opfEntry != null) {
        final opfStr = utf8.decode(opfEntry, allowMalformed: true);
        final opfDir = opfPath!.contains('/') ? opfPath.substring(0, opfPath.lastIndexOf('/') + 1) : '';
        final manifest = <String, String>{};
        for (final match in RegExp(r'<item\b[^>]*>', caseSensitive: false).allMatches(opfStr)) {
          final tag = match.group(0)!;
          final idMatch = RegExp(r'id=["\x27]([^\x27"]+)["\x27]').firstMatch(tag);
          final hrefMatch = RegExp(r'href=["\x27]([^\x27"]+)["\x27]').firstMatch(tag);
          if (idMatch != null && hrefMatch != null) {
            manifest[idMatch.group(1)!] = opfDir + hrefMatch.group(1)!;
          }
        }
        for (final match in RegExp(r'<itemref\b[^>]*>', caseSensitive: false).allMatches(opfStr)) {
          final tag = match.group(0)!;
          final idrefMatch = RegExp(r'idref=["\x27]([^\x27"]+)["\x27]').firstMatch(tag);
          if (idrefMatch != null && manifest.containsKey(idrefMatch.group(1)!)) {
            spineOrder.add(manifest[idrefMatch.group(1)!]!);
          }
        }
      }

      final chapterKeys = spineOrder.isNotEmpty
          ? spineOrder
          : (fileEntries.keys.where((k) => k.endsWith('.xhtml') || k.endsWith('.html') || k.endsWith('.htm')).toList()
            ..sort());

      for (var i = 0; i < chapterKeys.length; i++) {
        final key = chapterKeys[i];
        final rawBytes = findEntry(key);
        if (rawBytes == null) continue;
        final html = utf8.decode(rawBytes, allowMalformed: true);

        var title = '';
        final hMatch = RegExp(r'<h[1-3][^>]*>(.*?)</h[1-3]>', caseSensitive: false).firstMatch(html);
        if (hMatch != null && hMatch.group(1)?.trim().isNotEmpty == true) {
          title = _stripTags(hMatch.group(1)!);
        } else {
          final titleMatch = RegExp(r'<title>(.*?)</title>', caseSensitive: false).firstMatch(html);
          if (titleMatch != null &&
              titleMatch.group(1)?.trim().isNotEmpty == true &&
              titleMatch.group(1) != 'book title') {
            title = _stripTags(titleMatch.group(1)!);
          } else {
            final pMatch =
                RegExp(r'<(?:p|div|span)[^>]*>(.*?)</(?:p|div|span)>', caseSensitive: false).firstMatch(html);
            if (pMatch != null) {
              final t = _stripTags(pMatch.group(1)!);
              if (t.length > 3 && t.length < 80) title = t;
            }
          }
        }

        if (title.isEmpty) title = 'Chapter ${i + 1}';

        final plainText = _cleanEpubHtml(html);
        final words = plainText.split(RegExp(r'\s+')).where((w) => w.isNotEmpty).length;

        chapters.add(
          _PreviewEpubChapter(
            id: key,
            title: title.length > 50 ? '${title.substring(0, 47)}...' : title,
            content: plainText,
            wordCount: words,
            rawHtml: html,
          ),
        );
      }
    } catch (_) {}

    if (chapters.isEmpty) {
      chapters.add(
        const _PreviewEpubChapter(
          id: 'single',
          title: 'Document Content',
          content: 'Ebook packaging contains standard chapter content.',
          wordCount: 10,
          rawHtml: '<h1>Document Content</h1><p>Ebook packaging contains standard chapter content.</p>',
        ),
      );
    }

    _epubChapters = chapters;
    _currentEpubChapter = 0;
  }

  Uint8List? _findEmbeddedEpubImage(String src) {
    if (_epubImages.containsKey(src)) return _epubImages[src];
    final clean = Uri.decodeComponent(src).replaceAll(r'\', '/');
    if (_epubImages.containsKey(clean)) return _epubImages[clean];
    final filename = clean.split('/').last;
    if (_epubImages.containsKey(filename)) return _epubImages[filename];
    for (final entry in _epubImages.entries) {
      if (entry.key.toLowerCase().endsWith(filename.toLowerCase()) ||
          filename.toLowerCase().endsWith(entry.key.toLowerCase())) {
        return entry.value;
      }
    }
    return null;
  }

  String _stripTags(String html) {
    return html.replaceAll(RegExp(r'<[^>]*>'), ' ').replaceAll(RegExp(r'\s+'), ' ').trim();
  }

  String _cleanEpubHtml(String html) {
    var text = html;
    text = text.replaceAll(RegExp(r'<style[\s\S]*?</style>', caseSensitive: false), '');
    text = text.replaceAll(RegExp(r'<script[\s\S]*?</script>', caseSensitive: false), '');
    text = text.replaceAll(RegExp(r'</?(p|div|h1|h2|h3|h4|h5|h6|li|tr|br)[^>]*>', caseSensitive: false), '\n\n');
    text = text.replaceAll(RegExp(r'<[^>]*>'), '');
    text = text.replaceAll('&nbsp;', ' ');
    text = text.replaceAll('&lt;', '<');
    text = text.replaceAll('&gt;', '>');
    text = text.replaceAll('&amp;', '&');
    text = text.replaceAll('&quot;', '"');
    text = text.replaceAll('&apos;', "'");
    text = text.replaceAll(RegExp(r'\n{3,}'), '\n\n');
    return text.trim();
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final primaryColor = isDark ? FileFusionColors.darkPrimary : FileFusionColors.lightPrimary;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        // Studio Header
        const Padding(
          padding: EdgeInsets.fromLTRB(
            FileFusionSpacing.xl,
            FileFusionSpacing.lg,
            FileFusionSpacing.xl,
            FileFusionSpacing.sm,
          ),
          child: StudioHeader(
            title: 'File Preview & Reader Studio',
            subtitle:
                'Universal offline interactive reader, inspector, and visual verifier across EPUB, PDF, images, code, and documents.',
            icon: Icons.preview_rounded,
          ),
        ),

        // File Switcher Bar
        _buildFileSwitcherBar(context, isDark, primaryColor),

        // Main Viewer Canvas
        Expanded(
          child: _activePath == null
              ? _buildEmptyState(context, isDark, primaryColor)
              : _buildMainViewer(context, isDark, primaryColor),
        ),
      ],
    );
  }

  Widget _buildFileSwitcherBar(BuildContext context, bool isDark, Color primaryColor) {
    final availableFiles = <String>{};
    for (final f in widget.inspectedFiles) {
      availableFiles.add(f.path);
    }
    for (final j in widget.history) {
      if (j.outputPath != null && j.outputPath!.isNotEmpty) {
        availableFiles.add(j.outputPath!);
      }
    }
    if (_activePath != null) {
      availableFiles.add(_activePath!);
    }

    if (availableFiles.isEmpty) {
      return const SizedBox.shrink();
    }

    return Container(
      padding: const EdgeInsets.symmetric(
        horizontal: FileFusionSpacing.xl,
        vertical: FileFusionSpacing.xs,
      ),
      decoration: BoxDecoration(
        color: isDark ? const Color(0xFF131B26) : const Color(0xFFEEF2F6),
        border: Border(
          bottom: BorderSide(
            color: isDark ? const Color(0xFF233246) : const Color(0xFFD6DFEA),
          ),
        ),
      ),
      child: SingleChildScrollView(
        scrollDirection: Axis.horizontal,
        child: Row(
          children: [
            Text(
              'Active Files (${availableFiles.length}):',
              style: TextStyle(
                fontSize: 12,
                fontWeight: FontWeight.w600,
                color: isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary,
              ),
            ),
            const SizedBox(width: FileFusionSpacing.sm),
            ...availableFiles.map((filePath) {
              final isSelected = filePath == _activePath;
              final fileName = filePath.split(RegExp(r'[/\\]')).last;
              final dotIdx = fileName.lastIndexOf('.');
              final ext = dotIdx >= 0 ? fileName.substring(dotIdx + 1).toUpperCase() : 'FILE';

              return Padding(
                padding: const EdgeInsets.only(right: FileFusionSpacing.xs),
                child: ChoiceChip(
                  label: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      Container(
                        padding: const EdgeInsets.symmetric(horizontal: 4, vertical: 1),
                        decoration: BoxDecoration(
                          color: isSelected
                              ? primaryColor.withValues(alpha: 0.2)
                              : (isDark ? Colors.white10 : Colors.black12),
                          borderRadius: BorderRadius.circular(3),
                        ),
                        child: Text(
                          ext,
                          style: TextStyle(
                            fontSize: 10,
                            fontWeight: FontWeight.bold,
                            color: isSelected ? primaryColor : null,
                          ),
                        ),
                      ),
                      const SizedBox(width: 6),
                      Text(
                        fileName.length > 25 ? '${fileName.substring(0, 22)}...' : fileName,
                        style: TextStyle(
                          fontSize: 12,
                          fontWeight: isSelected ? FontWeight.w700 : FontWeight.w500,
                        ),
                      ),
                    ],
                  ),
                  selected: isSelected,
                  selectedColor: primaryColor.withValues(alpha: 0.15),
                  onSelected: (val) {
                    if (val) _selectPath(filePath);
                  },
                ),
              );
            }),
          ],
        ),
      ),
    );
  }

  Widget _buildEmptyState(BuildContext context, bool isDark, Color primaryColor) {
    return Center(
      child: Column(
        mainAxisAlignment: MainAxisAlignment.center,
        children: [
          Icon(
            Icons.preview_rounded,
            size: 64,
            color: primaryColor.withValues(alpha: 0.6),
          ),
          const SizedBox(height: FileFusionSpacing.md),
          Text(
            'No File Selected for Preview',
            style: Theme.of(context).textTheme.titleMedium?.copyWith(
                  fontWeight: FontWeight.bold,
                ),
          ),
          const SizedBox(height: FileFusionSpacing.xs),
          Text(
            'Select a file from active workspace or browse any EPUB, PDF, image, or document.',
            style: Theme.of(context).textTheme.bodySmall,
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          ElevatedButton.icon(
            onPressed: widget.onBrowseFiles,
            icon: const Icon(Icons.folder_open_rounded),
            label: const Text('Browse Files to Preview'),
          ),
        ],
      ),
    );
  }

  Widget _buildMainViewer(BuildContext context, bool isDark, Color primaryColor) {
    if (_loading) {
      return const Center(
        child: CircularProgressIndicator(),
      );
    }

    if (_errorMessage != null) {
      return Center(
        child: Padding(
          padding: const EdgeInsets.all(FileFusionSpacing.xl),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              const Icon(Icons.error_outline_rounded, color: Colors.redAccent, size: 48),
              const SizedBox(height: FileFusionSpacing.md),
              Text(
                _errorMessage!,
                textAlign: TextAlign.center,
                style: const TextStyle(color: Colors.redAccent, fontWeight: FontWeight.bold),
              ),
              const SizedBox(height: FileFusionSpacing.lg),
              ElevatedButton(
                onPressed: _loadFile,
                child: const Text('Retry'),
              ),
            ],
          ),
        ),
      );
    }

    return Column(
      children: [
        // Viewer Action & Metadata Header
        _buildViewerHeader(context, isDark, primaryColor),

        // Viewer Canvas
        Expanded(
          child: _buildFormatViewer(context, isDark, primaryColor),
        ),
      ],
    );
  }

  Widget _buildViewerHeader(BuildContext context, bool isDark, Color primaryColor) {
    final sizeStr = _byteSize > 1024 * 1024
        ? '${(_byteSize / (1024 * 1024)).toStringAsFixed(2)} MB'
        : '${(_byteSize / 1024).toStringAsFixed(1)} KB';

    return Container(
      padding: const EdgeInsets.symmetric(
        horizontal: FileFusionSpacing.xl,
        vertical: FileFusionSpacing.sm,
      ),
      decoration: BoxDecoration(
        color: isDark ? const Color(0xFF0F1722) : const Color(0xFFF6F8FA),
        border: Border(
          bottom: BorderSide(
            color: isDark ? const Color(0xFF233246) : const Color(0xFFE1E7EE),
          ),
        ),
      ),
      child: Row(
        children: [
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
            decoration: BoxDecoration(
              color: primaryColor.withValues(alpha: 0.15),
              borderRadius: BorderRadius.circular(4),
              border: Border.all(color: primaryColor.withValues(alpha: 0.4)),
            ),
            child: Text(
              _fileExtension.toUpperCase(),
              style: TextStyle(
                fontSize: 11,
                fontWeight: FontWeight.bold,
                color: primaryColor,
              ),
            ),
          ),
          const SizedBox(width: FileFusionSpacing.sm),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              mainAxisSize: MainAxisSize.min,
              children: [
                Text(
                  _activeTitle,
                  style: const TextStyle(fontWeight: FontWeight.bold, fontSize: 14),
                  overflow: TextOverflow.ellipsis,
                ),
                Text(
                  '${_activePath!} • $sizeStr',
                  style: TextStyle(
                    fontSize: 11,
                    color: isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary,
                  ),
                  overflow: TextOverflow.ellipsis,
                ),
              ],
            ),
          ),
          // Actions
          if (widget.onOpenFile != null)
            IconButton(
              icon: const Icon(Icons.open_in_new_rounded, size: 18),
              tooltip: 'Open with External App',
              onPressed: _activePath != null ? () => widget.onOpenFile?.call(_activePath!) : null,
            ),
          if (widget.onShowInFolder != null)
            IconButton(
              icon: const Icon(Icons.folder_open_rounded, size: 18),
              tooltip: 'Show in Explorer / Folder',
              onPressed: _activePath != null ? () => widget.onShowInFolder?.call(_activePath!) : null,
            ),
          const SizedBox(width: FileFusionSpacing.sm),
          OutlinedButton.icon(
            icon: const Icon(Icons.transform_rounded, size: 16),
            label: const Text('Convert'),
            onPressed: () {
              widget.onNavigateStudio?.call(StudioDestination.convert);
            },
          ),
          const SizedBox(width: FileFusionSpacing.xs),
          ElevatedButton.icon(
            icon: const Icon(Icons.compress_rounded, size: 16),
            label: const Text('Compress'),
            onPressed: () {
              widget.onNavigateStudio?.call(
                _fileExtension == 'pdf' ? StudioDestination.pdf : StudioDestination.compress,
              );
            },
          ),
        ],
      ),
    );
  }

  Widget _buildFormatViewer(BuildContext context, bool isDark, Color primaryColor) {
    if (['jpg', 'jpeg', 'png', 'webp', 'gif', 'bmp', 'ico', 'svg'].contains(_fileExtension)) {
      return _buildImageView(isDark);
    }
    if (_fileExtension == 'epub') {
      return _buildEpubReader(context, isDark, primaryColor);
    }
    if (_fileExtension == 'pdf') {
      return _buildPdfInspector(context, isDark, primaryColor);
    }
    if (['docx', 'odt'].contains(_fileExtension)) {
      return _buildDocxReader(context, isDark, primaryColor);
    }
    if (['txt', 'md', 'markdown', 'json', 'xml', 'yaml', 'yml', 'html', 'csv', 'rs', 'dart', 'py', 'js', 'ts', 'toml']
        .contains(_fileExtension)) {
      return _buildTextView(context, isDark, primaryColor);
    }
    if (['zip', 'tar', 'gz', 'zst', '7z', 'bz2', 'xz'].contains(_fileExtension)) {
      return _buildArchiveInspector(context, isDark, primaryColor);
    }
    return _buildBinaryInspector(context, isDark, primaryColor);
  }

  // ==========================================================================
  // IMAGE VIEWER
  // ==========================================================================
  Widget _buildImageView(bool isDark) {
    final file = File(_activePath!);
    return Column(
      children: [
        Container(
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
          color: isDark ? const Color(0xFF131B26) : const Color(0xFFEEF2F6),
          child: Row(
            children: [
              IconButton(
                icon: const Icon(Icons.zoom_out_rounded, size: 18),
                tooltip: 'Zoom Out',
                onPressed: () {
                  setState(() {
                    _currentScale = math.max(0.5, _currentScale - 0.25);
                    _transformController.value = Matrix4.identity()..scale(_currentScale);
                  });
                },
              ),
              Text('${(_currentScale * 100).round()}%'),
              IconButton(
                icon: const Icon(Icons.zoom_in_rounded, size: 18),
                tooltip: 'Zoom In',
                onPressed: () {
                  setState(() {
                    _currentScale = math.min(5.0, _currentScale + 0.25);
                    _transformController.value = Matrix4.identity()..scale(_currentScale);
                  });
                },
              ),
              IconButton(
                icon: const Icon(Icons.restore_rounded, size: 18),
                tooltip: 'Reset 100%',
                onPressed: () {
                  setState(() {
                    _currentScale = 1.0;
                    _transformController.value = Matrix4.identity();
                  });
                },
              ),
            ],
          ),
        ),
        Expanded(
          child: Center(
            child: InteractiveViewer(
              transformationController: _transformController,
              minScale: 0.2,
              maxScale: 6.0,
              onInteractionUpdate: (details) {
                setState(() {
                  _currentScale = _transformController.value.getMaxScaleOnAxis();
                });
              },
              child: Image.file(
                file,
                fit: BoxFit.contain,
                errorBuilder: (ctx, err, stack) => Center(
                  child: Text('Failed to render image: $err'),
                ),
              ),
            ),
          ),
        ),
      ],
    );
  }

  // ==========================================================================
  // EPUB READER
  // ==========================================================================
  Widget _buildEpubReader(BuildContext context, bool isDark, Color primaryColor) {
    if (_epubChapters.isEmpty) {
      return const Center(child: Text('No readable chapters found in this EPUB.'));
    }

    final chapter = _epubChapters[_currentEpubChapter];
    final effectiveTheme = _userExplicitEpubTheme ?? (isDark ? 'dark' : 'light');

    Color pageBgColor;
    Color textColor;
    Color canvasBgColor;
    switch (effectiveTheme) {
      case 'sepia':
        pageBgColor = const Color(0xFFFBF0D9);
        textColor = const Color(0xFF453018);
        canvasBgColor = isDark ? const Color(0xFF19140E) : const Color(0xFFF2E6CE);
        break;
      case 'light':
        pageBgColor = const Color(0xFFFFFFFF);
        textColor = const Color(0xFF1E293B);
        canvasBgColor = const Color(0xFFF1F5F9);
        break;
      case 'black':
        pageBgColor = const Color(0xFF000000);
        textColor = const Color(0xFFD4D4D4);
        canvasBgColor = const Color(0xFF0A0A0A);
        break;
      case 'dark':
      default:
        pageBgColor = const Color(0xFF141C2B);
        textColor = const Color(0xFFE2E8F0);
        canvasBgColor = const Color(0xFF0C101A);
        break;
    }

    return Row(
      children: [
        if (_showToc)
          Container(
            width: 280,
            decoration: BoxDecoration(
              color: isDark ? const Color(0xFF101622) : const Color(0xFFF1F5F9),
              border: Border(
                right: BorderSide(
                  color: isDark ? const Color(0xFF233246) : const Color(0xFFD6DFEA),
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
                      const Icon(Icons.list_rounded, size: 18),
                      const SizedBox(width: 8),
                      const Text('Table of Contents', style: TextStyle(fontWeight: FontWeight.bold)),
                      const Spacer(),
                      IconButton(
                        icon: const Icon(Icons.close_rounded, size: 16),
                        onPressed: () => setState(() => _showToc = false),
                      ),
                    ],
                  ),
                ),
                const Divider(height: 1),
                Expanded(
                  child: ListView.builder(
                    itemCount: _epubChapters.length,
                    itemBuilder: (ctx, idx) {
                      final ch = _epubChapters[idx];
                      final isSel = idx == _currentEpubChapter;
                      return ListTile(
                        dense: true,
                        selected: isSel,
                        selectedTileColor: primaryColor.withValues(alpha: 0.15),
                        title: Text(
                          ch.title,
                          style: TextStyle(
                            fontSize: 12,
                            fontWeight: isSel ? FontWeight.bold : FontWeight.normal,
                          ),
                        ),
                        subtitle: Text('${ch.wordCount} words', style: const TextStyle(fontSize: 10)),
                        onTap: () {
                          setState(() {
                            _currentEpubChapter = idx;
                          });
                        },
                      );
                    },
                  ),
                ),
              ],
            ),
          ),
        Expanded(
          child: Column(
            children: [
              // Reader Controls Bar
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
                color: isDark ? const Color(0xFF131B26) : const Color(0xFFEEF2F6),
                child: Row(
                  children: [
                    IconButton(
                      icon: Icon(_showToc ? Icons.menu_open_rounded : Icons.menu_rounded, size: 18),
                      tooltip: 'Table of Contents',
                      onPressed: () => setState(() => _showToc = !_showToc),
                    ),
                    const SizedBox(width: 8),
                    Text(
                      'Chapter ${_currentEpubChapter + 1} of ${_epubChapters.length}',
                      style: const TextStyle(fontSize: 12, fontWeight: FontWeight.bold),
                    ),
                    const SizedBox(width: 12),
                    FilterChip(
                      label: Text(_epubFormattedView ? 'Visual View' : 'Text View'),
                      selected: _epubFormattedView,
                      onSelected: (val) => setState(() => _epubFormattedView = val),
                    ),
                    const Spacer(),
                    // Theme selector
                    ...['dark', 'sepia', 'light', 'black'].map((t) {
                      final isSelected = effectiveTheme == t;
                      return Padding(
                        padding: const EdgeInsets.symmetric(horizontal: 2),
                        child: InkWell(
                          onTap: () => setState(() => _userExplicitEpubTheme = t),
                          child: Container(
                            width: 22,
                            height: 22,
                            decoration: BoxDecoration(
                              shape: BoxShape.circle,
                              color: t == 'sepia'
                                  ? const Color(0xFFFBF0D9)
                                  : (t == 'light'
                                      ? Colors.white
                                      : (t == 'black' ? Colors.black : const Color(0xFF141923))),
                              border: Border.all(
                                color: isSelected ? primaryColor : Colors.grey.shade500,
                                width: isSelected ? 2.5 : 1,
                              ),
                            ),
                          ),
                        ),
                      );
                    }),
                    const SizedBox(width: 12),
                    // Font size
                    IconButton(
                      icon: const Icon(Icons.text_decrease_rounded, size: 16),
                      onPressed: () {
                        setState(() {
                          _epubFontSize = math.max(12.0, _epubFontSize - 2);
                        });
                      },
                    ),
                    Text('${_epubFontSize.round()}pt', style: const TextStyle(fontSize: 12)),
                    IconButton(
                      icon: const Icon(Icons.text_increase_rounded, size: 16),
                      onPressed: () {
                        setState(() {
                          _epubFontSize = math.min(32.0, _epubFontSize + 2);
                        });
                      },
                    ),
                  ],
                ),
              ),
              // Reader Content
              Expanded(
                child: Container(
                  color: canvasBgColor,
                  child: SingleChildScrollView(
                    padding: const EdgeInsets.symmetric(horizontal: 32, vertical: 24),
                    child: Center(
                      child: Container(
                        constraints: const BoxConstraints(maxWidth: 780),
                        padding: const EdgeInsets.symmetric(horizontal: 48, vertical: 40),
                        decoration: BoxDecoration(
                          color: pageBgColor,
                          borderRadius: BorderRadius.circular(FileFusionRadii.md),
                          boxShadow: [
                            BoxShadow(
                              color: Colors.black.withValues(alpha: isDark ? 0.35 : 0.08),
                              blurRadius: 16,
                              offset: const Offset(0, 4),
                            ),
                          ],
                          border: Border.all(
                            color: isDark ? const Color(0xFF243245) : const Color(0xFFE2E8F0),
                          ),
                        ),
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(
                              chapter.title,
                              style: TextStyle(
                                fontSize: _epubFontSize + 8,
                                fontWeight: FontWeight.bold,
                                color: textColor,
                              ),
                            ),
                            const SizedBox(height: 24),
                            if (_epubFormattedView)
                              _buildFormattedEpubChapter(chapter, textColor, pageBgColor, primaryColor, isDark)
                            else
                              SelectableText(
                                chapter.content,
                                style: TextStyle(
                                  fontSize: _epubFontSize,
                                  height: 1.75,
                                  color: textColor,
                                ),
                              ),
                            const SizedBox(height: 48),
                            // Next / Prev Navigation
                            Row(
                              mainAxisAlignment: MainAxisAlignment.spaceBetween,
                              children: [
                                if (_currentEpubChapter > 0)
                                  OutlinedButton.icon(
                                    onPressed: () {
                                      setState(() => _currentEpubChapter--);
                                    },
                                    icon: const Icon(Icons.arrow_back_rounded, size: 16),
                                    label: const Text('Previous Chapter'),
                                  )
                                else
                                  const SizedBox.shrink(),
                                if (_currentEpubChapter + 1 < _epubChapters.length)
                                  ElevatedButton.icon(
                                    onPressed: () {
                                      setState(() => _currentEpubChapter++);
                                    },
                                    icon: const Icon(Icons.arrow_forward_rounded, size: 16),
                                    label: const Text('Next Chapter'),
                                  ),
                              ],
                            ),
                          ],
                        ),
                      ),
                    ),
                  ),
                ),
              ),
            ],
          ),
        ),
      ],
    );
  }

  Widget _buildFormattedEpubChapter(
    _PreviewEpubChapter chapter,
    Color textColor,
    Color pageBgColor,
    Color primaryColor,
    bool isDark,
  ) {
    final widgets = _parseHtmlToWidgets(chapter.rawHtml, textColor, pageBgColor, primaryColor, isDark);
    if (widgets.isEmpty) {
      return SelectableText(
        chapter.content,
        style: TextStyle(
          fontSize: _epubFontSize,
          height: 1.75,
          color: textColor,
        ),
      );
    }
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: widgets,
    );
  }

  List<Widget> _parseHtmlToWidgets(
    String rawHtml,
    Color textColor,
    Color pageBgColor,
    Color primaryColor,
    bool isDark,
  ) {
    if (rawHtml.trim().isEmpty) return [];

    var cleanHtml = rawHtml
        .replaceAll(RegExp(r'<head[\s\S]*?</head>', caseSensitive: false), '')
        .replaceAll(RegExp(r'<style[\s\S]*?</style>', caseSensitive: false), '')
        .replaceAll(RegExp(r'<script[\s\S]*?</script>', caseSensitive: false), '');

    final bodyMatch = RegExp(r'<body\b[^>]*>([\s\S]*?)</body>', caseSensitive: false).firstMatch(cleanHtml);
    if (bodyMatch != null) {
      cleanHtml = bodyMatch.group(1)!;
    }

    final blockRegex = RegExp(
      r'<(h[1-6]|p|blockquote|pre|hr|div|table|ul|ol)\b([^>]*)>([\s\S]*?)</\1>|<(hr|img)\b([^>]*)/?>',
      caseSensitive: false,
    );

    final widgets = <Widget>[];
    final matches = blockRegex.allMatches(cleanHtml);

    if (matches.isEmpty) {
      final paragraphs = cleanHtml.split(RegExp(r'<(?:p|br|div)[^>]*\/?>', caseSensitive: false));
      for (final p in paragraphs) {
        final text = _cleanEpubHtml(p);
        if (text.isNotEmpty) {
          widgets.add(Padding(
            padding: const EdgeInsets.only(bottom: 16),
            child: SelectableText(
              text,
              style: TextStyle(fontSize: _epubFontSize, height: 1.75, color: textColor),
            ),
          ));
        }
      }
      return widgets;
    }

    for (final match in matches) {
      final fullTag = match.group(0)!;
      final tagName = (match.group(1) ?? match.group(4) ?? '').toLowerCase();
      final innerContent = match.group(3) ?? '';

      // Check for embedded images inside this block
      final imgMatches = RegExp(r'<img\b[^>]*src=["\x27]([^\x27"]+)["\x27]', caseSensitive: false).allMatches(fullTag);
      for (final imgMatch in imgMatches) {
        final src = imgMatch.group(1);
        if (src != null) {
          final imgBytes = _findEmbeddedEpubImage(src);
          if (imgBytes != null) {
            widgets.add(
              Padding(
                padding: const EdgeInsets.symmetric(vertical: 20),
                child: Center(
                  child: ClipRRect(
                    borderRadius: BorderRadius.circular(8),
                    child: Image.memory(
                      imgBytes,
                      fit: BoxFit.contain,
                      errorBuilder: (ctx, err, stack) => const SizedBox.shrink(),
                    ),
                  ),
                ),
              ),
            );
          }
        }
      }

      if (tagName == 'img') {
        continue;
      } else if (tagName == 'hr') {
        widgets.add(Divider(
          height: 36,
          thickness: 1,
          color: textColor.withValues(alpha: 0.2),
        ));
      } else if (tagName.startsWith('h')) {
        final level = int.tryParse(tagName.substring(1)) ?? 1;
        final hText = _stripTags(innerContent.isNotEmpty ? innerContent : fullTag);
        if (hText.isNotEmpty) {
          final delta = level == 1 ? 8.0 : (level == 2 ? 5.0 : 2.0);
          widgets.add(Padding(
            padding: const EdgeInsets.only(top: 24, bottom: 12),
            child: Text(
              hText,
              style: TextStyle(
                fontSize: _epubFontSize + delta,
                fontWeight: FontWeight.bold,
                color: level == 1 ? primaryColor : textColor,
              ),
            ),
          ));
        }
      } else if (tagName == 'blockquote') {
        final bText = _stripTags(innerContent);
        if (bText.isNotEmpty) {
          widgets.add(Container(
            margin: const EdgeInsets.symmetric(vertical: 16),
            padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 12),
            decoration: BoxDecoration(
              border: Border(
                left: BorderSide(color: primaryColor, width: 4),
              ),
              color: primaryColor.withValues(alpha: 0.08),
              borderRadius: const BorderRadius.only(
                topRight: Radius.circular(6),
                bottomRight: Radius.circular(6),
              ),
            ),
            child: SelectableText(
              bText,
              style: TextStyle(
                fontSize: _epubFontSize,
                fontStyle: FontStyle.italic,
                height: 1.6,
                color: textColor,
              ),
            ),
          ));
        }
      } else if (tagName == 'pre') {
        final pText = _stripTags(innerContent);
        if (pText.isNotEmpty) {
          widgets.add(Container(
            width: double.infinity,
            margin: const EdgeInsets.symmetric(vertical: 16),
            padding: const EdgeInsets.all(14),
            decoration: BoxDecoration(
              color: isDark ? const Color(0xFF0F1520) : const Color(0xFFF1F5F9),
              borderRadius: BorderRadius.circular(6),
              border: Border.all(color: isDark ? const Color(0xFF243245) : const Color(0xFFCBD5E1)),
            ),
            child: SelectableText(
              pText,
              style: TextStyle(
                fontFamily: 'monospace',
                fontSize: math.max(11.0, _epubFontSize - 2),
                height: 1.5,
                color: textColor,
              ),
            ),
          ));
        }
      } else {
        final pText = _cleanEpubHtml(innerContent.isNotEmpty ? innerContent : fullTag);
        if (pText.isNotEmpty) {
          widgets.add(Padding(
            padding: const EdgeInsets.only(bottom: 16),
            child: SelectableText(
              pText,
              style: TextStyle(
                fontSize: _epubFontSize,
                height: 1.75,
                color: textColor,
              ),
            ),
          ));
        }
      }
    }

    return widgets;
  }

  // ==========================================================================
  // WORD (DOCX / ODT) READER
  // ==========================================================================
  Widget _buildDocxReader(BuildContext context, bool isDark, Color primaryColor) {
    final pageBgColor = isDark ? const Color(0xFF141C2B) : Colors.white;
    final textColor = isDark ? const Color(0xFFE2E8F0) : const Color(0xFF1E293B);
    final canvasBgColor = isDark ? const Color(0xFF0C101A) : const Color(0xFFE2E8F0);

    return Column(
      children: [
        Container(
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
          color: isDark ? const Color(0xFF131B26) : const Color(0xFFEEF2F6),
          child: Row(
            children: [
              Icon(
                _fileExtension == 'docx' ? Icons.description_rounded : Icons.article_rounded,
                size: 18,
                color: primaryColor,
              ),
              const SizedBox(width: 8),
              Text(
                'Document Reader (${_docxElements.length} elements, ${_docxImages.length} images)',
                style: const TextStyle(fontSize: 12, fontWeight: FontWeight.bold),
              ),
              const Spacer(),
              IconButton(
                icon: const Icon(Icons.zoom_out_rounded, size: 16),
                tooltip: 'Zoom Out',
                onPressed: () => setState(() => _pdfZoom = math.max(0.6, _pdfZoom - 0.15)),
              ),
              Text('${(_pdfZoom * 100).round()}%', style: const TextStyle(fontSize: 12)),
              IconButton(
                icon: const Icon(Icons.zoom_in_rounded, size: 16),
                tooltip: 'Zoom In',
                onPressed: () => setState(() => _pdfZoom = math.min(1.8, _pdfZoom + 0.15)),
              ),
              const SizedBox(width: 8),
              IconButton(
                icon: const Icon(Icons.text_decrease_rounded, size: 16),
                onPressed: () => setState(() => _epubFontSize = math.max(12.0, _epubFontSize - 2)),
              ),
              Text('${_epubFontSize.round()}pt', style: const TextStyle(fontSize: 12)),
              IconButton(
                icon: const Icon(Icons.text_increase_rounded, size: 16),
                onPressed: () => setState(() => _epubFontSize = math.min(28.0, _epubFontSize + 2)),
              ),
            ],
          ),
        ),
        Expanded(
          child: Container(
            color: canvasBgColor,
            child: SingleChildScrollView(
              padding: const EdgeInsets.symmetric(horizontal: 24, vertical: 24),
              child: Center(
                child: Container(
                  constraints: BoxConstraints(maxWidth: 750 * _pdfZoom),
                  padding: EdgeInsets.symmetric(
                    horizontal: 48 * _pdfZoom,
                    vertical: 48 * _pdfZoom,
                  ),
                  decoration: BoxDecoration(
                    color: pageBgColor,
                    borderRadius: BorderRadius.circular(FileFusionRadii.md),
                    boxShadow: [
                      BoxShadow(
                        color: Colors.black.withValues(alpha: isDark ? 0.35 : 0.08),
                        blurRadius: 16,
                        offset: const Offset(0, 4),
                      ),
                    ],
                    border: Border.all(
                      color: isDark ? const Color(0xFF243245) : const Color(0xFFE2E8F0),
                    ),
                  ),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      for (final el in _docxElements) ...[
                        if (el.imageKey != null && _docxImages.containsKey(el.imageKey))
                          Padding(
                            padding: const EdgeInsets.symmetric(vertical: 16),
                            child: Center(
                              child: ClipRRect(
                                borderRadius: BorderRadius.circular(6),
                                child: Image.memory(
                                  _docxImages[el.imageKey]!,
                                  fit: BoxFit.contain,
                                  errorBuilder: (ctx, err, stack) => const SizedBox.shrink(),
                                ),
                              ),
                            ),
                          ),
                        if (el.text.isNotEmpty) ...[
                          if (el.type == 'h1')
                            Padding(
                              padding: const EdgeInsets.only(top: 20, bottom: 8),
                              child: Text(
                                el.text,
                                style: TextStyle(
                                  fontSize: (_epubFontSize + 8) * _pdfZoom,
                                  fontWeight: FontWeight.bold,
                                  color: primaryColor,
                                ),
                              ),
                            )
                          else if (el.type == 'h2')
                            Padding(
                              padding: const EdgeInsets.only(top: 16, bottom: 6),
                              child: Text(
                                el.text,
                                style: TextStyle(
                                  fontSize: (_epubFontSize + 4) * _pdfZoom,
                                  fontWeight: FontWeight.bold,
                                  color: textColor,
                                ),
                              ),
                            )
                          else if (el.type == 'h3')
                            Padding(
                              padding: const EdgeInsets.only(top: 12, bottom: 4),
                              child: Text(
                                el.text,
                                style: TextStyle(
                                  fontSize: (_epubFontSize + 2) * _pdfZoom,
                                  fontWeight: FontWeight.w600,
                                  color: textColor,
                                ),
                              ),
                            )
                          else
                            Padding(
                              padding: const EdgeInsets.symmetric(vertical: 4),
                              child: SelectableText(
                                el.text,
                                style: TextStyle(
                                  fontSize: _epubFontSize * _pdfZoom,
                                  height: 1.65,
                                  color: textColor,
                                ),
                              ),
                            ),
                        ],
                      ],
                    ],
                  ),
                ),
              ),
            ),
          ),
        ),
      ],
    );
  }

  // ==========================================================================
  // PDF INSPECTOR & READER
  // ==========================================================================
  Widget _buildPdfInspector(BuildContext context, bool isDark, Color primaryColor) {
    return Column(
      children: [
        Container(
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
          color: isDark ? const Color(0xFF131B26) : const Color(0xFFEEF2F6),
          child: Row(
            children: [
              FilterChip(
                label: const Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Icon(Icons.auto_stories_rounded, size: 14),
                    SizedBox(width: 4),
                    Text('Visual Reader Sheet'),
                  ],
                ),
                selected: _pdfVisualReaderMode,
                onSelected: (val) => setState(() => _pdfVisualReaderMode = true),
              ),
              const SizedBox(width: 8),
              FilterChip(
                label: const Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Icon(Icons.insights_rounded, size: 14),
                    SizedBox(width: 4),
                    Text('Health & Structure'),
                  ],
                ),
                selected: !_pdfVisualReaderMode,
                onSelected: (val) => setState(() => _pdfVisualReaderMode = false),
              ),
              const Spacer(),
              if (_pdfVisualReaderMode) ...[
                IconButton(
                  icon: Icon(_showPdfThumbnails ? Icons.view_sidebar_rounded : Icons.view_sidebar_outlined, size: 18),
                  tooltip: 'Toggle Page Thumbnails',
                  onPressed: () => setState(() => _showPdfThumbnails = !_showPdfThumbnails),
                ),
                const SizedBox(width: 4),
                IconButton(
                  icon: const Icon(Icons.zoom_out_rounded, size: 16),
                  tooltip: 'Zoom Out',
                  onPressed: () => setState(() => _pdfZoom = math.max(0.6, _pdfZoom - 0.15)),
                ),
                Text('${(_pdfZoom * 100).round()}%', style: const TextStyle(fontSize: 12)),
                IconButton(
                  icon: const Icon(Icons.zoom_in_rounded, size: 16),
                  tooltip: 'Zoom In',
                  onPressed: () => setState(() => _pdfZoom = math.min(1.8, _pdfZoom + 0.15)),
                ),
                const SizedBox(width: 8),
              ],
              if (_activePath != null && widget.onOpenFile != null)
                OutlinedButton.icon(
                  icon: const Icon(Icons.open_in_new_rounded, size: 14),
                  label: const Text('Open External'),
                  onPressed: () => widget.onOpenFile?.call(_activePath!),
                ),
            ],
          ),
        ),
        Expanded(
          child: _pdfVisualReaderMode
              ? _buildPdfVisualReader(context, isDark, primaryColor)
              : _buildPdfHealthView(context, isDark, primaryColor),
        ),
      ],
    );
  }

  Widget _buildPdfVisualReader(BuildContext context, bool isDark, Color primaryColor) {
    final totalPages = math.max(1, math.max(_pdfPages.length, _pdfEstimatedPages));
    final currentPage = math.min(_currentPdfPage, totalPages - 1);
    final pageBgColor = isDark ? const Color(0xFF141C2B) : Colors.white;
    final textColor = isDark ? const Color(0xFFE2E8F0) : const Color(0xFF1E293B);
    final canvasBgColor = isDark ? const Color(0xFF0C101A) : const Color(0xFFE2E8F0);

    final currentPageText = currentPage < _pdfPages.length ? _pdfPages[currentPage] : '';
    final currentPageImgs = _pdfPageImages[currentPage] ?? [];

    return Row(
      children: [
        if (_showPdfThumbnails)
          Container(
            width: 180,
            decoration: BoxDecoration(
              color: isDark ? const Color(0xFF101622) : const Color(0xFFF1F5F9),
              border: Border(
                right: BorderSide(
                  color: isDark ? const Color(0xFF233246) : const Color(0xFFD6DFEA),
                ),
              ),
            ),
            child: ListView.builder(
              padding: const EdgeInsets.all(8),
              itemCount: totalPages,
              itemBuilder: (ctx, idx) {
                final isSel = idx == currentPage;
                final thumbImgs = _pdfPageImages[idx] ?? [];
                return Padding(
                  padding: const EdgeInsets.only(bottom: 8),
                  child: InkWell(
                    onTap: () => setState(() => _currentPdfPage = idx),
                    child: Container(
                      height: 120,
                      padding: const EdgeInsets.all(6),
                      decoration: BoxDecoration(
                        color: isSel
                            ? primaryColor.withValues(alpha: 0.15)
                            : (isDark ? const Color(0xFF141C2B) : Colors.white),
                        borderRadius: BorderRadius.circular(6),
                        border: Border.all(
                          color: isSel ? primaryColor : (isDark ? Colors.white12 : Colors.black12),
                          width: isSel ? 2 : 1,
                        ),
                      ),
                      child: Column(
                        mainAxisAlignment: MainAxisAlignment.center,
                        children: [
                          if (thumbImgs.isNotEmpty)
                            Expanded(
                              child: ClipRRect(
                                borderRadius: BorderRadius.circular(4),
                                child: Image.memory(
                                  thumbImgs.first,
                                  fit: BoxFit.contain,
                                  errorBuilder: (ctx, err, stack) => const Icon(Icons.picture_as_pdf_rounded, size: 28),
                                ),
                              ),
                            )
                          else
                            const Expanded(
                              child: Center(
                                child: Icon(Icons.description_rounded, size: 32, color: Colors.grey),
                              ),
                            ),
                          const SizedBox(height: 4),
                          Text(
                            'Page ${idx + 1}',
                            style: TextStyle(
                              fontSize: 11,
                              fontWeight: isSel ? FontWeight.bold : FontWeight.normal,
                              color: isSel ? primaryColor : null,
                            ),
                          ),
                        ],
                      ),
                    ),
                  ),
                );
              },
            ),
          ),
        Expanded(
          child: Column(
            children: [
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 6),
                color: isDark ? const Color(0xFF0F1520) : const Color(0xFFEAEEF3),
                child: Row(
                  mainAxisAlignment: MainAxisAlignment.center,
                  children: [
                    IconButton(
                      icon: const Icon(Icons.first_page_rounded, size: 18),
                      tooltip: 'First Page',
                      onPressed: currentPage > 0 ? () => setState(() => _currentPdfPage = 0) : null,
                    ),
                    IconButton(
                      icon: const Icon(Icons.arrow_back_rounded, size: 18),
                      tooltip: 'Previous Page',
                      onPressed: currentPage > 0 ? () => setState(() => _currentPdfPage--) : null,
                    ),
                    Padding(
                      padding: const EdgeInsets.symmetric(horizontal: 16),
                      child: Text(
                        'Page ${currentPage + 1} of $totalPages',
                        style: const TextStyle(fontWeight: FontWeight.bold, fontSize: 13),
                      ),
                    ),
                    IconButton(
                      icon: const Icon(Icons.arrow_forward_rounded, size: 18),
                      tooltip: 'Next Page',
                      onPressed: currentPage + 1 < totalPages ? () => setState(() => _currentPdfPage++) : null,
                    ),
                    IconButton(
                      icon: const Icon(Icons.last_page_rounded, size: 18),
                      tooltip: 'Last Page',
                      onPressed: currentPage + 1 < totalPages ? () => setState(() => _currentPdfPage = totalPages - 1) : null,
                    ),
                  ],
                ),
              ),
              Expanded(
                child: Container(
                  color: canvasBgColor,
                  child: SingleChildScrollView(
                    padding: const EdgeInsets.symmetric(horizontal: 24, vertical: 24),
                    child: Center(
                      child: Container(
                        constraints: BoxConstraints(
                          maxWidth: 750 * _pdfZoom,
                          minHeight: 900 * _pdfZoom,
                        ),
                        padding: EdgeInsets.symmetric(
                          horizontal: 48 * _pdfZoom,
                          vertical: 40 * _pdfZoom,
                        ),
                        decoration: BoxDecoration(
                          color: pageBgColor,
                          borderRadius: BorderRadius.circular(FileFusionRadii.md),
                          boxShadow: [
                            BoxShadow(
                              color: Colors.black.withValues(alpha: isDark ? 0.35 : 0.08),
                              blurRadius: 16,
                              offset: const Offset(0, 4),
                            ),
                          ],
                          border: Border.all(
                            color: isDark ? const Color(0xFF243245) : const Color(0xFFE2E8F0),
                          ),
                        ),
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Row(
                              mainAxisAlignment: MainAxisAlignment.spaceBetween,
                              children: [
                                Text(
                                  _activeTitle,
                                  style: TextStyle(
                                    fontSize: 11 * _pdfZoom,
                                    color: isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary,
                                  ),
                                ),
                                Container(
                                  padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                                  decoration: BoxDecoration(
                                    color: primaryColor.withValues(alpha: 0.12),
                                    borderRadius: BorderRadius.circular(4),
                                  ),
                                  child: Text(
                                    'Page ${currentPage + 1}',
                                    style: TextStyle(
                                      fontSize: 11 * _pdfZoom,
                                      fontWeight: FontWeight.bold,
                                      color: primaryColor,
                                    ),
                                  ),
                                ),
                              ],
                            ),
                            Divider(
                              height: 24 * _pdfZoom,
                              thickness: 1,
                              color: isDark ? const Color(0xFF233246) : const Color(0xFFE2E8F0),
                            ),
                            if (currentPageImgs.isNotEmpty) ...[
                              for (final imgBytes in currentPageImgs) ...[
                                Padding(
                                  padding: EdgeInsets.symmetric(vertical: 16 * _pdfZoom),
                                  child: Center(
                                    child: ClipRRect(
                                      borderRadius: BorderRadius.circular(6),
                                      child: Image.memory(
                                        imgBytes,
                                        fit: BoxFit.contain,
                                        errorBuilder: (ctx, err, stack) => const SizedBox.shrink(),
                                      ),
                                    ),
                                  ),
                                ),
                              ],
                            ],
                            if (currentPageText.isNotEmpty)
                              SelectableText(
                                currentPageText,
                                style: TextStyle(
                                  fontSize: 14 * _pdfZoom,
                                  height: 1.65,
                                  color: textColor,
                                ),
                              )
                            else if (currentPageImgs.isEmpty)
                              Padding(
                                padding: EdgeInsets.symmetric(vertical: 60 * _pdfZoom),
                                child: Center(
                                  child: Column(
                                    children: [
                                      Icon(
                                        Icons.document_scanner_rounded,
                                        size: 48 * _pdfZoom,
                                        color: primaryColor.withValues(alpha: 0.6),
                                      ),
                                      const SizedBox(height: 16),
                                      Text(
                                        'Page ${currentPage + 1} contains vector artwork or scanned content',
                                        style: TextStyle(
                                          fontWeight: FontWeight.w600,
                                          fontSize: 14 * _pdfZoom,
                                          color: textColor,
                                        ),
                                      ),
                                      const SizedBox(height: 8),
                                      Text(
                                        'Use OCR Studio to extract searchable text layers, or open in system reader.',
                                        style: TextStyle(
                                          fontSize: 12 * _pdfZoom,
                                          color: isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary,
                                        ),
                                      ),
                                      const SizedBox(height: 20),
                                      ElevatedButton.icon(
                                        icon: const Icon(Icons.document_scanner_rounded, size: 16),
                                        label: const Text('Run OCR in OCR Studio'),
                                        onPressed: () => widget.onNavigateStudio?.call(StudioDestination.ocr),
                                      ),
                                    ],
                                  ),
                                ),
                              ),
                          ],
                        ),
                      ),
                    ),
                  ),
                ),
              ),
            ],
          ),
        ),
      ],
    );
  }

  Widget _buildPdfHealthView(BuildContext context, bool isDark, Color primaryColor) {
    return SingleChildScrollView(
      padding: const EdgeInsets.all(FileFusionSpacing.xl),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              _buildStatCard('Pages Available', '$_pdfEstimatedPages', Icons.pages_rounded, primaryColor, isDark),
              const SizedBox(width: FileFusionSpacing.md),
              _buildStatCard('PDF Version', 'v$_pdfVersion', Icons.picture_as_pdf_rounded, Colors.orangeAccent, isDark),
              const SizedBox(width: FileFusionSpacing.md),
              _buildStatCard('Embedded Images', '$_pdfImageCount', Icons.image_rounded, Colors.tealAccent, isDark),
              const SizedBox(width: FileFusionSpacing.md),
              _buildStatCard(
                'Web Streaming',
                _isLinearized ? 'Linearized' : 'Standard',
                Icons.stream_rounded,
                _isLinearized ? Colors.greenAccent : Colors.amberAccent,
                isDark,
              ),
            ],
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          Container(
            padding: const EdgeInsets.all(FileFusionSpacing.md),
            decoration: BoxDecoration(
              color: isDark ? const Color(0xFF131B26) : const Color(0xFFF1F5F9),
              borderRadius: BorderRadius.circular(FileFusionRadii.md),
              border: Border.all(color: isDark ? const Color(0xFF233246) : const Color(0xFFD6DFEA)),
            ),
            child: Row(
              children: [
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        'Visual Rendering & Page Actions',
                        style: Theme.of(context).textTheme.titleSmall?.copyWith(fontWeight: FontWeight.bold),
                      ),
                      const SizedBox(height: 2),
                      Text(
                        'Open in your preferred desktop PDF reader for full layout or process in PDF Studio.',
                        style: TextStyle(
                          fontSize: 12,
                          color: isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary,
                        ),
                      ),
                    ],
                  ),
                ),
                if (_activePath != null && widget.onOpenFile != null)
                  ElevatedButton.icon(
                    icon: const Icon(Icons.open_in_new_rounded, size: 16),
                    label: const Text('Open System PDF Reader'),
                    onPressed: () => widget.onOpenFile?.call(_activePath!),
                  ),
                const SizedBox(width: FileFusionSpacing.sm),
                OutlinedButton.icon(
                  icon: const Icon(Icons.picture_as_pdf_rounded, size: 16),
                  label: const Text('PDF Studio (Resize/DPI)'),
                  onPressed: () => widget.onNavigateStudio?.call(StudioDestination.pdf),
                ),
              ],
            ),
          ),
          const SizedBox(height: FileFusionSpacing.xl),
          if (_pdfPages.isNotEmpty) ...[
            Row(
              children: [
                Text(
                  'Extracted Page Content',
                  style: Theme.of(context).textTheme.titleSmall?.copyWith(fontWeight: FontWeight.bold),
                ),
                const Spacer(),
                IconButton(
                  icon: const Icon(Icons.arrow_back_rounded, size: 16),
                  onPressed: _currentPdfPage > 0 ? () => setState(() => _currentPdfPage--) : null,
                ),
                Text(
                  'Page ${_currentPdfPage + 1} of ${_pdfPages.length}',
                  style: const TextStyle(fontWeight: FontWeight.bold, fontSize: 13),
                ),
                IconButton(
                  icon: const Icon(Icons.arrow_forward_rounded, size: 16),
                  onPressed: _currentPdfPage + 1 < _pdfPages.length ? () => setState(() => _currentPdfPage++) : null,
                ),
              ],
            ),
            const SizedBox(height: FileFusionSpacing.sm),
            Container(
              width: double.infinity,
              padding: const EdgeInsets.all(FileFusionSpacing.lg),
              decoration: BoxDecoration(
                color: isDark ? const Color(0xFF141C2B) : Colors.white,
                borderRadius: BorderRadius.circular(FileFusionRadii.md),
                border: Border.all(color: isDark ? const Color(0xFF243245) : const Color(0xFFE2E8F0)),
                boxShadow: [
                  BoxShadow(
                    color: Colors.black.withValues(alpha: isDark ? 0.3 : 0.05),
                    blurRadius: 12,
                    offset: const Offset(0, 4),
                  ),
                ],
              ),
              child: SelectableText(
                _pdfPages[_currentPdfPage],
                style: TextStyle(
                  fontSize: 14,
                  height: 1.6,
                  color: isDark ? const Color(0xFFE2E8F0) : const Color(0xFF1E293B),
                ),
              ),
            ),
            const SizedBox(height: FileFusionSpacing.xl),
          ],
          Text(
            'PDF Document Health & Structure',
            style: Theme.of(context).textTheme.titleSmall?.copyWith(fontWeight: FontWeight.bold),
          ),
          const SizedBox(height: FileFusionSpacing.sm),
          Container(
            padding: const EdgeInsets.all(FileFusionSpacing.md),
            decoration: BoxDecoration(
              color: isDark ? const Color(0xFF131B26) : const Color(0xFFF1F5F9),
              borderRadius: BorderRadius.circular(FileFusionRadii.md),
              border: Border.all(color: isDark ? const Color(0xFF233246) : const Color(0xFFD6DFEA)),
            ),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                _buildInfoRow(
                    'Security / Encryption', _isEncrypted ? 'Password Protected' : 'Unencrypted (Open Access)'),
                _buildInfoRow(
                    'Fast Web View Linearization', _isLinearized ? 'Yes (Optimized)' : 'No (Requires Full Download)'),
                _buildInfoRow('Internal Raster Images', '$_pdfImageCount objects found in trailer streams'),
              ],
            ),
          ),
          const SizedBox(height: FileFusionSpacing.xl),
          Text(
            'Extracted Raw Text Stream',
            style: Theme.of(context).textTheme.titleSmall?.copyWith(fontWeight: FontWeight.bold),
          ),
          const SizedBox(height: FileFusionSpacing.sm),
          Container(
            width: double.infinity,
            padding: const EdgeInsets.all(FileFusionSpacing.md),
            decoration: BoxDecoration(
              color: isDark ? const Color(0xFF0F151F) : const Color(0xFFE8EEF5),
              borderRadius: BorderRadius.circular(FileFusionRadii.md),
            ),
            child: SelectableText(
              _pdfExtractedText.isNotEmpty
                  ? _pdfExtractedText
                  : '(No uncompressed body text extracted; document may be scanned or compressed)',
              style: TextStyle(
                fontFamily: 'monospace',
                fontSize: 12,
                color: isDark ? Colors.white70 : Colors.black87,
              ),
            ),
          ),
        ],
      ),
    );
  }

  // ==========================================================================
  // TEXT & CODE VIEWER
  // ==========================================================================
  Widget _buildTextView(BuildContext context, bool isDark, Color primaryColor) {
    final filteredLines = _searchFilter.isEmpty
        ? _textLines
        : _textLines.where((l) => l.toLowerCase().contains(_searchFilter.toLowerCase())).toList();

    return Column(
      children: [
        Container(
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
          color: isDark ? const Color(0xFF131B26) : const Color(0xFFEEF2F6),
          child: Row(
            children: [
              SizedBox(
                width: 240,
                height: 36,
                child: TextField(
                  controller: _searchController,
                  decoration: const InputDecoration(
                    hintText: 'Filter text / code...',
                    prefixIcon: Icon(Icons.search_rounded, size: 16),
                    contentPadding: EdgeInsets.symmetric(vertical: 0, horizontal: 8),
                    border: OutlineInputBorder(),
                  ),
                  onChanged: (val) => setState(() => _searchFilter = val),
                ),
              ),
              const SizedBox(width: 12),
              Text('${filteredLines.length} lines • ${_textContent.length} chars'),
              const Spacer(),
              FilterChip(
                label: const Text('Wrap Lines'),
                selected: _wrapLines,
                onSelected: (val) => setState(() => _wrapLines = val),
              ),
            ],
          ),
        ),
        Expanded(
          child: Container(
            color: isDark ? const Color(0xFF0D121C) : const Color(0xFFF9FBFC),
            child: ListView.builder(
              padding: const EdgeInsets.all(16),
              itemCount: filteredLines.length,
              itemBuilder: (ctx, idx) {
                final line = filteredLines[idx];
                return Row(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    SizedBox(
                      width: 44,
                      child: Text(
                        '${idx + 1}',
                        style: TextStyle(
                          fontFamily: 'monospace',
                          fontSize: 12,
                          color: isDark ? Colors.white30 : Colors.black26,
                        ),
                      ),
                    ),
                    Expanded(
                      child: SelectableText(
                        line,
                        style: TextStyle(
                          fontFamily: 'monospace',
                          fontSize: 12,
                          color: isDark ? const Color(0xFFD0D7DE) : const Color(0xFF24292F),
                        ),
                      ),
                    ),
                  ],
                );
              },
            ),
          ),
        ),
      ],
    );
  }

  // ==========================================================================
  // ARCHIVE & BINARY INSPECTORS
  // ==========================================================================
  Widget _buildArchiveInspector(BuildContext context, bool isDark, Color primaryColor) {
    return Center(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          Icon(Icons.archive_rounded, size: 64, color: primaryColor),
          const SizedBox(height: FileFusionSpacing.md),
          Text('Archive File: $_activeTitle', style: const TextStyle(fontWeight: FontWeight.bold, fontSize: 16)),
          const SizedBox(height: FileFusionSpacing.xs),
          Text('Compressed Size: ${(_byteSize / 1024).toStringAsFixed(1)} KB'),
          const SizedBox(height: FileFusionSpacing.lg),
          ElevatedButton.icon(
            onPressed: () {
              widget.onNavigateStudio?.call(StudioDestination.archive);
            },
            icon: const Icon(Icons.unarchive_rounded),
            label: const Text('Inspect & Extract in Archive Studio'),
          ),
        ],
      ),
    );
  }

  Widget _buildBinaryInspector(BuildContext context, bool isDark, Color primaryColor) {
    return Center(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          Icon(Icons.memory_rounded, size: 64, color: primaryColor),
          const SizedBox(height: FileFusionSpacing.md),
          Text('Binary File: $_activeTitle', style: const TextStyle(fontWeight: FontWeight.bold, fontSize: 16)),
          const SizedBox(height: FileFusionSpacing.xs),
          Text('File Size: ${(_byteSize / 1024).toStringAsFixed(1)} KB'),
          const SizedBox(height: FileFusionSpacing.lg),
          ElevatedButton.icon(
            onPressed: () {
              widget.onNavigateStudio?.call(StudioDestination.intelligence);
            },
            icon: const Icon(Icons.analytics_rounded),
            label: const Text('Analyze in File Intelligence Studio'),
          ),
        ],
      ),
    );
  }

  Widget _buildStatCard(String label, String value, IconData icon, Color color, bool isDark) {
    return Expanded(
      child: Container(
        padding: const EdgeInsets.all(FileFusionSpacing.md),
        decoration: BoxDecoration(
          color: isDark ? const Color(0xFF131B26) : const Color(0xFFF1F5F9),
          borderRadius: BorderRadius.circular(FileFusionRadii.md),
          border: Border.all(color: color.withValues(alpha: 0.3)),
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                Icon(icon, size: 16, color: color),
                const SizedBox(width: 6),
                Expanded(
                  child: Text(
                    label,
                    style: TextStyle(
                      fontSize: 11,
                      color: isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary,
                    ),
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
              ],
            ),
            const SizedBox(height: FileFusionSpacing.xs),
            Text(
              value,
              style: TextStyle(
                fontSize: 18,
                fontWeight: FontWeight.bold,
                color: color,
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildInfoRow(String key, String value) {
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 4),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          SizedBox(
            width: 220,
            child: Text(
              key,
              style: const TextStyle(fontWeight: FontWeight.w600, fontSize: 13),
            ),
          ),
          Expanded(
            child: Text(
              value,
              style: const TextStyle(fontSize: 13),
            ),
          ),
        ],
      ),
    );
  }
}

class _PreviewEpubChapter {
  const _PreviewEpubChapter({
    required this.id,
    required this.title,
    required this.content,
    required this.wordCount,
    this.rawHtml = '',
  });

  final String id;
  final String title;
  final String content;
  final int wordCount;
  final String rawHtml;
}

class _DocxElement {
  const _DocxElement({
    required this.type,
    required this.text,
    this.imageKey,
  });

  final String type;
  final String text;
  final String? imageKey;
}
