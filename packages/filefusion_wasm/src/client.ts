/**
 * Client-side RPC driver for FileFusion Web Worker execution.
 * Reference: docs/CONTRACTS.md §5.2.
 */

import { FileFusionWorkerHost } from './worker.js';
import type {
  WasmArchiveInspectReport,
  WasmCompressionOptions,
  WasmConversionOptions,
  WasmConversionOutcome,
  WasmDiffReport,
  WasmDoctorReport,
  WasmInspectionReport,
  WorkerCommand,
  WorkerEvent,
} from './types.js';

export interface ProgressCallback {
  (percent: number, stage: string, bytesProcessed: number, totalBytes: number): void;
}

interface PendingRequest {
  resolve: (value: any) => void;
  reject: (reason: Error) => void;
  onProgress?: ProgressCallback;
}

export class FileFusionWorkerClient {
  private readonly worker?: Worker;
  private readonly inMemoryHost?: FileFusionWorkerHost;
  private readonly pendingRequests: Map<string, PendingRequest> = new Map();
  private reqCounter = 0;

  /**
   * Constructs client with either a native Worker or in-memory host (for tests/environments without workers).
   */
  constructor(target?: Worker | FileFusionWorkerHost) {
    if (target instanceof FileFusionWorkerHost) {
      this.inMemoryHost = target;
    } else if (typeof Worker !== 'undefined' && target instanceof Worker) {
      this.worker = target;
      this.worker.onmessage = (e: MessageEvent<WorkerEvent>) => this.handleEvent(e.data);
      this.worker.onerror = (e) => this.handleWorkerError(e);
    } else {
      // In-memory host fallback
      this.inMemoryHost = new FileFusionWorkerHost((event) => this.handleEvent(event));
    }
  }

  /**
   * Pings the worker to measure roundtrip latency.
   */
  public async ping(): Promise<number> {
    const start = Date.now();
    const id = this.nextId();
    await this.dispatch({ type: 'PING', id });
    return Date.now() - start;
  }

  /**
   * Queries Web Worker capability doctor report.
   */
  public async doctor(): Promise<WasmDoctorReport> {
    const id = this.nextId();
    const res = await this.dispatch({ type: 'DOCTOR', id });
    return res as WasmDoctorReport;
  }

  /**
   * Inspects file contents in worker memory, extracting magic-bytes, entropy, and actions.
   */
  public async inspect(
    buffer: ArrayBuffer,
    fileName: string,
    onProgress?: ProgressCallback,
  ): Promise<WasmInspectionReport> {
    const id = this.nextId();
    const res = await this.dispatch({ type: 'INSPECT', id, buffer, fileName }, onProgress);
    return res as WasmInspectionReport;
  }

  /**
   * Converts text/data/markup payload in worker memory.
   */
  public async convert(
    buffer: ArrayBuffer,
    fileName: string,
    fromFormat: string,
    toFormat: string,
    options?: WasmConversionOptions,
    onProgress?: ProgressCallback,
  ): Promise<{ buffer: ArrayBuffer; outcome: WasmConversionOutcome }> {
    const id = this.nextId();
    const { result, outputBuffer } = (await this.dispatch(
      { type: 'CONVERT', id, buffer, fileName, fromFormat, toFormat, options },
      onProgress,
      true,
    )) as { result: WasmConversionOutcome; outputBuffer?: ArrayBuffer };

    return {
      buffer: outputBuffer ?? new ArrayBuffer(0),
      outcome: result,
    };
  }

  /**
   * Compares two files structurally.
   */
  public async diff(
    left: { name: string; buffer: ArrayBuffer },
    right: { name: string; buffer: ArrayBuffer },
    onProgress?: ProgressCallback,
  ): Promise<WasmDiffReport> {
    const id = this.nextId();
    const res = await this.dispatch({ type: 'DIFF', id, left, right }, onProgress);
    return res as WasmDiffReport;
  }

  /**
   * Inspects archive entries safely.
   */
  public async inspectArchive(
    buffer: ArrayBuffer,
    fileName: string,
    onProgress?: ProgressCallback,
  ): Promise<WasmArchiveInspectReport> {
    const id = this.nextId();
    const res = await this.dispatch({ type: 'INSPECT_ARCHIVE', id, buffer, fileName }, onProgress);
    return res as WasmArchiveInspectReport;
  }

  /**
   * Cooperatively cancels an active operation within < 500 ms.
   */
  public cancel(operationId: string): void {
    if (this.worker) {
      this.worker.postMessage({ type: 'CANCEL', id: operationId });
    } else if (this.inMemoryHost) {
      void this.inMemoryHost.handleCommand({ type: 'CANCEL', id: operationId });
    }
  }

  /**
   * Terminates the worker thread and cleans up pending requests.
   */
  public terminate(): void {
    if (this.worker) {
      this.worker.terminate();
    }
    for (const [id, req] of this.pendingRequests.entries()) {
      req.reject(new Error(`Worker terminated while operation ${id} was in flight.`));
    }
    this.pendingRequests.clear();
  }

  private nextId(): string {
    this.reqCounter++;
    return `wasm_req_${Date.now()}_${this.reqCounter}`;
  }

  private dispatch(
    cmd: WorkerCommand,
    onProgress?: ProgressCallback,
    returnBuffer = false,
  ): Promise<any> {
    return new Promise((resolve, reject) => {
      this.pendingRequests.set(cmd.id, {
        resolve: (val) => {
          if (returnBuffer && typeof val === 'object' && val !== null && 'result' in val) {
            resolve(val);
          } else if (typeof val === 'object' && val !== null && 'result' in val) {
            resolve((val as any).result);
          } else {
            resolve(val);
          }
        },
        reject,
        onProgress,
      });

      if (this.worker) {
        // Collect transferables
        const transfer: Transferable[] = [];
        if ('buffer' in cmd && cmd.buffer instanceof ArrayBuffer) {
          transfer.push(cmd.buffer);
        } else if ('left' in cmd && cmd.left.buffer instanceof ArrayBuffer) {
          transfer.push(cmd.left.buffer, cmd.right.buffer);
        }
        this.worker.postMessage(cmd, transfer);
      } else if (this.inMemoryHost) {
        void this.inMemoryHost.handleCommand(cmd);
      }
    });
  }

  private handleEvent(event: WorkerEvent): void {
    const req = this.pendingRequests.get(event.id);
    if (!req) {
      return;
    }

    switch (event.type) {
      case 'PONG':
        this.pendingRequests.delete(event.id);
        req.resolve(event.timestamp);
        break;

      case 'PROGRESS':
        if (req.onProgress) {
          req.onProgress(event.percent, event.stage, event.bytesProcessed, event.totalBytes);
        }
        break;

      case 'COMPLETED':
        this.pendingRequests.delete(event.id);
        req.resolve({ result: event.result, outputBuffer: event.outputBuffer });
        break;

      case 'CANCELLED':
        this.pendingRequests.delete(event.id);
        req.reject(new Error(`[FF-ERR-JOB-CANCELLED] ${event.message}`));
        break;

      case 'ERROR':
        this.pendingRequests.delete(event.id);
        const err = new Error(`[${event.code}] ${event.message}`);
        (err as any).code = event.code;
        (err as any).retryable = event.retryable ?? false;
        req.reject(err);
        break;
    }
  }

  private handleWorkerError(e: ErrorEvent): void {
    for (const [id, req] of this.pendingRequests.entries()) {
      req.reject(new Error(`Worker fatal error during ${id}: ${e.message}`));
    }
    this.pendingRequests.clear();
  }
}
