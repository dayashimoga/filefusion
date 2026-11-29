/**
 * @file api_client.test.ts
 * Vitest suite for optional Stage 10 REST API offload client (`FR-CLD-001`, `PLAT-API`).
 */

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { OffloadClient } from './offload_client.svelte';

describe('Stage 10 REST API Offload Client', () => {
  let client: OffloadClient;

  beforeEach(() => {
    client = new OffloadClient();
    vi.restoreAllMocks();
  });

  it('starts disabled with offline-first default configuration', () => {
    expect(client.config.enabled).toBe(false);
    expect(client.config.endpointUrl).toBe('http://localhost:8080/api/v1');
    expect(client.lastHealth).toBeNull();
  });

  it('updates configuration and persists preferences', () => {
    client.updateConfig({
      enabled: true,
      endpointUrl: 'https://cloud.filefusion.dev/api/v1',
      apiKey: 'ff_test_token_123'
    });

    expect(client.config.enabled).toBe(true);
    expect(client.config.endpointUrl).toBe('https://cloud.filefusion.dev/api/v1');
    expect(client.config.apiKey).toBe('ff_test_token_123');
  });

  it('rejects job submission when offload is disabled to enforce WASM local execution', async () => {
    client.updateConfig({ enabled: false });

    await expect(
      client.submitJob('compress', 'test.png', new Uint8Array([1, 2, 3]))
    ).rejects.toThrow('Cloud offload is disabled. Workload must execute locally in WASM.');
  });

  it('handles offline / unreachable endpoints gracefully during health check', async () => {
    // Mock network failure (offline)
    (globalThis as any).fetch = vi.fn().mockRejectedValue(new Error('Failed to fetch'));

    client.updateConfig({ endpointUrl: 'http://unreachable-server.test/api/v1' });
    const health = await client.checkHealth();

    expect(health.reachable).toBe(false);
    expect(health.error).toBeDefined();
    expect(client.isProbing).toBe(false);
    expect(client.lastHealth?.reachable).toBe(false);
  });

  it('successfully parses health check response when server is reachable', async () => {
    (globalThis as any).fetch = vi.fn().mockResolvedValue({
      ok: true,
      json: async () => ({
        status: 'ok',
        version: '1.2.0',
        serverTime: '2026-11-29T12:00:00Z'
      })
    } as any);

    client.updateConfig({ endpointUrl: 'http://api.filefusion.local/api/v1', apiKey: 'secret' });
    const health = await client.checkHealth();

    expect(health.reachable).toBe(true);
    expect(health.version).toBe('1.2.0');
    expect(health.latencyMs).toBeGreaterThanOrEqual(0);
  });

  it('submits job with proper authorization headers and base64 payload when enabled', async () => {
    let capturedHeaders: any;
    let capturedBody: any;

    (globalThis as any).fetch = vi.fn().mockImplementation((url, init) => {
      capturedHeaders = init.headers;
      capturedBody = JSON.parse(init.body);
      return Promise.resolve({
        ok: true,
        json: async () => ({ jobId: 'job_remote_99', status: 'queued', message: 'Accepted' })
      });
    });

    client.updateConfig({
      enabled: true,
      endpointUrl: 'http://api.filefusion.local/api/v1',
      apiKey: 'my_bearer_token'
    });

    const payload = new Uint8Array([65, 66, 67]); // 'ABC'
    const result = await client.submitJob('compress', 'photo.jpg', payload, { quality: 80 });

    expect(result.jobId).toBe('job_remote_99');
    expect(result.status).toBe('queued');
    expect(capturedHeaders['Authorization']).toBe('Bearer my_bearer_token');
    expect(capturedBody.action).toBe('compress');
    expect(capturedBody.filename).toBe('photo.jpg');
    expect(capturedBody.dataBase64).toBe('QUJD'); // Base64 of 'ABC'
  });
});
