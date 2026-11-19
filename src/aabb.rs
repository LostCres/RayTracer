use crate::prelude::*;
#[derive(Clone, Copy, Default)]
pub struct AABB {
    x: Interval,
    y: Interval,
    z: Interval,
}

impl AABB {
    pub fn new(x: Interval, y: Interval, z: Interval) -> Self {
        let mut aabb = Self { x, y, z };
        aabb.pad_to_minimum();
        aabb
    }
    pub fn new_from_points(a: Point3, b: Point3) -> Self {
        let mut aabb = Self {
            x: if a[0] <= b[0] {
                interval(a[0], b[0])
            } else {
                interval(b[0], a[0])
            },
            y: if a[1] <= b[1] {
                interval(a[1], b[1])
            } else {
                interval(b[1], a[1])
            },
            z: if a[2] <= b[2] {
                interval(a[2], b[2])
            } else {
                interval(b[2], a[2])
            },
        };
        aabb.pad_to_minimum();
        aabb
    }

    pub fn new_from_box(box0: AABB, box1: AABB) -> Self {
        Self {
            x: box0.x.interval(&box1.x),
            y: box0.y.interval(&box1.y),
            z: box0.z.interval(&box1.z),
        }
    }
    pub fn axis_interval(&self, n: usize) -> Interval {
        if n == 1 {
            return self.y;
        }
        if n == 2 {
            return self.z;
        }
        self.x
    }

    pub fn hit(&self, r: &Ray, mut ray_t: Interval) -> bool {
        let ray_orig = r.orig();
        let ray_dir = r.dir();

        for axis in 0..3 {
            let ax = self.axis_interval(axis);
            let adinv = 1.0 / ray_dir[axis];
            let t0 = (ax.min - ray_orig[axis]) * adinv;
            let t1 = (ax.max - ray_orig[axis]) * adinv;

            if t0 < t1 {
                if t0 > ray_t.min {
                    ray_t.min = t0;
                }
                if t1 < ray_t.max {
                    ray_t.max = t1;
                }
            } else {
                if t1 > ray_t.min {
                    ray_t.min = t1;
                }
                if t0 < ray_t.max {
                    ray_t.max = t0;
                }
            }
            if ray_t.max <= ray_t.min {
                return false;
            }
        }
        true
    }

    pub fn longest_axis(&self) -> usize {
        if self.x.size() > self.y.size() && self.x.size() > self.z.size() {
            return 0;
        } else if self.y.size() > self.z.size() {
            return 1;
        } else {
            2
        }
    }

    fn pad_to_minimum(&mut self) {
        let delta = 0.0001;
        if self.x.size() < delta {
            self.x = self.x.expand(delta)
        };
        if self.y.size() < delta {
            self.y = self.y.expand(delta)
        };
        if self.z.size() < delta {
            self.z = self.z.expand(delta)
        };
    }

    pub const EMPTY: AABB = Self {
        x: Interval::EMPTY,
        y: Interval::EMPTY,
        z: Interval::EMPTY,
    };
    pub const UNIVERSE: AABB = Self {
        x: Interval::UNIVERSE,
        y: Interval::UNIVERSE,
        z: Interval::UNIVERSE,
    };
}
