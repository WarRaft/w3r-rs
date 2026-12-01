//! The text form of a region file, for people to read and edit: BNI (INI
//! as the game reads it, `bni-rs`), a `[w3r]` section first, then each
//! region as a section named after it, in file order.
//!
//! ```ini
//! [w3r]
//! version=5
//!
//! [Spawn Left]
//! index=0
//! left=-2048
//! bottom=-512
//! right=-1536
//! top=0
//! weather=RAhr
//! sound="gg_snd_RainAmbience"
//! color=255,0,0,255
//! ```
//!
//! `weather` is the effect's id, or `0x00000000` for none; its name is the
//! game's (`TerrainArt\Weather.slk`), for an editor to show. `color` is red,
//! green, blue, alpha; the editor shows it, and picks it, as a color
//! ([`colors`]). `sound` is quoted ([`bni_rs::string`]). Numbers are written as the shortest
//! decimal that reads back as the same `f32` (a NaN as `0x` and its bits),
//! so the text gives back the exact bytes. A field left out takes
//! [`Region::new`]'s value, and `index` one more than the largest so far.

use bni_rs::Document;
use bni_rs::ast::{Field, Item};
use bni_rs::string::{quote, unquote};
use parser_rs::{ParseError, Span};

use crate::{Rawcode, Region, Regions, VERSIONS};

/// The first section's name.
pub const HEADER: &str = "w3r";

/// Every field of a region, in the order the text writes them.
pub const FIELDS: [&str; 10] = [
    "index", "left", "bottom", "right", "top", "weather", "sound", "color", "block_camera", "minimap_color",
];

fn real(v: f32) -> String {
    if v.is_nan() {
        format!("0x{:08X}", v.to_bits())
    } else {
        v.to_string()
    }
}

/// An id: its four characters when they are letters, digits or `_`, else
/// `0x` and hex.
fn code(c: Rawcode) -> String {
    if c.0.iter().all(|b| b.is_ascii_alphanumeric() || *b == b'_') {
        c.to_string()
    } else {
        format!("0x{:08X}", c.to_int())
    }
}

/// The text form of `file`. Fails for a region whose name a section
/// header can't hold: one with `]` or a line break.
pub fn to_text(file: &Regions) -> Result<String, String> {
    let mut out = format!("[{HEADER}]\nversion={}\n", file.version);
    for r in &file.regions {
        if r.name.contains([']', '\n', '\r']) {
            return Err(format!(
                "region {:?}: a name with ']' or a line break can't be a section",
                r.name
            ));
        }
        out += &format!("\n[{}]\n", r.name);
        out += &format!("index={}\n", r.index);
        for (name, v) in r.bounds() {
            out += &format!("{name}={}\n", real(v));
        }
        out += &format!("weather={}\n", code(r.weather));
        out += &format!("sound={}\n", quote(&r.sound));
        out += &format!(
            "color={},{},{},{}\n",
            r.red, r.green, r.blue, r.alpha
        );
        if file.version >= 7 {
            out += &format!("block_camera={}\nminimap_color={}\n", r.block_camera, r.minimap_color);
        }
    }
    Ok(out)
}

/// Every `color` of a region file's text form that reads as one: the span
/// of its value, and red, green, blue, alpha.
pub fn colors(doc: &Document) -> Vec<(Span, [u8; 4])> {
    if !is_region_text(doc) {
        return Vec::new();
    }
    doc.sections[1..]
        .iter()
        .flat_map(|s| &s.items)
        .filter(|i| i.key.as_ref().map(|k| k.text.trim()) == Some("color"))
        .filter_map(|item| {
            let rgba = color(item).ok()?;
            let (first, last) = (item.fields.first()?.span, item.fields.last()?.span);
            let span = Span::new(first.start_line, first.start_col, last.end_line, last.end_col);
            Some((span, rgba))
        })
        .collect()
}

/// Is `doc` a region file's text form: is its first section `[w3r]`?
pub fn is_region_text(doc: &Document) -> bool {
    doc.sections.first().is_some_and(|s| s.name.text == HEADER)
}

/// What [`from_text`] read: the file when the text has no errors, and
/// every error, in order.
#[derive(Debug, Clone, PartialEq)]
pub struct Parsed {
    pub file: Option<Regions>,
    pub errors: Vec<ParseError>,
}

/// Reads the text form back.
pub fn from_text(text: &str) -> Parsed {
    from_bni(&bni_rs::parse_text(text))
}

/// [`from_text`] of a document already parsed. Its BNI errors come first.
pub fn from_bni(doc: &Document) -> Parsed {
    let mut errors = doc.errors.clone();
    for item in &doc.preamble {
        errors.push(error(
            item_span(item),
            format!("a field outside a section: the file starts with [{HEADER}]"),
        ));
    }
    let mut file = Regions::new();
    let Some((header, regions)) = doc
        .sections
        .split_first()
        .filter(|(h, _)| h.name.text == HEADER)
    else {
        let span = doc
            .sections
            .first()
            .map_or(Span::new(0, 0, 0, 1), |s| s.name.span);
        errors.push(error(span, format!("the file starts with [{HEADER}]")));
        return Parsed { file: None, errors };
    };
    for item in &header.items {
        match item.key.as_ref().map(|k| k.text.trim()) {
            Some("version") => match item.value_text().trim().parse::<u32>() {
                Ok(v) if VERSIONS.contains(&v) => file.version = v,
                _ => errors.push(error(
                    item_span(item),
                    "the version is 5, or 7 (Reforged 2.0)".to_string(),
                )),
            },
            _ => errors.push(error(
                item_span(item),
                format!("[{HEADER}] has only `version`"),
            )),
        }
    }
    for section in regions {
        let mut region = Region::new(section.name.text.clone(), 0.0, 0.0, 0.0, 0.0, 0);
        let mut index = None;
        let mut seen: Vec<&str> = Vec::new();
        for item in &section.items {
            let span = item_span(item);
            let Some(key) = item.key.as_ref().map(|k| k.text.trim()) else {
                errors.push(error(span, "a field without a name"));
                continue;
            };
            if !FIELDS.contains(&key) {
                errors.push(error(
                    span,
                    format!("no field `{key}`: a region has {}", FIELDS.join(", ")),
                ));
                continue;
            }
            if seen.contains(&key) {
                errors.push(error(span, format!("`{key}` is set twice")));
                continue;
            }
            seen.push(key);
            let result = match key {
                "index" => one(item)
                    .and_then(|f| {
                        f.text()
                            .trim()
                            .parse()
                            .map_err(|_| "a whole number".into())
                    })
                    .map(|n| index = Some(n)),
                "weather" => one(item).and_then(rawcode).map(|c| region.weather = c),
                "sound" => sound(item).map(|s| region.sound = s),
                "color" => color(item).map(|[r, g, b, a]| {
                    (region.red, region.green, region.blue, region.alpha) = (r, g, b, a)
                }),
                "block_camera" | "minimap_color" if file.version < 7 => {
                    Err(format!("in version 7 (Reforged 2.0) and later; this file is {}", file.version).into())
                }
                "block_camera" => one(item)
                    .and_then(|f| f.text().trim().parse().map_err(|_| "a whole number".into()))
                    .map(|n| region.block_camera = n),
                "minimap_color" => one(item)
                    .and_then(|f| f.text().trim().parse().map_err(|_| "a whole number".into()))
                    .map(|n| region.minimap_color = n),
                _ => one(item)
                    .and_then(float)
                    .map(|v| *region.bound_mut(key).expect("a bound") = v),
            };
            if let Err(m) = result {
                errors.push(match m {
                    Bad::At(e) => e,
                    Bad::Message(m) => error(span, format!("`{key}`: {m}")),
                });
            }
        }
        region.index = index.unwrap_or_else(|| file.next_index());
        file.regions.push(region);
    }
    let file = errors.is_empty().then_some(file);
    Parsed { file, errors }
}

/// Why a value is wrong: a message for its item, or an error with its own
/// place.
enum Bad {
    Message(String),
    At(ParseError),
}

impl From<&str> for Bad {
    fn from(m: &str) -> Bad {
        Bad::Message(m.into())
    }
}

impl From<String> for Bad {
    fn from(m: String) -> Bad {
        Bad::Message(m)
    }
}

fn one(item: &Item) -> Result<&Field, Bad> {
    match item.fields.as_slice() {
        [f] => Ok(f),
        _ => Err("one value".into()),
    }
}

/// A number, or `0x` and its bits (a NaN).
fn float(f: &Field) -> Result<f32, Bad> {
    let t = f.text();
    let t = t.trim();
    match t.strip_prefix("0x") {
        Some(h) => u32::from_str_radix(h, 16).map(f32::from_bits).ok(),
        None => t.parse().ok(),
    }
    .ok_or_else(|| "a number".into())
}

fn rawcode(f: &Field) -> Result<Rawcode, Bad> {
    let t = f.text();
    Rawcode::parse(t.trim()).ok_or_else(|| {
        format!(
            "`{}` isn't an id: four characters, or 0x00000000 for none",
            t.trim()
        )
        .into()
    })
}

fn sound(item: &Item) -> Result<String, Bad> {
    match item.fields.as_slice() {
        [] => Ok(String::new()),
        [f] => unquote(f).map_err(Bad::At),
        _ => Err("one string: a comma goes inside the quotes".into()),
    }
}

fn color(item: &Item) -> Result<[u8; 4], Bad> {
    let values: Vec<u8> = item
        .fields
        .iter()
        .map(|f| f.text().trim().parse::<u8>())
        .collect::<Result<_, _>>()
        .map_err(|_| "red, green, blue, alpha: numbers from 0 to 255")?;
    values
        .try_into()
        .map_err(|_| "four values: red, green, blue, alpha".into())
}

fn error(span: Span, message: impl Into<String>) -> ParseError {
    let end_col = if span.end_line == span.start_line {
        span.end_col.max(span.start_col + 1)
    } else {
        span.start_col + 1
    };
    ParseError {
        message: message.into(),
        line: span.start_line,
        col: span.start_col,
        end_col,
    }
}

fn item_span(item: &Item) -> Span {
    let start = item.key.as_ref().map_or(item.eq, |k| k.span);
    let end = item.fields.last().map_or(item.eq, |f| f.span);
    Span::new(start.start_line, start.start_col, end.end_line, end.end_col)
}

#[cfg(test)]
#[path = "text.test.rs"]
mod tests;
