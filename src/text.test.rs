use super::*;
use crate::tests::two;

fn back(text: &str) -> Regions {
    let p = from_text(text);
    assert_eq!(p.errors, vec![], "{text}");
    p.file.unwrap()
}

#[test]
fn text_reads_back_to_the_same_bytes() {
    let file = two();
    let text = to_text(&file).unwrap();
    assert_eq!(back(&text).to_bytes().unwrap(), file.to_bytes().unwrap());
    assert!(text.starts_with("[w3r]\nversion=5\n\n[Spawn]\nindex=0\nleft=-256\nbottom=-256.5\nright=256\ntop=0.1\nweather=0x00000000\nsound=\"\"\ncolor=255,255,255,255\n"), "{text}");
    for line in [
        "[ Rain  zone ]\nindex=7\nleft=-0\nbottom=0x7FC00001\nright=1000000000\n",
        "weather=RAhr\n",
        "sound=\"gg_snd_Rain, \"\\u{22}\"heavy\"\\u{22}\\n\n",
        "color=10,20,30,128\n",
    ] {
        assert!(text.contains(line), "{line:?} in\n{text}");
    }
    assert!(is_region_text(&bni_rs::parse(&text)));
}

#[test]
fn left_out_fields() {
    let f = back("[w3r]\n[A]\nindex=4\n[B]\nleft=-1\n");
    assert_eq!(f.regions[1].index, 5);
    assert_eq!(f.regions[1].left, -1.0);
    assert_eq!(f.regions[1].weather, Rawcode::NONE);
    assert_eq!((f.regions[1].red, f.regions[1].alpha), (255, 255));
}

#[test]
fn errors_in_the_text() {
    let p = from_text("[w3r]\nversion=4\n[A]\nleft=x\ncolor=1,2,3\nweather=abc\nsize=1\nleft=2\nsound=\"a\"\\q\n");
    assert!(p.file.is_none());
    let e: Vec<String> = p.errors.iter().map(|e| format!("{}: {}", e.line, e.message)).collect();
    let want = [
        "2: the version is 5",
        "4: `left`: a number",
        "5: `color`: four values",
        "6: `weather`: `abc` isn't an id",
        "7: no field `size`",
        "8: `left` is set twice",
        "9: between quoted parts only escapes",
    ];
    assert_eq!(e.len(), want.len(), "{e:#?}");
    for (got, want) in e.iter().zip(want) {
        assert!(got.starts_with(want), "{got} / {want}");
    }
    let mut file = two();
    file.regions[0].name = "a]b".into();
    assert!(to_text(&file).unwrap_err().contains("can't be a section"));
    assert!(from_text("[regions]\n").errors[0].message.contains("starts with [w3r]"));
}

#[test]
fn colors_and_their_places() {
    let text = "[w3r]\n[A]\nweather=0x00000000\ncolor=1,2,3,4\n[B]\nweather=RAhr // comment\ncolor= 10 , 20,30,255\n[C]\nweather=Abcd\ncolor=1,2\n";
    let doc = bni_rs::parse(text);
    let colors = colors(&doc);
    assert_eq!(colors.len(), 2);
    assert_eq!(colors[0], (Span::new(4, 7, 4, 14), [1, 2, 3, 4]));
    assert_eq!(colors[1].1, [10, 20, 30, 255]);
    assert!(super::colors(&bni_rs::parse("[w3c]\n[A]\ncolor=1,2,3,4\n")).is_empty());
}
