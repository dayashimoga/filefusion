export type RestoreLayerKind = 'text' | 'table' | 'diagram' | 'photo';
export type RestoreExportFormat = 'pdfa-1b' | 'docx' | 'markdown';

export interface RestoreRegionBox {
  id: number;
  kind: RestoreLayerKind;
  x: number;
  y: number;
  width: number;
  height: number;
  inkDensity: number;
  midtoneRatio: number;
}

export const LAYER_COLORS: Record<RestoreLayerKind, { label: string; color: string }> = {
  text: { label: 'Text Blocks', color: '#00f0ff' },
  table: { label: 'Tables', color: '#f59e0b' },
  diagram: { label: 'Diagrams / SVG', color: '#a855f7' },
  photo: { label: 'Photos', color: '#10b981' }
};

/**
 * Pure-TS `O(W*H)` integral-image Sauvola adaptive illumination removal for RGBA canvases.
 * Returns a new RGBA Uint8ClampedArray with crisp white background and dark ink.
 */
export function applySauvolaRgba(
  rgba: Uint8ClampedArray,
  width: number,
  height: number,
  radius = 12,
  k = 0.22
): Uint8ClampedArray {
  const n = width * height;
  if (n === 0) return new Uint8ClampedArray(0);
  const gray = new Float64Array(n);
  for (let i = 0; i < n; i++) {
    const o = i * 4;
    gray[i] = 0.299 * rgba[o] + 0.587 * rgba[o + 1] + 0.114 * rgba[o + 2];
  }

  const stride = width + 1;
  const sum = new Float64Array((height + 1) * stride);
  const sumSq = new Float64Array((height + 1) * stride);
  for (let y = 0; y < height; y++) {
    let rs = 0;
    let rsq = 0;
    for (let x = 0; x < width; x++) {
      const v = gray[y * width + x];
      rs += v;
      rsq += v * v;
      const idx = (y + 1) * stride + (x + 1);
      const up = y * stride + (x + 1);
      sum[idx] = sum[up] + rs;
      sumSq[idx] = sumSq[up] + rsq;
    }
  }

  const out = new Uint8ClampedArray(n * 4);
  const r = Math.max(1, Math.floor(radius));
  for (let y = 0; y < height; y++) {
    const y0 = Math.max(0, y - r);
    const y1 = Math.min(height, y + r + 1);
    for (let x = 0; x < width; x++) {
      const x0 = Math.max(0, x - r);
      const x1 = Math.min(width, x + r + 1);
      const area = Math.max(1, (y1 - y0) * (x1 - x0));
      const s = sum[y1 * stride + x1] - sum[y0 * stride + x1] - sum[y1 * stride + x0] + sum[y0 * stride + x0];
      const sq =
        sumSq[y1 * stride + x1] - sumSq[y0 * stride + x1] - sumSq[y1 * stride + x0] + sumSq[y0 * stride + x0];
      const mean = s / area;
      const variance = Math.max(0, sq / area - mean * mean);
      const stdDev = Math.sqrt(variance);
      const thresh = mean * (1 + k * (stdDev / 128 - 1));
      const val = gray[y * width + x] <= thresh ? 0 : 255;
      const o = (y * width + x) * 4;
      out[o] = val;
      out[o + 1] = val;
      out[o + 2] = val;
      out[o + 3] = 255;
    }
  }
  return out;
}

/**
 * Lightweight browser-local semantic layout segmentation mirroring `ai-engine::layout`
 * returning normalized `[0..1]` boxes sorted in top-to-bottom reading order.
 */
export function detectLayoutRegionsRgba(
  rgba: Uint8ClampedArray,
  width: number,
  height: number
): RestoreRegionBox[] {
  if (width < 8 || height < 8) return [];
  const cell = Math.max(2, Math.floor(Math.max(width, height) / 40));
  const gw = Math.ceil(width / cell);
  const gh = Math.ceil(height / cell);
  const active = new Uint8Array(gw * gh);

  for (let gy = 0; gy < gh; gy++) {
    const y0 = gy * cell;
    const y1 = Math.min(height, y0 + cell);
    for (let gx = 0; gx < gw; gx++) {
      const x0 = gx * cell;
      const x1 = Math.min(width, x0 + cell);
      let dark = 0;
      let total = 0;
      for (let y = y0; y < y1; y++) {
        for (let x = x0; x < x1; x++) {
          const o = (y * width + x) * 4;
          const luma = 0.299 * rgba[o] + 0.587 * rgba[o + 1] + 0.114 * rgba[o + 2];
          if (luma < 195) dark++;
          total++;
        }
      }
      if (total > 0 && dark / total >= 0.08) active[gy * gw + gx] = 1;
    }
  }

  const visited = new Uint8Array(gw * gh);
  const regions: RestoreRegionBox[] = [];
  const stack: Array<[number, number]> = [];

  for (let sy = 0; sy < gh; sy++) {
    for (let sx = 0; sx < gw; sx++) {
      const sIdx = sy * gw + sx;
      if (!active[sIdx] || visited[sIdx]) continue;
      visited[sIdx] = 1;
      stack.push([sx, sy]);
      let minX = sx;
      let maxX = sx;
      let minY = sy;
      let maxY = sy;
      let cells = 0;

      while (stack.length > 0) {
        const [cx, cy] = stack.pop()!;
        cells++;
        if (cx < minX) minX = cx;
        if (cx > maxX) maxX = cx;
        if (cy < minY) minY = cy;
        if (cy > maxY) maxY = cy;
        for (let ny = Math.max(0, cy - 1); ny <= Math.min(gh - 1, cy + 1); ny++) {
          for (let nx = Math.max(0, cx - 1); nx <= Math.min(gw - 1, cx + 1); nx++) {
            const idx = ny * gw + nx;
            if (active[idx] && !visited[idx]) {
              visited[idx] = 1;
              stack.push([nx, ny]);
            }
          }
        }
      }
      if (cells < 2) continue;

      const x0 = minX * cell;
      const y0 = minY * cell;
      const x1 = Math.min(width, (maxX + 1) * cell);
      const y1 = Math.min(height, (maxY + 1) * cell);

      let ink = 0;
      let mid = 0;
      let total = 0;
      let hLines = 0;
      for (let y = y0; y < y1; y++) {
        let rowInk = 0;
        for (let x = x0; x < x1; x++) {
          const o = (y * width + x) * 4;
          const luma = 0.299 * rgba[o] + 0.587 * rgba[o + 1] + 0.114 * rgba[o + 2];
          if (luma < 195) {
            ink++;
            rowInk++;
          }
          if (luma >= 65 && luma <= 190) mid++;
          total++;
        }
        if (x1 - x0 >= 8 && rowInk / (x1 - x0) >= 0.72) hLines++;
      }
      const inkDensity = ink / Math.max(1, total);
      const midtoneRatio = mid / Math.max(1, total);
      let kind: RestoreLayerKind = 'text';
      if (midtoneRatio >= 0.45) kind = 'photo';
      else if (hLines >= 2 && y1 - y0 >= 16) kind = 'table';
      else if (inkDensity < 0.22) kind = 'diagram';

      regions.push({
        id: 0,
        kind,
        x: x0 / width,
        y: y0 / height,
        width: (x1 - x0) / width,
        height: (y1 - y0) / height,
        inkDensity: Number(inkDensity.toFixed(3)),
        midtoneRatio: Number(midtoneRatio.toFixed(3))
      });
    }
  }

  regions.sort((a, b) => (Math.abs(a.y - b.y) < 0.04 ? a.x - b.x : a.y - b.y));
  return regions.map((r, i) => ({ ...r, id: i + 1 }));
}

export function buildRestoreCliCommand(params: {
  fileName: string;
  sauvola: boolean;
  upscale2x: boolean;
  exportFormat: RestoreExportFormat;
}): string {
  const base = params.fileName.includes('.') ? params.fileName.slice(0, params.fileName.lastIndexOf('.')) : params.fileName;
  const ext = params.exportFormat === 'pdfa-1b' ? 'pdf' : params.exportFormat === 'docx' ? 'docx' : 'md';
  const parts = [`filefusion restore "${params.fileName}" -o "${base}_restored.${ext}"`, `--format ${params.exportFormat}`];
  if (params.sauvola) parts.push('--sauvola');
  if (params.upscale2x) parts.push('--upscale-2x');
  return parts.join(' ');
}
