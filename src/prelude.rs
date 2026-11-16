pub use crate::camera::Camera;
pub use crate::color::write_color;
pub use crate::hittable::{HitRecord, Hittable};
pub use crate::hittable_list::HittableList;
pub use crate::interval::Interval;
pub use crate::ray::Ray;
pub use crate::sphere::Sphere;

pub use glam::{Vec3, vec3};
pub use std::fs::File;
pub use std::io::{BufWriter, Write};
pub use std::sync::Arc;

use rand;

//constants

pub const INFINITY: f32 = f32::INFINITY;
pub const NEG_INFINITY: f32 = f32::NEG_INFINITY;
pub const PI: f32 = 3.1415926535897932385;

pub type Color = Vec3;
pub type Point3 = Vec3;

pub fn color(r: f32, g: f32, b: f32) -> Color {
    Vec3::new(r, g, b)
}

pub fn point3(x: f32, y: f32, z: f32) -> Point3 {
    Vec3::new(x, y, z)
}

pub fn rand_f32() -> f32 {
    rand::random::<f32>()
}

pub fn rand_f32_range(min: f32, max: f32) -> f32 {
    min + (max - min) * rand_f32()
}

pub fn rand_vec3() -> Vec3 {
    Vec3::new(rand_f32(), rand_f32(), rand_f32())
}

pub fn rand_vec3_range(min: f32, max: f32) -> Vec3 {
    Vec3::new(
        rand_f32_range(min, max),
        rand_f32_range(min, max),
        rand_f32_range(min, max),
    )
}

pub fn rand_unit_vec3() -> Vec3 {
    loop {
        let p = rand_vec3_range(-1.0, 1.0);
        let lensq = p.length_squared();
        if 1e-38 < lensq && lensq <= 1.0 {
            return p / lensq.sqrt();
        }
    }
}

pub fn rand_on_hemisphere(normal: Vec3) -> Vec3 {
    let on_unit_sphere = rand_unit_vec3();
    if on_unit_sphere.dot(normal) > 0.0 {
        on_unit_sphere
    } else {
        -on_unit_sphere
    }
}
