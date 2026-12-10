//! The window icon, drawn here in code.
//!
//! Our own work: a grid in VietCell's brand colours. The mark in the shared design package is
//! not used, because `docs/vietsoft-integration.md` records that its redistribution terms have
//! not been established, and an asset may not be shipped before they are.

/// Side of the square icon, in pixels.
const SIDE: usize = 64;
/// VietCell's brand green, as `docs/reference/vietsoft-design.json` records it.
const GREEN: [u8; 3] = [0x08, 0x77, 0x4D];
/// The accent the selected block is filled with.
const ACCENT: [u8; 3] = [0xAC, 0xF1, 0x7A];
const WHITE: [u8; 3] = [0xFF, 0xFF, 0xFF];

/// Whether a pixel lies outside the rounded corner of the plate.
fn outside_rounding(x: usize, y: usize, radius: usize) -> bool {
    let near = |v: usize| {
        if v < radius {
            Some(radius - v)
        } else if v >= SIDE - radius {
            Some(v + 1 - (SIDE - radius))
        } else {
            None
        }
    };
    match (near(x), near(y)) {
        (Some(dx), Some(dy)) => dx * dx + dy * dy > radius * radius,
        _ => false,
    }
}

/// The icon as RGBA rows, top to bottom.
pub fn rgba() -> Vec<u8> {
    let mut pixels = Vec::with_capacity(SIDE * SIDE * 4);
    // The white sheet, inset inside the green plate, with a grid over it.
    let sheet = 10..SIDE - 10;
    for y in 0..SIDE {
        for x in 0..SIDE {
            let colour = if outside_rounding(x, y, 14) {
                None
            } else if !sheet.contains(&x) || !sheet.contains(&y) {
                Some(GREEN)
            } else {
                // Grid lines every 11 pixels, and one filled block to read as a selection.
                let on_line = (x - 10) % 11 < 2 || (y - 10) % 11 < 2;
                let selected = (33..SIDE - 10).contains(&x) && (33..SIDE - 10).contains(&y);
                match (on_line, selected) {
                    (true, _) => Some(GREEN),
                    (false, true) => Some(ACCENT),
                    (false, false) => Some(WHITE),
                }
            };
            match colour {
                Some([r, g, b]) => pixels.extend_from_slice(&[r, g, b, 0xFF]),
                None => pixels.extend_from_slice(&[0, 0, 0, 0]),
            }
        }
    }
    pixels
}

/// The icon, in the shape the framework wants.
pub fn icon() -> eframe::egui::IconData {
    eframe::egui::IconData {
        rgba: rgba(),
        width: SIDE as u32,
        height: SIDE as u32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icon_is_a_square_of_the_declared_size_with_transparent_corners() {
        let pixels = rgba();
        assert_eq!(pixels.len(), SIDE * SIDE * 4, "four channels per pixel");

        let alpha_at = |x: usize, y: usize| pixels.get((y * SIDE + x) * 4 + 3).copied();
        assert_eq!(alpha_at(0, 0), Some(0), "the corner is rounded away");
        assert_eq!(
            alpha_at(SIDE / 2, SIDE / 2),
            Some(0xFF),
            "the middle is opaque",
        );
    }

    #[test]
    fn the_icon_uses_the_brand_colours_and_nothing_else() {
        let pixels = rgba();
        let mut seen = std::collections::BTreeSet::new();
        let (whole, rest) = pixels.as_chunks::<4>();
        assert!(rest.is_empty(), "the buffer is whole pixels");
        for [r, g, b, a] in whole {
            if *a == 0 {
                continue;
            }
            seen.insert([*r, *g, *b]);
        }
        assert_eq!(
            seen,
            [GREEN, ACCENT, WHITE].into_iter().collect(),
            "an icon colour is not one of the three the brand declares",
        );
    }
}
