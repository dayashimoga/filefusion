# Workflow — Subphase Lifecycle (`Stages 13–18`)

Every subphase executes these 7 ordered steps without skipping or batching.

---

## Step 1 — Plan
- Identify the single active subphase ID (`X.Y.Z`), assigned agent, target paths, acceptance criteria, and token/time budget from the roadmap.
- Confirm prerequisite subphases are marked complete in `docs/PROGRESS.md`.

## Step 2 — Load Scoped Context
- Read only the files needed for `X.Y.Z` using bounded line windows.
- Apply [token-guard.md](token-guard.md) before reading large files or invoking broad searches.
- Do not inspect unrelated stages or future subphases.

## Step 3 — Implement
- Make minimal, surgical edits satisfying all acceptance criteria and [../contracts.md](../contracts.md).
- Add targeted unit/widget/integration tests for every new behavior or bug fix.
- Verify no stray files, debug prints, or fake stubs were introduced.

## Step 4 — Run Verification Gate
- Run the applicable Rust, Flutter, and Web verification commands from Contract 3.
- Capture exact pass/fail results concisely (do not dump full logs into context).
- If any check fails, fix and re-run only until clean (respecting the token cap).

## Step 5 — Update `docs/PROGRESS.md`
- Record for `X.Y.Z`:
  - Status (`[x] Completed`)
  - Owner agent
  - Files created/modified
  - Verification Gate output summary
  - Estimated tokens used vs cap & elapsed time
  - Commit SHA (updated immediately after Step 6, or noted cleanly)

## Step 6 — Commit
- Stage only files belonging to `X.Y.Z`.
- Commit using conventional commit format:
  `feat(stage-X.Y.Z): <concise summary>` (or `chore`/`fix`/`docs`).

## Step 7 — Halt & Present Completion Report
Output ONLY this structured report and **STOP**:

1. **Subphase Executed:** `<Stage.Phase.Subphase>` — `<Title>` (`<Active Agent>`)
2. **Files Created / Modified:** Bulleted list of exact paths.
3. **Verification Gate Results:** Pass/Fail summary of Rust / Flutter / Web checks.
4. **Budget Telemetry:** `Estimated Tokens Used / Max Cap` and `Elapsed Time`.
5. **PROGRESS.md Status:** Confirmed updated (`[x] Completed`).
6. **Next Action Gate:** `"Subphase X.Y.Z is complete. Reply 'Proceed to <Next Subphase>' to continue, or provide feedback."`

**NEVER auto-advance to the next subphase.**
