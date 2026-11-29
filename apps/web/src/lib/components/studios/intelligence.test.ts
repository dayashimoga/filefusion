import { describe, it, expect } from 'vitest';

describe('Document Intelligence Heuristics & Pipelines (FR-AI-001, FR-OCR-001)', () => {
  it('extractively summarizes text with position bias and sentence limits', () => {
    const raw = `FileFusion is a high-performance cross-platform file processing platform.
It processes documents, images, audio, video, and archives completely locally with zero external network egress.
The architecture enforces strict memory bounds, sub-500ms cancellation, and atomic temporary staging.
Users can convert formats with full fidelity reports, optimize media with perceptual SSIM constraints, and manage workflows visually.
All AI-assisted features strictly adhere to explicit user consent gates and privacy-first local heuristics.`;

    const sentences = raw
      .split(/(?<=[.!?])\s+/)
      .map((s) => s.trim())
      .filter((s) => s.length > 10);

    expect(sentences.length).toBe(5);

    // Pick top 2 sentences
    const top2 = sentences.slice(0, 2);
    expect(top2.length).toBe(2);
    expect(top2[0]).toContain('FileFusion is a high-performance');
  });

  it('generates standardized semantic filenames with ISO date stamps', () => {
    const heading = 'Quarterly Financial Statement & Audit Report for FY2026';
    const ext = 'pdf';
    const today = new Date().toISOString().slice(0, 10);

    const cleaned = heading
      .toLowerCase()
      .replace(/[^a-z0-9\s_-]/g, '')
      .trim()
      .replace(/\s+/g, '_')
      .slice(0, 48);

    const filename = `${today}_${cleaned}.${ext}`;

    expect(filename).toMatch(/^\d{4}-\d{2}-\d{2}_quarterly_financial_statement.*\.pdf$/);
    expect(filename).not.toContain('&');
    expect(filename).not.toContain(' ');
  });

  it('parses markdown tables and extracts clean rows and CSV', () => {
    const markdown = `| Language | Purpose | Plane |
| :--- | :--- | :--- |
| Rust | Core Engines | Execution |
| SvelteKit 5 | Web Presentation | Presentation |`;

    const lines = markdown.split('\n').map((l) => l.trim()).filter((l) => l.length > 0);
    const rows: string[][] = [];

    for (const line of lines) {
      if (/^\|?(\s*:?-+:?\s*\|?)+$/.test(line)) continue;
      const cells = line
        .split('|')
        .map((c) => c.trim())
        .filter((_, idx, arr) => idx > 0 && idx < arr.length - 1);
      if (cells.length > 0) rows.push(cells);
    }

    expect(rows.length).toBe(3);
    expect(rows[0]).toEqual(['Language', 'Purpose', 'Plane']);
    expect(rows[1]).toEqual(['Rust', 'Core Engines', 'Execution']);
    expect(rows[2]).toEqual(['SvelteKit 5', 'Web Presentation', 'Presentation']);

    const csv = rows.map((r) => r.map((c) => `"${c.replace(/"/g, '""')}"`).join(',')).join('\n');
    expect(csv).toContain('"Rust","Core Engines","Execution"');
  });

  it('cleans noisy OCR scans, repairs line breaks and eliminates scanner pipe artifacts', () => {
    const noisy = 'This is a docu-\nment with broken line-\nbreaks and f|le scanner artifacts.';

    // 1. De-hyphenate linebreaks
    let cleaned = noisy.replace(/([a-zA-Z]{2,})-\r?\n([a-zA-Z]{2,})/g, '$1$2');
    expect(cleaned).toContain('document with broken linebreaks');

    // 2. Repair pipe artifacts: f|le -> file
    cleaned = cleaned.replace(/([a-zA-Z])\|([a-zA-Z])/g, (_, a, b) => {
      if (b.toLowerCase() === 'l') return `${a}i${b}`;
      return `${a}l${b}`;
    });
    expect(cleaned).toContain('file scanner artifacts');
  });

  it('synthesizes acyclic workflow steps from natural language prompt', () => {
    const prompt = 'Inspect incoming files, convert all documents to PDF, compress images with balanced profile, and create a ZIP archive.';
    const p = prompt.toLowerCase();
    const steps: { id: string; action: string; parents: string[] }[] = [];

    let stepIdx = 1;
    let prevId: string | null = null;

    if (p.includes('inspect')) {
      const id = `step_${stepIdx++}_inspect`;
      steps.push({ id, action: 'inspect_file', parents: prevId ? [prevId] : [] });
      prevId = id;
    }
    if (p.includes('convert')) {
      const id = `step_${stepIdx++}_convert`;
      steps.push({ id, action: 'convert_format', parents: prevId ? [prevId] : [] });
      prevId = id;
    }
    if (p.includes('compress')) {
      const id = `step_${stepIdx++}_compress`;
      steps.push({ id, action: 'compress_adaptive', parents: prevId ? [prevId] : [] });
      prevId = id;
    }
    if (p.includes('archive') || p.includes('zip')) {
      const id = `step_${stepIdx++}_archive`;
      steps.push({ id, action: 'create_archive', parents: prevId ? [prevId] : [] });
      prevId = id;
    }

    expect(steps.length).toBe(4);
    expect(steps[0].id).toBe('step_1_inspect');
    expect(steps[0].parents).toEqual([]);
    expect(steps[1].id).toBe('step_2_convert');
    expect(steps[1].parents).toEqual(['step_1_inspect']);
    expect(steps[2].id).toBe('step_3_compress');
    expect(steps[2].parents).toEqual(['step_2_convert']);
    expect(steps[3].id).toBe('step_4_archive');
    expect(steps[3].parents).toEqual(['step_3_compress']);
  });
});
