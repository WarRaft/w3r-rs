# w3r-rs

Reader, writer and text form of `war3map.w3r`, the regions World Editor
places (`gg_rct_*` in the script): a rectangle, name, weather, ambient
sound and editor color. The [wc3-rs](../wc3-rs) editor opens `.w3r` as the
text; [wc3-mcp](../wc3-mcp)'s region tools are built on it.

## At a glance

- **Code:** `src/lib.rs` (`parse`, `to_bytes`, `Region::new`,
  `next_index`), `src/text.rs` (`to_text`, `from_text`, `colors`),
  `src/main.rs` (CLI: `w3r-rs file` check; `--list`; `--text`;
  `--from-text map.ini war3map.w3r`).
- **Build / test:** `cargo test`; `W3R_CORPUS=<folder of map folders>
  cargo test --release corpus -- --ignored` (binary and text both give
  back the bytes). Exact on 207 files, 13 004 regions.

## Rules

- `Region::new`: no weather, no sound, white; `index` one more than the
  largest so far (`next_index`).
- Colour kept as `red`, `green`, `blue`, `alpha` whatever the file order.
- Bounds compare by bits (a NaN equals itself). Errors are
  `parser_rs::BinError` with the byte offset.

## Reference

**Binary** (little-endian, strings NUL-ended): u32 version (5, or 7
Reforged 2.0), u32 count; per region: f32 left, bottom, right, top; string
name (`Region 000` → `gg_rct_Region_000`); i32 index (World Editor's
number, never repeated in the corpus); char[4] weather (`RAhr` …, zeros
for none); string ambient sound (`gg_snd_...` or empty); u8 × 4 colour as
blue, green, red, alpha (alpha always 255); (7) u32 × 2: blocks camera,
its colour on an alpha-tile minimap.

**Text:** BNI, a `[w3r]` section, then a section per region named after
it, in file order.

```ini
[w3r]
version=5

[RegionDust]
index=12
left=4544
bottom=4000
right=4608
top=4992
weather=WNcw
sound="gg_snd_N06Furion30"
color=255,255,255,255
```

- `weather`: the id, or `0x00000000`; its name (`TerrainArt\Weather.slk`
  via `UI\WorldEditStrings.txt`) an inlay hint in the editor.
- `color` red, green, blue, alpha; `text::colors` places for a picker.
- `sound` quoted, JASS-string escapes (`bni_rs::string`).
- Numbers: shortest decimal that reads back as the same `f32`; NaN as
  `0x` + bits.
- A field left out takes `Region::new`'s value. A name with `]` or a line
  break can't be a section: such a file has no text form.
