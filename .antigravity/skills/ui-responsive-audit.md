# Skill — `ui-responsive-audit`

**Purpose:** Validate responsive layout integrity, Dark/Light theme parity, WCAG 2.1 AA contrast, and zero fake controls across Flutter (`packages/filefusion_ui`) and Web (`apps/web`).

## Breakpoint Matrix
- **Mobile (`< 600px`):** Single-column layout, 4-tab bottom bar or collapsed rail, modal parameter sheets, zero horizontal `RenderFlex` overflow.
- **Tablet (`600px–1199px`):** Compact `72px` icon rail, adaptive `Wrap` grids, comfortably reachable primary CTAs.
- **Desktop / Ultrawide (`>= 1200px`):** Expanded rail (`240px` or consolidated 8-workspace rail), auto-collapsing studio headers on `<= 1366x768`, split-pane preview/inspector ergonomics.

## Audit Checks
1. **WCAG 2.1 AA Contrast:** Normal text `>= 4.5:1`; large text & UI borders/icons `>= 3.0:1` in both Dark (`#0B0F19` base, `#00F0FF` cyan accent) and Frost Light (`#F8FAFC` base, `#0369A1` accent).
2. **Theme Parity:** Zero hardcoded dark-only or light-only text/background colors that become unreadable when toggling themes.
3. **Real Wiring:** Every button, slider, chip, toggle, and badge connects to real state/backend callbacks; no decorative stubs.
4. **Tests:** Run widget tests at both desktop (`1280x900` / `800x600`) and narrow mobile (`380x760`) viewports, plus `apps/web` `wcag_audit.test.ts` when Web UI changes.
