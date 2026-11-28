# Shared component expansion backlog

[한국어 (default)](components-backlog.md) · **English**

For current package availability see [language support](languages.en.md). The issue states and test results below were recorded at the time of each milestone.

Registered under TVR-7 with user approval following the 2026-10-28 MUI review. Reuse existing Tree/tabs/panels/splits/status/breadcrumbs and distinguish Go styling/example-local behavior from shared public Go/Rust components.

| Order | Issue | Scope | Status |
| --- | --- | --- | --- |
| 1 | [TVR-8](https://leechis7.atlassian.net/browse/TVR-8) | Shared control states, focus and popup foundation | dev implementation/validation complete; PR/CI evidence in Jira |
| 2 | [TVR-9](https://leechis7.atlassian.net/browse/TVR-9) | Inputs/buttons/checks/radios/selects/forms | dev implementation/validation complete; PR/CI evidence in Jira |
| 3 | [TVR-10](https://leechis7.atlassian.net/browse/TVR-10) | Lists/menus/search selection | dev implementation/validation complete; PR/CI evidence in Jira |
| 4 | [TVR-11](https://leechis7.atlassian.net/browse/TVR-11) | Tables/data grid | dev implementation/validation complete; PR/CI evidence in Jira |
| 5 | [TVR-12](https://leechis7.atlassian.net/browse/TVR-12) | Notifications/progress/loading/empty/error views | dev implementation/validation complete; PR/CI evidence in Jira |
| 6 | [TVR-13](https://leechis7.atlassian.net/browse/TVR-13) | Layout/density tokens, badges/chips/help and related components | dev implementation/validation complete; PR/CI evidence in Jira |

Finish implementation, bilingual documentation/images and validation for each stage, report results and request explicit commit/publication approval for that stage. Earlier publication approval does not cover later stages. Do not start another feature branch before finishing the current stage's commit/publication; keep TVR-7 open.

Shared models provide state/event/presentation specifications. Hosts connect validation, search, DB/business actions, clocks, external I/O and terminal lifecycle. Verify static linking, Go/Rust parity, bilingual examples, Unicode/ASCII, color profiles and narrow layouts throughout. Reuse framework behavior and add shared adapters/composition where needed.

References: [MUI components](https://mui.com/material-ui/all-components/), [TextField](https://mui.com/material-ui/react-text-field/), [Dialog](https://mui.com/material-ui/react-dialog/), [MUI X Data Grid](https://mui.com/x/react-data-grid/), [theming](https://mui.com/material-ui/customization/theming/). Adapt web pixels/DOM/shadows/animation to terminal cells/focus/keyboard behavior. Evaluate command palettes as search+list+popup composition; defer image/custom-icon-font dependencies.

Approved stage publication/merges target `dev` only. After all work is complete, a separate user release instruction authorizes `main`, tags and Releases. Do not synchronize main/dev after each stage.

On 2026-10-28 the user explicitly authorized TVR-9 through TVR-13 implementation, commits, publication and individual dev merges in order without further approval prompts. Report each checkpoint; main/tags/Releases still require a separate instruction.

TVR-8–13 public APIs/examples are complete in the dev integration sequence. Historical initial checkpoints above do not imply pending implementation. Main/tags/releases remain separate; application/SSH integration and other languages remain follow-up work.

## TVR-17 grid configuration (0.3.0)

[Shared options/presets](grid.en.md) extend the existing Grid with Go/Rust ranges, original-value copy, numbering, columns, density, status, stale-response protection and identical comparison data. [Local validation](grid-validation.en.md) is separate from GitHub CI/tags and actual LazyOra integration.

## TVR-7 boundary follow-up

Update documentation/examples under the existing TVR-7 epic using the [boundary](component-boundary.en.md) and [current audit](component-audit.en.md). Hosts own screens, global focus/keys and business bindings. Record nested menus as an unimplemented candidate; creating/implementing a new issue is outside this work. Tab overflow and shortcut-help already exist. This correction was committed as 50bf212 and integrated into dev in PR #16; included in 0.3.0 alongside subsequent menus and grid options.

## TVR-7 menu improvement

The user’s subsequent instruction implements [shared menus](menus.en.md) under the existing epic, following the earlier candidate record; no new issue number was created. The library owns hierarchy/back/bar/presentation/internal interaction; hosts own taxonomy/global keys/command execution. Menus were committed as 27e6019 and integrated into dev in PR #16; included in 0.3.0.

0.10.0 TVR-7/18: [responsive Go Modal](modals.en.md) fixes narrow confirmation buttons; [Go/Rust drag and drop](drag-drop.en.md) adds request-only tab/tree moves. Bilingual API/examples/screens and local physical/PTY/consumer checks accompany the implementation. Included in 0.10.0; half-row shadows are dropped.
