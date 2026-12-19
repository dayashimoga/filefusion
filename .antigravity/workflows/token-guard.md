# Workflow — Token & Context Guard (`Stages 13–18`)

Keep token usage predictable and low-bloat without compromising engineering rigor or test quality.

---

## 1. Complexity Tiers & Calibrated Caps

| Tier | Typical Scope | Max Token Cap (In + Out) | Target Time |
| :--- | :--- | :--- | :--- |
| **S** | Config, docs, governance scaffolds, targeted bugfix | `10,000 – 16,000 tokens` | `10 – 20 min` |
| **M** | Studio view, CLI bridge routing, UI component, test suite | `20,000 – 32,000 tokens` | `25 – 45 min` |
| **L** | FFI native wiring, PDF rasterizer, full multi-OS CI matrix | `36,000 – 52,000 tokens` | `45 – 75 min` |

*Each subphase uses its specific cap from the Stage 13–18 roadmap (e.g., `13.1.1` = `12k tokens / 15 min`).*

## 2. Context Hygiene Rules

1. **Targeted Reads:** Use `StartLine`/`EndLine` windows instead of reading whole multi-thousand-line files. Avoid re-reading files already verified in the current turn.
2. **No Full Lockfile or Log Dumps:** Never read `Cargo.lock`, `pnpm-lock.yaml`, `pubspec.lock`, or full compiler/test logs into context. Summarize counts (`N passed; 0 failed`) and quote only failing lines.
3. **Targeted Edits:** Use surgical `edit_file` replacements rather than rewriting entire source files.
4. **Scoped Verification:** While iterating, run package-scoped checks (`cargo test -p <crate>`, single Flutter test file). Run the full gate once before completion.
5. **Fresh Stage Sessions:** Start a fresh IDE chat at the boundary of each new Stage (14, 15, 16, 17, 18), loading only `.antigravity/rules.md` and `docs/PROGRESS.md` as anchor context.

## 3. Budget Warning & Override Protocol

- **At 80% of Cap:** Tighten reads to exact error lines only, finish current verification, and avoid exploratory refactors.
- **If Cap Would Be Exceeded:** Pause immediately before making further large reads/edits. Report:
  1. Work completed vs remaining
  2. Estimated additional tokens needed
  3. Concrete options (split into a subphase, defer polish to `TODO.md`, or request an explicit cap override).
