/**
 * Browser tab heap memory ceiling guard.
 * Reference: ADR-005, PLAT-WEB, NFR-PERF-001 (<= 2 GB tab heap budget).
 */

import type { MemoryBudgetStatus } from './types.js';

export const MAX_TAB_HEAP_BYTES = 2 * 1024 * 1024 * 1024; // 2 GB
export const MAX_SINGLE_FILE_BYTES = Math.floor(1.5 * 1024 * 1024 * 1024); // 1.5 GB

export class MemoryGuardError extends Error {
  public readonly code: string;

  constructor(code: string, message: string) {
    super(`[${code}] ${message}`);
    this.name = 'MemoryGuardError';
    this.code = code;
  }
}

export class MemoryGuard {
  private readonly totalBudgetBytes: number;
  private readonly maxSingleFileBytes: number;
  private readonly allocations: Map<string, number> = new Map();

  constructor(
    totalBudgetBytes: number = MAX_TAB_HEAP_BYTES,
    maxSingleFileBytes: number = MAX_SINGLE_FILE_BYTES,
  ) {
    this.totalBudgetBytes = totalBudgetBytes;
    this.maxSingleFileBytes = maxSingleFileBytes;
  }

  /**
   * Validates if a single buffer size is within permissible limits before allocation.
   * Throws MemoryGuardError if size exceeds single file budget or overall remaining capacity.
   */
  public validateBufferSize(bytes: number): void {
    if (bytes < 0) {
      throw new MemoryGuardError('FF-ERR-ARG-INVALID', 'Buffer size cannot be negative.');
    }
    if (bytes > this.maxSingleFileBytes) {
      throw new MemoryGuardError(
        'FF-ERR-RES-MEMORY',
        `File size (${(bytes / 1024 / 1024).toFixed(1)} MB) exceeds maximum browser tab limit of ${(this.maxSingleFileBytes / 1024 / 1024).toFixed(1)} MB. Please use Desktop app or API offload.`,
      );
    }
    const currentReserved = this.getReservedBytes();
    if (currentReserved + bytes > this.totalBudgetBytes) {
      throw new MemoryGuardError(
        'FF-ERR-RES-MEMORY',
        `Insufficient tab heap budget: requested ${(bytes / 1024 / 1024).toFixed(1)} MB, but only ${((this.totalBudgetBytes - currentReserved) / 1024 / 1024).toFixed(1)} MB remaining of ${(this.totalBudgetBytes / 1024 / 1024).toFixed(0)} MB ceiling.`,
      );
    }
  }

  /**
   * Reserves memory for an active in-flight operation.
   */
  public reserve(operationId: string, bytes: number): void {
    this.validateBufferSize(bytes);
    const existing = this.allocations.get(operationId) ?? 0;
    this.allocations.set(operationId, existing + bytes);
  }

  /**
   * Releases memory associated with a completed or cancelled operation.
   */
  public release(operationId: string): void {
    this.allocations.delete(operationId);
  }

  /**
   * Returns total reserved bytes currently in-flight.
   */
  public getReservedBytes(): number {
    let sum = 0;
    for (const b of this.allocations.values()) {
      sum += b;
    }
    return sum;
  }

  /**
   * Returns current memory budget status snapshot.
   */
  public getStatus(): MemoryBudgetStatus {
    const reserved = this.getReservedBytes();
    return {
      totalBudgetBytes: this.totalBudgetBytes,
      reservedBytes: reserved,
      availableBytes: Math.max(0, this.totalBudgetBytes - reserved),
      activeAllocations: this.allocations.size,
    };
  }

  /**
   * Clears all allocations (e.g. on worker restart).
   */
  public reset(): void {
    this.allocations.clear();
  }
}
