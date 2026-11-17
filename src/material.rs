use std::arch::x86_64::_MM_FROUND_CUR_DIRECTION;

use glam::Vec3;

use crate::prelude::*;

pub trait Material {
    fn scatter(
        &self,
        r_in: &Ray,
        rec: &HitRecord,
        attenuation: &mut Color,
        scattered: &mut Ray,
    ) -> bool;
}
pub struct Lambertian {
    albedo: Color,
}
pub struct Metal {
    albedo: Color,
    fuzz: f64,
}

pub struct Dielectric {
    ior: f64,
}

impl Lambertian {
    pub fn new(albedo: Color) -> Self {
        Self { albedo }
    }
}

impl Metal {
    pub fn new(albedo: Color, fuzz: f64) -> Self {
        Self {
            albedo,
            fuzz: if fuzz < 1.0 { fuzz } else { 1.0 },
        }
    }
}

impl Dielectric {
    pub fn new(ior: f64) -> Self {
        Self { ior }
    }
    fn reflectance(cos_theta: f64, ri: f64) -> f64 {
        let mut r0 = (1.0 - ri) / (1.0 + ri);
        r0 = r0 * r0;
        r0 + (1.0 - r0) * (1.0 - cos_theta).powi(5)
    }
}

impl Material for Lambertian {
    fn scatter(
        &self,
        _r_in: &Ray,
        rec: &HitRecord,
        attenuation: &mut Color,
        scattered: &mut Ray,
    ) -> bool {
        let mut scatter_direction = rec.normal + rand_unit_dvec3();
        if near_zero(scatter_direction) {
            scatter_direction = rec.normal;
        }
        *scattered = Ray::new(rec.p, scatter_direction);
        *attenuation = self.albedo;
        true
    }
}

impl Material for Metal {
    fn scatter(
        &self,
        r_in: &Ray,
        rec: &HitRecord,
        attenuation: &mut Color,
        scattered: &mut Ray,
    ) -> bool {
        let mut reflected = r_in.dir.reflect(rec.normal);
        reflected = reflected.normalize() + (self.fuzz * rand_unit_dvec3());
        *scattered = Ray::new(rec.p, reflected);
        *attenuation = self.albedo;
        scattered.dir.dot(rec.normal) > 0.0
    }
}

impl Material for Dielectric {
    fn scatter(
        &self,
        r_in: &Ray,
        rec: &HitRecord,
        attenuation: &mut Color,
        scattered: &mut Ray,
    ) -> bool {
        let ri = if rec.front_face {
            1.0 / self.ior
        } else {
            self.ior
        };
        let unit_direction = r_in.dir.normalize();
        let cos_theta = (-unit_direction).dot(rec.normal).min(1.0);
        let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();

        let cant_refract = ri * sin_theta > 1.0;

        let direction = if cant_refract || Self::reflectance(cos_theta, ri) > rand_f64() {
            unit_direction.reflect(rec.normal)
        } else {
            unit_direction.refract(rec.normal, ri)
        };

        *scattered = Ray::new(rec.p, direction);
        *attenuation = color(1.0, 1.0, 1.0);
        true
    }
}
