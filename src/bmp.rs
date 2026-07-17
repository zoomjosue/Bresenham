use std::fs::File;
use std::io::{self, Write};

use crate::framebuffer::Framebuffer;

pub fn write_bmp(framebuffer: &Framebuffer, path: &str) -> io::Result<()> {
    let row_size = framebuffer.width * 3;
    let padding = (4 - row_size % 4) % 4;
    let pixel_data_size = (row_size + padding) * framebuffer.height;
    let file_size = 14 + 40 + pixel_data_size;

    let mut file = File::create(path)?;

    file.write_all(b"BM")?;
    file.write_all(&(file_size as u32).to_le_bytes())?;
    file.write_all(&[0; 4])?;
    file.write_all(&(54u32).to_le_bytes())?;

    file.write_all(&(40u32).to_le_bytes())?;
    file.write_all(&(framebuffer.width as i32).to_le_bytes())?;
    file.write_all(&(framebuffer.height as i32).to_le_bytes())?;
    file.write_all(&(1u16).to_le_bytes())?;
    file.write_all(&(24u16).to_le_bytes())?;
    file.write_all(&(0u32).to_le_bytes())?;
    file.write_all(&(pixel_data_size as u32).to_le_bytes())?;
    file.write_all(&(0i32).to_le_bytes())?;
    file.write_all(&(0i32).to_le_bytes())?;
    file.write_all(&(0u32).to_le_bytes())?;
    file.write_all(&(0u32).to_le_bytes())?;

    for y in (0..framebuffer.height).rev() {
        for x in 0..framebuffer.width {
            let color = framebuffer.buffer[y * framebuffer.width + x];
            let red = ((color >> 16) & 0xFF) as u8;
            let green = ((color >> 8) & 0xFF) as u8;
            let blue = (color & 0xFF) as u8;

            file.write_all(&[blue, green, red])?;
        }

        for _ in 0..padding {
            file.write_all(&[0])?;
        }
    }

    Ok(())
}