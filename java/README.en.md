# Tuivory Java

[한국어 (기본)](README.md) · **English**

The Java SDK provides reusable TUI components, an independent cell buffer, semantic styles and input handling. The host owns screen composition, global focus and application actions.

## Use in an application

Compile using JDK 17 or newer and run on JVM 17 or newer. Add the release JAR to the application classpath. The public entry point is `import static io.tuivory.Tuivory.*;`.

[Download and installation](../docs/installation.en.md) · [Component APIs](../docs/languages.en.md) · [Grid selection and editing](../docs/language-grid.en.md)

## Run the source example

From a repository checkout, run the following commands.

```sh
make build-java
java -jar .cache/packages/java/tuivory-0.12.9.jar --demo tree --lang en
```

The default example accepts a command followed by Enter. The optional POSIX raw session uses the system’s `stty` and `/dev/tty`. Use `--snapshot` for noninteractive output and `--ascii`, `--theme` or `--colors` to compare presentation.

[Examples](../docs/examples.en.md) · [TVR-32](https://leechis7.atlassian.net/browse/TVR-32)
