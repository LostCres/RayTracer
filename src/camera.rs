use crate::prelude::*;
pub struct Camera {
    pub aspect_ratio: f32,
    pub image_width: usize,
    pub sample_per_pixel: usize,
    image_height: usize, // Rendered image image_height
    pixel_sample_scale: f32,
    center: Point3,      // Camera center
    pixel00_loc: Point3, // Location of pixel 0, 0
    pixel_delta_u: Vec3, // Offset to pixel to the right
    pixel_delta_v: Vec3,
}

impl Camera {
    pub fn new(aspect_ratio: f32, image_width: usize, sample_per_pixel: usize) -> Self {
        Self {
            aspect_ratio,
            image_width,
            sample_per_pixel,
            image_height: 1,
            center: Point3::ZERO,
            pixel_sample_scale: 0.0,
            pixel00_loc: Point3::ZERO,
            pixel_delta_u: Vec3::ZERO,
            pixel_delta_v: Vec3::ZERO,
        }
    }
    pub fn render(&mut self, world: &dyn Hittable) -> std::io::Result<()> {
        self.initialize();
        let file = File::create("image.ppm")?;
        let mut writer = BufWriter::new(file);

        writeln!(
            writer,
            "P3\n{} {} \n255",
            self.image_width, self.image_height
        )?;

        for j in 0..self.image_height {
            print!("\rScanlines remaining {}", self.image_height - j);
            for i in 0..self.image_width {
                let mut pixel_color = color(0.0, 0.0, 0.0);
                for _ in 0..self.sample_per_pixel {
                    let r = self.get_ray(i, j);
                    pixel_color += Self::ray_color(&r, world);
                }
                write_color(&mut writer, self.pixel_sample_scale * pixel_color)?;
            }
            writeln!(writer, "")?;
        }
        print!("\rDone.                      ");
        writer.flush()?;
        Ok(())
    }

    fn initialize(&mut self) {
        self.image_height = (self.image_width as f32 / self.aspect_ratio) as usize;

        self.pixel_sample_scale = 1.0 / self.sample_per_pixel as f32;

        let focal_length = 1.0;
        let viewport_height = 2.0;
        let viewport_width = viewport_height * (self.image_width as f32 / self.image_height as f32);
        self.center = point3(0.0, 0.0, 0.0);

        let viewport_u = vec3(viewport_width, 0.0, 0.0);
        let viewport_v = vec3(0.0, -viewport_height, 0.0);

        self.pixel_delta_u = viewport_u / self.image_width as f32;
        self.pixel_delta_v = viewport_v / self.image_height as f32;

        let pixel_upper_left =
            self.center - vec3(0.0, 0.0, focal_length) - viewport_u * 0.5 - viewport_v * 0.5;

        self.pixel00_loc = pixel_upper_left + 0.5 * (self.pixel_delta_u + self.pixel_delta_v);
    }

    fn ray_color(r: &Ray, world: &dyn Hittable) -> Color {
        let mut rec = HitRecord::default();
        if world.hit(r, Interval::new(0.0, INFINITY), &mut rec) {
            let direction = rand_on_hemisphere(rec.normal);
            return 0.5 * Self::ray_color(&Ray::new(rec.p, direction), world);
        }
        let unit_direction = r.dir.normalize();
        let a = 0.5 * (unit_direction.y + 1.0);
        (1.0 - a) * color(1.0, 1.0, 1.0) + a * color(0.5, 0.7, 1.0)
    }

    fn get_ray(&self, i: usize, j: usize) -> Ray {
        let offset = self.sample_square();
        let pixel_sample = self.pixel00_loc
            + ((i as f32 + offset.x) * self.pixel_delta_u)
            + ((j as f32 + offset.y) * self.pixel_delta_v);
        let ray_origin = self.center;
        let ray_direction = pixel_sample - ray_origin;
        Ray::new(ray_origin, ray_direction)
    }

    fn sample_square(&self) -> Vec3 {
        vec3(rand_f32() - 0.5, rand_f32() - 0.5, 0.0)
    }
}
