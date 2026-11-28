# Tuivory 0.12.7 release

[한국어 (기본)](release-0.12.7.md) · **English**

All seven SDKs now share the same rules for the current grid cell, tab input, tree hierarchy and disabled text. [Design guide](design-guide.en.md)

- **Grids** distinguish the current row from a selected range. When the active cell and the range have the same background, as in monochrome 8-color mode, `>` identifies the active cell. Row edits put `*` beside the row number. Cell edits put `*` beside the value. In a one-column-wide edited cell, `*` takes priority. Copying returns the original value. [Grid guide](grid.en.md)
- **Tabs** accept clicks, drag starts, drops and drag-edge scrolling on the visible title row. The title is on the first row at heights one and two, and the second row at heights three and above. [Tab guide](workspace.en.md#tabs)
- **Trees** mark leaves with `·` or ASCII `.`. The name and count precede the secondary description in both the tree and its drag preview. Horizontal panning through a wide character preserves the alignment of subsequent text. [Tree guide](tree.en.md)
- **Disabled text** uses `Dim` on the default 8-color surface and a gray foreground at 16 colors and above. If contrast correction on another background produces the same foreground as the body or the surface, the renderer applies `Dim`. [Disabled states](disabled-states.en.md)

Local checks covered 350 grid outputs, 144 disabled-color frames in C, C++ and Java, and 48 Korean and English terminal interaction scenarios in Python and JavaScript. [Verification results](evidence/README.en.md#design-guide-regressions-after-0126)

| Language | Installation |
| --- | --- |
| Go | `go get github.com/leechis7/tuivory/go@v0.12.7` |
| Rust | Set the Cargo Git dependency tag to `rust/v0.12.7`. The source archive is `tuivory-0.12.7.crate`. |
| Python | `python -m pip install ./tuivory-0.12.7-py3-none-any.whl` |
| TypeScript/JavaScript | `npm install ./tuivory-0.12.7.tgz` |
| C | Extract `tuivory-c-0.12.7-sdk.tar.gz`, compile `src/tuivory.c` with `-Iinclude`, and link it into your app. |
| C++ | Extract `tuivory-cpp-0.12.7-sdk.tar.gz`, add `include/` to your build path, and include `tuivory.hpp`. |
| Java | Add `tuivory-0.12.7.jar` to your classpath with JDK/JVM 17 or later. |

Download all release files into one directory and run `sha256sum -c SHA256SUMS` to check their integrity. [Downloads](https://github.com/leechis7/tuivory/releases/tag/go/v0.12.7) · [Installation](installation.en.md) · [Source examples](examples.en.md)
