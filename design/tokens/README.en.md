# Language-independent token data

[한국어 (default)](README.md) · **English**

[candidate.json](candidate.json) holds the shared palette data; [schema.json](schema.json) describes its JSON structure. The format identifier `tuivory.tokens.draft` marks a draft, not a product version. It guarantees neither DTCG compatibility nor public API stability.

```json
{
  "foreground": "7",
  "background": "0",
  "referenceForeground": "#c0c0c0",
  "referenceBackground": "#000000",
  "fontWeight": "none"
}
```

Top-level `roles` defines display order; `palettes` keys combine theme and capability, such as `dark-8`. Each palette contains every listed role exactly once. The bundled data has 3 themes × 4 profiles × 22 roles.


| Menu role | Cells painted |
| --- | --- |
| `menu.surface` | Bar, frame, popup padding, ordinary rows, separators and empty space |
| `menu.selection` | Selected bar item or current popup row, including its shortcut |
| `menu.disabled` | Disabled text on the menu background. Use Dim when the foreground matches normal menu text. |

TVR-38 supplies these roles in every bundled theme and color depth. The reference contrast target is 4.5:1 for ordinary and selected text and 2:1 for disabled text. These roles are available in 0.12.8.

- `foreground`/`background`: normalized decimal index strings or `#RRGGBB`. Profiles 8/16/256 allow indices 0–7/15/255 respectively. Truecolor accepts RGB and indices 0–255.
- `referenceForeground`/`referenceBackground`: reference RGB for validation; these do not replace the user's ANSI palette.
- `fontWeight`: `none` or `bold`. Validate terminals where bold selects brighter colors separately.

The schema checks structure. Matching role sets and profile-specific color ranges require semantic checks, performed by Go's `tuivory.ParseTokens` and Rust's `TokenDocument::from_json`. JSON object property names must not repeat.

## Candidate sources and generation

The candidate is generated from the [source CSV](../themes/lazyora-candidate.csv), design review material derived from LazyOra rather than a mandatory default for all applications. Edit the CSV and regenerate JSON when changing this candidate. Additional themes can use independent documents with the same format.

```sh
python3 tools/export_tokens.py
python3 tools/export_tokens.py --check
```

The exporter embeds copies in `go/internal/tokens/candidate.json` and `rust/src/data/candidate.json`. Edit the source CSV to change a palette.

The shared JSON is the palette source. `tools/export_tokens.py --check` compares the CSV, shared JSON and embedded Go/Rust copies. `tools/export_language_data.py --check` verifies generated palette data in Python, TypeScript/JavaScript, C, C++ and Java. Installed packages read their bundled data.

Distinguish raw role backgrounds from actual component surfaces. Bind plain text to its real surface and check foreground contrast there. Preserve explicit field, selection, edit and custom backgrounds. [Surface rules](../surfaces.en.md)
