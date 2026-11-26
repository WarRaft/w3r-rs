//! Reader and writer for Warcraft III region files, `war3map.w3r`: the
//! regions a map's World Editor places (`gg_rct_*` in the map's script),
//! each a rectangle with a name, a weather effect, an ambient sound and
//! the color World Editor draws it in.
//!
//! ```no_run
//! let bytes = std::fs::read("war3map.w3r").unwrap();
//! let mut file = w3r_rs::parse(&bytes).unwrap();
//! for r in &file.regions {
//!     println!("{}: {} {} {} {}", r.name, r.left, r.bottom, r.right, r.top);
//! }
//! file.regions.push(w3r_rs::Region::new("Spawn", -256.0, -256.0, 256.0, 256.0, 7));
//! std::fs::write("war3map.w3r", file.to_bytes().unwrap()).unwrap();
//! ```
//!
//! Reading and writing are exact: `to_bytes` gives back the bytes `parse`
//! read. The format is described in the README. For people, a file has a
//! text form ([`text`]).

pub mod text;

pub use parser_rs::bin::Rawcode;
use parser_rs::bin::{Reader, Writer};
pub use parser_rs::{BinError, BinResult};

/// The format version a new file has: The Frozen Throne's (and up to
/// 1.36's).
pub const VERSION: u32 = 5;

/// The versions read and written: 5, and Reforged 2.0's 7 (a region's
/// camera blocking and minimap colour).
pub const VERSIONS: [u32; 2] = [5, 7];

/// One region, as World Editor's Region Palette shows it.
#[derive(Debug, Clone)]
pub struct Region {
    /// The rectangle, in world coordinates.
    pub left: f32,
    pub bottom: f32,
    pub right: f32,
    pub top: f32,
    /// `Region 000`: the script names it `gg_rct_Region_000`.
    pub name: String,
    /// The number World Editor gave it when it was made, one more than the
    /// last; it doesn't change when regions are removed.
    pub index: i32,
    /// The weather effect (`RAhr` ...), all zero for none.
    pub weather: Rawcode,
    /// The ambient sound: a sound variable of the map (`gg_snd_...`), or
    /// empty.
    pub sound: String,
    /// The color World Editor draws it in. The file stores blue, green,
    /// red, alpha.
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub alpha: u8,
    /// Version 7 (Reforged 2.0): whether it blocks the camera, and its
    /// colour on an alpha-tile minimap (as stored); 0 before.
    pub block_camera: u32,
    pub minimap_color: u32,
}

impl Region {
    /// A region with no weather and no sound, drawn white.
    pub fn new(
        name: impl Into<String>,
        left: f32,
        bottom: f32,
        right: f32,
        top: f32,
        index: i32,
    ) -> Region {
        Region {
            left,
            bottom,
            right,
            top,
            name: name.into(),
            index,
            weather: Rawcode::NONE,
            sound: String::new(),
            red: 255,
            green: 255,
            blue: 255,
            alpha: 255,
            block_camera: 0,
            minimap_color: 0,
        }
    }

    /// The rectangle's bounds, left, bottom, right, top, with their names.
    pub fn bounds(&self) -> [(&'static str, f32); 4] {
        [
            ("left", self.left),
            ("bottom", self.bottom),
            ("right", self.right),
            ("top", self.top),
        ]
    }

    /// The bound called `name` ([`bounds`](Self::bounds)).
    pub fn bound_mut(&mut self, name: &str) -> Option<&mut f32> {
        Some(match name {
            "left" => &mut self.left,
            "bottom" => &mut self.bottom,
            "right" => &mut self.right,
            "top" => &mut self.top,
            _ => return None,
        })
    }

    /// The script's variable for it: `gg_rct_` and the name, spaces as `_`.
    pub fn variable(&self) -> String {
        format!("gg_rct_{}", self.name.replace(' ', "_"))
    }
}

/// Bounds compare by their bits, so a NaN equals itself and equal regions
/// write equal bytes.
impl PartialEq for Region {
    fn eq(&self, other: &Region) -> bool {
        self.bounds()
            .iter()
            .zip(other.bounds())
            .all(|(a, b)| a.1.to_bits() == b.1.to_bits())
            && self.name == other.name
            && self.index == other.index
            && self.weather == other.weather
            && self.sound == other.sound
            && (self.red, self.green, self.blue, self.alpha)
                == (other.red, other.green, other.blue, other.alpha)
            && (self.block_camera, self.minimap_color) == (other.block_camera, other.minimap_color)
    }
}

/// A whole `war3map.w3r`.
#[derive(Debug, Clone, PartialEq)]
pub struct Regions {
    /// One of [`VERSIONS`].
    pub version: u32,
    pub regions: Vec<Region>,
}

impl Default for Regions {
    fn default() -> Regions {
        Regions::new()
    }
}

impl Regions {
    pub fn new() -> Regions {
        Regions {
            version: VERSION,
            regions: Vec::new(),
        }
    }

    /// The index for a new region: one more than the largest.
    pub fn next_index(&self) -> i32 {
        self.regions
            .iter()
            .map(|r| r.index)
            .max()
            .map_or(0, |i| i.saturating_add(1))
    }

    /// The file's bytes.
    pub fn to_bytes(&self) -> BinResult<Vec<u8>> {
        if !VERSIONS.contains(&self.version) {
            return Err(BinError::new(
                0,
                format!("unknown w3r version {}", self.version),
            ));
        }
        let v7 = self.version >= 7;
        let mut w = Writer::new();
        w.u32(self.version);
        w.count(self.regions.len())?;
        for r in &self.regions {
            for (_, v) in r.bounds() {
                w.f32(v);
            }
            w.cstr(&r.name)?;
            w.i32(r.index);
            w.rawcode(r.weather);
            w.cstr(&r.sound)?;
            w.bytes(&[r.blue, r.green, r.red, r.alpha]);
            if v7 {
                w.u32(r.block_camera);
                w.u32(r.minimap_color);
            }
        }
        Ok(w.into_bytes())
    }
}

/// The smallest a region can be: four numbers, an empty name, the index,
/// the weather, an empty sound, the color.
const MIN_REGION: usize = 16 + 1 + 4 + 4 + 1 + 4;

/// Reads a `war3map.w3r`. Every byte must be read.
pub fn parse(bytes: &[u8]) -> BinResult<Regions> {
    let mut r = Reader::new(bytes);
    let version = r.u32()?;
    if !VERSIONS.contains(&version) {
        return Err(BinError::new(
            0,
            format!("unknown w3r version {version} (5 and 7 are known)"),
        ));
    }
    let v7 = version >= 7;
    let regions = r.list(MIN_REGION, |r| {
        let (left, bottom, right, top) = (r.f32()?, r.f32()?, r.f32()?, r.f32()?);
        let name = r.cstr()?;
        let index = r.i32()?;
        let weather = r.rawcode()?;
        let sound = r.cstr()?;
        let [blue, green, red, alpha] = r.array()?;
        let (block_camera, minimap_color) = if v7 { (r.u32()?, r.u32()?) } else { (0, 0) };
        Ok(Region {
            block_camera,
            minimap_color,
            left,
            bottom,
            right,
            top,
            name,
            index,
            weather,
            sound,
            red,
            green,
            blue,
            alpha,
        })
    })?;
    r.finish()?;
    Ok(Regions { version, regions })
}

#[cfg(test)]
#[path = "lib.test.rs"]
mod tests;
