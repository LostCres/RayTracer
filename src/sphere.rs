use crate::prelude::*;
pub struct Sphere {
    center: Ray,
    radius: f64,
    mat: Arc<dyn Material>,
}

impl Sphere {
    pub fn new(
        center1: Point3,
        center2: impl Into<Option<Point3>>,
        radius: f64,
        mat: Arc<dyn Material>,
    ) -> Self {
        Self {
            center: ray(center1, center2.into().unwrap_or(center1) - center1, 0.0),
            radius: radius.max(0.0),
            mat,
        }
    }
}

impl Hittable for Sphere {
    fn hit(&self, r: &Ray, ray_t: Interval, rec: &mut HitRecord) -> bool {
        let current_center = self.center.at(r.time());
        let oc = current_center - r.orig();
        let a = r.dir().length_squared();
        let h = r.dir().dot(oc);
        let c = oc.length_squared() - self.radius * self.radius;
        let determinant = h * h - a * c;
        if determinant < 0.0 {
            return false;
        }

        let sqrtd = determinant.sqrt();

        let mut root = (h - sqrtd) / a;

        if !ray_t.surrounds(root) {
            root = (h + sqrtd) / a;
            if !ray_t.surrounds(root) {
                return false;
            }
        }

        rec.t = root;
        rec.p = r.at(rec.t);
        let outward_normal = (rec.p - current_center) / self.radius;
        rec.set_face_normal(r, &outward_normal);
        rec.mat = Some(Arc::clone(&self.mat));

        true
    }
}
