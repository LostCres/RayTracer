use crate::prelude::*;
pub struct Camera {
    pub aspect_ratio: f64,
    pub image_width: usize,
    pub sample_per_pixel: usize,
    pub max_depth: usize,
    pub image_height: usize, // Rendered image image_height
    pub vfov: f64,
    pub lookfrom: DVec3,
    pub lookat: DVec3,
    pub vup: DVec3,
    pub defocus_angle: f64,
    pub focus_dist: f64,
    pub background: Color,
    pub use_sky: bool,
    pixel_sample_scale: f64,
    center: Point3,       // Camera center
    pixel00_loc: Point3,  // Location of pixel 0, 0
    pixel_delta_u: DVec3, // Offset to pixel to the right
    pixel_delta_v: DVec3,
    defocus_disk_u: DVec3,
    defocus_disk_v: DVec3,
}

impl Camera {
    pub fn new() -> Self {
        Self {
            aspect_ratio: 16.0 / 9.0,
            image_width: 400,
            sample_per_pixel: 100,
            max_depth: 10,
            image_height: 1,
            vfov: 90.0,
            lookfrom: dvec3(0.0, 0.0, 0.0),
            lookat: dvec3(0.0, 0.0, -1.0),
            vup: dvec3(0.0, 1.0, 0.0),
            defocus_angle: 0.0,
            focus_dist: 10.0,
            background: Color::ZERO,
            use_sky: true,
            center: Point3::ZERO,
            pixel_sample_scale: 0.0,
            pixel00_loc: Point3::ZERO,
            pixel_delta_u: DVec3::ZERO,
            pixel_delta_v: DVec3::ZERO,
            defocus_disk_u: DVec3::ZERO,
            defocus_disk_v: DVec3::ZERO,
        }
    }
    pub fn render(
        &mut self,
        world: &dyn Hittable,
        window: &mut Window,
        buffer: &mut Vec<u32>,
    ) -> std::io::Result<()> {
        self.initialize();

        let file = File::create("image.ppm")?;
        let mut writer = BufWriter::new(file);

        buffer.resize(self.image_width * self.image_height, 0); //window rendering

        writeln!(
            writer,
            "P3\n{} {} \n255",
            self.image_width, self.image_height
        )?;

        let mut cancel_render = false;
        let now = time::Instant::now();
        for j in 0..self.image_height {
            if !window.is_open() || window.is_key_down(Key::Escape) {
                cancel_render = true;
                break;
            } //window

            let progress = format!(
                "RayTracer | Progress: {:.2}% | Render time: {:.2}s                 ",
                (j as f32 / self.image_height as f32) * 100.0,
                now.elapsed().as_secs_f32()
            );
            print!("\r{}", progress);
            std::io::stdout().flush()?;

            window.set_title(&progress); //window rendering

            for i in 0..self.image_width {
                let mut pixel_color = color(0.0, 0.0, 0.0);
                for _ in 0..self.sample_per_pixel {
                    let r = self.get_ray(i, j);
                    pixel_color += self.ray_color(&r, self.max_depth, world);
                }
                write_color(&mut writer, self.pixel_sample_scale * pixel_color)?;
                buffer[j * self.image_width + i] = u32_color(self.pixel_sample_scale * pixel_color); //window rendering
            }
            writeln!(writer)?;
            window
                .update_with_buffer(&buffer, self.image_width, self.image_height)
                .unwrap(); //window rendering
        }
        let elapsed = now.elapsed().as_secs_f32();
        let progess = format!(
            "RayTracer | Progress: Done   | Render time: {:.2}s                 ",
            elapsed
        );
        if cancel_render {
            println!(
                "\rRayTracer | Render Cancelled | Render time: {:.2}s                 ",
                elapsed
            );
        } else {
            window.set_title(&progess);
            println!("\r{}", progess);
        }

        writer.flush()?;
        Ok(())
    }

    fn initialize(&mut self) {
        self.image_height = (self.image_width as f64 / self.aspect_ratio) as usize;

        self.pixel_sample_scale = 1.0 / self.sample_per_pixel as f64;

        self.center = self.lookfrom;

        let theta = self.vfov.to_radians();
        let h = (theta / 2.0).tan();
        let viewport_height = 2.0 * h * self.focus_dist;
        let viewport_width = viewport_height * (self.image_width as f64 / self.image_height as f64);

        let w = (self.lookfrom - self.lookat).normalize();
        let u = self.vup.cross(w).normalize();
        let v = w.cross(u);

        let viewport_u = viewport_width * u;
        let viewport_v = viewport_height * -v;

        self.pixel_delta_u = viewport_u / self.image_width as f64;
        self.pixel_delta_v = viewport_v / self.image_height as f64;

        let pixel_upper_left =
            self.center - (self.focus_dist * w) - viewport_u * 0.5 - viewport_v * 0.5;

        self.pixel00_loc = pixel_upper_left + 0.5 * (self.pixel_delta_u + self.pixel_delta_v);

        let defocus_radius = self.focus_dist * (self.defocus_angle / 2.0).to_radians();
        self.defocus_disk_u = u * defocus_radius;
        self.defocus_disk_v = v * defocus_radius;
    }

    fn ray_color(&self, r: &Ray, depth: usize, world: &dyn Hittable) -> Color {
        if depth <= 0 {
            return color(0.0, 0.0, 0.0);
        }
        let mut rec = HitRecord::default();
        if world.hit(r, Interval::new(0.001, INFINITY), &mut rec) {
            let mut scattered = Ray::default();
            let mut attenuation = Color::default();
            if let Some(mat) = &rec.mat {
                let color_from_emission = mat.emitted();
                if mat.scatter(r, &rec, &mut attenuation, &mut scattered) {
                    return color_from_emission
                        + (attenuation * self.ray_color(&scattered, depth - 1, world));
                } else {
                    return color_from_emission;
                }
            }

            return color(0.0, 0.0, 0.0);
        }
        if self.use_sky {
            let unit_direction = r.dir().normalize();
            let a = 0.5 * (unit_direction.y + 1.0);
            (1.0 - a) * color(1.0, 1.0, 1.0) + a * color(0.5, 0.7, 1.0)
        } else {
            self.background
        }
    }

    fn get_ray(&self, i: usize, j: usize) -> Ray {
        let offset = self.sample_square();
        let pixel_sample = self.pixel00_loc
            + ((i as f64 + offset.x) * self.pixel_delta_u)
            + ((j as f64 + offset.y) * self.pixel_delta_v);
        let ray_origin = if self.defocus_angle <= 0.0 {
            self.center
        } else {
            self.defocus_disk_sample()
        };
        let ray_direction = pixel_sample - ray_origin;
        let ray_time = rand_f64();
        ray(ray_origin, ray_direction, ray_time)
    }

    fn sample_square(&self) -> DVec3 {
        dvec3(rand_f64() - 0.5, rand_f64() - 0.5, 0.0)
    }
    fn defocus_disk_sample(&self) -> Point3 {
        let p = rand_in_unit_disk();
        self.center + (p[0] * self.defocus_disk_u) + (p[1] * self.defocus_disk_v)
    }
}
