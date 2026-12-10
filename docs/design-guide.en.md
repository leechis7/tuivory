# TUI component design guide

[한국어 (기본)](design-guide.md) · **English**

Use this guide to compose Tuivory components or implement them in another language. Each component owns the cells it draws and the input inside its bounds. The host chooses the screen layout, focus order between regions, global shortcuts and application actions. See [language support](languages.en.md) for package and feature availability and [component responsibilities](component-boundary.en.md) for the division of work.

The [0.12.7 release notes](release-0.12.7.en.md) describe how the grid, tabs, trees and disabled text changed.

## Color and surfaces

Dark, light and monochrome are theme choices. The 8-color, 16-color, 256-color and True Color profiles describe terminal capabilities. Choose the two independently. Text and padding follow the surface they are drawn on. Fields, selections and edited cells keep their semantic backgrounds. The reference target for active plain text is 4.5:1. Dark and light 8-color grid ranges use teal with a reference contrast of about 4.40:1. [Terminal profiles](terminal-profiles.en.md) · [Tokens](../design/tokens/README.en.md) · [Palettes and exceptions](../design/themes/README.en.md) · [Surface composition](../design/surfaces.en.md)

## State and focus

Selection identifies the item the user chose. Focus identifies the destination of the next input. Selection and edit cues survive a focus change. Menus show the selected item and open path. Mnemonics appear as `파일(F)` in Korean and <u>F</u>ile in English. Use `menu.surface` for the bar, popup frame and empty space. Menu popups default to double and accept a single border independently of focus (TVR-39 · 0.12.9). Bordered navigation and editing regions show focus with a double border, or a title marker in ASCII. [Focus](focus.en.md) · [Menus](menus.en.md)

Disabled items skip focus, activation and clicks. On the default surface, 8-color profiles use the `Dim` intensity attribute and 16-color or richer profiles use a gray foreground. On other surfaces, apply `Dim` when the final foreground matches ordinary text after contrast correction. Checkboxes, radio buttons and checkable menu items keep their selection markers. [Disabled states](disabled-states.en.md)

## Cell width and layout

Clip Korean text, emoji and combining sequences at grapheme boundaries. Use the same display cells for drawing and pointer hit testing. Repair both horizontal edges when an overlay intersects a wide character. Automatic density reduces spacing below 80 columns. In a narrow dialog, wrap buttons and center each row independently. If height also runs out, keep the focused button visible. [Layout and density](layout.en.md) · [Wide characters and overlays](overlay-drawing.en.md) · [Dialogs](modals.en.md)

Reduce menu-bar gaps before moving whole labels behind the overflow control. Use the same display cells for hit testing. [Menus](menus.en.md)

## Keyboard and mouse

Arrow keys navigate lists and trees, and Enter requests activation. In a tab bar, arrows move the focus candidate and Enter activates it. A drag preview preserves the source, selection and expansion until the host approves the move. Draw the destination marker on its actual background and show `!` for a rejected drop. Cancel an ongoing drag on layout, theme or focus changes. A front modal blocks input behind it and restores focus to its caller on close. [Drag and drop](drag-drop.en.md) · [Layer input](layer-input.en.md)

## Component rules

| Component | What to look for on screen and during input |
| --- | --- |
| [Tree](tree.en.md) | Indent by two cells per level. Draw leaves with `·` or ASCII `.`. Show the name and count first, then the secondary description using `hint`. Use one selection style across the selected row. |
| [Tabs, panels and status](workspace.en.md) | Tabs default to one row. Only the middle title row of a three-row tab accepts clicks and drag starts. Show the active background independently of keyboard focus. Warnings and errors both use `!` in the status bar. If the distinction matters, include “Warning” or “Error” in the host message. |
| [Grid](grid.en.md) | The header covers dividers and unused cells. In dark and light 8-color profiles the header and current cell are blue and the selected range is teal. When the backgrounds match, `>` locates the current cell. Highlighting the current row does not extend a range. A changed cell keeps its `*` independently of the row-gutter marker. |
| [Grid editing and input](grid-workspace.en.md) | Use the same viewport for editor text, mouse input and the real cursor. Hide the cursor for NULL, pending approval or loss of focus. Cells and row numbers select ranges, header dividers resize, and header titles sort or reorder. The host owns permissions, approval and persistence. |
| [Popup shadows](popup-shadows.en.md) | Shadows are optional. When enabled, the default extends one cell right and half a row below. Shadow cells accept no input. The lower corner stays continuous when the host hides the top cap. |

Other controls are covered in the [component patterns](patterns.en.md) and [control specification](../design/controls.en.md).

## Checking a design

Use the same data, perform one action and compare the cells before and after. Check that moving to an empty cell reveals the new position, that a cell immediately outside a range keeps its own style, and that copying returns the raw value without its change marker. Check output cells alongside key and click results. Record reference RGB contrast, renderer output and observations on a real terminal and font separately. [Principles](principles.en.md) · [Output and input results for all seven SDKs](evidence/README.en.md#design-guide-regressions-after-0126)
