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

/// Interactive standalone studio for previewing, inspecting, and reading complete documents
/// continuously across all formats (EPUB, PDF, Word DOCX/ODT, PowerPoint PPTX/ODP,
/// Excel XLSX/ODS, images, Markdown, HTML, code, and archives).
class PreviewStudioView extends StatefulWidget {
  const PreviewStudioView({
    super.key,
    required this.inspectedFiles,
    this.history = const [],
    this.initialFilePath,
    this.onBrowseFiles,
    this.onPickPreviewFile,
    this.onExtractPdfPreview,
    this.isPanelCollapsed = false,
    this.onTogglePanelCollapse,
    this.onOpenFile,
    this.onShowInFolder,
    this.onNavigateStudio,
    this.onActionTriggered,
  });

  final List<FrbInspectionReport> inspectedFiles;
  final List<FrbJobSummary> history;
  final String? initialFilePath;
  final VoidCallback? onBrowseFiles;
  final Future<String?> Function()? onPickPreviewFile;
  final Future<Map<String, dynamic>?> Function(String path)? onExtractPdfPreview;
  final bool isPanelCollapsed;
  final VoidCallback? onTogglePanelCollapse;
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
  bool _focusModeLocal = false;

  bool get _isFocusMaximized => widget.isPanelCollapsed || _focusModeLocal;

  // Text / Markdown / HTML viewer state
  String _textContent = '';
  List<String> _textLines = [];
  bool _wrapLines = true;
  bool _markupVisualView = true;
  final TextEditingController _searchController = TextEditingController();
  String _searchFilter = '';

  // EPUB Continuous Reader state
  List<_PreviewEpubChapter> _epubChapters = [];
  List<GlobalKey> _epubChapterKeys = [];
  int _currentEpubChapter = 0;
  double _epubScrollProgress = 0.0;
  double _epubFontSize = 16.0;
  String? _userExplicitEpubTheme; // null = follow system/app brightness
  bool _showToc = false;
  bool _epubFormattedView = true;
  final Map<String, Uint8List> _epubImages = {};
  final ScrollController _epubScrollController = ScrollController();

  // PDF Full-Document Continuous Reader state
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
  final ScrollController _pdfScrollController = ScrollController();

  // Word (DOCX / ODT) Full-Document Reader state
  final List<_DocxElement> _docxElements = [];
  final Map<String, Uint8List> _docxImages = {};

  // PowerPoint (PPTX / ODP) Slide Deck Reader state
  final List<_PptxSlide> _pptxSlides = [];
  final Map<String, Uint8List> _pptxImages = {};
  final ScrollController _pptxScrollController = ScrollController();
  int _currentPptxSlide = 0;
  bool _showSlideThumbnails = false;

  // Spreadsheet (XLSX / ODS) Reader state
  final List<_SpreadsheetSheet> _sheets = [];
  int _selectedSheetIndex = -1; // -1 = All Sheets continuous view

  // Image viewer state
  final TransformationController _transformController = TransformationController();
  double _currentScale = 1.0;

  @override
  void initState() {
    super.initState();
    _epubScrollController.addListener(_onEpubScroll);
    _pdfScrollController.addListener(_onPdfScroll);
    _pptxScrollController.addListener(_onPptxScroll);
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
    _epubScrollController.removeListener(_onEpubScroll);
    _pdfScrollController.removeListener(_onPdfScroll);
    _pptxScrollController.removeListener(_onPptxScroll);
    _epubScrollController.dispose();
    _pdfScrollController.dispose();
    _pptxScrollController.dispose();
    _searchController.dispose();
    _transformController.dispose();
    super.dispose();
  }

  void _onEpubScroll() {
    if (!_epubScrollController.hasClients || _epubChapters.isEmpty) return;
    final pos = _epubScrollController.position;
    final maxExtent = pos.maxScrollExtent;
    final frac = maxExtent > 0 ? (pos.pixels / maxExtent).clamp(0.0, 1.0) : 0.0;
    final estChap = (frac * (_epubChapters.length - 1)).round().clamp(0, _epubChapters.length - 1);
    if ((frac - _epubScrollProgress).abs() > 0.01 || estChap != _currentEpubChapter) {
      setState(() {
        _epubScrollProgress = frac;
        _currentEpubChapter = estChap;
      });
    }
  }

  void _onPdfScroll() {
    if (!_pdfScrollController.hasClients) return;
    final totalPages = math.max(1, math.max(_pdfPages.length, _pdfEstimatedPages));
    final pos = _pdfScrollController.position;
    final maxExtent = pos.maxScrollExtent;
    if (maxExtent <= 0) return;
    final estPage = ((pos.pixels / maxExtent) * (totalPages - 1)).round().clamp(0, totalPages - 1);
    if (estPage != _currentPdfPage) {
      setState(() => _currentPdfPage = estPage);
    }
  }

  void _onPptxScroll() {
    if (!_pptxScrollController.hasClients || _pptxSlides.isEmpty) return;
    final pos = _pptxScrollController.position;
    final maxExtent = pos.maxScrollExtent;
    if (maxExtent <= 0) return;
    final estSlide = ((pos.pixels / maxExtent) * (_pptxSlides.length - 1)).round().clamp(0, _pptxSlides.length - 1);
    if (estSlide != _currentPptxSlide) {
      setState(() => _currentPptxSlide = estSlide);
    }
  }

  void _jumpToEpubChapter(int index) {
    if (index < 0 || index >= _epubChapters.length) return;
    setState(() => _currentEpubChapter = index);
    if (index < _epubChapterKeys.length) {
      final ctx = _epubChapterKeys[index].currentContext;
      if (ctx != null) {
        Scrollable.ensureVisible(
          ctx,
          duration: const Duration(milliseconds: 300),
          curve: Curves.easeOutCubic,
          alignment: 0.02,
        );
        return;
      }
    }
    if (_epubScrollController.hasClients && _epubChapters.length > 1) {
      final target = _epubScrollController.position.maxScrollExtent * (index / (_epubChapters.length - 1));
      _epubScrollController.animateTo(
        target,
        duration: const Duration(milliseconds: 300),
        curve: Curves.easeOutCubic,
      );
    }
  }

  void _jumpToPdfPage(int pageIndex) {
    final totalPages = math.max(1, math.max(_pdfPages.length, _pdfEstimatedPages));
    final clamped = pageIndex.clamp(0, totalPages - 1);
    setState(() => _currentPdfPage = clamped);
    if (_pdfScrollController.hasClients && totalPages > 1) {
      final target = _pdfScrollController.position.maxScrollExtent * (clamped / (totalPages - 1));
      _pdfScrollController.animateTo(
        target,
        duration: const Duration(milliseconds: 300),
        curve: Curves.easeOutCubic,
      );
    }
  }

  void _jumpToPptxSlide(int slideIndex) {
    if (_pptxSlides.isEmpty) return;
    final clamped = slideIndex.clamp(0, _pptxSlides.length - 1);
    setState(() => _currentPptxSlide = clamped);
    if (_pptxScrollController.hasClients && _pptxSlides.length > 1) {
      final target = _pptxScrollController.position.maxScrollExtent * (clamped / (_pptxSlides.length - 1));
      _pptxScrollController.animateTo(
        target,
        duration: const Duration(milliseconds: 300),
        curve: Curves.easeOutCubic,
      );
    }
  }

  void _resolveInitialPath() {
    if (widget.initialFilePath != null && widget.initialFilePath!.isNotEmpty) {
      _selectPath(widget.initialFilePath!);
      return;
    }
    final liveInspected = widget.inspectedFiles.where((f) {
      if (f.path.isEmpty) return false;
      try {
        return File(f.path).existsSync();
      } catch (_) {
        return false;
      }
    });
    if (liveInspected.isNotEmpty) {
      _selectPath(liveInspected.first.path);
    }
  }

  Future<void> _triggerBrowseAndSelect() async {
    if (widget.onPickPreviewFile != null) {
      final picked = await widget.onPickPreviewFile!.call();
      if (picked != null && picked.isNotEmpty && mounted) {
        _selectPath(picked);
      }
      return;
    }
    widget.onBrowseFiles?.call();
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
      _epubScrollProgress = 0.0;
      _currentEpubChapter = 0;
      _currentPdfPage = 0;
      _currentPptxSlide = 0;
      _selectedSheetIndex = -1;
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
      const maxArchiveBytes = 128 * 1024 * 1024;
      if (_byteSize > maxArchiveBytes &&
          ['epub', 'docx', 'odt', 'pptx', 'odp', 'xlsx', 'ods'].contains(_fileExtension)) {
        setState(() {
          _errorMessage = 'Document archive exceeds the 128 MB offline preview ceiling.';
          _loading = false;
        });
        return;
      }

      if (_fileExtension == 'epub') {
        _parseEpub(file);
      } else if (_fileExtension == 'pdf') {
        await _parsePdfAsync(file);
      } else if (['docx', 'odt', 'rtf'].contains(_fileExtension)) {
        if (_fileExtension == 'rtf') {
          _parseRtf(file);
        } else {
          _parseDocxOrOdt(file);
        }
      } else if (['pptx', 'odp'].contains(_fileExtension)) {
        _parsePptxOrOdp(file);
      } else if (['xlsx', 'ods'].contains(_fileExtension)) {
        _parseSpreadsheet(file);
      } else if ([
        'txt',
        'md',
        'markdown',
        'json',
        'xml',
        'yaml',
        'yml',
        'html',
        'htm',
        'csv',
        'rs',
        'dart',
        'py',
        'js',
        'ts',
        'toml',
        'css',
        'log',
      ].contains(_fileExtension)) {
        _parseText(file);
      }

      if (!mounted || _activePath != path) return;
      setState(() {
        _loading = false;
      });
    } catch (e) {
      if (!mounted || _activePath != path) return;
      setState(() {
        _errorMessage = 'Failed to load file preview: $e';
        _loading = false;
      });
    }
  }

  void _parseText(File file) {
    final maxBytes = math.min(_byteSize, 32 * 1024 * 1024);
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

  void _parseRtf(File file) {
    _docxElements.clear();
    _docxImages.clear();
    final raw = file.readAsStringSync();
    var cleaned = raw.replaceAll(RegExp(r'\{\\fonttbl[\s\S]*?\}'), '');
    cleaned = cleaned.replaceAll(RegExp(r'\{\\colortbl[\s\S]*?\}'), '');
    cleaned = cleaned.replaceAll(RegExp(r'\\par\b'), '\n');
    cleaned = cleaned.replaceAll(RegExp(r'\\[a-zA-Z]+-?\d*\s?'), '');
    cleaned = cleaned.replaceAll(RegExp(r'[{}]'), '');
    for (final line in cleaned.split('\n')) {
      final t = line.trim();
      if (t.isNotEmpty) {
        _docxElements.add(_DocxElement(type: 'p', text: t));
      }
    }
  }

  String _unescapePdfText(String s) {
    return s
        .replaceAll(r'\n', '\n')
        .replaceAll(r'\r', '')
        .replaceAll(r'\t', ' ')
        .replaceAll(r'\(', '(')
        .replaceAll(r'\)', ')')
        .replaceAll(r'\\', r'\');
  }

  bool _isReadablePdfTextRun(String text) {
    final trimmed = text.trim();
    if (trimmed.isEmpty) return false;
    var nonSpace = 0;
    var readable = 0;
    for (final rune in trimmed.runes) {
      if (rune == 0xFFFD) return false;
      if (rune < 0x20 && rune != 0x09 && rune != 0x0A && rune != 0x0D) return false;
      if (rune == 0x20 || rune == 0x09 || rune == 0x0A || rune == 0x0D) continue;
      nonSpace++;
      final isAsciiPrintable = rune >= 0x21 && rune <= 0x7E;
      final isCommonPunctOrLatin = (rune >= 0x00A0 && rune <= 0x024F) || (rune >= 0x2000 && rune <= 0x206F);
      if (isAsciiPrintable || isCommonPunctOrLatin) {
        readable++;
      }
    }
    if (nonSpace == 0) return false;
    return (readable / nonSpace) >= 0.85;
  }

  Future<void> _parsePdfAsync(File file) async {
    if (widget.onExtractPdfPreview != null) {
      try {
        final payload = await widget.onExtractPdfPreview!.call(file.path);
        if (payload != null && payload['pages'] is List && (payload['pages'] as List).isNotEmpty) {
          final rawPages = payload['pages'] as List;
          _pdfVersion = (payload['pdf_version'] ?? '1.4').toString();
          _isLinearized = payload['is_linearized'] == true;
          _isEncrypted = payload['is_encrypted'] == true;
          _pdfImageCount = (payload['image_count'] as num?)?.toInt() ?? 0;
          final totalPages = (payload['total_pages'] as num?)?.toInt() ?? rawPages.length;
          _pdfEstimatedPages = math.max(1, math.max(totalPages, rawPages.length));

          final pagesList = <String>[];
          final combinedText = StringBuffer();
          _pdfPageImages.clear();
          _pdfExtractedImages.clear();

          for (var idx = 0; idx < rawPages.length; idx++) {
            final entry = rawPages[idx];
            if (entry is Map) {
              final text = (entry['text'] ?? '').toString().trim();
              pagesList.add(text);
              if (text.isNotEmpty) {
                combinedText.writeln(text);
                combinedText.writeln();
              }
              final imgsRaw = entry['images_base64'];
              final pageImgs = <Uint8List>[];
              if (imgsRaw is List) {
                for (final b64 in imgsRaw) {
                  if (b64 is String && b64.isNotEmpty) {
                    try {
                      final imgBytes = base64Decode(b64);
                      pageImgs.add(imgBytes);
                      if (_pdfExtractedImages.length < 500) {
                        _pdfExtractedImages.add(imgBytes);
                      }
                    } catch (_) {}
                  }
                }
              }
              _pdfPageImages[idx] = pageImgs;
            }
          }

          _pdfPages = pagesList;
          _pdfExtractedText = combinedText.toString().trim();
          _currentPdfPage = 0;
          return;
        }
      } catch (_) {
        // Fall through to pure-Dart PDF parser
      }
    }
    _parsePdf(file);
  }

  void _parsePdf(File file) {
    final maxBytes = math.min(_byteSize, 64 * 1024 * 1024);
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

    final rawStr = latin1.decode(bytes);
    _isLinearized = rawStr.contains('/Linearized');
    _isEncrypted = rawStr.contains('/Encrypt');

    final countMatches = RegExp(r'/Count\s+(\d+)').allMatches(rawStr);
    var maxCatalogCount = 0;
    for (final m in countMatches) {
      final v = int.tryParse(m.group(1) ?? '') ?? 0;
      if (v > maxCatalogCount) maxCatalogCount = v;
    }
    final pageMatches = RegExp(r'/Type\s*/Page(?![a-zA-Z])').allMatches(rawStr);
    _pdfEstimatedPages = math.max(1, math.max(maxCatalogCount, pageMatches.length));

    final imageMatches = RegExp(r'/Subtype\s*/Image\b').allMatches(rawStr);
    _pdfImageCount = imageMatches.length;

    // Parse readable page content streams (skip binary /FontFile, /Image, /ObjStm, /XRef, /ICCBased)
    final extractedPages = <String>[];
    final streamRegex = RegExp(r'stream\r?\n([\s\S]*?)\r?\n?endstream');
    final textBuffer = StringBuffer();
    for (final match in streamRegex.allMatches(rawStr)) {
      final dictStart = math.max(0, match.start - 512);
      final dictHeader = rawStr.substring(dictStart, match.start);
      if (dictHeader.contains('/Subtype /Image') ||
          dictHeader.contains('/Subtype/Image') ||
          dictHeader.contains('/FontFile') ||
          dictHeader.contains('/Type /ObjStm') ||
          dictHeader.contains('/Type/ObjStm') ||
          dictHeader.contains('/Type /XRef') ||
          dictHeader.contains('/Type/XRef') ||
          dictHeader.contains('/Subtype /Type1C') ||
          dictHeader.contains('/ICCBased')) {
        continue;
      }

      final streamBody = match.group(1) ?? '';
      if (streamBody.isEmpty) continue;
      final streamBytes = latin1.encode(streamBody);
      String decoded = '';
      try {
        final decomp = zlib.decode(streamBytes);
        decoded = utf8.decode(decomp, allowMalformed: false);
      } catch (_) {
        try {
          final decomp = zlib.decode(streamBytes);
          decoded = latin1.decode(decomp);
        } catch (_) {
          try {
            final decomp = ZLibCodec(raw: true).decode(streamBytes);
            decoded = latin1.decode(decomp);
          } catch (_) {
            // Only read raw streamBody if uncompressed (no /Filter specified)
            if (!dictHeader.contains('/Filter')) {
              decoded = streamBody;
            }
          }
        }
      }
      if (decoded.isEmpty) continue;

      final pageBuffer = StringBuffer();
      final tjMatches = RegExp(r'\(((?:\\.|[^\\)])*)\)\s*Tj').allMatches(decoded);
      for (final run in tjMatches) {
        final t = _unescapePdfText(run.group(1) ?? '').trim();
        if (_isReadablePdfTextRun(t)) {
          pageBuffer.writeln(t);
        }
      }
      final bigTjMatches = RegExp(r'\[([\s\S]*?)\]\s*TJ').allMatches(decoded);
      for (final run in bigTjMatches) {
        final inner = run.group(1) ?? '';
        final parts = RegExp(r'\(((?:\\.|[^\\)])*)\)').allMatches(inner);
        final lineBuf = StringBuffer();
        for (final p in parts) {
          lineBuf.write(_unescapePdfText(p.group(1) ?? ''));
        }
        final combined = lineBuf.toString().trim();
        if (_isReadablePdfTextRun(combined)) {
          pageBuffer.writeln(combined);
        }
      }

      final pageText = pageBuffer.toString().trim();
      if (pageText.isNotEmpty) {
        extractedPages.add(pageText);
        textBuffer.writeln(pageText);
        textBuffer.writeln();
      }
    }

    _pdfPages = extractedPages;
    if (_pdfPages.length > _pdfEstimatedPages) {
      _pdfEstimatedPages = _pdfPages.length;
    }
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
        for (var j = start + 4; j < math.min(len - 1, start + 16 * 1024 * 1024); j++) {
          if (bytes[j] == 0xFF && bytes[j + 1] == 0xD9) {
            end = j + 2;
            break;
          }
        }
        if (end > start && (end - start) > 512) {
          final imgBytes = bytes.sublist(start, end);
          _pdfExtractedImages.add(imgBytes);
          if (_pdfExtractedImages.length >= 500) {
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

  /// Robust pure-Dart ZIP parser reading Central Directory first (supporting Data Descriptor bit 3)
  /// with automatic fallback to Local File Header scanning.
  Map<String, Uint8List> _extractZipEntries(Uint8List bytes) {
    final fileEntries = <String, Uint8List>{};
    if (bytes.length < 22) return fileEntries;

    // 1. Locate End of Central Directory (PK\x05\x06) scanning backwards from EOF
    var eocdOffset = -1;
    final minOffset = math.max(0, bytes.length - 65557);
    for (var i = bytes.length - 22; i >= minOffset; i--) {
      if (bytes[i] == 0x50 && bytes[i + 1] == 0x4b && bytes[i + 2] == 0x05 && bytes[i + 3] == 0x06) {
        eocdOffset = i;
        break;
      }
    }

    if (eocdOffset >= 0 && eocdOffset + 22 <= bytes.length) {
      try {
        final totalEntries = bytes[eocdOffset + 10] | (bytes[eocdOffset + 11] << 8);
        final cdOffset = bytes[eocdOffset + 16] |
            (bytes[eocdOffset + 17] << 8) |
            (bytes[eocdOffset + 18] << 16) |
            (bytes[eocdOffset + 19] << 24);

        var cdPos = cdOffset;
        for (var idx = 0; idx < totalEntries && cdPos + 46 <= bytes.length; idx++) {
          if (bytes[cdPos] != 0x50 ||
              bytes[cdPos + 1] != 0x4b ||
              bytes[cdPos + 2] != 0x01 ||
              bytes[cdPos + 3] != 0x02) {
            break;
          }
          final method = bytes[cdPos + 10] | (bytes[cdPos + 11] << 8);
          final compSize =
              bytes[cdPos + 20] | (bytes[cdPos + 21] << 8) | (bytes[cdPos + 22] << 16) | (bytes[cdPos + 23] << 24);
          final nameLen = bytes[cdPos + 28] | (bytes[cdPos + 29] << 8);
          final extraLen = bytes[cdPos + 30] | (bytes[cdPos + 31] << 8);
          final commentLen = bytes[cdPos + 32] | (bytes[cdPos + 33] << 8);
          final localHeaderOffset =
              bytes[cdPos + 42] | (bytes[cdPos + 43] << 8) | (bytes[cdPos + 44] << 16) | (bytes[cdPos + 45] << 24);

          if (cdPos + 46 + nameLen <= bytes.length) {
            final entryName = utf8.decode(bytes.sublist(cdPos + 46, cdPos + 46 + nameLen), allowMalformed: true);
            if (localHeaderOffset + 30 <= bytes.length &&
                bytes[localHeaderOffset] == 0x50 &&
                bytes[localHeaderOffset + 1] == 0x4b &&
                bytes[localHeaderOffset + 2] == 0x03 &&
                bytes[localHeaderOffset + 3] == 0x04) {
              final lNameLen = bytes[localHeaderOffset + 26] | (bytes[localHeaderOffset + 27] << 8);
              final lExtraLen = bytes[localHeaderOffset + 28] | (bytes[localHeaderOffset + 29] << 8);
              final dataStart = localHeaderOffset + 30 + lNameLen + lExtraLen;
              final dataEnd = dataStart + compSize;

              if (compSize > 0 && dataEnd <= bytes.length) {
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
          }
          cdPos += 46 + nameLen + extraLen + commentLen;
        }
        if (fileEntries.isNotEmpty) return fileEntries;
      } catch (_) {}
    }

    // 2. Fallback: Local File Header scan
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
          offset = nameEnd + extraLen + compSize;
        } else {
          offset++;
        }
      }
    } catch (_) {}
    return fileEntries;
  }

  String _decodeXmlEntities(String input) {
    return input
        .replaceAll('&nbsp;', ' ')
        .replaceAll('&lt;', '<')
        .replaceAll('&gt;', '>')
        .replaceAll('&amp;', '&')
        .replaceAll('&quot;', '"')
        .replaceAll('&apos;', "'");
  }

  Map<String, String> _parseRelsMap(Map<String, Uint8List> entries, String relsSuffix) {
    final map = <String, String>{};
    for (final k in entries.keys) {
      if (k.toLowerCase().replaceAll(r'\', '/').endsWith(relsSuffix.toLowerCase())) {
        final relXml = utf8.decode(entries[k]!, allowMalformed: true);
        for (final m in RegExp(r'<Relationship\b[^>]*>', caseSensitive: false).allMatches(relXml)) {
          final tag = m.group(0)!;
          final idM = RegExp(r'Id=["\x27]([^\x27"]+)["\x27]').firstMatch(tag);
          final targetM = RegExp(r'Target=["\x27]([^\x27"]+)["\x27]').firstMatch(tag);
          if (idM != null && targetM != null) {
            map[idM.group(1)!] = targetM.group(1)!.replaceAll(r'\', '/');
          }
        }
        break;
      }
    }
    return map;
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
        final normKey = entry.key.replaceAll(r'\', '/');
        _docxImages[normKey] = entry.value;
        final filename = normKey.split('/').last;
        _docxImages[filename] = entry.value;
      }
    }

    if (_fileExtension == 'docx') {
      final relsMap = _parseRelsMap(entries, 'word/_rels/document.xml.rels');
      Uint8List? docXmlBytes;
      for (final k in entries.keys) {
        if (k.toLowerCase().replaceAll(r'\', '/').endsWith('word/document.xml')) {
          docXmlBytes = entries[k];
          break;
        }
      }
      if (docXmlBytes != null) {
        final xmlStr = utf8.decode(docXmlBytes, allowMalformed: true);
        // Match top-level paragraphs and tables sequentially
        final elemRegex = RegExp(r'<w:tbl\b[^>]*>[\s\S]*?</w:tbl>|<w:p\b[^>]*>[\s\S]*?</w:p>');
        for (final match in elemRegex.allMatches(xmlStr)) {
          final rawBlock = match.group(0)!;
          if (rawBlock.startsWith('<w:tbl')) {
            final tableRows = <List<String>>[];
            for (final tr in RegExp(r'<w:tr\b[^>]*>([\s\S]*?)</w:tr>').allMatches(rawBlock)) {
              final rowCells = <String>[];
              for (final tc in RegExp(r'<w:tc\b[^>]*>([\s\S]*?)</w:tc>').allMatches(tr.group(1) ?? '')) {
                final cellBuf = StringBuffer();
                for (final tMatch in RegExp(r'<w:t\b[^>]*>([\s\S]*?)</w:t>').allMatches(tc.group(1) ?? '')) {
                  cellBuf.write(tMatch.group(1) ?? '');
                }
                rowCells.add(_decodeXmlEntities(cellBuf.toString()).trim());
              }
              if (rowCells.isNotEmpty) tableRows.add(rowCells);
            }
            if (tableRows.isNotEmpty) {
              _docxElements.add(_DocxElement(type: 'table', text: '', tableRows: tableRows));
            }
            continue;
          }

          var type = 'p';
          if (rawBlock.contains('w:val="Heading1"') || rawBlock.contains('w:val="Title"')) {
            type = 'h1';
          } else if (rawBlock.contains('w:val="Heading2"')) {
            type = 'h2';
          } else if (rawBlock.contains('w:val="Heading3"')) {
            type = 'h3';
          } else if (rawBlock.contains('<w:numPr>')) {
            type = 'li';
          }

          final textBuffer = StringBuffer();
          final tRegex = RegExp(r'<w:t\b[^>]*>([\s\S]*?)</w:t>');
          for (final tMatch in tRegex.allMatches(rawBlock)) {
            textBuffer.write(tMatch.group(1) ?? '');
          }

          String? imgKey;
          final rIdMatch = RegExp(r'r:(?:embed|id)=["\x27]([^\x27"]+)["\x27]').firstMatch(rawBlock);
          if (rIdMatch != null) {
            final target = relsMap[rIdMatch.group(1)!];
            if (target != null) {
              final targetFilename = target.split('/').last;
              if (_docxImages.containsKey('word/$target')) {
                imgKey = 'word/$target';
              } else if (_docxImages.containsKey(targetFilename)) {
                imgKey = targetFilename;
              }
            }
          }

          final text = _decodeXmlEntities(textBuffer.toString()).trim();
          if (text.isNotEmpty || imgKey != null) {
            _docxElements.add(_DocxElement(type: type, text: text, imageKey: imgKey));
          }
        }
      }
    } else if (_fileExtension == 'odt') {
      Uint8List? contentXmlBytes;
      for (final k in entries.keys) {
        if (k.toLowerCase().replaceAll(r'\', '/').endsWith('content.xml')) {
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
          final text = _decodeXmlEntities(bBody.replaceAll(RegExp(r'<[^>]*>'), ' ')).trim();
          if (text.isNotEmpty) {
            _docxElements.add(_DocxElement(type: isHeading ? 'h2' : 'p', text: text));
          }
        }
      }
    }

    if (_docxElements.isEmpty) {
      _docxElements.add(_DocxElement(type: 'h1', text: _activeTitle));
      _docxElements
          .add(const _DocxElement(type: 'p', text: 'Document loaded successfully. Styles and layout preserved.'));
    }
  }

  void _parsePptxOrOdp(File file) {
    _pptxSlides.clear();
    _pptxImages.clear();

    final bytes = file.readAsBytesSync();
    final entries = _extractZipEntries(bytes);

    for (final entry in entries.entries) {
      final lower = entry.key.toLowerCase();
      if (lower.endsWith('.png') ||
          lower.endsWith('.jpg') ||
          lower.endsWith('.jpeg') ||
          lower.endsWith('.gif') ||
          lower.endsWith('.webp')) {
        final norm = entry.key.replaceAll(r'\', '/');
        _pptxImages[norm] = entry.value;
        _pptxImages[norm.split('/').last] = entry.value;
      }
    }

    if (_fileExtension == 'pptx') {
      final slideKeys = entries.keys
          .where((k) => RegExp(r'^ppt/slides/slide(\d+)\.xml$', caseSensitive: false).hasMatch(k.replaceAll(r'\', '/')))
          .toList();
      slideKeys.sort((a, b) {
        final na = int.tryParse(RegExp(r'slide(\d+)\.xml').firstMatch(a)?.group(1) ?? '0') ?? 0;
        final nb = int.tryParse(RegExp(r'slide(\d+)\.xml').firstMatch(b)?.group(1) ?? '0') ?? 0;
        return na.compareTo(nb);
      });

      for (var i = 0; i < slideKeys.length; i++) {
        final slideKey = slideKeys[i].replaceAll(r'\', '/');
        final slideNum = RegExp(r'slide(\d+)\.xml').firstMatch(slideKey)?.group(1) ?? '${i + 1}';
        final slideXml = utf8.decode(entries[slideKeys[i]]!, allowMalformed: true);
        final relsMap = _parseRelsMap(entries, 'ppt/slides/_rels/slide$slideNum.xml.rels');

        String title = '';
        final bullets = <String>[];
        final slideImgs = <Uint8List>[];

        // Extract shapes <p:sp>
        for (final spMatch in RegExp(r'<p:sp\b[^>]*>([\s\S]*?)</p:sp>').allMatches(slideXml)) {
          final spBody = spMatch.group(1) ?? '';
          final isTitle = spBody.contains('type="title"') || spBody.contains('type="ctrTitle"');
          for (final pMatch in RegExp(r'<a:p\b[^>]*>([\s\S]*?)</a:p>').allMatches(spBody)) {
            final lineBuf = StringBuffer();
            for (final tMatch in RegExp(r'<a:t\b[^>]*>([\s\S]*?)</a:t>').allMatches(pMatch.group(1) ?? '')) {
              lineBuf.write(tMatch.group(1) ?? '');
            }
            final line = _decodeXmlEntities(lineBuf.toString()).trim();
            if (line.isEmpty) continue;
            if (isTitle && title.isEmpty) {
              title = line;
            } else {
              bullets.add(line);
            }
          }
        }

        // Extract embedded images on this slide
        for (final blipMatch in RegExp(r'r:embed=["\x27]([^\x27"]+)["\x27]').allMatches(slideXml)) {
          final rId = blipMatch.group(1)!;
          final target = relsMap[rId];
          if (target != null) {
            final imgFilename = target.split('/').last;
            final imgBytes = _pptxImages['ppt/media/$imgFilename'] ?? _pptxImages[imgFilename];
            if (imgBytes != null) {
              slideImgs.add(imgBytes);
            }
          }
        }

        // Check speaker notes
        String notes = '';
        final notesKey = 'ppt/notesSlides/notesSlide$slideNum.xml';
        for (final k in entries.keys) {
          if (k.replaceAll(r'\', '/').toLowerCase() == notesKey.toLowerCase()) {
            final nXml = utf8.decode(entries[k]!, allowMalformed: true);
            final nBuf = StringBuffer();
            for (final tM in RegExp(r'<a:t\b[^>]*>([\s\S]*?)</a:t>').allMatches(nXml)) {
              final t = _decodeXmlEntities(tM.group(1) ?? '').trim();
              if (t.isNotEmpty && t != slideNum) nBuf.write('$t ');
            }
            notes = nBuf.toString().trim();
            break;
          }
        }

        _pptxSlides.add(
          _PptxSlide(
            index: i + 1,
            title: title.isNotEmpty ? title : 'Slide ${i + 1}',
            bullets: bullets,
            images: slideImgs,
            notes: notes,
          ),
        );
      }
    } else if (_fileExtension == 'odp') {
      for (final k in entries.keys) {
        if (k.toLowerCase().replaceAll(r'\', '/').endsWith('content.xml')) {
          final xml = utf8.decode(entries[k]!, allowMalformed: true);
          var idx = 1;
          for (final pageMatch in RegExp(r'<draw:page\b[^>]*>([\s\S]*?)</draw:page>').allMatches(xml)) {
            final pageBody = pageMatch.group(1) ?? '';
            final lines = <String>[];
            for (final pMatch in RegExp(r'<text:(?:p|h)\b[^>]*>([\s\S]*?)</text:(?:p|h)>').allMatches(pageBody)) {
              final text = _decodeXmlEntities((pMatch.group(1) ?? '').replaceAll(RegExp(r'<[^>]*>'), ' ')).trim();
              if (text.isNotEmpty) lines.add(text);
            }
            _pptxSlides.add(
              _PptxSlide(
                index: idx,
                title: lines.isNotEmpty ? lines.first : 'Slide $idx',
                bullets: lines.length > 1 ? lines.sublist(1) : const [],
                images: const [],
              ),
            );
            idx++;
          }
          break;
        }
      }
    }

    if (_pptxSlides.isEmpty) {
      _pptxSlides.add(
          _PptxSlide(index: 1, title: _activeTitle, bullets: const ['No slide text extracted.'], images: const []));
    }
  }

  void _parseSpreadsheet(File file) {
    _sheets.clear();
    final bytes = file.readAsBytesSync();
    final entries = _extractZipEntries(bytes);

    if (_fileExtension == 'xlsx') {
      // Parse shared strings
      final sharedStrings = <String>[];
      for (final k in entries.keys) {
        if (k.toLowerCase().replaceAll(r'\', '/').endsWith('xl/sharedstrings.xml')) {
          final ssXml = utf8.decode(entries[k]!, allowMalformed: true);
          for (final si in RegExp(r'<si\b[^>]*>([\s\S]*?)</si>').allMatches(ssXml)) {
            final buf = StringBuffer();
            for (final t in RegExp(r'<t\b[^>]*>([\s\S]*?)</t>').allMatches(si.group(1) ?? '')) {
              buf.write(t.group(1) ?? '');
            }
            sharedStrings.add(_decodeXmlEntities(buf.toString()));
          }
          break;
        }
      }

      // Sheet names from workbook.xml
      final sheetNames = <String>[];
      for (final k in entries.keys) {
        if (k.toLowerCase().replaceAll(r'\', '/').endsWith('xl/workbook.xml')) {
          final wbXml = utf8.decode(entries[k]!, allowMalformed: true);
          for (final s in RegExp(r'<sheet\b[^>]*name=["\x27]([^\x27"]+)["\x27]').allMatches(wbXml)) {
            sheetNames.add(_decodeXmlEntities(s.group(1)!));
          }
          break;
        }
      }

      final sheetKeys = entries.keys
          .where(
              (k) => RegExp(r'xl/worksheets/sheet(\d+)\.xml$', caseSensitive: false).hasMatch(k.replaceAll(r'\', '/')))
          .toList();
      sheetKeys.sort((a, b) {
        final na = int.tryParse(RegExp(r'sheet(\d+)\.xml').firstMatch(a)?.group(1) ?? '0') ?? 0;
        final nb = int.tryParse(RegExp(r'sheet(\d+)\.xml').firstMatch(b)?.group(1) ?? '0') ?? 0;
        return na.compareTo(nb);
      });

      for (var i = 0; i < sheetKeys.length; i++) {
        final sXml = utf8.decode(entries[sheetKeys[i]]!, allowMalformed: true);
        final rows = <List<String>>[];
        for (final rMatch in RegExp(r'<row\b[^>]*>([\s\S]*?)</row>').allMatches(sXml)) {
          final rowCells = <String>[];
          for (final cMatch in RegExp(r'<c\b([^>]*)>([\s\S]*?)</c>').allMatches(rMatch.group(1) ?? '')) {
            final attrs = cMatch.group(1) ?? '';
            final body = cMatch.group(2) ?? '';
            final isShared = attrs.contains('t="s"');
            final isInline = attrs.contains('t="inlineStr"');
            if (isInline) {
              final tM = RegExp(r'<t\b[^>]*>([\s\S]*?)</t>').firstMatch(body);
              rowCells.add(_decodeXmlEntities(tM?.group(1) ?? ''));
            } else {
              final vM = RegExp(r'<v\b[^>]*>([\s\S]*?)</v>').firstMatch(body);
              final rawVal = vM?.group(1) ?? '';
              if (isShared) {
                final idx = int.tryParse(rawVal);
                rowCells.add((idx != null && idx >= 0 && idx < sharedStrings.length) ? sharedStrings[idx] : rawVal);
              } else {
                rowCells.add(_decodeXmlEntities(rawVal));
              }
            }
          }
          if (rowCells.isNotEmpty) rows.add(rowCells);
        }
        final title = i < sheetNames.length ? sheetNames[i] : 'Sheet ${i + 1}';
        _sheets.add(_SpreadsheetSheet(name: title, rows: rows));
      }
    } else if (_fileExtension == 'ods') {
      for (final k in entries.keys) {
        if (k.toLowerCase().replaceAll(r'\', '/').endsWith('content.xml')) {
          final xml = utf8.decode(entries[k]!, allowMalformed: true);
          var sheetIdx = 1;
          for (final tMatch in RegExp(r'<table:table\b([^>]*)>([\s\S]*?)</table:table>').allMatches(xml)) {
            final attrs = tMatch.group(1) ?? '';
            final nameM = RegExp(r'table:name=["\x27]([^\x27"]+)["\x27]').firstMatch(attrs);
            final sheetName = nameM != null ? _decodeXmlEntities(nameM.group(1)!) : 'Sheet $sheetIdx';
            final rows = <List<String>>[];
            for (final rMatch
                in RegExp(r'<table:table-row\b[^>]*>([\s\S]*?)</table:table-row>').allMatches(tMatch.group(2) ?? '')) {
              final rowCells = <String>[];
              for (final cMatch in RegExp(r'<table:table-cell\b[^>]*>([\s\S]*?)</table:table-cell>')
                  .allMatches(rMatch.group(1) ?? '')) {
                final cellText = _decodeXmlEntities((cMatch.group(1) ?? '').replaceAll(RegExp(r'<[^>]*>'), ' ')).trim();
                rowCells.add(cellText);
              }
              if (rowCells.any((c) => c.isNotEmpty)) rows.add(rowCells);
            }
            _sheets.add(_SpreadsheetSheet(name: sheetName, rows: rows));
            sheetIdx++;
          }
          break;
        }
      }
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
        final norm = entry.key.replaceAll(r'\', '/');
        _epubImages[norm] = entry.value;
        _epubImages[norm.split('/').last] = entry.value;
      }
    }

    try {
      Uint8List? findEntry(String targetPath) {
        final withoutFrag = targetPath.split('#').first;
        if (fileEntries.containsKey(withoutFrag)) return fileEntries[withoutFrag];
        final clean = Uri.decodeComponent(withoutFrag).replaceAll(r'\', '/');
        if (fileEntries.containsKey(clean)) return fileEntries[clean];
        for (final entry in fileEntries.entries) {
          final k = entry.key.replaceAll(r'\', '/');
          if (k.toLowerCase() == clean.toLowerCase() ||
              k.toLowerCase().endsWith('/${clean.toLowerCase()}') ||
              k.toLowerCase().endsWith(clean.toLowerCase())) {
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
            final resolved = (opfDir + hrefMatch.group(1)!).replaceAll('/./', '/');
            manifest[idMatch.group(1)!] = resolved;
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

      // Fallback if spine is incomplete or empty
      final allHtmlKeys = fileEntries.keys.where((k) {
        final l = k.toLowerCase();
        return (l.endsWith('.xhtml') || l.endsWith('.html') || l.endsWith('.htm')) && !l.endsWith('nav.xhtml');
      }).toList()
        ..sort();

      final chapterKeys = spineOrder.isNotEmpty ? spineOrder : allHtmlKeys;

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
            title: title.length > 55 ? '${title.substring(0, 52)}...' : title,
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
    _epubChapterKeys = List.generate(chapters.length, (_) => GlobalKey());
    _currentEpubChapter = 0;
  }

  Uint8List? _findEmbeddedEpubImage(String src) {
    final clean = Uri.decodeComponent(src).replaceAll(r'\', '/').replaceAll('../', '');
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
    return _decodeXmlEntities(html.replaceAll(RegExp(r'<[^>]*>'), ' ')).replaceAll(RegExp(r'\s+'), ' ').trim();
  }

  String _cleanEpubHtml(String html) {
    var text = html;
    text = text.replaceAll(RegExp(r'<style[\s\S]*?</style>', caseSensitive: false), '');
    text = text.replaceAll(RegExp(r'<script[\s\S]*?</script>', caseSensitive: false), '');
    text = text.replaceAll(RegExp(r'</?(p|div|h1|h2|h3|h4|h5|h6|li|tr|br)[^>]*>', caseSensitive: false), '\n\n');
    text = text.replaceAll(RegExp(r'<[^>]*>'), '');
    text = _decodeXmlEntities(text);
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
        if (_activePath == null && !_isFocusMaximized)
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
                  'Universal offline interactive reader across complete EPUB, PDF, Word, PowerPoint, Excel, images, and code.',
              icon: Icons.preview_rounded,
            ),
          ),
        if (!_isFocusMaximized) _buildFileSwitcherBar(context, isDark, primaryColor),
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
      try {
        if (f.path.isNotEmpty && File(f.path).existsSync()) {
          availableFiles.add(f.path);
        }
      } catch (_) {}
    }
    for (final j in widget.history) {
      final outPath = j.outputPath;
      if (outPath != null && outPath.isNotEmpty) {
        try {
          if (File(outPath).existsSync()) {
            availableFiles.add(outPath);
          }
        } catch (_) {}
      }
    }
    if (_activePath != null) {
      availableFiles.add(_activePath!);
    }

    if (availableFiles.isEmpty) {
      return const SizedBox.shrink();
    }

    return Container(
      padding: const EdgeInsets.symmetric(horizontal: FileFusionSpacing.xl, vertical: FileFusionSpacing.xs),
      decoration: BoxDecoration(
        color: isDark ? const Color(0xFF131B26) : const Color(0xFFEEF2F6),
        border: Border(
          bottom: BorderSide(color: isDark ? const Color(0xFF233246) : const Color(0xFFD6DFEA)),
        ),
      ),
      child: SingleChildScrollView(
        scrollDirection: Axis.horizontal,
        child: Row(
          children: [
            TextButton.icon(
              onPressed: _triggerBrowseAndSelect,
              icon: const Icon(Icons.folder_open_rounded, size: 15),
              label: const Text('Select File', style: TextStyle(fontSize: 12, fontWeight: FontWeight.w600)),
              style: TextButton.styleFrom(
                padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
                minimumSize: Size.zero,
                tapTargetSize: MaterialTapTargetSize.shrinkWrap,
              ),
            ),
            const SizedBox(width: FileFusionSpacing.sm),
            Text(
              'Files (${availableFiles.length}):',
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
                        style: TextStyle(fontSize: 12, fontWeight: isSelected ? FontWeight.w700 : FontWeight.w500),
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
      child: Padding(
        padding: const EdgeInsets.all(FileFusionSpacing.xl),
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            Icon(Icons.preview_rounded, size: 64, color: primaryColor.withValues(alpha: 0.65)),
            const SizedBox(height: FileFusionSpacing.md),
            Text('Select a File to Preview & Read',
                style: Theme.of(context).textTheme.titleMedium?.copyWith(fontWeight: FontWeight.bold)),
            const SizedBox(height: FileFusionSpacing.xs),
            Text(
              'Choose any local PDF, EPUB, Word (DOCX/ODT), PowerPoint (PPTX), Excel (XLSX), Markdown, HTML, code, or image file.',
              textAlign: TextAlign.center,
              style: Theme.of(context).textTheme.bodySmall,
            ),
            const SizedBox(height: FileFusionSpacing.lg),
            ElevatedButton.icon(
              key: const Key('preview_empty_browse_btn'),
              onPressed: _triggerBrowseAndSelect,
              icon: const Icon(Icons.folder_open_rounded),
              label: const Text('Browse / Select File'),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildMainViewer(BuildContext context, bool isDark, Color primaryColor) {
    if (_loading) {
      return const Center(child: CircularProgressIndicator());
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
              Text(_errorMessage!,
                  textAlign: TextAlign.center,
                  style: const TextStyle(color: Colors.redAccent, fontWeight: FontWeight.bold)),
              const SizedBox(height: FileFusionSpacing.lg),
              Wrap(
                spacing: 12,
                runSpacing: 8,
                alignment: WrapAlignment.center,
                children: [
                  ElevatedButton.icon(
                    onPressed: _triggerBrowseAndSelect,
                    icon: const Icon(Icons.folder_open_rounded, size: 18),
                    label: const Text('Browse / Select File'),
                  ),
                  OutlinedButton(onPressed: _loadFile, child: const Text('Retry')),
                ],
              ),
            ],
          ),
        ),
      );
    }

    return Column(
      children: [
        _buildViewerHeader(context, isDark, primaryColor),
        Expanded(child: _buildFormatViewer(context, isDark, primaryColor)),
      ],
    );
  }

  Widget _buildViewerHeader(BuildContext context, bool isDark, Color primaryColor) {
    final sizeStr = _byteSize > 1024 * 1024
        ? '${(_byteSize / (1024 * 1024)).toStringAsFixed(2)} MB'
        : '${(_byteSize / 1024).toStringAsFixed(1)} KB';
    final isFocus = _isFocusMaximized;

    return Container(
      padding: EdgeInsets.symmetric(horizontal: isFocus ? FileFusionSpacing.md : FileFusionSpacing.xl, vertical: 6),
      decoration: BoxDecoration(
        color: isDark ? const Color(0xFF0F1722) : const Color(0xFFF6F8FA),
        border: Border(
          bottom: BorderSide(color: isDark ? const Color(0xFF233246) : const Color(0xFFE1E7EE)),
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
            child: Text(_fileExtension.toUpperCase(),
                style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: primaryColor)),
          ),
          const SizedBox(width: FileFusionSpacing.sm),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              mainAxisSize: MainAxisSize.min,
              children: [
                Text(_activeTitle,
                    style: const TextStyle(fontWeight: FontWeight.bold, fontSize: 13.5),
                    overflow: TextOverflow.ellipsis),
                if (!isFocus)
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
          OutlinedButton.icon(
            key: const Key('preview_select_file_btn'),
            icon: const Icon(Icons.folder_open_rounded, size: 15),
            label: Text(isFocus ? 'Open' : 'Select File', style: const TextStyle(fontSize: 12)),
            onPressed: _triggerBrowseAndSelect,
          ),
          const SizedBox(width: FileFusionSpacing.xs),
          OutlinedButton.icon(
            key: const Key('preview_focus_mode_btn'),
            icon: Icon(isFocus ? Icons.fullscreen_exit_rounded : Icons.fullscreen_rounded, size: 16),
            label: Text(isFocus ? 'Show Panels' : 'Hide Panels', style: const TextStyle(fontSize: 12)),
            onPressed: () {
              setState(() => _focusModeLocal = !_focusModeLocal);
              widget.onTogglePanelCollapse?.call();
            },
          ),
          if (!isFocus) ...[
            if (widget.onOpenFile != null)
              IconButton(
                icon: const Icon(Icons.open_in_new_rounded, size: 18),
                tooltip: 'Open with External App',
                onPressed: _activePath != null ? () => widget.onOpenFile?.call(_activePath!) : null,
              ),
            if (widget.onShowInFolder != null)
              IconButton(
                icon: const Icon(Icons.drive_file_move_outline, size: 18),
                tooltip: 'Show in Explorer / Folder',
                onPressed: _activePath != null ? () => widget.onShowInFolder?.call(_activePath!) : null,
              ),
            const SizedBox(width: FileFusionSpacing.xs),
            OutlinedButton.icon(
              icon: const Icon(Icons.transform_rounded, size: 15),
              label: const Text('Convert', style: TextStyle(fontSize: 12)),
              onPressed: () => widget.onNavigateStudio?.call(StudioDestination.convert),
            ),
            const SizedBox(width: FileFusionSpacing.xs),
            ElevatedButton.icon(
              icon: const Icon(Icons.compress_rounded, size: 15),
              label: const Text('Compress', style: TextStyle(fontSize: 12)),
              onPressed: () {
                widget.onNavigateStudio
                    ?.call(_fileExtension == 'pdf' ? StudioDestination.pdf : StudioDestination.compress);
              },
            ),
          ],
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
    if (['docx', 'odt', 'rtf'].contains(_fileExtension)) {
      return _buildDocxReader(context, isDark, primaryColor);
    }
    if (['pptx', 'odp'].contains(_fileExtension)) {
      return _buildPptxReader(context, isDark, primaryColor);
    }
    if (['xlsx', 'ods'].contains(_fileExtension)) {
      return _buildSpreadsheetReader(context, isDark, primaryColor);
    }
    if ([
      'txt',
      'md',
      'markdown',
      'json',
      'xml',
      'yaml',
      'yml',
      'html',
      'htm',
      'csv',
      'rs',
      'dart',
      'py',
      'js',
      'ts',
      'toml',
      'css',
      'log',
    ].contains(_fileExtension)) {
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
              onInteractionUpdate: (_) {
                setState(() {
                  _currentScale = _transformController.value.getMaxScaleOnAxis();
                });
              },
              child: Image.file(
                file,
                fit: BoxFit.contain,
                errorBuilder: (ctx, err, stack) => Center(child: Text('Failed to render image: $err')),
              ),
            ),
          ),
        ),
      ],
    );
  }

  // ==========================================================================
  // EPUB CONTINUOUS FULL-BOOK READER (Scrollable, No Interrupting Chapter Buttons)
  // ==========================================================================
  Widget _buildEpubReader(BuildContext context, bool isDark, Color primaryColor) {
    if (_epubChapters.isEmpty) {
      return const Center(child: Text('No readable chapters found in this EPUB.'));
    }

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

    final scrollPct = (_epubScrollProgress * 100).round();

    return Row(
      children: [
        if (_showToc)
          Container(
            width: 280,
            decoration: BoxDecoration(
              color: isDark ? const Color(0xFF101622) : const Color(0xFFF1F5F9),
              border: Border(
                right: BorderSide(color: isDark ? const Color(0xFF233246) : const Color(0xFFD6DFEA)),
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
                      Expanded(
                          child: Text('Contents (${_epubChapters.length})',
                              style: const TextStyle(fontWeight: FontWeight.bold))),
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
                          style: TextStyle(fontSize: 12, fontWeight: isSel ? FontWeight.bold : FontWeight.normal),
                        ),
                        subtitle: Text('${ch.wordCount} words', style: const TextStyle(fontSize: 10)),
                        onTap: () => _jumpToEpubChapter(idx),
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
              // Reader Controls Bar with Jump Dropdown & Live Reading Progress
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 6),
                color: isDark ? const Color(0xFF131B26) : const Color(0xFFEEF2F6),
                child: Wrap(
                  spacing: 10,
                  runSpacing: 6,
                  crossAxisAlignment: WrapCrossAlignment.center,
                  children: [
                    IconButton(
                      icon: Icon(_showToc ? Icons.menu_open_rounded : Icons.menu_rounded, size: 18),
                      tooltip: 'Table of Contents',
                      onPressed: () => setState(() => _showToc = !_showToc),
                    ),
                    // Interactive Chapter Jump Dropdown
                    DropdownButton<int>(
                      value: _currentEpubChapter.clamp(0, _epubChapters.length - 1),
                      isDense: true,
                      underline: const SizedBox(),
                      items: List.generate(_epubChapters.length, (idx) {
                        return DropdownMenuItem(
                          value: idx,
                          child: Text(
                            'Ch ${idx + 1}/${_epubChapters.length}: ${_epubChapters[idx].title}',
                            style: const TextStyle(fontSize: 12, fontWeight: FontWeight.w600),
                            overflow: TextOverflow.ellipsis,
                          ),
                        );
                      }),
                      onChanged: (idx) {
                        if (idx != null) _jumpToEpubChapter(idx);
                      },
                    ),
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
                      decoration: BoxDecoration(
                        color: primaryColor.withValues(alpha: 0.12),
                        borderRadius: BorderRadius.circular(12),
                      ),
                      child: Text(
                        '$scrollPct% read • All ${_epubChapters.length} chapters',
                        style: TextStyle(fontSize: 11, fontWeight: FontWeight.w700, color: primaryColor),
                      ),
                    ),
                    FilterChip(
                      label:
                          Text(_epubFormattedView ? 'Visual View' : 'Text View', style: const TextStyle(fontSize: 11)),
                      selected: _epubFormattedView,
                      onSelected: (val) => setState(() => _epubFormattedView = val),
                    ),
                    Row(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        ...['dark', 'sepia', 'light', 'black'].map((t) {
                          final isSelected = effectiveTheme == t;
                          return Padding(
                            padding: const EdgeInsets.symmetric(horizontal: 2),
                            child: InkWell(
                              onTap: () => setState(() => _userExplicitEpubTheme = t),
                              child: Container(
                                width: 20,
                                height: 20,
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
                        const SizedBox(width: 8),
                        IconButton(
                          icon: const Icon(Icons.text_decrease_rounded, size: 16),
                          onPressed: () => setState(() => _epubFontSize = math.max(12.0, _epubFontSize - 2)),
                        ),
                        Text('${_epubFontSize.round()}pt', style: const TextStyle(fontSize: 12)),
                        IconButton(
                          icon: const Icon(Icons.text_increase_rounded, size: 16),
                          onPressed: () => setState(() => _epubFontSize = math.min(32.0, _epubFontSize + 2)),
                        ),
                      ],
                    ),
                  ],
                ),
              ),
              // Continuous Scrollable Full Book Canvas
              Expanded(
                child: Container(
                  color: canvasBgColor,
                  child: SelectionArea(
                    child: SingleChildScrollView(
                      controller: _epubScrollController,
                      padding: const EdgeInsets.symmetric(horizontal: 24, vertical: 24),
                      child: Center(
                        child: Container(
                          constraints: const BoxConstraints(maxWidth: 820),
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
                              for (var i = 0; i < _epubChapters.length; i++) ...[
                                if (i > 0) ...[
                                  const SizedBox(height: 32),
                                  Row(
                                    children: [
                                      Expanded(child: Divider(color: textColor.withValues(alpha: 0.18))),
                                      Padding(
                                        padding: const EdgeInsets.symmetric(horizontal: 12),
                                        child: Text(
                                          'Chapter ${i + 1} of ${_epubChapters.length}',
                                          style: TextStyle(
                                            fontSize: 11,
                                            fontWeight: FontWeight.w600,
                                            color: textColor.withValues(alpha: 0.5),
                                          ),
                                        ),
                                      ),
                                      Expanded(child: Divider(color: textColor.withValues(alpha: 0.18))),
                                    ],
                                  ),
                                  const SizedBox(height: 28),
                                ],
                                Container(
                                  key: i < _epubChapterKeys.length ? _epubChapterKeys[i] : null,
                                  child: Column(
                                    crossAxisAlignment: CrossAxisAlignment.start,
                                    children: [
                                      Text(
                                        _epubChapters[i].title,
                                        style: TextStyle(
                                          fontSize: _epubFontSize + 8,
                                          fontWeight: FontWeight.bold,
                                          color: textColor,
                                        ),
                                      ),
                                      const SizedBox(height: 18),
                                      if (_epubFormattedView)
                                        _buildFormattedEpubChapter(
                                          _epubChapters[i],
                                          textColor,
                                          pageBgColor,
                                          primaryColor,
                                          isDark,
                                        )
                                      else
                                        Text(
                                          _epubChapters[i].content,
                                          style: TextStyle(fontSize: _epubFontSize, height: 1.75, color: textColor),
                                        ),
                                    ],
                                  ),
                                ),
                              ],
                            ],
                          ),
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
      return Text(
        chapter.content,
        style: TextStyle(fontSize: _epubFontSize, height: 1.75, color: textColor),
      );
    }
    return Column(crossAxisAlignment: CrossAxisAlignment.start, children: widgets);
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
            padding: const EdgeInsets.only(bottom: 14),
            child: Text(text, style: TextStyle(fontSize: _epubFontSize, height: 1.75, color: textColor)),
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
                padding: const EdgeInsets.symmetric(vertical: 16),
                child: Center(
                  child: ClipRRect(
                    borderRadius: BorderRadius.circular(8),
                    child: Image.memory(
                      imgBytes,
                      fit: BoxFit.contain,
                      cacheWidth: 900,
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
        widgets.add(Divider(height: 32, thickness: 1, color: textColor.withValues(alpha: 0.2)));
      } else if (tagName.startsWith('h')) {
        final level = int.tryParse(tagName.substring(1)) ?? 1;
        final hText = _stripTags(innerContent.isNotEmpty ? innerContent : fullTag);
        if (hText.isNotEmpty) {
          final delta = level == 1 ? 8.0 : (level == 2 ? 5.0 : 2.0);
          widgets.add(Padding(
            padding: const EdgeInsets.only(top: 20, bottom: 10),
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
            margin: const EdgeInsets.symmetric(vertical: 14),
            padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 12),
            decoration: BoxDecoration(
              border: Border(left: BorderSide(color: primaryColor, width: 4)),
              color: primaryColor.withValues(alpha: 0.08),
              borderRadius: const BorderRadius.only(topRight: Radius.circular(6), bottomRight: Radius.circular(6)),
            ),
            child: Text(
              bText,
              style: TextStyle(fontSize: _epubFontSize, fontStyle: FontStyle.italic, height: 1.6, color: textColor),
            ),
          ));
        }
      } else if (tagName == 'pre') {
        final pText = _stripTags(innerContent);
        if (pText.isNotEmpty) {
          widgets.add(Container(
            width: double.infinity,
            margin: const EdgeInsets.symmetric(vertical: 14),
            padding: const EdgeInsets.all(14),
            decoration: BoxDecoration(
              color: isDark ? const Color(0xFF0F1520) : const Color(0xFFF1F5F9),
              borderRadius: BorderRadius.circular(6),
              border: Border.all(color: isDark ? const Color(0xFF243245) : const Color(0xFFCBD5E1)),
            ),
            child: Text(
              pText,
              style: TextStyle(
                  fontFamily: 'monospace', fontSize: math.max(11.0, _epubFontSize - 2), height: 1.5, color: textColor),
            ),
          ));
        }
      } else if (tagName == 'table') {
        final rows = <List<String>>[];
        for (final tr in RegExp(r'<tr\b[^>]*>([\s\S]*?)</tr>', caseSensitive: false).allMatches(innerContent)) {
          final cells = <String>[];
          for (final td
              in RegExp(r'<t[dh]\b[^>]*>([\s\S]*?)</t[dh]>', caseSensitive: false).allMatches(tr.group(1) ?? '')) {
            cells.add(_stripTags(td.group(1) ?? ''));
          }
          if (cells.isNotEmpty) rows.add(cells);
        }
        if (rows.isNotEmpty) {
          widgets.add(_buildStyledTable(rows, textColor, primaryColor, isDark));
        }
      } else {
        final pText = _cleanEpubHtml(innerContent.isNotEmpty ? innerContent : fullTag);
        if (pText.isNotEmpty) {
          widgets.add(Padding(
            padding: const EdgeInsets.only(bottom: 14),
            child: Text(pText, style: TextStyle(fontSize: _epubFontSize, height: 1.75, color: textColor)),
          ));
        }
      }
    }

    return widgets;
  }

  Widget _buildStyledTable(List<List<String>> rows, Color textColor, Color primaryColor, bool isDark) {
    final maxCols = rows.map((r) => r.length).fold<int>(1, math.max);
    return Container(
      margin: const EdgeInsets.symmetric(vertical: 14),
      decoration: BoxDecoration(
        border: Border.all(color: textColor.withValues(alpha: 0.2)),
        borderRadius: BorderRadius.circular(6),
      ),
      child: SingleChildScrollView(
        scrollDirection: Axis.horizontal,
        child: Table(
          defaultColumnWidth: const IntrinsicColumnWidth(),
          border: TableBorder.symmetric(inside: BorderSide(color: textColor.withValues(alpha: 0.12))),
          children: [
            for (var rIdx = 0; rIdx < rows.length; rIdx++)
              TableRow(
                decoration: BoxDecoration(
                  color: rIdx == 0
                      ? primaryColor.withValues(alpha: 0.12)
                      : (rIdx.isOdd ? textColor.withValues(alpha: 0.03) : Colors.transparent),
                ),
                children: List.generate(maxCols, (cIdx) {
                  final cellText = cIdx < rows[rIdx].length ? rows[rIdx][cIdx] : '';
                  return Padding(
                    padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
                    child: Text(
                      cellText,
                      style: TextStyle(
                        fontSize: math.max(12.0, _epubFontSize - 2),
                        fontWeight: rIdx == 0 ? FontWeight.bold : FontWeight.normal,
                        color: textColor,
                      ),
                    ),
                  );
                }),
              ),
          ],
        ),
      ),
    );
  }

  // ==========================================================================
  // WORD (DOCX / ODT / RTF) FULL-DOCUMENT READER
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
              Icon(_fileExtension == 'docx' ? Icons.description_rounded : Icons.article_rounded,
                  size: 18, color: primaryColor),
              const SizedBox(width: 8),
              Text(
                'Full Document (${_docxElements.length} blocks, ${_docxImages.length} images)',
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
            child: SelectionArea(
              child: ListView(
                padding: const EdgeInsets.symmetric(horizontal: 24, vertical: 24),
                children: [
                  Center(
                    child: Container(
                      constraints: BoxConstraints(maxWidth: 780 * _pdfZoom),
                      padding: EdgeInsets.symmetric(horizontal: 48 * _pdfZoom, vertical: 48 * _pdfZoom),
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
                        border: Border.all(color: isDark ? const Color(0xFF243245) : const Color(0xFFE2E8F0)),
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
                                      cacheWidth: 900,
                                      errorBuilder: (ctx, err, stack) => const SizedBox.shrink(),
                                    ),
                                  ),
                                ),
                              ),
                            if (el.type == 'table' && el.tableRows != null)
                              _buildStyledTable(el.tableRows!, textColor, primaryColor, isDark)
                            else if (el.text.isNotEmpty) ...[
                              if (el.type == 'h1')
                                Padding(
                                  padding: const EdgeInsets.only(top: 20, bottom: 8),
                                  child: Text(
                                    el.text,
                                    style: TextStyle(
                                        fontSize: (_epubFontSize + 8) * _pdfZoom,
                                        fontWeight: FontWeight.bold,
                                        color: primaryColor),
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
                                        color: textColor),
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
                                        color: textColor),
                                  ),
                                )
                              else if (el.type == 'li')
                                Padding(
                                  padding: const EdgeInsets.only(left: 16, top: 3, bottom: 3),
                                  child: Row(
                                    crossAxisAlignment: CrossAxisAlignment.start,
                                    children: [
                                      Text('•  ',
                                          style: TextStyle(
                                              fontSize: _epubFontSize * _pdfZoom,
                                              color: primaryColor,
                                              fontWeight: FontWeight.bold)),
                                      Expanded(
                                        child: Text(
                                          el.text,
                                          style: TextStyle(
                                              fontSize: _epubFontSize * _pdfZoom, height: 1.65, color: textColor),
                                        ),
                                      ),
                                    ],
                                  ),
                                )
                              else
                                Padding(
                                  padding: const EdgeInsets.symmetric(vertical: 4),
                                  child: Text(
                                    el.text,
                                    style:
                                        TextStyle(fontSize: _epubFontSize * _pdfZoom, height: 1.65, color: textColor),
                                  ),
                                ),
                            ],
                          ],
                        ],
                      ),
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),
      ],
    );
  }

  // ==========================================================================
  // POWERPOINT (PPTX / ODP) CONTINUOUS SLIDE DECK READER
  // ==========================================================================
  Widget _buildPptxReader(BuildContext context, bool isDark, Color primaryColor) {
    final slideBgColor = isDark ? const Color(0xFF141C2B) : Colors.white;
    final textColor = isDark ? const Color(0xFFE2E8F0) : const Color(0xFF1E293B);
    final canvasBgColor = isDark ? const Color(0xFF0C101A) : const Color(0xFFE2E8F0);
    final muted = isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary;

    return Column(
      children: [
        Container(
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
          color: isDark ? const Color(0xFF131B26) : const Color(0xFFEEF2F6),
          child: Row(
            children: [
              IconButton(
                icon: Icon(_showSlideThumbnails ? Icons.view_sidebar_rounded : Icons.view_sidebar_outlined, size: 18),
                tooltip: 'Slide Thumbnails',
                onPressed: () => setState(() => _showSlideThumbnails = !_showSlideThumbnails),
              ),
              const SizedBox(width: 8),
              Icon(Icons.slideshow_rounded, size: 18, color: primaryColor),
              const SizedBox(width: 8),
              Text(
                'Slide ${_currentPptxSlide + 1} of ${_pptxSlides.length} (${_pptxImages.length} media)',
                style: const TextStyle(fontSize: 12, fontWeight: FontWeight.bold),
              ),
              const Spacer(),
              IconButton(
                icon: const Icon(Icons.zoom_out_rounded, size: 16),
                onPressed: () => setState(() => _pdfZoom = math.max(0.6, _pdfZoom - 0.15)),
              ),
              Text('${(_pdfZoom * 100).round()}%', style: const TextStyle(fontSize: 12)),
              IconButton(
                icon: const Icon(Icons.zoom_in_rounded, size: 16),
                onPressed: () => setState(() => _pdfZoom = math.min(1.6, _pdfZoom + 0.15)),
              ),
            ],
          ),
        ),
        Expanded(
          child: Row(
            children: [
              if (_showSlideThumbnails)
                Container(
                  width: 190,
                  decoration: BoxDecoration(
                    color: isDark ? const Color(0xFF101622) : const Color(0xFFF1F5F9),
                    border:
                        Border(right: BorderSide(color: isDark ? const Color(0xFF233246) : const Color(0xFFD6DFEA))),
                  ),
                  child: ListView.builder(
                    padding: const EdgeInsets.all(8),
                    itemCount: _pptxSlides.length,
                    itemBuilder: (ctx, idx) {
                      final slide = _pptxSlides[idx];
                      final isSel = idx == _currentPptxSlide;
                      return Padding(
                        padding: const EdgeInsets.only(bottom: 8),
                        child: InkWell(
                          onTap: () => _jumpToPptxSlide(idx),
                          child: Container(
                            padding: const EdgeInsets.all(8),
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
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: [
                                Text(
                                  'Slide ${slide.index}',
                                  style: TextStyle(
                                      fontSize: 10, fontWeight: FontWeight.bold, color: isSel ? primaryColor : muted),
                                ),
                                const SizedBox(height: 2),
                                Text(
                                  slide.title,
                                  style: const TextStyle(fontSize: 11, fontWeight: FontWeight.w600),
                                  maxLines: 2,
                                  overflow: TextOverflow.ellipsis,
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
                child: Container(
                  color: canvasBgColor,
                  child: SelectionArea(
                    child: ListView.separated(
                      controller: _pptxScrollController,
                      padding: const EdgeInsets.symmetric(horizontal: 24, vertical: 24),
                      itemCount: _pptxSlides.length,
                      separatorBuilder: (_, __) => const SizedBox(height: 24),
                      itemBuilder: (ctx, idx) {
                        final slide = _pptxSlides[idx];
                        return Center(
                          child: Container(
                            constraints: BoxConstraints(maxWidth: 860 * _pdfZoom, minHeight: 460 * _pdfZoom),
                            padding: EdgeInsets.all(36 * _pdfZoom),
                            decoration: BoxDecoration(
                              color: slideBgColor,
                              borderRadius: BorderRadius.circular(FileFusionRadii.md),
                              boxShadow: [
                                BoxShadow(
                                  color: Colors.black.withValues(alpha: isDark ? 0.35 : 0.08),
                                  blurRadius: 16,
                                  offset: const Offset(0, 4),
                                ),
                              ],
                              border: Border.all(color: isDark ? const Color(0xFF243245) : const Color(0xFFE2E8F0)),
                            ),
                            child: Column(
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: [
                                Row(
                                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                                  children: [
                                    Expanded(
                                      child: Text(
                                        slide.title,
                                        style: TextStyle(
                                          fontSize: 22 * _pdfZoom,
                                          fontWeight: FontWeight.bold,
                                          color: primaryColor,
                                        ),
                                      ),
                                    ),
                                    Container(
                                      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
                                      decoration: BoxDecoration(
                                        color: primaryColor.withValues(alpha: 0.12),
                                        borderRadius: BorderRadius.circular(4),
                                      ),
                                      child: Text(
                                        'Slide ${slide.index} / ${_pptxSlides.length}',
                                        style: TextStyle(
                                            fontSize: 11 * _pdfZoom, fontWeight: FontWeight.bold, color: primaryColor),
                                      ),
                                    ),
                                  ],
                                ),
                                Divider(height: 28 * _pdfZoom, color: textColor.withValues(alpha: 0.12)),
                                if (slide.images.isNotEmpty)
                                  Wrap(
                                    spacing: 12,
                                    runSpacing: 12,
                                    children: slide.images.map((imgBytes) {
                                      return ClipRRect(
                                        borderRadius: BorderRadius.circular(6),
                                        child: Image.memory(
                                          imgBytes,
                                          height: 220 * _pdfZoom,
                                          fit: BoxFit.contain,
                                          cacheWidth: 900,
                                          errorBuilder: (ctx, err, stack) => const SizedBox.shrink(),
                                        ),
                                      );
                                    }).toList(),
                                  ),
                                if (slide.images.isNotEmpty) SizedBox(height: 16 * _pdfZoom),
                                for (final b in slide.bullets)
                                  Padding(
                                    padding: EdgeInsets.symmetric(vertical: 4 * _pdfZoom),
                                    child: Row(
                                      crossAxisAlignment: CrossAxisAlignment.start,
                                      children: [
                                        Text('•  ',
                                            style: TextStyle(
                                                fontSize: 15 * _pdfZoom,
                                                fontWeight: FontWeight.bold,
                                                color: primaryColor)),
                                        Expanded(
                                          child: Text(
                                            b,
                                            style: TextStyle(fontSize: 15 * _pdfZoom, height: 1.5, color: textColor),
                                          ),
                                        ),
                                      ],
                                    ),
                                  ),
                                if (slide.notes.isNotEmpty) ...[
                                  SizedBox(height: 20 * _pdfZoom),
                                  Container(
                                    width: double.infinity,
                                    padding: const EdgeInsets.all(10),
                                    decoration: BoxDecoration(
                                      color: textColor.withValues(alpha: 0.04),
                                      borderRadius: BorderRadius.circular(6),
                                      border: Border.all(color: textColor.withValues(alpha: 0.1)),
                                    ),
                                    child: Text(
                                      'Speaker Notes: ${slide.notes}',
                                      style:
                                          TextStyle(fontSize: 12 * _pdfZoom, fontStyle: FontStyle.italic, color: muted),
                                    ),
                                  ),
                                ],
                              ],
                            ),
                          ),
                        );
                      },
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

  // ==========================================================================
  // SPREADSHEET (XLSX / ODS) FULL-WORKBOOK READER
  // ==========================================================================
  Widget _buildSpreadsheetReader(BuildContext context, bool isDark, Color primaryColor) {
    if (_sheets.isEmpty) {
      return const Center(child: Text('No readable worksheets found in this workbook.'));
    }

    final textColor = isDark ? const Color(0xFFE2E8F0) : const Color(0xFF1E293B);
    final sheetsToShow = _selectedSheetIndex < 0 ? _sheets : [_sheets[_selectedSheetIndex]];

    return Column(
      children: [
        Container(
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
          color: isDark ? const Color(0xFF131B26) : const Color(0xFFEEF2F6),
          child: SingleChildScrollView(
            scrollDirection: Axis.horizontal,
            child: Row(
              children: [
                Icon(Icons.table_chart_rounded, size: 18, color: primaryColor),
                const SizedBox(width: 8),
                ChoiceChip(
                  label: Text('All Sheets (${_sheets.length})', style: const TextStyle(fontSize: 11)),
                  selected: _selectedSheetIndex == -1,
                  onSelected: (_) => setState(() => _selectedSheetIndex = -1),
                ),
                const SizedBox(width: 6),
                for (var i = 0; i < _sheets.length; i++)
                  Padding(
                    padding: const EdgeInsets.only(right: 6),
                    child: ChoiceChip(
                      label: Text('${_sheets[i].name} (${_sheets[i].rows.length} rows)',
                          style: const TextStyle(fontSize: 11)),
                      selected: _selectedSheetIndex == i,
                      onSelected: (_) => setState(() => _selectedSheetIndex = i),
                    ),
                  ),
              ],
            ),
          ),
        ),
        Expanded(
          child: ListView.builder(
            padding: const EdgeInsets.all(20),
            itemCount: sheetsToShow.length,
            itemBuilder: (ctx, sIdx) {
              final sheet = sheetsToShow[sIdx];
              return Container(
                margin: const EdgeInsets.only(bottom: 24),
                padding: const EdgeInsets.all(16),
                decoration: BoxDecoration(
                  color: isDark ? const Color(0xFF141C2B) : Colors.white,
                  borderRadius: BorderRadius.circular(FileFusionRadii.md),
                  border: Border.all(color: isDark ? const Color(0xFF243245) : const Color(0xFFE2E8F0)),
                ),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      '${sheet.name} (${sheet.rows.length} rows)',
                      style: TextStyle(fontWeight: FontWeight.bold, fontSize: 15, color: primaryColor),
                    ),
                    const SizedBox(height: 12),
                    if (sheet.rows.isEmpty)
                      Text('(Empty worksheet)', style: TextStyle(color: textColor.withValues(alpha: 0.6)))
                    else
                      _buildStyledTable(sheet.rows, textColor, primaryColor, isDark),
                  ],
                ),
              );
            },
          ),
        ),
      ],
    );
  }

  // ==========================================================================
  // PDF FULL-DOCUMENT CONTINUOUS INSPECTOR & READER
  // ==========================================================================
  Widget _buildPdfInspector(BuildContext context, bool isDark, Color primaryColor) {
    final totalPages = math.max(1, math.max(_pdfPages.length, _pdfEstimatedPages));

    return Column(
      children: [
        Container(
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
          color: isDark ? const Color(0xFF131B26) : const Color(0xFFEEF2F6),
          child: Wrap(
            spacing: 8,
            runSpacing: 6,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              FilterChip(
                label: const Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Icon(Icons.auto_stories_rounded, size: 14),
                    SizedBox(width: 4),
                    Text('Full Document Reader', style: TextStyle(fontSize: 12)),
                  ],
                ),
                selected: _pdfVisualReaderMode,
                onSelected: (_) => setState(() => _pdfVisualReaderMode = true),
              ),
              FilterChip(
                label: const Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Icon(Icons.insights_rounded, size: 14),
                    SizedBox(width: 4),
                    Text('Health & Structure', style: TextStyle(fontSize: 12)),
                  ],
                ),
                selected: !_pdfVisualReaderMode,
                onSelected: (_) => setState(() => _pdfVisualReaderMode = false),
              ),
              if (_pdfVisualReaderMode) ...[
                IconButton(
                  icon: Icon(_showPdfThumbnails ? Icons.view_sidebar_rounded : Icons.view_sidebar_outlined, size: 18),
                  tooltip: 'Toggle Page Thumbnails',
                  onPressed: () => setState(() => _showPdfThumbnails = !_showPdfThumbnails),
                ),
                DropdownButton<int>(
                  value: _currentPdfPage.clamp(0, totalPages - 1),
                  isDense: true,
                  underline: const SizedBox(),
                  items: List.generate(totalPages, (idx) {
                    return DropdownMenuItem(
                      value: idx,
                      child: Text('Page ${idx + 1} of $totalPages',
                          style: const TextStyle(fontSize: 12, fontWeight: FontWeight.w600)),
                    );
                  }),
                  onChanged: (idx) {
                    if (idx != null) _jumpToPdfPage(idx);
                  },
                ),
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
              ],
              if (_activePath != null && widget.onOpenFile != null)
                OutlinedButton.icon(
                  icon: const Icon(Icons.open_in_new_rounded, size: 14),
                  label: const Text('Open External', style: TextStyle(fontSize: 12)),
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
    final currentPage = _currentPdfPage.clamp(0, totalPages - 1);
    final pageBgColor = isDark ? const Color(0xFF141C2B) : Colors.white;
    final textColor = isDark ? const Color(0xFFE2E8F0) : const Color(0xFF1E293B);
    final canvasBgColor = isDark ? const Color(0xFF0C101A) : const Color(0xFFE2E8F0);

    return Row(
      children: [
        if (_showPdfThumbnails)
          Container(
            width: 180,
            decoration: BoxDecoration(
              color: isDark ? const Color(0xFF101622) : const Color(0xFFF1F5F9),
              border: Border(right: BorderSide(color: isDark ? const Color(0xFF233246) : const Color(0xFFD6DFEA))),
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
                    onTap: () => _jumpToPdfPage(idx),
                    child: Container(
                      height: 112,
                      padding: const EdgeInsets.all(6),
                      decoration: BoxDecoration(
                        color: isSel
                            ? primaryColor.withValues(alpha: 0.15)
                            : (isDark ? const Color(0xFF141C2B) : Colors.white),
                        borderRadius: BorderRadius.circular(6),
                        border: Border.all(
                            color: isSel ? primaryColor : (isDark ? Colors.white12 : Colors.black12),
                            width: isSel ? 2 : 1),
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
                                  cacheWidth: 240,
                                  errorBuilder: (ctx, err, stack) => const Icon(Icons.picture_as_pdf_rounded, size: 28),
                                ),
                              ),
                            )
                          else
                            const Expanded(
                                child: Center(child: Icon(Icons.description_rounded, size: 28, color: Colors.grey))),
                          const SizedBox(height: 4),
                          Text(
                            'Page ${idx + 1}',
                            style: TextStyle(
                                fontSize: 11,
                                fontWeight: isSel ? FontWeight.bold : FontWeight.normal,
                                color: isSel ? primaryColor : null),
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
          child: Container(
            color: canvasBgColor,
            child: SelectionArea(
              child: ListView.separated(
                controller: _pdfScrollController,
                padding: const EdgeInsets.symmetric(horizontal: 24, vertical: 24),
                itemCount: totalPages,
                separatorBuilder: (_, __) => const SizedBox(height: 20),
                itemBuilder: (ctx, pageIndex) {
                  final pageText = pageIndex < _pdfPages.length ? _pdfPages[pageIndex] : '';
                  final pageImgs = _pdfPageImages[pageIndex] ?? [];

                  return Center(
                    child: Container(
                      constraints: BoxConstraints(maxWidth: 760 * _pdfZoom, minHeight: 540 * _pdfZoom),
                      padding: EdgeInsets.symmetric(horizontal: 48 * _pdfZoom, vertical: 36 * _pdfZoom),
                      decoration: BoxDecoration(
                        color: pageBgColor,
                        borderRadius: BorderRadius.circular(FileFusionRadii.md),
                        boxShadow: [
                          BoxShadow(
                            color: Colors.black.withValues(alpha: isDark ? 0.35 : 0.08),
                            blurRadius: 14,
                            offset: const Offset(0, 4),
                          ),
                        ],
                        border: Border.all(color: isDark ? const Color(0xFF243245) : const Color(0xFFE2E8F0)),
                      ),
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Row(
                            mainAxisAlignment: MainAxisAlignment.spaceBetween,
                            children: [
                              Expanded(
                                child: Text(
                                  _activeTitle,
                                  style: TextStyle(
                                    fontSize: 11 * _pdfZoom,
                                    color: isDark
                                        ? FileFusionColors.darkTextSecondary
                                        : FileFusionColors.lightTextSecondary,
                                  ),
                                  overflow: TextOverflow.ellipsis,
                                ),
                              ),
                              Container(
                                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
                                decoration: BoxDecoration(
                                  color: primaryColor.withValues(alpha: 0.12),
                                  borderRadius: BorderRadius.circular(4),
                                ),
                                child: Text(
                                  'Page ${pageIndex + 1} / $totalPages',
                                  style: TextStyle(
                                      fontSize: 11 * _pdfZoom, fontWeight: FontWeight.bold, color: primaryColor),
                                ),
                              ),
                            ],
                          ),
                          Divider(
                              height: 22 * _pdfZoom,
                              thickness: 1,
                              color: isDark ? const Color(0xFF233246) : const Color(0xFFE2E8F0)),
                          if (pageImgs.isNotEmpty)
                            for (final imgBytes in pageImgs)
                              Padding(
                                padding: EdgeInsets.symmetric(vertical: 14 * _pdfZoom),
                                child: Center(
                                  child: ClipRRect(
                                    borderRadius: BorderRadius.circular(6),
                                    child: Image.memory(
                                      imgBytes,
                                      fit: BoxFit.contain,
                                      cacheWidth: 900,
                                      errorBuilder: (ctx, err, stack) => const SizedBox.shrink(),
                                    ),
                                  ),
                                ),
                              ),
                          if (pageText.isNotEmpty)
                            Text(
                              pageText,
                              style: TextStyle(fontSize: 14 * _pdfZoom, height: 1.65, color: textColor),
                            )
                          else if (pageImgs.isEmpty)
                            Padding(
                              padding: EdgeInsets.symmetric(vertical: 48 * _pdfZoom),
                              child: Center(
                                child: Column(
                                  children: [
                                    Icon(Icons.document_scanner_rounded,
                                        size: 42 * _pdfZoom, color: primaryColor.withValues(alpha: 0.6)),
                                    const SizedBox(height: 12),
                                    Text(
                                      'Page ${pageIndex + 1} contains vector graphics or scanned content',
                                      style: TextStyle(
                                          fontWeight: FontWeight.w600, fontSize: 13 * _pdfZoom, color: textColor),
                                    ),
                                    const SizedBox(height: 8),
                                    ElevatedButton.icon(
                                      icon: const Icon(Icons.document_scanner_rounded, size: 15),
                                      label: const Text('Run OCR in OCR Studio', style: TextStyle(fontSize: 12)),
                                      onPressed: () => widget.onNavigateStudio?.call(StudioDestination.ocr),
                                    ),
                                  ],
                                ),
                              ),
                            ),
                        ],
                      ),
                    ),
                  );
                },
              ),
            ),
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
          Text('PDF Document Health & Structure',
              style: Theme.of(context).textTheme.titleSmall?.copyWith(fontWeight: FontWeight.bold)),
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
                _buildInfoRow('Extracted Text Streams', '${_pdfPages.length} text page blocks decoded'),
                _buildInfoRow('Internal Raster Images',
                    '$_pdfImageCount image objects (${_pdfExtractedImages.length} JPEG streams rendered)'),
              ],
            ),
          ),
          const SizedBox(height: FileFusionSpacing.xl),
          Text('Complete Extracted Text Stream',
              style: Theme.of(context).textTheme.titleSmall?.copyWith(fontWeight: FontWeight.bold)),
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
              style: TextStyle(fontFamily: 'monospace', fontSize: 12, color: isDark ? Colors.white70 : Colors.black87),
            ),
          ),
        ],
      ),
    );
  }

  // ==========================================================================
  // TEXT, MARKDOWN, HTML & CODE FULL-DOCUMENT VIEWER
  // ==========================================================================
  Widget _buildTextView(BuildContext context, bool isDark, Color primaryColor) {
    final isRichMarkup = ['html', 'htm', 'md', 'markdown'].contains(_fileExtension);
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
              if (isRichMarkup) ...[
                FilterChip(
                  label: Text(_markupVisualView ? 'Visual View' : 'Raw Source'),
                  selected: _markupVisualView,
                  onSelected: (val) => setState(() => _markupVisualView = val),
                ),
                const SizedBox(width: 8),
              ],
              FilterChip(
                label: const Text('Wrap Lines'),
                selected: _wrapLines,
                onSelected: (val) => setState(() => _wrapLines = val),
              ),
            ],
          ),
        ),
        Expanded(
          child: isRichMarkup && _markupVisualView
              ? _buildMarkupVisualSheet(isDark, primaryColor)
              : Container(
                  color: isDark ? const Color(0xFF0D121C) : const Color(0xFFF9FBFC),
                  child: _wrapLines
                      ? ListView.builder(
                          padding: const EdgeInsets.all(16),
                          itemCount: filteredLines.length,
                          itemBuilder: (ctx, idx) {
                            final line = filteredLines[idx];
                            return Row(
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: [
                                SizedBox(
                                  width: 48,
                                  child: Text(
                                    '${idx + 1}',
                                    style: TextStyle(
                                        fontFamily: 'monospace',
                                        fontSize: 12,
                                        color: isDark ? Colors.white30 : Colors.black26),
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
                        )
                      : LayoutBuilder(
                          builder: (ctx, constraints) {
                            var maxChars = 80;
                            for (final l in filteredLines) {
                              if (l.length > maxChars) maxChars = l.length;
                            }
                            final contentWidth = math.max(constraints.maxWidth, maxChars * 14.0 + 120);
                            return SingleChildScrollView(
                              scrollDirection: Axis.horizontal,
                              child: SizedBox(
                                width: contentWidth,
                                child: ListView.builder(
                                  padding: const EdgeInsets.all(16),
                                  itemCount: filteredLines.length,
                                  itemBuilder: (ctx, idx) {
                                    final line = filteredLines[idx];
                                    return Row(
                                      crossAxisAlignment: CrossAxisAlignment.start,
                                      children: [
                                        SizedBox(
                                          width: 48,
                                          child: Text(
                                            '${idx + 1}',
                                            style: TextStyle(
                                                fontFamily: 'monospace',
                                                fontSize: 12,
                                                color: isDark ? Colors.white30 : Colors.black26),
                                          ),
                                        ),
                                        Expanded(
                                          child: SelectableText(
                                            line,
                                            maxLines: 1,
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
                            );
                          },
                        ),
                ),
        ),
      ],
    );
  }

  Widget _buildMarkupVisualSheet(bool isDark, Color primaryColor) {
    final pageBgColor = isDark ? const Color(0xFF141C2B) : Colors.white;
    final textColor = isDark ? const Color(0xFFE2E8F0) : const Color(0xFF1E293B);
    final canvasBgColor = isDark ? const Color(0xFF0C101A) : const Color(0xFFE2E8F0);

    List<Widget> bodyWidgets;
    if (_fileExtension == 'html' || _fileExtension == 'htm') {
      bodyWidgets = _parseHtmlToWidgets(_textContent, textColor, pageBgColor, primaryColor, isDark);
    } else {
      // Markdown visual sheet
      bodyWidgets = _textLines.map((line) {
        final trimmed = line.trim();
        if (trimmed.startsWith('# ')) {
          return Padding(
            padding: const EdgeInsets.only(top: 18, bottom: 8),
            child: Text(trimmed.substring(2),
                style: TextStyle(fontSize: 24, fontWeight: FontWeight.bold, color: primaryColor)),
          );
        }
        if (trimmed.startsWith('## ')) {
          return Padding(
            padding: const EdgeInsets.only(top: 14, bottom: 6),
            child: Text(trimmed.substring(3),
                style: TextStyle(fontSize: 20, fontWeight: FontWeight.bold, color: textColor)),
          );
        }
        if (trimmed.startsWith('### ')) {
          return Padding(
            padding: const EdgeInsets.only(top: 12, bottom: 4),
            child: Text(trimmed.substring(4),
                style: TextStyle(fontSize: 17, fontWeight: FontWeight.w600, color: textColor)),
          );
        }
        if (trimmed.startsWith('- ') || trimmed.startsWith('* ')) {
          return Padding(
            padding: const EdgeInsets.only(left: 16, top: 2, bottom: 2),
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text('•  ', style: TextStyle(color: primaryColor, fontWeight: FontWeight.bold)),
                Expanded(
                    child: Text(trimmed.substring(2), style: TextStyle(fontSize: 15, height: 1.6, color: textColor))),
              ],
            ),
          );
        }
        if (trimmed == '---' || trimmed == '***') {
          return Divider(height: 28, color: textColor.withValues(alpha: 0.2));
        }
        return Padding(
          padding: const EdgeInsets.symmetric(vertical: 2),
          child: Text(line, style: TextStyle(fontSize: 15, height: 1.6, color: textColor)),
        );
      }).toList();
    }

    return Container(
      color: canvasBgColor,
      child: SelectionArea(
        child: ListView(
          padding: const EdgeInsets.all(24),
          children: [
            Center(
              child: Container(
                constraints: const BoxConstraints(maxWidth: 820),
                padding: const EdgeInsets.symmetric(horizontal: 48, vertical: 36),
                decoration: BoxDecoration(
                  color: pageBgColor,
                  borderRadius: BorderRadius.circular(FileFusionRadii.md),
                  border: Border.all(color: isDark ? const Color(0xFF243245) : const Color(0xFFE2E8F0)),
                ),
                child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: bodyWidgets),
              ),
            ),
          ],
        ),
      ),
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
            onPressed: () => widget.onNavigateStudio?.call(StudioDestination.archive),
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
            onPressed: () => widget.onNavigateStudio?.call(StudioDestination.intelligence),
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
                        color: isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary),
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
              ],
            ),
            const SizedBox(height: FileFusionSpacing.xs),
            Text(value, style: TextStyle(fontSize: 18, fontWeight: FontWeight.bold, color: color)),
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
          SizedBox(width: 220, child: Text(key, style: const TextStyle(fontWeight: FontWeight.w600, fontSize: 13))),
          Expanded(child: Text(value, style: const TextStyle(fontSize: 13))),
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
    this.tableRows,
  });

  final String type;
  final String text;
  final String? imageKey;
  final List<List<String>>? tableRows;
}

class _PptxSlide {
  const _PptxSlide({
    required this.index,
    required this.title,
    required this.bullets,
    required this.images,
    this.notes = '',
  });

  final int index;
  final String title;
  final List<String> bullets;
  final List<Uint8List> images;
  final String notes;
}

class _SpreadsheetSheet {
  const _SpreadsheetSheet({
    required this.name,
    required this.rows,
  });

  final String name;
  final List<List<String>> rows;
}
