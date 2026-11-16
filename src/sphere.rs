use crate::prelude::*;
pub struct Sphere {
    center: Point3,
    radius: f64,
    mat: Arc<dyn Material>,
}

impl Sphere {
    pub fn new(center: Point3, radius: f64, mat: Arc<dyn Material>) -> Self {
        Self {
            center,
            radius: radius.max(0.0),
            mat,
        }
    }
}

impl Hittable for Sphere {
    fn hit(&self, r: &Ray, ray_t: Interval, rec: &mut HitRecord) -> bool {
        let oc = self.center - r.orig;
        let a = DVec3::length_squared(r.dir);
        let h = DVec3::dot(r.dir, oc);
        let c = DVec3::length_squared(oc) - self.radius * self.radius;
        let determinant = h * h - a * c;
        if determinant < 0.0 {
            return false;
        }

        let mut root = (h - determinant.sqrt()) / a;

        if !ray_t.surrounds(root) {
            root = (h + determinant.sqrt()) / a;
            if !ray_t.surrounds(root) {
                return false;
            }
        }

        rec.t = root;
        rec.p = r.at(rec.t);
        let outward_normal = (rec.p - self.center) / self.radius;
        rec.set_face_normal(r, &outward_normal);
        rec.mat = Some(Arc::clone(&self.mat));

        true
    }
}
