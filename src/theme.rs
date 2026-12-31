//! Colours, fonts and icon.

use eframe::egui::{
    Color32, Context, FontData, FontDefinitions, FontFamily, FontId, FontTweak, IconData,
    epaint::text::VariationCoords,
};
use std::sync::Arc;

pub const BACKGROUND: Color32 = Color32::from_rgb(0x1A, 0x17, 0x14);
pub const BORDER: Color32 = Color32::from_rgb(0x35, 0x2F, 0x2A);
pub const SURFACE: Color32 = Color32::from_rgb(0x2A, 0x25, 0x21);
pub const SURFACE_ACTIVE: Color32 = Color32::from_rgb(0x45, 0x3A, 0x33);
pub const TRACK: Color32 = Color32::from_rgb(0x3A, 0x31, 0x2B);
pub const TEXT: Color32 = Color32::from_rgb(0xEF, 0xE9, 0xE4);
pub const TEXT_DIM: Color32 = Color32::from_rgb(0xA0, 0x97, 0x90);
pub const TEXT_DISABLED: Color32 = Color32::from_rgb(0x5E, 0x57, 0x51);
pub const ACCENT: Color32 = Color32::from_rgb(0xEC, 0x74, 0x40);
pub const ON_ACCENT: Color32 = Color32::from_rgb(0x2A, 0x16, 0x0C);

const DISPLAY: &str = "display";

/// Bold, DIN-like: digits, title and main buttons.
pub fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(DISPLAY.into()))
}

pub fn body(size: f32) -> FontId {
    FontId::proportional(size)
}

/// Uses the fonts installed with Windows (their licence forbids shipping them).
/// If one is missing, the fonts embedded in egui take over.
pub fn install_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let fallback = fonts.families[&FontFamily::Proportional].clone();
    fonts
        .families
        .insert(FontFamily::Name(DISPLAY.into()), fallback);

    let dir = std::env::var_os("WINDIR").map(|w| std::path::PathBuf::from(w).join("Fonts"));
    let bold = FontTweak {
        coords: VariationCoords::new([(b"wght", 700.0)]),
        y_offset_factor: 0.15, // Bahnschrift sits too high in its line box
        ..Default::default()
    };
    for (family, file, tweak) in [
        (
            FontFamily::Proportional,
            "segoeui.ttf",
            FontTweak::default(),
        ),
        (FontFamily::Name(DISPLAY.into()), "bahnschrift.ttf", bold),
    ] {
        let Some(bytes) = dir.as_ref().and_then(|d| std::fs::read(d.join(file)).ok()) else {
            continue;
        };
        let data = FontData::from_owned(bytes).tweak(tweak);
        fonts.font_data.insert(file.into(), Arc::new(data));
        fonts
            .families
            .entry(family)
            .or_default()
            .insert(0, file.into());
    }
    ctx.set_fonts(fonts);
}

/// An orange ring with a clock hand, drawn pixel by pixel.
pub fn icon() -> IconData {
    const SIZE: u32 = 64;
    let mut rgba = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let (dx, dy) = (x as f32 - 31.5, y as f32 - 31.5);
            let ring = 4.5 - (dx.hypot(dy) - 25.0).abs();
            let hand = if dy <= 0.0 {
                (3.5 - dx.abs()).min(dy + 17.0)
            } else {
                0.0
            };
            let alpha = ring.max(hand).clamp(0.0, 1.0);
            rgba.extend([ACCENT.r(), ACCENT.g(), ACCENT.b(), (alpha * 255.0) as u8]);
        }
    }
    IconData {
        rgba,
        width: SIZE,
        height: SIZE,
    }
}
