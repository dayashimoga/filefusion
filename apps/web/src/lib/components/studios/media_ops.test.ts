import { describe, expect, it } from 'vitest';
import {
  buildAudioCliCommand,
  buildVideoCliCommand,
  computeGainForTargetLufs,
  encodePcm16Wav,
  estimateLoudnessLufs,
  formatDuration,
  probeVideoContainer
} from './media_ops';

describe('media_ops', () => {
  it('probes ISO Base Media ftyp and moov boxes accurately', () => {
    const ftyp = new Uint8Array([
      0x00, 0x00, 0x00, 0x10, 0x66, 0x74, 0x79, 0x70, 0x69, 0x73, 0x6f, 0x6d, 0x00, 0x00, 0x02, 0x00,
      0x00, 0x00, 0x00, 0x08, 0x6d, 0x6f, 0x6f, 0x76
    ]);
    const probe = probeVideoContainer(ftyp);
    expect(probe.majorBrand).toBe('isom');
    expect(probe.hasMoovAtom).toBe(true);
    expect(probe.boxesFound).toEqual(['ftyp', 'moov']);
  });

  it('builds exact CLI commands for video and audio workflows', () => {
    const vCmd = buildVideoCliCommand({
      fileName: 'clip.mp4',
      codec: 'av1',
      container: 'webm',
      crf: 30,
      remuxOnly: false,
      stripAudio: true,
      trimStartSec: 2,
      trimEndSec: 12
    });
    expect(vCmd).toContain('--codec av1');
    expect(vCmd).toContain('--crf 30');
    expect(vCmd).toContain('--no-audio');
    expect(vCmd).toContain('--trim-start 2');
    expect(vCmd).toContain('--trim-end 12');

    const aCmd = buildAudioCliCommand({
      fileName: 'track.wav',
      codec: 'opus',
      bitrateKbps: 128,
      targetLufs: -16,
      extractStreamOnly: true
    });
    expect(aCmd).toContain('--codec opus');
    expect(aCmd).toContain('--bitrate 128k');
    expect(aCmd).toContain('--lufs -16');
    expect(aCmd).toContain('--extract-audio');
  });

  it('estimates loudness, computes bounded gain, and encodes valid 16-bit WAV PCM', () => {
    const ch = new Float32Array(4800).fill(0.1);
    const lufs = estimateLoudnessLufs([ch]);
    expect(lufs).toBeLessThan(-18);
    expect(lufs).toBeGreaterThan(-24);

    const gain = computeGainForTargetLufs(lufs, -14);
    expect(gain).toBeGreaterThan(1.0);
    expect(computeGainForTargetLufs(-20, 0)).toBe(1.0);

    const wav = encodePcm16Wav([ch], 48000, gain);
    expect(String.fromCharCode(wav[0], wav[1], wav[2], wav[3])).toBe('RIFF');
    expect(String.fromCharCode(wav[8], wav[9], wav[10], wav[11])).toBe('WAVE');
    expect(wav.byteLength).toBe(44 + 4800 * 2);
    expect(formatDuration(125)).toBe('2:05');
  });
});
