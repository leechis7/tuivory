# Tuivory C++

[한국어 (기본)](README.md) · **English**

The C++ SDK provides reusable TUI components, an independent cell buffer, semantic styles and input handling. The host owns screen composition, global focus and application actions.

## Use in an application

Add the C++17 SDK’s `include/` directory to the app’s header search path. The header package is independent of Tuivory C. The public entry point is `#include "tuivory.hpp"`.

[Download and installation](../docs/installation.en.md) · [Component APIs](../docs/languages.en.md) · [Grid selection and editing](../docs/language-grid.en.md)

## Run the source example

From a repository checkout, run the following commands.

```sh
make build-cpp
./bin/cpp/tuivory-linux-* --demo tree --lang en
```

Navigate the tree example with `w/s/a/d` and Enter. Use `--snapshot` for noninteractive output and `--ascii`, `--theme` or `--colors` to compare presentation.

[Examples](../docs/examples.en.md) · [TVR-31](https://leechis7.atlassian.net/browse/TVR-31)
