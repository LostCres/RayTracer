mod camera;
mod color;
mod hittable;
mod hittable_list;
mod interval;
mod material;
mod prelude;
mod ray;
mod sphere;

use crate::prelude::*;

fn main() {
    let mut world = HittableList::default();

    let mat_ground = Arc::new(Lambertian::new(color(0.8, 0.8, 0.0)));
    let mat_sphere = Arc::new(Lambertian::new(color(0.1, 0.2, 0.5)));
    let mat_metal = Arc::new(Metal::new(color(0.8, 0.8, 0.8)));
    world.add(Arc::new(Sphere::new(
        point3(0.0, 0.0, -1.0),
        0.5,
        mat_sphere,
    )));
    world.add(Arc::new(Sphere::new(
        point3(1.2, 0.0, -1.0),
        0.5,
        mat_metal,
    )));
    world.add(Arc::new(Sphere::new(
        point3(0.0, -100.5, -1.0),
        100.0,
        mat_ground,
    )));

    let mut cam = Camera::new();
    cam.aspect_ratio = 16.0 / 9.0;
    cam.image_width = 400;
    cam.sample_per_pixel = 100;
    cam.max_depth = 10;

    Some(cam.render(&world));
}
