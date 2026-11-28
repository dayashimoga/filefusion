import { describe, expect, it } from 'vitest';
import {
  MAX_SINGLE_FILE_BYTES,
  MAX_TAB_HEAP_BYTES,
  MemoryGuard,
  MemoryGuardError,
} from '../src/memory_guard.js';

describe('MemoryGuard', () => {
  it('enforces 2 GB tab heap budget constants', () => {
    expect(MAX_TAB_HEAP_BYTES).toBe(2 * 1024 * 1024 * 1024);
    expect(MAX_SINGLE_FILE_BYTES).toBe(Math.floor(1.5 * 1024 * 1024 * 1024));
  });

  it('rejects negative buffer sizes', () => {
    const guard = new MemoryGuard();
    expect(() => guard.validateBufferSize(-10)).toThrow(MemoryGuardError);
    expect(() => guard.validateBufferSize(-10)).toThrow('FF-ERR-ARG-INVALID');
  });

  it('rejects single files larger than 1.5 GB', () => {
    const guard = new MemoryGuard();
    const oversize = 1.6 * 1024 * 1024 * 1024;
    expect(() => guard.validateBufferSize(oversize)).toThrow(MemoryGuardError);
    expect(() => guard.validateBufferSize(oversize)).toThrow('FF-ERR-RES-MEMORY');
  });

  it('tracks reservations and releases accurately', () => {
    const guard = new MemoryGuard(100 * 1024 * 1024, 50 * 1024 * 1024);
    guard.reserve('job-1', 20 * 1024 * 1024);
    guard.reserve('job-2', 30 * 1024 * 1024);

    let status = guard.getStatus();
    expect(status.reservedBytes).toBe(50 * 1024 * 1024);
    expect(status.availableBytes).toBe(50 * 1024 * 1024);
    expect(status.activeAllocations).toBe(2);

    guard.release('job-1');
    status = guard.getStatus();
    expect(status.reservedBytes).toBe(30 * 1024 * 1024);
    expect(status.availableBytes).toBe(70 * 1024 * 1024);
    expect(status.activeAllocations).toBe(1);

    guard.reset();
    expect(guard.getStatus().reservedBytes).toBe(0);
    expect(guard.getStatus().activeAllocations).toBe(0);
  });

  it('rejects cumulative allocations exceeding total tab budget', () => {
    const guard = new MemoryGuard(100 * 1024 * 1024, 80 * 1024 * 1024);
    guard.reserve('op-1', 60 * 1024 * 1024);

    // 60 MB + 50 MB > 100 MB ceiling
    expect(() => guard.reserve('op-2', 50 * 1024 * 1024)).toThrow(MemoryGuardError);
    expect(() => guard.reserve('op-2', 50 * 1024 * 1024)).toThrow('FF-ERR-RES-MEMORY');

    // op-1 should still be reserved
    expect(guard.getReservedBytes()).toBe(60 * 1024 * 1024);
  });
});
