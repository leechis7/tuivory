# Validation evidence

[한국어 (default)](README.md) · **English**

Menu rendering and input were checked across 336 combinations of seven SDKs, two UI languages, twelve palettes, and Unicode/ASCII. [TVR-38 verification](tvr38-menu-results.json)

TVR-28 moves these records from root `evidence/` to `docs/evidence/`. Commands, hashes and paths in earlier records describe their original validation environment. Local `bin/validation/`, `bin/releases/` and `bin/worktrees/` data now live under the corresponding `.cache/validation/`, `.cache/releases/` and `.cache/worktrees/` paths; Rust build output uses `.cache/rust/`. For current commands, see [development](../development.en.md) and [unified examples](../examples.en.md).

Distinguish calculations, simulations, and actual terminal observations. Mark unverified items as unverified. Use synthetic data instead of actual hostnames, accounts, passwords, or business data.

## Design-guide regressions after 0.12.6

On 2026-11-21 the working tree based on `e2ab5ae` was checked on Linux ARM64. Go checks read cells after `Show()`, Rust checks read the Ratatui output buffer, and the other SDKs check Canvas or ANSI output. These are local results for this change.

| Area | Behavior and result |
| --- | --- |
| Grid in seven SDKs | Each SDK rendered four focus and range steps across twelve palettes, then a one-column-wide empty cell and an edited cell in monochrome 8-color. All 350 outputs passed. [Shared data](../../design/grid-work-cases.json) · [Monochrome view](../images/grid-range-blackwhite-8-en.png) |
| Tabs and trees | At heights 1, 2, 3 and 5, only the title row accepted a tab drag or drop. Tree checks covered leaves, a zero count, secondary text, selection, focus, horizontal panning through a Korean character and preview rows. [Pointer cases](../../design/drag-cases.json) · [Tree guide](../tree.en.md) |
| Disabled text | Checks inspected foreground, background, weight, Dim and underline on the default and alternate surfaces. C, C++ and Java each passed twelve palettes on four surfaces, for 144 ANSI frames. [Surface cases](../../design/surface-cases.json) |
| Terminal interaction | Python and JavaScript ran from source. Grid, document, syntax, dialog, surface, drag, workspace and tree were exercised in Korean light 16-color, English monochrome 8-color ASCII, and Korean dark True Color. All 48 PTY scenarios passed. |

Brightness on physical terminals with user palettes and fonts was not measured. This records the uncommitted local change before GitHub CI and release.

```text
Rule/component ID:
Guide/theme/adapter version or commit:
Application/widget version, OS/architecture:
Theme, profile, TERM/COLORTERM, library-reported color count:
Terminal/version, local/SSH/tmux path:
ANSI palette (reference/custom/unverified), bold settings:
Window size (columns×rows), font, language:
Initial state and reproduction steps:
Expected / actual result:
Method: palette calculation / widget simulation / actual terminal
Result: pass / fail / unverified, exceptions:
Evidence location, observation date:
```

## Initial case: LazyOra LORA-69

[Investigation](https://github.com/leechis7/lazyora/blob/a38c46ed7f5d85e1fc8f823ef4bfe6fabfdb17f7/docs/audits/lora-69.md) · [Implementation and validation](https://github.com/leechis7/lazyora/blob/a38c46ed7f5d85e1fc8f823ef4bfe6fabfdb17f7/docs/audits/lora-69-implementation.md)

The case compared 67 scenes × 12 combinations × Korean/English × initial/round-trip: 3,216 frames rendered from actual application widgets through tcell simulation. General rules came from theme restoration broken by value substitution, form input colors hiding read-only descriptions, and ANSI Bold reducing selected-cell contrast.

Oracle data types, workers, and database test infrastructure are not copied here. The application-specific capture harness stays in LazyOra. Tuivory provides its own independent playground and bilingual SVG generation through the [playground guide](../playground.en.md), plus executable checks in `tools/smoke_playground.py`. Use the template above for general observations. The LazyOra case is not evidence of actual SecureCRT/MobaXterm user palettes.

## Static distribution

[Go/Rust/CentOS 7.4 validation](static-build.en.md): actual legacy guest kernel, external static hosts, bilingual UI and local ARM64 checks.

## Shared control states, focus and popups

[TVR-8 validation](focus.en.md): shared specifications, twelve palettes, localized PTYs, external static hosts, CentOS 7.4 and localized references. Local validation before publication; remote publication/CI results are recorded separately in TVR-8 comments.

[TVR-9–13 component validation](components.en.md): public APIs, row sources, requests/lifetimes, geometry, localized PTYs and static external hosts.

[TVR-14 overlay boundary validation](overlay-drawing.en.md): shared Go API, actual widgets, output after Show, external static imports, PTYs and limitations.

[0.2.0 release preparation validation](release-0.2.0.en.md): candidate assets, versions/checksums, static builds, external installation and native/legacy-kernel execution.

[TVR-17 grid local validation](../grid-validation.en.md) · [static artifacts, CentOS and source hashes](grid-options-results.json). Working source validated before this local commit; unpublished on GitHub; actual LazyOra integration remains separate.

[TVR-7 boundary validation](component-boundary.en.md): support audit, host composition choices, eight bilingual PTYs, static ELF, default CentOS execution and unchanged default references. Included in this local commit; unpublished on GitHub work.

[TVR-7 shared menu validation](menu.en.md): common hierarchical navigation/caller context, twelve palettes, physical output, bilingual PTYs, isolated imports, static ELF and CentOS. Menu work is uncommitted/unpublished.

[TVR-7 single-border menu follow-up](menu-single-border.en.md): Go/Rust output, PTYs and localized images for menu-only removal of separate focus decoration.

[TVR-7 double area / single menu borders](focus-borders.en.md): Go/Rust active/inactive frames, physical output and localized references.

[TVR-7 component background audit](../background-audit.en.md) · [results JSON](background-audit-results.json): Go/Rust cell comparisons, 16 roles/12 palettes, host context and intentional differences.

[TVR-7 background fix evidence](background-fix.en.md): matrix comparison, surface/contrast APIs, explicit state backgrounds, bilingual design rules and live references.

[Disabled states across twelve palettes](../disabled-states.en.md): no ordinary disabled prefixes, gray/Dim foregrounds, blocked input and localized runnable references.

[TVR-7 disabled-color follow-up](../disabled-states.en.md) · [results JSON](disabled-colors-results.json): no ordinary disabled prefixes, twelve-palette gray/Dim and input exclusions, 104 localized references.

[TVR-20 API lifecycle/overlap](../api-lifecycle.en.md) · [results JSON](api-lifecycle-results.json): ten unreleased deprecations, migration diagnostics/render/input compatibility, paired docs and API-family audit.
