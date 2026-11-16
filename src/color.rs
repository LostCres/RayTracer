use crate::prelude::*;

pub fn write_color(writer: &mut BufWriter<File>, pixel_color: Color) -> std::io::Result<()> {
    let r = linear_to_gamma(pixel_color.x);
    let g = linear_to_gamma(pixel_color.y);
    let b = linear_to_gamma(pixel_color.z);

    let intensity = Interval::new(0.000, 0.999);

    let rbyte = (256.0 * intensity.clamp(r)) as u8;
    let gbyte = (256.0 * intensity.clamp(g)) as u8;
    let bbyte = (256.0 * intensity.clamp(b)) as u8;

    write!(writer, "{rbyte}\t{gbyte}\t{bbyte}\t")?;
    Ok(())
}

pub fn u32_color(pixel_color: Color) -> u32 {
    let r = linear_to_gamma(pixel_color.x);
    let g = linear_to_gamma(pixel_color.y);
    let b = linear_to_gamma(pixel_color.z);

    let intensity = Interval::new(0.000, 0.999);

    let rbyte = (256.0 * intensity.clamp(r)) as u32;
    let gbyte = (256.0 * intensity.clamp(g)) as u32;
    let bbyte = (256.0 * intensity.clamp(b)) as u32;

    (rbyte << 16) | (gbyte << 8) | bbyte
}

#[inline]
pub fn linear_to_gamma(linear_component: f64) -> f64 {
    linear_component.sqrt()
}
