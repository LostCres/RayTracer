use crate::prelude::*;

pub struct Quad {
    q: Point3,
    u: DVec3,
    v: DVec3,
    w: DVec3,
    mat: Arc<dyn Material>,
    bbox: AABB,
    normal: DVec3,
    d: f64,
}
impl Quad {
    pub fn new(q: Point3, u: DVec3, v: DVec3, mat: Arc<dyn Material>) -> Self {
        let n = u.cross(v);
        let unit_n = n.normalize();
        let mut quad = Self {
            q,
            u,
            v,
            w: n / n.dot(n),
            mat,
            bbox: AABB::EMPTY,
            normal: unit_n,
            d: n.dot(q),
        };
        quad.set_bounding_box();
        quad
    }
    pub fn set_bounding_box(&mut self) {
        let bbox_diagonal1 = AABB::new_from_points(self.q, self.q + self.u + self.v);
        let bbox_diagonal2 = AABB::new_from_points(self.q + self.u, self.q + self.v);
        self.bbox = AABB::new_from_box(bbox_diagonal1, bbox_diagonal2);
    }
    pub fn is_interior(a: f64, b: f64, rec: &mut HitRecord) -> bool {
        let unit_interval = interval(0.0, 1.0);
        if !unit_interval.contains(a) || !unit_interval.contains(b) {
            return false;
        }
        rec.u = a;
        rec.v = b;
        true
    }
}

impl Hittable for Quad {
    fn hit(&self, r: &Ray, ray_t: Interval, rec: &mut HitRecord) -> bool {
        let denom = self.normal.dot(r.dir());

        if denom.abs() < 1e-8 {
            return false;
        }

        let t = (self.d - self.normal.dot(r.orig())) / denom;

        if !ray_t.contains(t) {
            return false;
        }

        let intersection = r.at(t);

        let planar_hitpt_vector = intersection - self.q;
        let alpha = self.w.dot(planar_hitpt_vector.cross(self.v));
        let beta = self.w.dot(self.u.cross(planar_hitpt_vector));

        if !Self::is_interior(alpha, beta, rec) {
            return false;
        }

        rec.t = t;
        rec.p = intersection;
        rec.mat = Some(self.mat.clone());
        rec.set_face_normal(r, &self.normal);

        true
    }
    fn bounding_box(&self) -> AABB {
        self.bbox
    }
}
