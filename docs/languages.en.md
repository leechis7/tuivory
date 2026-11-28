# Independent language support

[한국어 (기본)](languages.md) · **English**

Python, TypeScript/JavaScript, C, C++ and Java packages have been available since 0.12.0. The [installation guide](installation.en.md) lists the current release packages.

## Independence and availability

Each language implements its own models, state and drawing. There is no FFI/JNI, shared native engine or subprocess calling another Tuivory language implementation. C++ does not link Tuivory C. Only common design/Unicode/palette data, specifications, fixtures and build-time tools are shared. TypeScript/JavaScript use one TS implementation emitting JS and declarations.

The first verification unit covers installation/import/include, 12 embedded palettes, semantic states, cell buffers/panels and Tree. Trees provide stable IDs, contiguous parent-first preorder with a 128-level limit, expansion, selection, scrolling, horizontal panning, action routing and coordinate-based clicks. Hosts replace Trees when data changes, reconnect state and choose application composition, global keys, cross-component focus, terminal lifecycle and business I/O.

| Language | One public entry point | Package | Current adapter scope |
| --- | --- | --- | --- |
| [Python](../python/README.en.md) | `import tuivory` | Normal wheel/sdist, Python 3.11+, regex/wcwidth | Independent canvas, opt-in POSIX session, bilingual source execution |
| [TypeScript/JavaScript](../javascript/README.en.md) | `import * as ui from 'tuivory'` | ESM npm package, JS and declarations, Node.js 22+ | Independent canvas, Node TerminalIO and TTY example |
| [C](../c/README.en.md) | `#include "tuivory.h"` | C11 source and header SDK for static linking | Independent canvas, optional POSIX Terminal and example |
| [C++](../cpp/README.en.md) | `#include "tuivory.hpp"` | Independent C++17 header package | Independent canvas, optional POSIX Terminal and RAII example |
| [Java](../java/README.en.md) | `import static io.tuivory.Tuivory.*;` | Java 17 JAR, no JNI | Independent canvas, line-input example, optional POSIX Terminal (stty) |

## Component APIs

| Area | Available API | Specification |
| --- | --- | --- |
| Workspace | Tree, Tabs, panels, splits, paths, status | [API](language-workspace.en.md) |
| Text | Text, real cursor, source ranges | [API](language-text.en.md) |
| Forms and controls | Form, Field, choices, disabled states | [API](language-forms.en.md) |
| Focus scopes | Focus, popup blocking, restoration | [API](language-focus.en.md) |
| Collections | List, SearchPicker | [API](language-collections.en.md) |
| Menus | Hierarchy, menu bar, context menu | [API](language-menu.en.md) |
| Feedback | NoticeQueue, Progress, DataState | [API](language-feedback.en.md) |
| Layout and supporting components | Spacing, stacks, Badge, Chip, Help | [API](language-layout.en.md) |
| Containers and cell copying | Container, virtual children, Canvas copy | [API](language-containers.en.md) |
| Surfaces and styles | Surface, semantic text on actual backgrounds | [API](language-surfaces.en.md) |
| Popups and dialogs | Shadow, Dialog | [API](language-popups.en.md) |
| Documents | TextDocument, markup, highlight ranges | [API](language-documents.en.md) |
| Syntax | SQLAnalyzer, optional analyzer binding | [API](language-syntax.en.md) |
| Data grids | Virtual data, edits, paste, pointer ranges, views | [API](language-grid.en.md) |
| Drag and drop | DragState, move requests, host approval | [API](language-drag.en.md) |
| Input and terminals | InputDecoder, optional Terminal | [API](language-terminal.en.md) |

Each specification states concrete APIs, ownership, host responsibilities and verification. The catalog includes Grid pointer interactions.

## How this relates to Go and Rust

The common design covers the component areas above. API names, ownership, rendering adapters and terminal sessions follow each language. The independent packages return component events and draw to their own Canvas; Go tview views and Rust Ratatui widgets are specific to those implementations.

The independent Grid offers on-demand `find`, per-cell edited state and in-memory view snapshots. Two confirmed gaps in the five independent packages are persistent Grid search highlighting and the separate edited row marker callback. Go and Rust provide both. See the [Grid specification](language-grid.en.md) for the behavior available now.

## API use

```python
import tuivory as ui
model = ui.Tree([ui.Node("root", "Workspace"), ui.Node("child", "Child", parent="root")])
model.handle("right", height=10)
canvas = ui.Canvas(40, 10, ui.Palette("dark", "8"))
model.draw(canvas, ui.Rect(0, 0, 40, 10))
output = canvas.ansi()  # The host chooses output and terminal lifecycle.
```

```javascript
import * as ui from 'tuivory';
const tree = new ui.Tree([{id:'root',name:'Workspace'},{id:'child',parent:'root',name:'Child'}]);
tree.handle('right', 10);
const canvas = new ui.Canvas(40, 10, new ui.Palette('dark', '8'));
tree.draw(canvas, ui.rect(0, 0, 40, 10));
```

```c
#include "tuivory.h"
/* Inside a function: Tree creation copies input strings. */
TuiNode nodes[] = {{.id="root", .name="Workspace"}, {.id="child", .parent="root", .name="Child"}};
TuiTree *tree = tui_tree_new(nodes, 2);
/* Check for NULL before use. */
tui_tree_free(tree);
```

```cpp
#include "tuivory.hpp"
tuivory::Tree tree({{"root", "Workspace"}, {"child", "Child", "root"}});
tree.handle("right", 10);
```

```java
import static io.tuivory.Tuivory.*;
// Inside a method
var tree = new Tree(java.util.List.of(new Node("root", "Workspace"), new Node("child", "Child", "root")));
tree.handle("right", 10);
```

Tree actions are `up/down/left/right/home/end/page_up/page_down/pan_left/pan_right/toggle/activate`. Events return `select/expand/collapse/activate` and a stable ID, or an empty event if unchanged. Click coordinates are relative to the inner Tree viewport. Changing theme/profile means drawing the same model with a new canvas/palette, preserving selection, expansion and scrolling.

Trees show the name and optional count before the secondary hint. The selected row keeps the selection style across its full width. [Tree presentation and scrolling](tree.en.md)

C copies inputs and uses `tui_tree_free`, `tui_canvas_free` and `tui_string_free`. Event IDs remain valid until Tree destruction; returned output strings belong to the caller. C++ uses values/RAII, while Python/JS/Java use their own runtime ownership. Concurrent model mutation is unsupported: serialize through the host event loop.

Drawing clips by grapheme, repairs wide glyphs intersecting either horizontal overlay edge and preserves outside styles. ANSI output sanitizes literal control characters and uses cursor position/visibility without forcing shape/blink modes. Actual fonts, terminals and Unicode versions can disagree on width; physical-client validation is distinct from model/PTY checks.

## Building and testing from source

Python and JavaScript examples run from source. To build an example explicitly, use the language’s build target in the [examples guide](examples.en.md). C and C++ target the current Linux host and place one executable per language in `bin/<language>/`. Python, JavaScript and Java use their own runtimes.

The original SDK checks covered shared Tree and state behavior, 12 palettes, CJK and emoji at wide-glyph boundaries, and installation and linking in external applications. [Initial SDK validation record](evidence/language-foundation-results.json)

[Python TVR-15](https://leechis7.atlassian.net/browse/TVR-15) → [TS/JS TVR-16](https://leechis7.atlassian.net/browse/TVR-16) → [C TVR-30](https://leechis7.atlassian.net/browse/TVR-30) → [C++ TVR-31](https://leechis7.atlassian.net/browse/TVR-31) → [Java TVR-32](https://leechis7.atlassian.net/browse/TVR-32).

## Tree references

These dark, True Color images come from the example hosts’ ANSI buffers. The Python and JavaScript captures below use the updated Tree renderer.

![Python Tree](images/language-python-tree-en.png)

![JavaScript Tree](images/language-javascript-tree-en.png)

**Earlier C, C++ and Java captures. The leaf markers and row styling predate this correction.**

![C Tree](images/language-c-tree-en.png)

![C++ Tree](images/language-cpp-tree-en.png)

![Java Tree](images/language-java-tree-en.png)

Native C/C++/Java style colors encode RGB as `0x1000000 | RRGGBB`; other values are ANSI indices 0–255. Python/TS use `#RRGGBB` strings or decimal index strings. The canvas handles this conversion internally. Unicode width cases explicitly cover emoji modifiers, flags, combining marks, Hangul Jamo and presentation selectors.

## Release packages and local installation checks

GitHub Release 0.12.7 provides the Python wheel and sdist, npm tarball, C source and header SDK, C++ header SDK and Java JAR. Download the packages and `SHA256SUMS` from the release page. [Release assets](https://github.com/leechis7/tuivory/releases/tag/go/v0.12.7) · [Installation](installation.en.md)

To test locally built Python and npm packages in isolated environments, activate a Python virtual environment and run the following commands from the repository root.

```sh
python -m pip install build
python -m build python --outdir .cache/packages/python
python -m pip download --only-binary=:all: --dest .cache/packages/python/deps regex wcwidth
npm --prefix javascript install
npm --prefix javascript run build
mkdir -p .cache/packages/javascript
NPM_CONFIG_CACHE="$PWD/.cache/npm" npm pack ./javascript --pack-destination .cache/packages/javascript
python tools/check_runtime_languages.py
```
