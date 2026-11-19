mod aabb;
mod bvh;
mod camera;
mod color;
mod hittable;
mod hittable_list;
mod interval;
mod material;
mod prelude;
mod quad;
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

    let ground_material = Arc::new(Lambertian::new(color(0.5, 0.5, 0.5)));
    world.add(Arc::new(Sphere::new(
        point3(0.0, -1000.0, 0.0),
        None,
        1000.0,
        ground_material,
    )));

    //small sphere scatter

    for a in -11..11 {
        for b in -11..11 {
            let choose_mat = rand_f64();
            let center = point3(
                a as f64 + 0.9 * rand_f64(),
                0.2,
                b as f64 + 0.9 * rand_f64(),
            );
            let mut center2 = DVec3::default(); //center2 motion

            if (center - point3(4.0, 0.2, 0.0)).length() > 0.9 {
                let sphere_material: Arc<dyn Material> = if choose_mat < 0.8 {
                    // diffuse
                    let albedo = rand_dvec3() * rand_dvec3();
                    center2 = center + dvec3(0.0, rand_f64_range(0.0, 0.5), 0.0); //center2 motion
                    Arc::new(Lambertian::new(albedo))
                } else if choose_mat < 0.95 {
                    // metal
                    let albedo = rand_dvec3_range(0.5, 1.0);
                    let fuzz = rand_f64_range(0.0, 0.5);
                    Arc::new(Metal::new(albedo, fuzz))
                } else {
                    // glass
                    Arc::new(Dielectric::new(1.5))
                };

                world.add(Arc::new(Sphere::new(center, None, 0.2, sphere_material)));
            }
        }
    }

    let material1 = Arc::new(Dielectric::new(1.5));
    world.add(Arc::new(Sphere::new(
        point3(0.0, 1.0, 2.0),
        None,
        1.0,
        material1,
    )));

    let material2 = Arc::new(Lambertian::new(color(0.4, 0.2, 0.1)));
    world.add(Arc::new(Sphere::new(
        point3(-0.5, 1.0, -1.5),
        None,
        1.0,
        material2,
    )));

    let material3 = Arc::new(Metal::new(color(0.7, 0.6, 0.5), 0.0));
    world.add(Arc::new(Sphere::new(
        point3(4.0, 1.0, 0.0),
        None,
        1.0,
        material3,
    )));

    let material4 = Arc::new(DiffuseLight::new(color(1.0, 0.5, 0.5), 1.0));
    world.add(Arc::new(Sphere::new(
        point3(0.0, 2.0, 0.0),
        None,
        0.5,
        material4,
    )));

    let material5 = Arc::new(DiffuseLight::new(color(0.0, 0.0, 1.0), 5.0));
    world.add(Arc::new(Quad::new(
        point3(0.0, 1.0, 2.0),
        dvec3(0.0, 1.0, 0.0),
        dvec3(1.0, 0.0, 0.0),
        material5,
    )));

    world = HittableList::new(Arc::new(BVHNode::new_from_list(world)));

    //camera
    let mut cam = Camera::new();
    cam.aspect_ratio = 16.0 / 9.0;
    cam.image_width = 1280;
    cam.sample_per_pixel = 50;
    cam.max_depth = 20;
    cam.tile_size = 64;

    cam.vfov = 20.0;
    cam.lookfrom = point3(13.0, 2.0, 7.0);
    cam.lookat = point3(0.0, 0.0, 0.0);
    cam.vup = dvec3(0.0, 1.0, 0.0);

    cam.defocus_angle = 0.6;
    cam.focus_dist = 10.0;

    cam.background = color(0.0, 0.0, 0.0);
    cam.use_sky = false;

    //render
    cam.render(&world, &mut window, &mut buffer).unwrap();

    while window.is_open() && !window.is_key_down(Key::Escape) {
        window
            .update_with_buffer(&buffer, cam.image_width, cam.image_height)
            .unwrap();
    }
}
