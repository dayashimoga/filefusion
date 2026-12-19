import { describe, expect, it } from 'vitest';
import {
  apply10BandEqOffline,
  applyAdaptiveDenoiseGate,
  applyFadeRamps,
  buildAudioCliCommand,
  buildVideoCliCommand,
  computeGainForTargetLufs,
  computeWaveformPeaks,
  encodePcm16Wav,
  estimateLoudnessLufs,
  formatDuration,
  formatTimecode,
  probeBrowserMediaCapabilities,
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

  it('formats frame-accurate timecodes and multi-segment GIF/SRT video CLI commands', () => {
    expect(formatTimecode(65.49)).toBe('01:05.4');
    const cmd = buildVideoCliCommand({
      fileName: 'demo.mp4',
      codec: 'h264',
      container: 'gif',
      crf: 23,
      remuxOnly: false,
      stripAudio: true,
      trimStartSec: 0,
      trimEndSec: 10,
      segments: [
        { id: 's1', startSec: 1, endSec: 3.5 },
        { id: 's2', startSec: 6, endSec: 8.5 }
      ],
      scaleHeight: 480,
      crop: { width: 640, height: 480, x: 20, y: 10 },
      subtitleMode: 'burn-in',
      subtitleFile: 'en.srt',
      clipFps: 15
    });
    expect(cmd).toContain('--codec gif');
    expect(cmd).toContain('--fps 15');
    expect(cmd).toContain('--scale -2:480');
    expect(cmd).toContain('--crop 640:480:20:10');
    expect(cmd).toContain('--burn-subs "en.srt"');
    expect(cmd).toContain('--segments "1.0-3.5,6.0-8.5"');
  });

  it('probes browser WebAudio/WebCodecs/WASM capabilities safely without throwing (20.4.2)', () => {
    const caps = probeBrowserMediaCapabilities();
    expect(typeof caps.audioContext).toBe('boolean');
    expect(typeof caps.audioEncoder).toBe('boolean');
    expect(typeof caps.videoEncoder).toBe('boolean');
    expect(typeof caps.webAssembly).toBe('boolean');
  });

  it('computes waveform peaks, applies fade ramps, 10-band EQ, and voice denoise gate', () => {
    const sr = 16000;
    const ch = new Float32Array(sr);
    for (let i = 0; i < sr / 2; i++) ch[i] = 0.005;
    for (let i = sr / 2; i < sr; i++) ch[i] = Math.sin((2 * Math.PI * 1000 * i) / sr) * 0.3;

    const peaks = computeWaveformPeaks([ch], 32);
    expect(peaks).toHaveLength(32);
    expect(Math.max(...peaks)).toBeCloseTo(1, 3);
    expect(peaks[0]).toBeLessThan(peaks[24]);

    const quietBefore = ch.slice(0, sr / 2).reduce((acc, v) => acc + Math.abs(v), 0);
    applyAdaptiveDenoiseGate([ch], sr, 0.85);
    const quietAfter = ch.slice(0, sr / 2).reduce((acc, v) => acc + Math.abs(v), 0);
    expect(quietAfter).toBeLessThan(quietBefore * 0.5);

    const eqBuf = new Float32Array(4800);
    for (let i = 0; i < eqBuf.length; i++) eqBuf[i] = Math.sin((2 * Math.PI * 1000 * i) / 48000) * 0.2;
    const beforeEnergy = eqBuf.reduce((acc, v) => acc + v * v, 0);
    apply10BandEqOffline([eqBuf], 48000, [0, 0, 0, 0, 0, 6, 0, 0, 0, 0]);
    const afterEnergy = eqBuf.reduce((acc, v) => acc + v * v, 0);
    expect(afterEnergy).toBeGreaterThan(beforeEnergy * 1.8);

    const fadeBuf = new Float32Array(1000).fill(1);
    applyFadeRamps([fadeBuf], 1000, 0.1, 0.1);
    expect(fadeBuf[0]).toBeCloseTo(0, 4);
    expect(fadeBuf[500]).toBeCloseTo(1, 4);
    expect(fadeBuf[999]).toBeLessThan(0.02);

    const cmd = buildAudioCliCommand({
      fileName: 'voice.wav',
      codec: 'opus',
      bitrateKbps: 96,
      targetLufs: -16,
      extractStreamOnly: false,
      fadeInSec: 1.0,
      fadeOutSec: 2.0,
      denoiseMode: 'rnnoise',
      eqGainsDb: [0, 0, 0, 0, 0, 3, 0, 0, 0, 0]
    });
    expect(cmd).toContain('--fade-in 1.0');
    expect(cmd).toContain('--fade-out 2.0');
    expect(cmd).toContain('--denoise rnnoise');
    expect(cmd).toContain('--eq "0.0,0.0,0.0,0.0,0.0,3.0,0.0,0.0,0.0,0.0"');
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
