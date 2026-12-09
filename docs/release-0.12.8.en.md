# Tuivory 0.12.8 release

[한국어 (기본)](release-0.12.8.md) · **English**

TVR-38 improves menus in all seven SDKs. The menu bar and popup use matching surfaces, with distinct selection and disabled styles across all twelve palettes.

- A Korean label appears as `파일(F)`. English menus underline the matching letter as in <u>F</u>ile. Drawing, click ranges and popup anchors use the same display cells.
- Popups default to a single border, with an optional double border independent of focus. Both styles use ASCII borders in ASCII mode.
- Context menus keep their invocation point while navigating submenus. The host connects actions and restores focus when the popup closes.

Local output and input tests covered 336 combinations. [Menu API](menus.en.md) · [Verification](evidence/tvr38-menu-results.json) · [English menu preview](images/language-python-menu-en.png)

| Language | Installation |
| --- | --- |
| Go | `go get github.com/leechis7/tuivory/go@v0.12.8` |
| Rust | Set the Cargo Git dependency tag to `rust/v0.12.8`. The source archive is `tuivory-0.12.8.crate`. |
| Python | `python -m pip install ./tuivory-0.12.8-py3-none-any.whl` |
| TypeScript/JavaScript | `npm install ./tuivory-0.12.8.tgz` |
| C | Extract `tuivory-c-0.12.8-sdk.tar.gz`, compile `src/tuivory.c` with `-Iinclude`, and link it into your app. |
| C++ | Extract `tuivory-cpp-0.12.8-sdk.tar.gz`, add `include/` to your build path, and include `tuivory.hpp`. |
| Java | Add `tuivory-0.12.8.jar` to your classpath with JDK/JVM 17 or later. |

Download all release files into one directory and run `sha256sum -c SHA256SUMS` to check their integrity. [Downloads](https://github.com/leechis7/tuivory/releases/tag/go/v0.12.8) · [Installation](installation.en.md) · [Source examples](examples.en.md)
