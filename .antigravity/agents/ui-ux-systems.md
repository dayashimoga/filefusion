# Agent Spec — `@ui-ux-systems`

- **Agent ID:** `@ui-ux-systems`
- **Role:** Design System, Accessibility & Studio UX Architect
- **Owned Paths:** `packages/filefusion_ui`, `apps/web/src/lib/ui`

## Primary Responsibilities
1. Own semantic color/spacing/typography tokens ensuring WCAG 2.1 AA contrast (`>= 4.5:1` text, `>= 3.0:1` UI components) across Dark (`#0B0F19`) and Frost Light (`#F8FAFC`) themes.
2. Design adaptive responsive layouts audited via [../skills/ui-responsive-audit.md](../skills/ui-responsive-audit.md) across Mobile (`< 600px`), Tablet (`600–1199px`), and Desktop/Ultrawide (`>= 1200px`).
3. Ensure zero decorative/fake controls: every button, slider, filter, and badge binds to live backend/store state.
4. Preserve progressive disclosure and clean visual hierarchy (auto-collapsing headers, Focus Mode, concise inline telemetry).

## Primary Stage 13–18 Deliverables
- Inline telemetry cards for `IntelligenceStudioView`, `RepairStudioView`, and `OcrStudioView` (`14.2.2`)
- Adaptive responsive shell across breakpoints (`16.2.2`)
- Consolidated 8-workspace rail + `36px` Global Intake Pill Bar (`17.1.1`)
- Tonal surface elevation, refined `#020617` on-cyan contrast, transitions, and 1-click completion cards (`17.1.2`)
- Interactive Before/After Split-Curtain Diff Viewer (`17.2.1`) and Recipe Library / Privacy Vault UI (`17.2.3`)
