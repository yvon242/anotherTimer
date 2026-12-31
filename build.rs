//! Runs before the compilation: embeds the icon in the `.exe`.

#[path = "src/icon.rs"]
mod icon;

use std::{env, error::Error, fs, path::Path};

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=src/icon.rs");
    let path = Path::new(&env::var("OUT_DIR")?).join("icon.ico");
    fs::write(&path, ico(&[16, 20, 24, 32, 48, 64, 256]))?;
    winresource::WindowsResource::new()
        // Windows shows this name in the task manager and the taskbar settings.
        .set("FileDescription", "anotherTimer")
        .set("ProductName", "anotherTimer")
        .set_icon(path.to_str().ok_or("non-UTF-8 path")?)
        .compile()?;
    Ok(())
}

/// Builds an `.ico` file: a directory, then one bitmap per size.
fn ico(sizes: &[u32]) -> Vec<u8> {
    let mut directory = Vec::new();
    let mut images = Vec::new();
    for value in [0u16, 1, sizes.len() as u16] {
        directory.extend(value.to_le_bytes());
    }
    for &size in sizes {
        let offset = 6 + 16 * sizes.len() + images.len();
        let image = bitmap(size);
        // One byte per side, where 0 stands for 256.
        directory.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        directory.extend((image.len() as u32).to_le_bytes());
        directory.extend((offset as u32).to_le_bytes());
        images.extend(image);
    }
    directory.extend(images);
    directory
}

fn bitmap(size: u32) -> Vec<u8> {
    let mut out = Vec::new();
    // BITMAPINFOHEADER. The height counts double: colours, then a mask.
    for value in [40, size, size * 2, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] {
        out.extend(value.to_le_bytes());
    }
    let pixels = icon::rgba(size);
    for row in pixels.chunks_exact(size as usize * 4).rev() {
        for [r, g, b, a] in row.as_chunks().0 {
            out.extend([b, g, r, a]);
        }
    }
    // The mask is unused with 32-bit colours, but must be there.
    let mask_row = size.div_ceil(32) * 4;
    out.resize(out.len() + (mask_row * size) as usize, 0);
    out
}
