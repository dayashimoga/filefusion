/**
 * @file offload_client.ts
 * Optional Stage 10 REST API cloud offload and sync client (`FR-CLD-001`, `PLAT-API`).
 *
 * Local-first & offline by default:
 * FileFusion executes 100% offline within the browser WASM engine.
 * If user explicitly enables cloud offloading and configures an API endpoint,
 * heavy batch tasks can optionally be submitted to the remote Stage 10 REST API.
 * If the remote service is unreachable or unconfigured, it transparently falls back to local WASM.
 */

export interface OffloadConfig {
  enabled: boolean;
  endpointUrl: string;
  apiKey: string;
  timeoutMs: number;
}

export interface OffloadHealthStatus {
  reachable: boolean;
  latencyMs?: number;
  version?: string;
  serverTime?: string;
  error?: string;
}

export interface OffloadJobSubmission {
  jobId: string;
  status: 'queued' | 'running' | 'completed' | 'failed';
  message?: string;
}

export interface OffloadJobStatus {
  jobId: string;
  status: 'queued' | 'running' | 'completed' | 'failed' | 'cancelled';
  progress: number;
  resultUrl?: string;
  error?: string;
}

const STORAGE_KEY = 'filefusion_offload_config';

export class OffloadClient {
  config = $state<OffloadConfig>({
    enabled: false,
    endpointUrl: 'http://localhost:8080/api/v1',
    apiKey: '',
    timeoutMs: 10000
  });

  isProbing = $state<boolean>(false);
  lastHealth = $state<OffloadHealthStatus | null>(null);

  constructor() {
    this.loadFromStorage();
  }

  private loadFromStorage() {
    if (typeof localStorage !== 'undefined') {
      try {
        const stored = localStorage.getItem(STORAGE_KEY);
        if (stored) {
          const parsed = JSON.parse(stored);
          this.config = {
            enabled: Boolean(parsed.enabled),
            endpointUrl: String(parsed.endpointUrl || 'http://localhost:8080/api/v1'),
            apiKey: String(parsed.apiKey || ''),
            timeoutMs: Number(parsed.timeoutMs || 10000)
          };
        }
      } catch {
        // Use defaults
      }
    }
  }

  saveToStorage() {
    if (typeof localStorage !== 'undefined') {
      try {
        localStorage.setItem(STORAGE_KEY, JSON.stringify(this.config));
      } catch {
        // Ignore
      }
    }
  }

  updateConfig(updates: Partial<OffloadConfig>) {
    this.config = {
      ...this.config,
      ...updates
    };
    this.saveToStorage();
  }

  /**
   * Performs an active health check / ping probe against the configured API endpoint.
   */
  async checkHealth(): Promise<OffloadHealthStatus> {
    if (!this.config.endpointUrl) {
      const result: OffloadHealthStatus = {
        reachable: false,
        error: 'No endpoint URL configured'
      };
      this.lastHealth = result;
      return result;
    }

    this.isProbing = true;
    const start = performance.now();

    try {
      const cleanUrl = this.config.endpointUrl.replace(/\/+$/, '');
      const healthUrl = `${cleanUrl}/health`;

      const controller = new AbortController();
      const timer = setTimeout(() => controller.abort(), Math.min(this.config.timeoutMs, 5000));

      const headers: Record<string, string> = {
        Accept: 'application/json'
      };
      if (this.config.apiKey) {
        headers['Authorization'] = `Bearer ${this.config.apiKey}`;
      }

      const response = await fetch(healthUrl, {
        method: 'GET',
        headers,
        signal: controller.signal
      }).catch((err) => {
        // Network error / offline
        return null;
      });

      clearTimeout(timer);
      const latencyMs = Math.round(performance.now() - start);

      if (response && response.ok) {
        const data = await response.json().catch(() => ({ status: 'ok' }));
        const result: OffloadHealthStatus = {
          reachable: true,
          latencyMs,
          version: data.version || '1.0.0',
          serverTime: data.serverTime || new Date().toISOString()
        };
        this.lastHealth = result;
        return result;
      } else {
        const status = response ? `HTTP ${response.status}` : 'Endpoint unreachable (Offline / CORS)';
        const result: OffloadHealthStatus = {
          reachable: false,
          latencyMs,
          error: status
        };
        this.lastHealth = result;
        return result;
      }
    } catch (err: any) {
      const latencyMs = Math.round(performance.now() - start);
      const result: OffloadHealthStatus = {
        reachable: false,
        latencyMs,
        error: err?.message || 'Connection failed'
      };
      this.lastHealth = result;
      return result;
    } finally {
      this.isProbing = false;
    }
  }

  /**
   * Submits a job to the remote Stage 10 REST API if enabled, or indicates fallback to WASM.
   */
  async submitJob(
    action: string,
    filename: string,
    data: Uint8Array,
    options: Record<string, any> = {}
  ): Promise<OffloadJobSubmission> {
    if (!this.config.enabled) {
      throw new Error('Cloud offload is disabled. Workload must execute locally in WASM.');
    }

    const cleanUrl = this.config.endpointUrl.replace(/\/+$/, '');
    const submitUrl = `${cleanUrl}/jobs`;

    const headers: Record<string, string> = {
      'Content-Type': 'application/json'
    };
    if (this.config.apiKey) {
      headers['Authorization'] = `Bearer ${this.config.apiKey}`;
    }

    // Convert Uint8Array to base64 for portable JSON payload
    let binary = '';
    const len = Math.min(data.byteLength, 10 * 1024 * 1024); // Cap base64 transfer at 10 MB
    for (let i = 0; i < len; i++) {
      binary += String.fromCharCode(data[i]);
    }
    const dataBase64 = typeof btoa !== 'undefined' ? btoa(binary) : '';

    const payload = {
      action,
      filename,
      dataBase64,
      options,
      submittedAt: new Date().toISOString()
    };

    const response = await fetch(submitUrl, {
      method: 'POST',
      headers,
      body: JSON.stringify(payload)
    });

    if (!response.ok) {
      throw new Error(`Offload submission failed with HTTP ${response.status}`);
    }

    const result = await response.json();
    return {
      jobId: result.jobId || `cld_${Date.now()}`,
      status: result.status || 'queued',
      message: result.message
    };
  }
}

export const offloadClient = new OffloadClient();
