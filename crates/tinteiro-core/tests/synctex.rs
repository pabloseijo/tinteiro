use tinteiro_core::paths::RelPath;
use tinteiro_core::synctex::{SourcePos, SyncTex};

// Tectonic 0.17, article class, two pages with an included file and two paragraphs
// on each page. Only the Input paths were rewritten before recompressing.
const TECTONIC: &[u8] = include_bytes!("fixtures/two-pages.synctex.gz");

#[test]
fn real_output_maps_pdf_text_to_the_included_file() {
    let map = SyncTex::read(TECTONIC, true, |name| {
        RelPath::new(name.strip_prefix("/fixture/")?).ok()
    })
    .unwrap();
    let file = RelPath::new("capítulos/notes.tex").unwrap();
    let rects = map.forward(&file, 1);
    assert_eq!(rects.len(), 1);
    assert_eq!(rects[0].page, 2);
    // Measured independently on the PDF generated alongside this SyncTeX file.
    let (x, y) = (154.0, 133.0);
    assert!((rects[0].x..=rects[0].x + rects[0].width).contains(&x));
    assert!((rects[0].y..=rects[0].y + rects[0].height).contains(&y));
    assert_eq!(
        map.inverse(2, x, y),
        Some(SourcePos {
            file: file.clone(),
            line: 1
        })
    );
    assert_eq!(
        map.inverse(2, 154.0, 145.0),
        Some(SourcePos { file, line: 3 })
    );
    assert_eq!(map.inverse(3, x, y), None);
}

#[test]
fn plain_map_scales_with_the_header_and_skips_unresolved_inputs() {
    let raw = b"SyncTeX Version:1\nInput:1:main.tex\nInput:2:../other.tex\n\
Magnification:1250\nUnit:2\nX Offset:65782\nY Offset:0\nContent:\n{1\n\
(1,4:263127,263127:65782,65782,0\ng1,4:263127,263127\ng2,8:270000,263127\n)\n}1\nPostamble:\n";
    let map = SyncTex::read(&raw[..], false, |name| RelPath::new(name).ok()).unwrap();
    let file = RelPath::new("main.tex").unwrap();
    let area = map.forward(&file, 4)[0];
    assert!((area.x - 12.0).abs() < 0.01);
    assert!((area.y - 7.5).abs() < 0.01);
    assert_eq!(
        map.inverse(1, area.x, area.y),
        Some(SourcePos { file, line: 4 })
    );
    assert_eq!(map.inverse(1, f64::NAN, area.y), None);
    assert!(SyncTex::read(b"invalid".as_slice(), false, |_| None).is_err());
}
