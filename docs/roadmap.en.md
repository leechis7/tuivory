# Roadmap

[한국어 (default)](roadmap.md) · **English**

## Product goal and boundary

Tuivory is a **TUI component library** imported by hosts. Its SDKs provide reusable controls, styles, input handling and configurable layout tools. Hosts choose screen composition, global focus, commands/keys, content/data and business actions. Host UI-composition code alone is not a reason to require migration into the library. [Boundary](component-boundary.en.md).

The root is language-neutral: shared specifications/tokens live in design/, implementations/packages in language directories. Examples are usage hosts, not mandatory screen templates. The user decides product major versions and releases.

## Supported packages and release milestones

Go, Rust, Python, TypeScript/JavaScript, C, C++ and Java provide independently importable SDKs. Shell supplies a reference example. See the component matrix for platform-specific adapters and input support. [Support by language](languages.en.md) · [Installation](installation.en.md)

- [0.2.0](release-0.2.0.en.md) shipped the shared Go/Rust component collection.
- [0.3.0](release-0.3.0.en.md) shipped the Go/Rust hierarchical menu, TVR-17 grid options (initially implemented in `e34b824`), and examples of the TVR-7 host/library boundary.
- [0.12.0](release-0.12.0.en.md) first distributed the Python, TypeScript/JavaScript, C, C++ and Java packages. [Release history](../CHANGELOG.en.md)

## Further work

Apply component changes across supported languages, respecting each runtime’s input and rendering APIs. Record regression tests alongside the host, platform and release used. Integration results for LazyOra, LazyBeaver, SSH and physical terminals need evidence from those environments. [TVR project](https://leechis7.atlassian.net/browse/TVR) · [Component responsibilities](component-boundary.en.md)
