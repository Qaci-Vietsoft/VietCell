//! Validate the actual embedded font against precomposed and decomposed Vietnamese text.
use std::{collections::BTreeSet, path::Path};

pub fn missing(data: &[u8], text: &str) -> Result<Vec<String>, String> {
    let face =
        ttf_parser::Face::parse(data, 0).map_err(|e| format!("invalid interface font: {e:?}"))?;
    Ok(text
        .chars()
        .filter(|c| !c.is_whitespace() && face.glyph_index(*c).is_none())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(|c| format!("U+{:04X} ({c})", u32::from(c)))
        .collect())
}
pub fn run(root: &Path) -> Result<usize, String> {
    let fixture = std::fs::read_to_string(root.join("xtask/fixtures/vietnamese-glyphs.txt"))
        .map_err(|e| e.to_string())?;
    let mut violations = 0;
    for file in ["BeVietnamPro-Regular.ttf", "BeVietnamPro-SemiBold.ttf"] {
        let data = std::fs::read(root.join("assets/fonts").join(file))
            .map_err(|e| format!("{file}: {e}"))?;
        let absent = missing(&data, &fixture)?;
        for character in &absent {
            eprintln!("glyphs: {file} missing {character}");
        }
        violations += absent.len();
    }
    println!(
        "glyphs: 2 embedded fonts, {} distinct fixture characters, {violations} missing",
        fixture
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<BTreeSet<_>>()
            .len()
    );
    Ok(violations)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixture_covers_the_entire_vietnamese_precomposed_block() {
        let fixture = include_str!("../fixtures/vietnamese-glyphs.txt");
        for code in 0x1ea0..=0x1ef9 {
            let character = char::from_u32(code).unwrap();
            assert!(fixture.contains(character), "fixture omits U+{code:04X}");
        }
        for character in "ăâêôơưĂÂÊÔƠƯĐđ".chars() {
            assert!(fixture.contains(character), "fixture omits {character}");
        }
    }
    #[test]
    fn real_vietnamese_font_passes_and_missing_code_point_is_named() {
        let font = include_bytes!("../../assets/fonts/BeVietnamPro-Regular.ttf");
        assert!(
            missing(font, include_str!("../fixtures/vietnamese-glyphs.txt"))
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            missing(font, "ế\u{10ffff}").unwrap(),
            ["U+10FFFF (\u{10ffff})"]
        );
        assert!(
            missing(&[], "ế")
                .unwrap_err()
                .contains("invalid interface font")
        );
    }
}
