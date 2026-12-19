import 'package:filefusion_desktop/src/cli_bridge.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('CliProcessFileFusionBridge CLI Argument Mapping Tests', () {
    late CliProcessFileFusionBridge bridge;

    setUp(() {
      bridge = CliProcessFileFusionBridge();
    });

    test('Maps compression actions to valid filefusion compress arguments', () {
      final defaultArgs = bridge.buildCliArgs('compress', '/tmp/photo.jpg', ['/tmp/photo.jpg']);
      expect(defaultArgs, equals(['compress', '/tmp/photo.jpg', '--profile', 'balanced', '--json']));

      final fastArgs = bridge.buildCliArgs('process_fast', '/tmp/photo.jpg', ['/tmp/photo.jpg']);
      expect(fastArgs, equals(['compress', '/tmp/photo.jpg', '--profile', 'web', '--json']));

      final losslessArgs = bridge.buildCliArgs('image_optimize_lossless', '/tmp/icon.png', ['/tmp/icon.png']);
      expect(losslessArgs, equals(['compress', '/tmp/icon.png', '--profile', 'lossless', '--json']));

      final extremeArgs = bridge.buildCliArgs('compress_maximum', '/tmp/video.mp4', ['/tmp/video.mp4']);
      expect(extremeArgs, equals(['compress', '/tmp/video.mp4', '--profile', 'extreme', '--json']));
    });

    test('Maps conversion actions to valid filefusion convert arguments', () {
      final convertArgs = bridge.buildCliArgs('convert_to_pdf', '/tmp/report.docx', ['/tmp/report.docx']);
      expect(convertArgs, equals(['convert', '/tmp/report.docx', '--to', 'pdf', '--json']));
    });

    test('Maps PDF operations according to CLI schema', () {
      // Linearize
      final linearizeArgs = bridge.buildCliArgs('compress_linearize', '/tmp/doc.pdf', ['/tmp/doc.pdf']);
      expect(linearizeArgs, equals(['compress', '/tmp/doc.pdf', '--profile', 'balanced', '--json']));

      // PDF Compress with target size budget, DPI, and grayscale
      final pdfCompressArgs = bridge.buildCliArgs(
        'pdf_compress?target_mb=2.0&dpi=150&quality=80&grayscale=true&strip=true',
        '/tmp/doc.pdf',
        ['/tmp/doc.pdf'],
      );
      expect(
        pdfCompressArgs,
        equals([
          'pdf',
          'compress',
          '/tmp/doc.pdf',
          '--json',
          '--target-size',
          '2097152',
          '--dpi',
          '150',
          '--image-quality',
          '80',
          '--grayscale',
          '--strip-metadata',
        ]),
      );

      // Scrub
      final scrubArgs = bridge.buildCliArgs('pdf_scrub', '/tmp/doc.pdf', ['/tmp/doc.pdf']);
      expect(scrubArgs, equals(['compress', '/tmp/doc.pdf', '--strip-metadata', '--json']));

      // Merge (positional: <OUTPUT> <INPUTS>..., NO -o flag)
      final mergeArgs = bridge.buildCliArgs('merge_pdfs', '/tmp/doc1.pdf', ['/tmp/doc1.pdf', '/tmp/doc2.pdf']);
      expect(mergeArgs[0], equals('pdf'));
      expect(mergeArgs[1], equals('merge'));
      expect(mergeArgs[2], contains('merged_'));
      expect(mergeArgs[2].endsWith('.pdf'), isTrue);
      expect(mergeArgs[3], equals('/tmp/doc1.pdf'));
      expect(mergeArgs[4], equals('/tmp/doc2.pdf'));
      expect(mergeArgs.contains('-o'), isFalse);

      // OCR
      final ocrArgs = bridge.buildCliArgs('pdf_ocr', '/tmp/scanned.pdf', ['/tmp/scanned.pdf']);
      expect(ocrArgs[0], equals('pdf'));
      expect(ocrArgs[1], equals('ocr'));
      expect(ocrArgs[2], equals('/tmp/scanned.pdf'));
      expect(ocrArgs[3], equals('-o'));
      expect(ocrArgs[4], equals('/tmp/scanned.ocr.pdf'));
    });

    test('Maps Archive creation according to CLI schema (positional: <ARCHIVE> <INPUTS>..., NO -o flag)', () {
      final archiveArgs = bridge.buildCliArgs('create_archive_zip', '/tmp/item.txt', [
        '/tmp/item.txt',
        '/tmp/item2.txt',
      ]);
      expect(archiveArgs[0], equals('archive'));
      expect(archiveArgs[1], equals('create'));
      expect(archiveArgs[2], equals('/tmp/item.zip'));
      expect(archiveArgs[3], equals('/tmp/item.txt'));
      expect(archiveArgs[4], equals('/tmp/item2.txt'));
      expect(archiveArgs.contains('-o'), isFalse);
    });

    test('Maps Diagnostic and Repair actions according to CLI schema', () {
      final inspectArgs = bridge.buildCliArgs('inspect_hex_entropy', '/tmp/test.bin', ['/tmp/test.bin']);
      expect(inspectArgs, equals(['inspect', '/tmp/test.bin', '--json']));

      // Repair uses --diagnose-only flag directly on repair <INPUT>, not 'analyze' subcommand
      final repairArgs = bridge.buildCliArgs('repair_corrupted', '/tmp/corrupt.pdf', ['/tmp/corrupt.pdf']);
      expect(repairArgs, equals(['repair', '/tmp/corrupt.pdf', '--diagnose-only', '--json']));
      expect(repairArgs.contains('analyze'), isFalse);
    });

    test('Maps Image, Video, Audio, OCR, and Deep Inspect studio payloads cleanly', () {
      final imgArgs = bridge.buildCliArgs(
        'image_transcode_to_png_(oxipng)?scale=0.50&auto_orient=true',
        '/tmp/photo.jpg',
        ['/tmp/photo.jpg'],
      );
      expect(
        imgArgs,
        equals(['compress', '/tmp/photo.jpg', '--format', 'png', '--json', '--dpi', '150', '--strip-metadata']),
      );

      final av1Args = bridge.buildCliArgs('video_transcode?codec=av1&crf=32&hw_accel=true', '/tmp/clip.mkv', [
        '/tmp/clip.mkv',
      ]);
      expect(av1Args, equals(['compress', '/tmp/clip.mkv', '--profile', 'extreme', '--format', 'mp4', '--json']));

      final vp9Args = bridge.buildCliArgs('video_transcode?codec=vp9&crf=20&hw_accel=false', '/tmp/clip.mp4', [
        '/tmp/clip.mp4',
      ]);
      expect(vp9Args, equals(['compress', '/tmp/clip.mp4', '--profile', 'balanced', '--format', 'webm', '--json']));

      final audioArgs = bridge.buildCliArgs('audio_process?codec=flac&lufs=-14', '/tmp/song.wav', ['/tmp/song.wav']);
      expect(audioArgs, equals(['compress', '/tmp/song.wav', '--profile', 'lossless', '--format', 'flac', '--json']));

      final opusArgs = bridge.buildCliArgs('audio_process?codec=opus&lufs=-14', '/tmp/song.wav', ['/tmp/song.wav']);
      expect(opusArgs, equals(['compress', '/tmp/song.wav', '--profile', 'balanced', '--format', 'opus', '--json']));

      final ocrArgs = bridge.buildCliArgs('ocr_extract', '/tmp/scan.png', ['/tmp/scan.png']);
      expect(ocrArgs, equals(['pdf', 'ocr', '/tmp/scan.png', '-o', '/tmp/scan.png.ocr.pdf']));

      final deepArgs = bridge.buildCliArgs('deep_inspect', '/tmp/blob.bin', ['/tmp/blob.bin']);
      expect(deepArgs, equals(['inspect', '/tmp/blob.bin', '--json']));
    });

    test('Resolves native CLI binary path when available on host', () {
      final cliPath = bridge.resolveCliPath();
      expect(cliPath, isNotNull);
      expect(cliPath!.isNotEmpty, isTrue);
    });
  });
}
