# API reference

[한국어 (default)](README.md) · **English**

Go and Rust declarations are generated from source. The guides for the other SDKs cover constructors, state, events, and runnable examples.

- [Go public declarations](go.en.md) · [Styles and palettes](../go-package.en.md)
- [Rust public declarations](rust.en.md) · [Crate features](../../rust/README.en.md)
- [Component APIs for Python, TypeScript/JavaScript, C, C++, and Java](../languages.en.md)
- [Installation by language](../installation.en.md) · [Deprecated APIs and migration](../api-lifecycle.en.md)

## Reading the specification

Declarations specify parameter and return types; the guides below specify allowed values, defaults, errors and state/event behavior. Handle constructor error/Result values. Events request host actions; they do not execute database or business commands. Go views route tview input, while Rust models accept actions and widgets render. Hosts own global keys, cross-component focus and backdrop redraws. Defaults and error policies differ by component.

| Component | Scope |
| --- | --- |
| [Tree](../tree.en.md) | Nodes, selection, expansion, scrolling |
| [Menu](../menus.en.md) | Menu bars and context menus |
| [Workspace](../workspace.en.md) | Tabs, panels, splits, breadcrumbs, status |
| [Focus](../focus.en.md) | States, focus, popups |
| [Forms](../forms.en.md) | Input, validation, submission |
| [Collections](../collections.en.md) | Lists and search pickers |
| [Grid](../grid.en.md) | Tables, editing, range selection |
| [Feedback](../feedback.en.md) | Notices, progress, data states |
| [Layout](../layout.en.md) | Layout, density, badges, shortcut help |
| [Shadows](../popup-shadows.en.md) | Popup shadows, placement, hit areas |
| [Drawing](../overlay-drawing.en.md) | Wide glyphs and region drawing |

Additional references cover [grid editing and host approval](../grid-workspace.en.md), [grid input in the five independent SDKs](../language-grid.en.md), [tab and tree dragging](../drag-drop.en.md), [syntax highlighting](../syntax.en.md), and [single imports and compatibility paths](../ui-facade.en.md).

## Regeneration

Declarations and original comments are generated from source. Update semantic guides in both languages. Rust extraction uses Rust 1.88.0 JSON format 45; RUSTC_BOOTSTRAP below is required only for documentation extraction. Adjust the JSON path when CARGO_TARGET_DIR is customized.

```sh
RUSTC_BOOTSTRAP=1 cargo +1.88.0 rustdoc --manifest-path rust/Cargo.toml --locked --all-features --lib -- -Z unstable-options --output-format json
python3 tools/generate_api_reference.py --rust-json .cache/rust/doc/tuivory.json
python3 tools/generate_api_reference.py --rust-json .cache/rust/doc/tuivory.json --check
python3 tools/check_links.py
```

Underlying Go aliases may show internal package names; applications use public tuivory aliases. Use cargo doc for full Rust trait implementations, including Default and Widget.

```sh
cargo doc --manifest-path rust/Cargo.toml --locked --all-features --no-deps --open
```
