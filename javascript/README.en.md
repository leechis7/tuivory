# Tuivory TypeScript / JavaScript

[한국어 (기본)](README.md) · **English**

The TypeScript / JavaScript SDK provides reusable TUI components, an independent cell buffer, semantic styles and input handling. The host owns screen composition, global focus and application actions.

## Use in an application

This ESM package runs on Node.js 22 or newer and ships JavaScript and TypeScript declarations. The public entry point is `import * as ui from "tuivory"`.

[Download and installation](../docs/installation.en.md) · [Component APIs](../docs/languages.en.md) · [Grid selection and editing](../docs/language-grid.en.md)

## Run the source example

From a repository checkout, run the following commands.

```sh
npm --prefix javascript install
npm --prefix javascript run build
node javascript/examples/catalog.mjs --demo tree --lang en
```

The TypeScript compiler is a development dependency for source builds. Use `--snapshot` for noninteractive output and `--ascii`, `--theme` or `--colors` to compare presentation.

[Examples](../docs/examples.en.md) · [TVR-16](https://leechis7.atlassian.net/browse/TVR-16)
