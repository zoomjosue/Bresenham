mod bmp;
mod framebuffer;
mod line;

use crate::bmp::write_bmp;
use crate::framebuffer::Framebuffer;
use crate::line::Line;

fn main() -> std::io::Result<()> {
    let mut framebuffer = Framebuffer::new(800, 600);

    framebuffer.set_background_color(0x06402B);
    framebuffer.clear();

    framebuffer.set_current_color(0xFFFFFF);
    framebuffer.line(100, 100, 700, 500);

    write_bmp(&framebuffer, "out.bmp")?;

    println!("Framebuffer rendered to out.bmp");

    Ok(())
}
