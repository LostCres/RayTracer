pub use crate::aabb::AABB;
pub use crate::bvh::BVHNode;
pub use crate::camera::Camera;
pub use crate::color::{u32_color, write_color};
pub use crate::hittable::{HitRecord, Hittable};
pub use crate::hittable_list::HittableList;
pub use crate::interval::Interval;
pub use crate::material::*;
pub use crate::quad::Quad;
pub use crate::ray::Ray;
pub use crate::sphere::Sphere;

pub use glam::{DVec3, dvec3};
pub use rayon::prelude::*; // multithreading Rayon
pub use std::fs::File;
pub use std::io::{BufWriter, Write};
pub use std::sync::Arc;
pub use std::sync::Mutex;
pub use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
pub use std::thread;
pub use std::time::{Duration, Instant};

//window
pub use minifb::{Key, Window, WindowOptions};

use rand;

//constants
pub const INFINITY: f64 = f64::INFINITY;
pub const NEG_INFINITY: f64 = f64::NEG_INFINITY;
pub const PI: f64 = 3.1415926535897932385;

pub type Color = DVec3;
pub type Point3 = DVec3;

//shortform

#[inline]
pub fn color(r: f64, g: f64, b: f64) -> Color {
    DVec3::new(r, g, b)
}
#[inline]
pub fn point3(x: f64, y: f64, z: f64) -> Point3 {
    DVec3::new(x, y, z)
}
#[inline]
pub fn ray(orig: DVec3, dir: DVec3, tm: f64) -> Ray {
    Ray::new(orig, dir, tm)
}

pub fn interval(min: f64, max: f64) -> Interval {
    Interval { min, max }
}

//time
pub fn get_time(secs: f32) -> String {
    let min = (secs / 60.0) as u32;
    let sec = secs - min as f32 * 60.0;
    format!(
        "{}m: {}s: {}",
        min,
        sec as u32,
        ((sec * 100.0) as u32 - sec as u32 * 100)
    )
}

//utility
#[inline]
pub fn rand_u8_range(min: u8, max: u8) -> u8 {
    (min as f64 + (max as f64 + 1.0 - min as f64) * rand_f64()) as u8
}

#[inline]
pub fn rand_f64() -> f64 {
    rand::random::<f64>()
}
#[inline]
pub fn rand_f64_range(min: f64, max: f64) -> f64 {
    min + (max - min) * rand_f64()
}
#[inline]
pub fn rand_dvec3() -> DVec3 {
    DVec3::new(rand_f64(), rand_f64(), rand_f64())
}
#[inline]
pub fn rand_dvec3_range(min: f64, max: f64) -> DVec3 {
    DVec3::new(
        rand_f64_range(min, max),
        rand_f64_range(min, max),
        rand_f64_range(min, max),
    )
}
#[inline]
pub fn rand_unit_dvec3() -> DVec3 {
    loop {
        let p = rand_dvec3_range(-1.0, 1.0);
        let lensq = p.length_squared();
        if 1e-38 < lensq && lensq <= 1.0 {
            return p / lensq.sqrt();
        }
    }
}

#[inline]
pub fn rand_on_hemisphere(normal: &DVec3) -> DVec3 {
    let on_unit_sphere = rand_unit_dvec3();
    if on_unit_sphere.dot(*normal) > 0.0 {
        on_unit_sphere
    } else {
        -on_unit_sphere
    }
}

#[inline]
pub fn near_zero(v: DVec3) -> bool {
    const S: f64 = 1e-8;
    v.x.abs() < S && v.y.abs() < S && v.z.abs() < S
}

#[inline]
pub fn rand_in_unit_disk() -> DVec3 {
    loop {
        let p = dvec3(rand_f64_range(-1.0, 1.0), rand_f64_range(-1.0, 1.0), 0.0);
        if p.length_squared() < 1.0 {
            return p;
        }
    }
}
