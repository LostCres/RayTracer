mod camera;
mod color;
mod hittable;
mod hittable_list;
mod interval;
mod prelude;
mod ray;
mod sphere;

use crate::prelude::*;

fn main() {
    let mut world = HittableList::default();

    world.add(Arc::new(Sphere::new(point3(0.0, 0.0, -1.0), 0.5)));
    world.add(Arc::new(Sphere::new(point3(0.0, -100.5, -1.0), 100.0)));

    let mut cam = Camera::new(16.0 / 9.0, 400, 100, 10);
    Some(cam.render(&world));
}
