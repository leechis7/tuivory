# Tuivory Rust package

[한국어 (default)](README.md) · **English**

TVR-7 in 0.11.0: [grid editing and data work](../docs/grid-workspace.en.md). Extends `grid::Grid / GridWidget` and shared input; view state supports serde.

**Do not use 0.10.1:** [Withdrawal and upgrade](../docs/withdrawn-versions.en.md). Use 0.10.2 or later.

**0.10.2 TVR-29:** [Compact popup shadows](../docs/popup-shadows.en.md) use one cell right and half a row down; preserve borders and the off default.

0.10.0 TVR-18: [opt-in Go/Rust tab/tree drag and drop](../docs/drag-drop.en.md), immutable host-approved movement requests, captured outside input, cancellation and keyboard alternatives. Available starting with 0.10.0.


**0.9.1 TVR-27:** [Unified example executables](../docs/examples.en.md) provide one file per language, built only for the current Linux host architecture. Select examples with `--demo tree`, `--demo menu`, `--demo syntax`, etc.

**0.9.0 TVR-24:** [optional Oracle SQL/PLSQL analysis, common tokens and editor migration](../docs/syntax.en.md). Go uses one root import; Rust opts in with syntax-sql.

[Public API reference](../docs/api/rust.en.md)

The library owns component rendering/internal interaction; hosts own real screens, global keys, cross-component focus and business bindings. Examples are optional compositions, not required screen templates. [Component/application boundary](../docs/component-boundary.en.md).

Crate version **0.12.9** matches root `VERSION`. Use Git tag `rust/v0.12.9`. [Release guide](../docs/release-0.12.9.en.md).

The package provides shared component models, candidate-token/style core, optional Ratatui renderers and database-free interactive examples. The default core requires Rust 1.85+ (verified with 1.85.1); the Ratatui 0.30.2 adapter and Crossterm 0.29 example require Rust 1.88+ (verified with 1.88.0). The core and adapter do not depend on Go, terminal I/O, or databases.

## Usage

Version 0.12.9 is distributed through Git tag `rust/v0.12.9`, not crates.io. Use a Git dependency or a local path to rust/:

```toml
[dependencies]
tuivory = { git = "https://github.com/leechis7/tuivory", tag = "rust/v0.12.9" }
# Add features = ["ratatui"] for the optional adapter.
```

```toml
[dependencies]
tuivory = { path = "/path/to/tuivory/rust" }
```

```rust
use tuivory::{Color, ColorProfile, Theme, TokenDocument};

fn main() -> Result<(), tuivory::Error> {
    let document = TokenDocument::candidate()?;
    let palette = document.palette(Theme::Dark, ColorProfile::Indexed256)?;
    let selection = palette.style("selection")?;
    assert!(matches!(selection.foreground, Color::Indexed(_)));
    Ok(())
}
```

## Available scope

- `Theme`: dark/light/blackwhite. `ColorProfile`: 8/16/256/truecolor.
- `profile_for_colors(count, limited)`: selects from host-reported capability with the same thresholds as Go; it does not detect the terminal.
- `TokenDocument::candidate()`: loads shared JSON embedded in the crate.
- `TokenDocument::from_json()`: validates format, roles, profiles, color ranges, reference RGB, weight, fields, and duplicate keys.
- `tokens()`: independent raw palette. `palette()` and `style(role)`: foreground/background/weight values preserving ANSI indices versus RGB.
- Version 0.12.9 supplies 22 roles in each of the twelve palettes. The new roles are `menu.surface`, `menu.selection`, and `menu.disabled`. Older custom palettes use the ordinary surface, selection, and disabled text on the menu surface as fallbacks.

Shared candidate JSON is distinct from the actual LazyOra-derived Go styles. This crate does not claim parity with the entire Go widget styler. The host owns data, focus, selection, scrolling, and events. Shared complex components such as trees and tabs belong to TVR-7; actual LazyBeaver application integration has not been validated.

The default [playground](../docs/rust-playground.en.md) uses an example-only Go palette copy to align its screens and controls with Go. This does not change the SDK default palette.

## Ratatui integration

Enable the optional feature with Rust 1.88+. Default features have no framework dependency. The `ratatui` feature does not force a terminal backend.

```toml
[dependencies]
tuivory = { path = "/path/to/tuivory/rust", features = ["ratatui"] }
ratatui = { version = "0.30.2", default-features = false }
```

```rust
use tuivory::{ColorProfile, Theme};
use tuivory::ratatui::Styles;

fn main() -> Result<(), tuivory::Error> {
    let styles = Styles::new(Theme::Dark, ColorProfile::Indexed256)?;
    let selection = styles.role("selection")?;
    let panel = styles.block("Panel", true)?;
    Ok(())
}
```

`Styles::from_palette()` accepts a validated custom palette. `role()` returns a Ratatui Style; `block(title, focused)` applies role colors and double borders when focused. Core Color/Style `Into` conversions preserve ANSI indices, RGB, and bold. Replace Styles on theme changes while retaining host widget state.

The original [playground](../docs/rust-playground.en.md) controls are host implementations. The 0.2.0 source separately provides forms/collections/grid/feedback/layout models and public Ratatui widgets; see the [catalog and APIs](../docs/release-0.10.2.en.md).

## Example and validation

Run from the repository root. The example prints JSON without ANSI control codes or terminal configuration changes.

```sh
cargo run --manifest-path rust/Cargo.toml --locked --example tokens -- dark 256
make test-rust
make check-rust
make check-rust-consumers
python3 tools/check_rust_module.py
```

Run adapter and interactive checks separately with Rust 1.88+:

```sh
make test-rust-ui check-rust-ui
python3 tools/check_rust_module.py --ratatui
make run-rust ARGS="--lang en"
make build-rust
./bin/rust/tuivory-linux-arm64 --lang en
```

`make build-rust` produces one unified static executable matching the host architecture, using the matching musl standard library and bundled rust-lld without mandatory native runtime dependencies. [Build and demo selection](../docs/examples.en.md) · [Static distribution](../docs/static-build.en.md).

`make check-rust-consumers` compares Go/Python/Node.js/Rust against the shared tokens and requires those tools. `make check-consumers` retains the existing Go/Python/Node.js check. Install format/lint components with `rustup component add rustfmt clippy`.

The isolated check copies only rust/, builds a Cargo package, then builds/runs an external path-dependent project against that package. `--ratatui` also checks TestBackend rendering in the external project. This does not validate crates.io downloads. Validation executables stay in temporary directories. Local state/rendering checks and Korean/English PTY startup, Ctrl+Q exit, and screen restoration passed; remote terminals and GitHub CI have not been run.

Shared sources live in [design/tokens](https://github.com/leechis7/tuivory/blob/main/design/tokens/README.en.md). `src/data/candidate.json` is generated by `python3 tools/export_tokens.py`; do not edit it manually. `include_str!` bundles it so external Rust projects need neither design/ nor generation tools.

Cargo version 0.12.9 retains `publish = false` for Git distribution. It is not published to crates.io. [License](LICENSE) · [Origin notice](NOTICE.en.md)

## Shared Tree

`tuivory::tree::{Tree, TreeNode, TreeState, TreeAction, TreeEvent}` works without a framework on Rust 1.85+. Optional `tuivory::ratatui::TreeWidget` requires Rust 1.88+. It shares stable-ID expansion, selection, scroll, and event handling rules with Go and renders icons, secondary text, counts, and Unicode/ASCII alternatives. [Tree guide](../docs/tree.en.md) · [Support audit](../docs/component-audit.en.md). Run `make run-tree-rust ARGS="--lang en"` from the root. These TVR-7 changes are included in `rust/v0.5.0`.

## Shared workspace components

The [tabs, panels, splitters, status, and breadcrumbs guide](../docs/workspace.en.md) documents public Go/Rust APIs and shared control/color/state principles. Run database-free bilingual integrated examples with `make run-workspace-go ARGS="--lang en"` or `make run-workspace-rust ARGS="--lang en"` from the root. These APIs are included in `go/v0.5.0` and `rust/v0.5.0`; CI evidence and actual application integration are distinguished in [work tracking](https://leechis7.atlassian.net/browse/TVR-7).

## Shared control states and focus

Version 0.5.0 `interaction::{ControlState, FocusTarget, FocusStack}` and Ratatui `Styles::control` are available. See the [shared specification and localized examples](../docs/focus.en.md); run `make run-focus-rust ARGS="--lang en"` from the root. These APIs are included in rust/v0.5.0.

[TVR-9: Inputs and forms](../docs/forms.en.md): `Form / FormField / FormWidget`. Public Go/Rust APIs and localized hosts; included in 0.2.0.

[TVR-10: Lists, menus and search selection](../docs/collections.en.md): `ListModel / SearchPicker / ListWidget / SearchPickerWidget`. Public Go/Rust APIs and localized hosts; included in 0.2.0.

[TVR-11: Tables and data grid](../docs/grid.en.md): `Grid / GridSource / GridWidget`. Public Go/Rust APIs and localized hosts; included in 0.2.0.

[TVR-12: Notices, progress and data states](../docs/feedback.en.md): `NoticeQueue / Progress / DataState`. Public Go/Rust APIs and localized hosts; included in 0.2.0.

[TVR-13: Layout, density and supporting components](../docs/layout.en.md): `SpacingTokens / StackLayout / Badge / Chip / Help`. Public Go/Rust APIs and localized hosts; included in 0.2.0.

[TVR-17 grid options](../docs/grid.en.md): simple/data presets, ranges, column configuration, status, response generations and a five-row comparison. Included in 0.5.0 and later.

[Shared menus](../docs/menus.en.md): Go/Rust hierarchy, bar/back navigation, shortcuts/disabled state, popup/caller-context requests and bilingual database-free hosts. Included in 0.5.0.

Starting with 0.12.8, set `menu.popup_border = tuivory::menu::MenuPopupBorder::Double` to request a double border independently of input focus. Version 0.12.9 defaults to double. Choose `MenuPopupBorder::Single` for a single border. ASCII mode uses `+-|` for either setting. Korean mnemonics appear as `파일(F)`, and matching English letters are underlined as in <u>F</u>ile. Use `menu.popup_anchor(bar, source)` to align a bar popup with its visible root item and keep a context menu at its source when opening a submenu. [Menu presentation rules](../docs/menus.en.md).

Version 0.5.0 TextOnSurface / Styles::text_on_surface and ControlStyleOnSurface / Styles::control_on_surface bind plain text to its real surface and correct contrast. Preserve original tokens/raw styles and explicit state/custom backgrounds. [Bilingual surface design guide](../design/surfaces.en.md).

[Disabled states across twelve palettes](../docs/disabled-states.en.md): no ordinary disabled prefixes, gray/Dim foregrounds, blocked input and localized runnable references.

[API lifecycle, deprecation and migration](../docs/api-lifecycle.en.md) · [Public API overlap audit](../docs/api-overlap-audit.en.md): document targets, replacements and first-release/removal plans.

TVR-19 in 0.5.0 adds optional popup shadows, disabled by default: `off/auto/solid/dim`, placement including the full footprint, card-only hit testing and wide-glyph boundary protection. Hosts own backdrop redraws and opening/closing. [APIs, runnable examples and 12-palette views](../docs/popup-shadows.en.md).

0.6.0 TVR-22–25 adds borderless Surface, standalone/secret controls, text editing/viewing and row/column/grid/layer containers. [Usage, source availability and examples](../docs/controls.en.md).

0.7.0 TVR-26 adds SDK-only Go/Rust UI composition, shared input/byte-span conversion and terminal lifetime. [API mappings, examples and availability](../docs/ui-facade.en.md).

0.9.2 also improves dark/8 SQL highlighting with seven foreground/attribute combinations shared by Go/Rust, retaining >=4.5:1 reference text contrast. [Rules and terminal limitations](../docs/syntax.en.md).

Use Go NewCursorScreen/NewGridView or Rust GridWidget::render_frame to display the [real grid editor cursor](../docs/grid-workspace.en.md). These APIs are available from 0.11.1.
