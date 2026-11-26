use super::*;

/// Two regions: one plain, one with weather, a sound and a color.
pub(crate) fn two() -> Regions {
    let mut file = Regions::new();
    file.regions.push(Region::new("Spawn", -256.0, -256.5, 256.0, 0.1, 0));
    let mut r = Region::new(" Rain  zone ", -0.0, f32::from_bits(0x7FC0_0001), 1e9, 3.0, 7);
    r.weather = Rawcode(*b"RAhr");
    r.sound = "gg_snd_Rain, \"heavy\"\n".into();
    (r.red, r.green, r.blue, r.alpha) = (10, 20, 30, 128);
    file.regions.push(r);
    file
}

#[test]
fn reads_and_writes_back() {
    let file = two();
    let bytes = file.to_bytes().unwrap();
    assert_eq!(&bytes[..8], &[5, 0, 0, 0, 2, 0, 0, 0]);
    // Color as stored: blue, green, red, alpha, last.
    assert_eq!(&bytes[bytes.len() - 4..], &[30, 20, 10, 128]);
    let back = parse(&bytes).unwrap();
    assert_eq!(back, file);
    assert_eq!(back.to_bytes().unwrap(), bytes);
    assert_eq!(file.next_index(), 8);
    assert_eq!(Regions::new().next_index(), 0);
    assert_eq!(file.regions[1].variable(), "gg_rct__Rain__zone_");
}

#[test]
fn bad_files() {
    let err = |b: &[u8]| parse(b).unwrap_err().to_string();
    assert!(err(&[4, 0, 0, 0, 0, 0, 0, 0]).contains("unknown w3r version 4"));
    assert!(err(&[5, 0, 0, 0, 0xFF, 0xFF, 0, 0]).contains("doesn't fit"));
    let mut bytes = two().to_bytes().unwrap();
    bytes.push(0);
    assert!(err(&bytes).contains("1 extra byte"));
    let mut file = two();
    file.regions[0].name = "a\0b".into();
    assert!(file.to_bytes().is_err());
}

/// Every map's regions read and write back to the same bytes, and through
/// the text form: `W3R_CORPUS` is a folder of `<map>/war3map.w3r`.
#[test]
#[ignore]
fn corpus() {
    let dir = std::env::var("W3R_CORPUS").expect("W3R_CORPUS");
    let (mut n, mut bad) = (0, Vec::new());
    let mut stats = std::collections::BTreeMap::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path().join("war3map.w3r");
        let Ok(bytes) = std::fs::read(&path) else { continue };
        n += 1;
        match parse(&bytes) {
            Ok(f) if f.to_bytes().unwrap() != bytes => bad.push(format!("{}: differs", path.display())),
            Ok(f) => {
                let back = text::from_text(&text::to_text(&f).unwrap());
                if back.file.map(|f| f.to_bytes().unwrap()) != Some(bytes.clone()) {
                    bad.push(format!("{}: differs through text: {:?}", path.display(), back.errors));
                }
                let mut seen = std::collections::HashSet::new();
                for r in &f.regions {
                    if !seen.insert(r.index) { *stats.entry("duplicate index").or_insert(0) += 1; }
                    if r.alpha != 255 { *stats.entry("alpha not 255").or_insert(0) += 1; }
                    if !r.sound.is_empty() { *stats.entry("sound").or_insert(0) += 1; }
                    if !r.weather.is_none() { *stats.entry("weather").or_insert(0) += 1; }
                    if r.name.contains([']', '\n']) { *stats.entry("awkward name").or_insert(0) += 1; }
                    *stats.entry("regions").or_insert(0) += 1;
                }
            }
            Err(e) => bad.push(format!("{}: {e}", path.display())),
        }
    }
    println!("{n} files {stats:?}");
    assert!(bad.is_empty(), "{} of {n}:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn version_7_a_regions_camera_and_minimap_colour() {
    let mut file = Regions::new();
    file.version = 7;
    let mut r = Region::new("Gate", -64.0, 0.0, 64.0, 128.0, 0);
    (r.block_camera, r.minimap_color) = (1, 0xFF00_80FF);
    file.regions.push(r);
    let bytes = file.to_bytes().unwrap();
    assert_eq!(parse(&bytes).unwrap(), file);
    let text = crate::text::to_text(&file).unwrap();
    assert!(text.contains("block_camera=1"), "{text}");
    assert_eq!(crate::text::from_text(&text).file.unwrap().to_bytes().unwrap(), bytes);
    // Version 5 has neither.
    let errors = crate::text::from_text(&text.replace("version=7", "version=5")).errors;
    assert!(errors.iter().any(|e| e.message.contains("version 7")), "{errors:?}");
}

