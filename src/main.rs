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
    //window
    let mut buffer: Vec<u32> = Vec::new();
    let mut window = Window::new(
        "RayTracer",
        1280,
        720,
        WindowOptions {
            resize: true,
            ..WindowOptions::default()
        },
    )
    .unwrap();

    //world
    let mut world = HittableList::default();

    let mat_ground = Arc::new(Lambertian::new(color(0.8, 0.8, 0.0)));
    let mat_sphere = Arc::new(Lambertian::new(color(0.1, 0.2, 0.5)));
    let mat_metal = Arc::new(Metal::new(color(0.8, 0.8, 0.8), 1.0));
    let mat_dielec = Arc::new(Dielectric::new(1.50));
    let mat_bubble = Arc::new(Dielectric::new(1.00 / 1.50));

    world.add(Arc::new(Sphere::new(
        point3(0.0, 0.0, -1.2),
        0.5,
        mat_sphere,
    )));
    world.add(Arc::new(Sphere::new(
        point3(1.0, 0.0, -1.0),
        0.5,
        mat_metal,
    )));
    world.add(Arc::new(Sphere::new(
        point3(-1.0, 0.0, -1.0),
        0.5,
        mat_dielec,
    )));
    world.add(Arc::new(Sphere::new(
        point3(-1.0, 0.0, -1.0),
        0.4,
        mat_bubble,
    )));
    world.add(Arc::new(Sphere::new(
        point3(0.0, -100.5, -1.0),
        100.0,
        mat_ground,
    )));

    //camera
    let mut cam = Camera::new();
    cam.aspect_ratio = 16.0 / 9.0;
    cam.image_width = 720;
    cam.sample_per_pixel = 500;
    cam.max_depth = 50;
    cam.vfov = 90.0;

    //render
    cam.render(&world, &mut window, &mut buffer).unwrap();

    window.set_title("RayTracer | Done");
    while window.is_open() && !window.is_key_down(Key::Escape) {
        window
            .update_with_buffer(&buffer, cam.image_width, cam.image_height)
            .unwrap();
    }
}
