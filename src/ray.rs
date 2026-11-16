use crate::prelude::*;

#[derive(Clone, Copy, Default)]
pub struct Ray {
    pub orig: Point3,
    pub dir: DVec3,
}

impl Ray {
    pub fn new(orig: Point3, dir: DVec3) -> Self {
        Self { orig, dir }
    }

    pub fn at(&self, t: f64) -> DVec3 {
        self.orig + t * self.dir
    }
}
