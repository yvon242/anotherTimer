//! The app icon, drawn pixel by pixel: an orange ring with a clock hand.
//!
//! Depends on nothing, because `build.rs` also includes this file to give the
//! `.exe` its icon.

pub const COLOR: [u8; 3] = [0xEC, 0x74, 0x40];

/// `size` × `size` pixels, 4 bytes each (red, green, blue, opacity).
pub fn rgba(size: u32) -> Vec<u8> {
    let scale = size as f32 / 64.0; // the shape is described on a 64 × 64 grid
    let mut pixels = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let dx = (x as f32 + 0.5) / scale - 32.0;
            let dy = (y as f32 + 0.5) / scale - 32.0;
            let ring = 4.5 - (dx.hypot(dy) - 25.0).abs();
            let hand = (3.5 - dx.abs()).min(dy + 17.0).min(3.5 - dy);
            let opacity = (ring.max(hand) * scale + 0.5).clamp(0.0, 1.0);
            pixels.extend(COLOR);
            pixels.push((opacity * 255.0) as u8);
        }
    }
    pixels
}
