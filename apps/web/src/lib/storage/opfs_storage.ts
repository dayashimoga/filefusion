/**
 * @file opfs_storage.ts
 * Origin Private File System (OPFS) and IndexedDB large file staging abstraction
 * for high-throughput browser storage (`PLAT-WEB`, `NFR-PERF-001`).
 */

export interface StorageQuotaInfo {
  usageBytes: number;
  quotaBytes: number;
  usagePercent: number;
  isOpfsSupported: boolean;
}

export class BrowserStagingStorage {
  private inMemoryFallback = new Map<string, Uint8Array>();
  private readonly tempPrefix = 'ff_temp_';

  /**
   * Checks if OPFS (navigator.storage.getDirectory) is supported in current context.
   */
  isOpfsSupported(): boolean {
    return (
      typeof navigator !== 'undefined' &&
      typeof navigator.storage !== 'undefined' &&
      typeof (navigator.storage as any).getDirectory === 'function'
    );
  }

  /**
   * Retrieves estimated storage quota and current usage.
   */
  async getQuota(): Promise<StorageQuotaInfo> {
    const isOpfs = this.isOpfsSupported();
    if (typeof navigator !== 'undefined' && navigator.storage && navigator.storage.estimate) {
      try {
        const estimate = await navigator.storage.estimate();
        const usageBytes = estimate.usage ?? 0;
        const quotaBytes = estimate.quota ?? 2 * 1024 * 1024 * 1024; // Default 2 GB tab ceiling
        const usagePercent = quotaBytes > 0 ? Math.min(100, (usageBytes / quotaBytes) * 100) : 0;
        return {
          usageBytes,
          quotaBytes,
          usagePercent: Math.round(usagePercent * 10) / 10,
          isOpfsSupported: isOpfs
        };
      } catch {
        // Fall through to fallback
      }
    }

    // Fallback: estimate from in-memory cache
    let memoryUsage = 0;
    for (const buf of this.inMemoryFallback.values()) {
      memoryUsage += buf.byteLength;
    }
    const defaultQuota = 2 * 1024 * 1024 * 1024; // 2 GB
    return {
      usageBytes: memoryUsage,
      quotaBytes: defaultQuota,
      usagePercent: Math.round((memoryUsage / defaultQuota) * 100 * 10) / 10,
      isOpfsSupported: isOpfs
    };
  }

  /**
   * Stores a binary blob or Uint8Array in OPFS (or fallback).
   */
  async stageFile(filename: string, data: Uint8Array | Blob): Promise<string> {
    const safeName = filename.startsWith(this.tempPrefix) ? filename : `${this.tempPrefix}${filename}`;
    let bytes: Uint8Array;
    if (data instanceof Uint8Array) {
      bytes = data;
    } else if (typeof (data as any).arrayBuffer === 'function') {
      bytes = new Uint8Array(await (data as any).arrayBuffer());
    } else if (typeof (data as any).text === 'function') {
      const text = await (data as any).text();
      bytes = new TextEncoder().encode(text);
    } else if (typeof FileReader !== 'undefined') {
      bytes = await new Promise<Uint8Array>((resolve, reject) => {
        const reader = new FileReader();
        reader.onload = () => {
          if (reader.result instanceof ArrayBuffer) {
            resolve(new Uint8Array(reader.result));
          } else if (typeof reader.result === 'string') {
            resolve(new TextEncoder().encode(reader.result));
          } else {
            resolve(new Uint8Array(0));
          }
        };
        reader.onerror = () => reject(reader.error);
        reader.readAsArrayBuffer(data as Blob);
      });
    } else {
      bytes = new Uint8Array(0);
    }

    if (this.isOpfsSupported()) {
      try {
        const root = await (navigator.storage as any).getDirectory();
        const fileHandle = await root.getFileHandle(safeName, { create: true });
        const writable = await fileHandle.createWritable();
        await writable.write(bytes);
        await writable.close();
        return safeName;
      } catch {
        // Fall back to memory map if OPFS throws
      }
    }

    this.inMemoryFallback.set(safeName, bytes);
    return safeName;
  }

  /**
   * Reads a staged binary file.
   */
  async readFile(filename: string): Promise<Uint8Array | null> {
    const safeName = filename.startsWith(this.tempPrefix) ? filename : `${this.tempPrefix}${filename}`;

    if (this.isOpfsSupported()) {
      try {
        const root = await (navigator.storage as any).getDirectory();
        const fileHandle = await root.getFileHandle(safeName);
        const file = await fileHandle.getFile();
        const arrayBuf = await file.arrayBuffer();
        return new Uint8Array(arrayBuf);
      } catch {
        // Fall back to memory map
      }
    }

    return this.inMemoryFallback.get(safeName) ?? null;
  }

  /**
   * Deletes a staged file.
   */
  async deleteFile(filename: string): Promise<boolean> {
    const safeName = filename.startsWith(this.tempPrefix) ? filename : `${this.tempPrefix}${filename}`;
    let deleted = false;

    if (this.isOpfsSupported()) {
      try {
        const root = await (navigator.storage as any).getDirectory();
        await root.removeEntry(safeName);
        deleted = true;
      } catch {
        // Ignore error if not in OPFS
      }
    }

    if (this.inMemoryFallback.delete(safeName)) {
      deleted = true;
    }

    return deleted;
  }

  /**
   * Lists all staged temporary files.
   */
  async listFiles(): Promise<string[]> {
    const files = new Set<string>();

    if (this.isOpfsSupported()) {
      try {
        const root = await (navigator.storage as any).getDirectory();
        // values() iterator in Chromium OPFS
        if (root.values) {
          for await (const entry of root.values()) {
            if (entry.kind === 'file') {
              files.add(entry.name);
            }
          }
        }
      } catch {
        // Ignore
      }
    }

    for (const name of this.inMemoryFallback.keys()) {
      files.add(name);
    }

    return Array.from(files);
  }

  /**
   * Purges all staged temporary files (`ff_temp_*`).
   */
  async clearTempFiles(): Promise<number> {
    const all = await this.listFiles();
    let count = 0;
    for (const name of all) {
      if (name.startsWith(this.tempPrefix)) {
        await this.deleteFile(name);
        count++;
      }
    }
    this.inMemoryFallback.clear();
    return count;
  }
}

export const browserStorage = new BrowserStagingStorage();
