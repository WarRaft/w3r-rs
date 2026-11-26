# w3r-rs

Reader and writer for Warcraft III region files, `war3map.w3r`: the
regions a map's World Editor places (`gg_rct_*` in the map's script),
each a rectangle with a name, a weather effect, an ambient sound and the
color World Editor draws it in. A library, a small CLI and a text form
for people; the [wc3-rs](../wc3-rs) editor opens `.w3r` files as that
text, and the [wc3-mcp](../wc3-mcp) server's region tools are built on it.

Reading and writing are exact: `to_bytes` gives back the bytes `parse`
read, and so does the text form, on every map of the game, a corpus of
custom maps and the maps in `maps/` (207 files, 13 004 regions).

## Format

Little-endian; strings end with a NUL.

| type | field |
|---|---|
| u32 | format version: 5, or 7 (Reforged 2.0) |
| u32 | the number of regions |
| | then each region: |
| f32 × 4 | left, bottom, right, top, in world coordinates |
| string | name: `Region 000` is `gg_rct_Region_000` in the script |
| i32 | index: World Editor's number for it, one more than the last made |
| char[4] | weather effect id (`RAhr` ...), all zero for none |
| string | ambient sound: a sound variable (`gg_snd_...`), or empty |
| u8 × 4 | color: blue, green, red, alpha |
| u32 × 2 | (7) blocks the camera; its colour on an alpha-tile minimap |

Indexes don't repeat in any map of the corpus, and alpha is always 255.

## Library

```rust
let mut file = w3r_rs::parse(&std::fs::read("war3map.w3r")?)?;
let index = file.next_index();
file.regions.push(w3r_rs::Region::new("Spawn", -256.0, -256.0, 256.0, 256.0, index));
std::fs::write("war3map.w3r", file.to_bytes()?)?;
```

`Region::new` has no weather, no sound and is white. The color is kept
as `red`, `green`, `blue`, `alpha`, whatever order the file stores.
Regions compare bounds by their bits, so a NaN equals itself. Errors are
`parser_rs::BinError`, with the byte offset.

## Text

`text::to_text` and `text::from_text`: BNI, a `[w3r]` section, then a
section per region named after it, in file order.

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

- `weather` is the effect's id, or `0x00000000` (none). Its name is the
  game's (`TerrainArt\Weather.slk`, through `UI\WorldEditStrings.txt`),
  for an editor to show: the wc3-rs editor does, as an inlay hint.
- `color` is red, green, blue, alpha; `text::colors` gives each one's
  place and value, for an editor's color picker.
- `sound` is quoted; a line break or `"` goes between quoted parts as an
  escape (`bni_rs::string`).
- Numbers are the shortest decimal that reads back as the same `f32`, a
  NaN as `0x` and its bits.
- A field left out takes `Region::new`'s value, and `index` one more than
  the largest so far. A name with `]` or a line break can't be a section,
  so such a file has no text form.

## CLI

```sh
w3r-rs war3map.w3r                       # read and write back: a check
w3r-rs --list war3map.w3r                # the regions, tab-separated
w3r-rs --text war3map.w3r                # the text form
w3r-rs --from-text map.ini war3map.w3r   # text back to a file
```

## Tests

```sh
cargo test
W3R_CORPUS=<folder of map folders> cargo test --release corpus -- --ignored
```

The corpus test reads every `<map>/war3map.w3r`, writes it back and goes
through the text form; both must give the file's bytes.
