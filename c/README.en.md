# Tuivory C

[한국어 (기본)](README.md) · **English**

The C SDK provides reusable TUI components, an independent cell buffer, semantic styles and input handling. The host owns screen composition, global focus and application actions.

## Use in an application

Compile the C11 SDK’s `src/tuivory.c` with `-Iinclude` and link the object into your app. Use `ar` to archive it as a static library. The public entry point is `#include "tuivory.h"`.

[Download and installation](../docs/installation.en.md) · [Component APIs](../docs/languages.en.md) · [Grid selection and editing](../docs/language-grid.en.md)

## Run the source example

From a repository checkout, run the following commands.

```sh
make build-c
./bin/c/tuivory-linux-* --demo tree --lang en
```

Navigate the tree example with `w/s/a/d` and Enter. Use `--snapshot` for noninteractive output and `--ascii`, `--theme` or `--colors` to compare presentation.

[Examples](../docs/examples.en.md) · [TVR-30](https://leechis7.atlassian.net/browse/TVR-30)
