# Independent-language menus and context menus

[한국어 (기본)](language-menu.md) · **English**

This is work for TVR-15/16/30/31/32. Python, TS/JS, C, C++ and Java implement menus independently, without another Tuivory implementation, FFI/JNI or a subprocess engine. Available in 0.12.0.

## API and ownership

| Feature | Python | TS/JS | C | C++ | Java |
| --- | --- | --- | --- | --- | --- |
| Item/model | `MenuItem`, `Menu` | same | `TuiMenuItem`, `tui_menu_new` | `MenuItem`, `Menu` | `MenuItem`, `Menu` |
| Replace source | `set_items` | `setItems` | `tui_menu_set_items` | `set_items` | `setItems` |
| Open/close | `open/close/back` | same | `tui_menu_open/close/back` | same | same |
| Actions/hits | `handle/click/click_id` | `handle/click/clickId` | `tui_menu_handle/click/click_id` | Python names | TS names |
| Rows/painting | `layout/draw` | same | `tui_menu_layout/draw` | same | same |
| Menu bar | `bar_layout/handle_bar/bar_click/draw_bar` | `barLayout/handleBar/barClick/drawBar` | `tui_menu_bar_layout/handle_bar/bar_click/draw_bar` | Python names | TS names |
| Popup painting | `draw_popup` | `drawPopup` | `tui_menu_draw_popup` | `draw_popup` | `drawPopup` |
| Popup anchor (0.12.8) | `popup_anchor(bar, source)` | `popupAnchor(bar, source)` | `tui_menu_popup_anchor(menu, bar, source)` | `popup_anchor(bar, source)` | `popupAnchor(bar, source)` |
| Placement | `menu_placement` | `menuPlacement` | `tui_menu_placement` | `menu_placement` | `menuPlacement` |

Items have `id/parent/label/secondary/shortcut/mnemonic/icon/ascii_icon/disabled/separator`; Java spells the ASCII icon `asciiIcon`. Sources are copied. Replacement preserves the open path and navigation candidates by stable ID. Removing, reparenting, disabling or removing the children of an open ancestor returns `close`. Invalid replacement preserves the existing model.

IDs must be nonempty, unique and cannot start with `@`. Missing parents, cycles, children of separators and duplicate sibling mnemonics are rejected. Mnemonics are one ASCII letter/digit, compared case-insensitively. Limits are 10,000 items and 32 levels.

Free C models with `tui_menu_free`; free `tui_menu_title` strings with `tui_string_free`. Item, row and event strings are borrowed until the relevant mutation, next layout or destruction. Constructors fail with `NULL`; other failures use `TuiResult` or event `result`. C++ uses values/RAII; other languages use their runtime ownership.

## Interaction and host responsibilities

`open(id, return_id)` opens a menu-bar branch; an empty ID opens the context-menu root. TS/Java spell the argument `returnId`. `handle(action, text, height)` accepts `next/previous/first/last/page_down/page_up`, arrow/Home/End aliases, `activate/right`, `back/left/cancel` and `mnemonic`. Disabled items and separators cannot navigate, click or execute. Submenus include a Back row.

Menus show **selection and open state**, with underlining reserved for inline mnemonics. Menu-bar actions and clicks return `open_request`; the host calls `open` with the actual return target. Activation returns `activate`, item ID and return ID, and closes the menu. Hosts connect business callbacks and [Focus](language-focus.en.md) scopes. Hosts own global F10/Escape policy, the overall screen, menu contents and approval for outside-click dismissal.

The popup painter returns the content rectangle used for hit testing. Padding defaults to one cell and shrinks in tiny allocations. C and Java take an explicit padding argument. Menu roles, localized mnemonics and the optional double border are available in 0.12.8 in all five SDKs. Packages through 0.12.7 use the original colors, spaced mnemonics and single border.

SDK | Opt in to a single popup border
--- | ---
Python | `menu.draw_popup(canvas, area, title, border="single")`
TypeScript / JavaScript | `menu.drawPopup(canvas, area, title, 1, false, "single")`
C | `tui_menu_draw_popup_with_border(menu, canvas, area, title, 1, false, TUI_MENU_BORDER_SINGLE, &content)`
C++ | `menu.draw_popup(canvas, area, title, 1, false, MenuBorder::Single)`
Java | `menu.drawPopup(canvas, area, title, 1, false, MenuBorder.SINGLE)`

Version 0.12.9 defaults to double. Pass an explicit single border to retain the 0.12.8 appearance. The glyph setting affects the frame only. Both weights use ASCII borders in ASCII mode. The menu fills blank cells and separates normal, selected and disabled items with shared roles. Anchor a bar popup to the current item’s cell range and a context popup to its invocation point. [Menu behavior](menus.en.md) · [Optional shadows](language-popups.en.md)

Placement prefers below the anchor, flips above when needed and clamps to the viewport. After resizing, use the latest returned content rectangle for hits. Long labels use `~` ellipsis; shortcuts and submenu indicators align right. The menu bar provides overflow arrows and keeps its candidate visible.

On narrow terminals, the menu bar first reduces inter-item space to one column. If the full labels still do not fit, the remaining items move into the `>` menu as a group. A click on `>` or the bar action `overflow` returns `open_request` with ID `@overflow`. Pass that ID to the existing `open` call with the actual caller ID. The SDK lists the hidden items in source order. The host still assigns popup geometry using the bar anchor and draws the popup. Widening the terminal restores normal spacing and order. An already open overflow popup retains the items it was opened with until dismissal or a source update. The examples bind `>` to the same bar action. This behavior is available from 0.12.9.

Read `overflow_opened` (Python), `overflowOpened` (TS/JS), `tui_menu_overflow_opened` (C), `overflow_opened()` (C++), or `overflowOpened()` (Java) to label the open overflow popup.

## Examples and validation

Use `--demo menu` or `--demo context-menu` in each integrated example. Shared options are `--lang ko|en --theme dark|light|blackwhite --colors 8|16|256|truecolor --ascii`. Python/JS/C/C++ hosts connect F10 toggle, Shift+F10, a context popup at the right-click position, arrows, Enter and Escape. Java uses ordinary JVM line commands: `down`, `activate`, `cancel`, `f10`, `context 52 14`, `insert Z`, `quit`, followed by Enter. Java line input is not claimed as raw mouse support.

The menu and context-menu examples use the default double border. The `+` marks the popup anchor. While open, the host blocks background editor input/clicks; closing restores its real cursor. Wide-character background text is database-free fixture data that exercises both popup edges.

Validation covers [shared cases](../design/menu-cases.json), atomic invalid updates, narrow rows/bars/placement, 12 palettes, C/C++ memory checks, isolated static SDK/JAR/wheel/npm consumers and actual PTY output. [Evidence](evidence/language-menu-results.json) distinguishes local checks, CI, dev merges and product publication.

The C, C++ and Java screenshots predate the disabled item color change. The Python and JavaScript menu bar screenshots show the current color in the open menu. [Disabled state guide](disabled-states.en.md)

| Language | Menu bar and popup | Context menu |
| --- | --- | --- |
| Python | ![Python menu](images/language-python-menu-en.png) | ![Python context menu](images/language-python-context-menu-en.png) |
| JavaScript | ![JS menu](images/language-javascript-menu-en.png) | ![JS context menu](images/language-javascript-context-menu-en.png) |
| C | ![C menu](images/language-c-menu-en.png) | ![C context menu](images/language-c-context-menu-en.png) |
| C++ | ![C++ menu](images/language-cpp-menu-en.png) | ![C++ context menu](images/language-cpp-context-menu-en.png) |
| Java | ![Java menu](images/language-java-menu-en.png) | ![Java context menu](images/language-java-context-menu-en.png) |

[Independent languages](languages.en.md) · [API](api/README.en.md) · [Examples](examples.en.md)
