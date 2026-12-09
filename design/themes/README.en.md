# Theme candidates and reference checks

[한국어 (default)](README.md) · **English**

[lazyora-candidate.csv](lazyora-candidate.csv) contains **12 profiles × 22 roles, or 264 foreground/background pairs**, initially created during LazyOra design and extended with the Tuivory grid header, current cell, range selection, and menu roles. It is neither a dump of the current deployed palette nor a standard palette for every TUI.

| Column | Meaning |
| --- | --- |
| profile | Theme and capability, e.g. dark-8 / light-256 / blackwhite-truecolor |
| role | Semantic role |
| foreground / background | Index or True Color #RRGGBB |
| reference_fg / reference_bg | RGB interpreted through the reference palette |
| contrast | Reference contrast under a regular-font model |
| target | Internal review target for the role |
| font_weight | none or bold |

```sh
python3 tools/check_palette.py design/themes/lazyora-candidate.csv
```

The checker validates required columns, duplicate roles, color ranges, reference RGB, finite target/contrast values, calculations, and the bold-to-bright model. Failures return exit code 1. It does not require every input to have exactly the bundled 264 rows, so partial role tables can also be checked.

Targets of 4.5:1 for regular text and 3:1 for focus borders are internal design references. CSV rows specify their own target. Passing does not certify whole-screen accessibility; layers, cursor, glyph width, Dim, reverse video, and behavior require separate checks.

The CSV generates the [shared JSON](../tokens/README.en.md). Each SDK uses packaged palette data derived from that source. The draft format does not guarantee DTCG compatibility or public API stability. [Component support](../../docs/components.en.md)

Distinguish raw role backgrounds from actual component surfaces. Bind plain text to its real surface and check foreground contrast there; preserve explicit field/selection/edit/custom backgrounds. [Surface rules](../surfaces.en.md).

Disabled roles use a 2.0:1 reference contrast floor to remain visibly muted. Light-16 gray on the gray surface is about 2.17:1, separate from the 4.5:1 active-text target. Eight-color Dim is outside the CSV RGB calculation; validate its output attribute and [comparison view](../../docs/disabled-states.en.md) separately.

The dark and light 8-color grid header and current cell use light gray text on ANSI blue. Selected ranges use black text on ANSI teal (about 4.40:1 reference contrast).
