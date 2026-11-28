# Tuivory Python

[한국어 (기본)](README.md) · **English**

The Python SDK provides reusable TUI components, an independent cell buffer, semantic styles and input handling. The host owns screen composition, global focus and application actions.

## Use in an application

Install the wheel on Python 3.11 or newer. Its dependencies are `regex` and `wcwidth`. The public entry point is `import tuivory`.

[Download and installation](../docs/installation.en.md) · [Component APIs](../docs/languages.en.md) · [Grid selection and editing](../docs/language-grid.en.md)

## Run the source example

From a repository checkout, run the following commands.

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install ./python
python3 -m tuivory --demo tree --lang en
```

The example can open a POSIX terminal session. Use `--snapshot` for noninteractive output and `--ascii`, `--theme` or `--colors` to compare presentation.

[Examples](../docs/examples.en.md) · [TVR-15](https://leechis7.atlassian.net/browse/TVR-15)
