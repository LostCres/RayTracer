use crate::prelude::*;

#[derive(Clone, Copy, Default)]
pub struct Ray {
    orig: Point3,
    dir: DVec3,
    tm: f64,
}

impl Ray {
    pub fn new(orig: Point3, dir: DVec3, tm: impl Into<Option<f64>>) -> Self {
        Self {
            orig,
            dir,
            tm: tm.into().unwrap_or(0.0),
        }
    }

    pub fn at(&self, t: f64) -> DVec3 {
        self.orig + t * self.dir
    }

    pub fn orig(&self) -> Point3 {
        self.orig
    }

    pub fn dir(&self) -> DVec3 {
        self.dir
    }

    pub fn time(&self) -> f64 {
        self.tm
    }
}
