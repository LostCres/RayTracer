use crate::prelude::*;

pub fn write_color(writer: &mut BufWriter<File>, pixel_color: Color) -> std::io::Result<()> {
    let intensity = Interval::new(0.000, 0.999);
    let r = (256.0 * intensity.clamp(pixel_color.x)) as u8;
    let g = (256.0 * intensity.clamp(pixel_color.y)) as u8;
    let b = (256.0 * intensity.clamp(pixel_color.z)) as u8;

    writeln!(writer, "{r} {g} {b}")?;
    Ok(())
}
