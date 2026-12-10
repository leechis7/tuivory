# Tuivory 0.12.9 release

[한국어 (기본)](release-0.12.9.md) · **English**

TVR-39 makes the menu bar adapt to narrow windows in all seven SDKs. The bar first reduces gaps to one column, then moves whole labels into the right-edge `>` menu. Widening the window restores the original spacing and order.

- Open `>` by mouse or keyboard. Hosts pass its `@overflow` open request to the existing menu model with the caller ID.
- Menu, context, and overflow popups use a double border by default. A single border remains available as an explicit option.
- Go tests replayed the LazyOra labels while resizing. At 60 English columns, `Help` fits with compact spacing. At 52 columns, both keyboard and mouse reach it through overflow.

[Menu API](menus.en.md) · [Verification](evidence/tvr39-menu-overflow-results.json) · [Overflow preview](images/menu-overflow-en.png)

| Language | Installation |
| --- | --- |
| Go | `go get github.com/leechis7/tuivory/go@v0.12.9` |
| Rust | Set the Cargo Git dependency tag to `rust/v0.12.9`. The source archive is `tuivory-0.12.9.crate`. |
| Python | `python -m pip install ./tuivory-0.12.9-py3-none-any.whl` |
| TypeScript/JavaScript | `npm install ./tuivory-0.12.9.tgz` |
| C | Extract `tuivory-c-0.12.9-sdk.tar.gz`, compile `src/tuivory.c` with `-Iinclude`, and link it into your app. |
| C++ | Extract `tuivory-cpp-0.12.9-sdk.tar.gz`, add `include/` to your build path, and include `tuivory.hpp`. |
| Java | Add `tuivory-0.12.9.jar` to your classpath with JDK/JVM 17 or later. |

Download all release files into one directory and run `sha256sum -c SHA256SUMS` to check their integrity. [Downloads](https://github.com/leechis7/tuivory/releases/tag/go/v0.12.9) · [Installation](installation.en.md) · [Source examples](examples.en.md)
