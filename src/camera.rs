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
    pub tile_size: usize,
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
            tile_size: 32,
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

        let width = self.image_width;
        let height = self.image_height;
        buffer.resize(width * height, 0); //window rendering

        let shared_u32 = Mutex::new(vec![0u32; width * height]);

        let mut tiles = Vec::new();

        //top left corner for start points
        for x in (0..width).step_by(self.tile_size) {
            for y in (0..height).step_by(self.tile_size) {
                tiles.push((x, y));
            }
        }
        let tile_count = tiles.len();

        let completed_tiles = AtomicUsize::new(0);
        let cancel_flag = AtomicBool::new(false);

        let now = Instant::now();
        let cam_ref: &Self = self; //read only
        thread::scope(|s| {
            s.spawn(|| {
                tiles.par_iter().for_each(|&(tx, ty)| {
                    if cancel_flag.load(Ordering::Relaxed) {
                        return;
                    }
                    let tx_end = (tx + cam_ref.tile_size).min(width);
                    let ty_end = (ty + cam_ref.tile_size).min(height);

                    let tile_w = tx_end - tx;
                    let tile_h = ty_end - ty;
                    let mut u32_tile = vec![0u32; tile_w * tile_h];

                    for j in ty..ty_end {
                        let local_y = j - ty;
                        for i in tx..tx_end {
                            let local_x = i - tx;

                            let mut pixel_color = color(0.0, 0.0, 0.0);
                            for _ in 0..cam_ref.sample_per_pixel {
                                let r = cam_ref.get_ray(i, j);
                                pixel_color += cam_ref.ray_color(&r, cam_ref.max_depth, world);
                            }
                            let final_color = cam_ref.pixel_sample_scale * pixel_color;
                            u32_tile[local_y * tile_w + local_x] = u32_color(final_color);
                        }
                    }

                    let mut dst = shared_u32.lock().unwrap();
                    for local_y in 0..tile_h {
                        let dst_start = (ty + local_y) * width + tx;
                        let src_start = local_y * tile_w;
                        dst[dst_start..dst_start + tile_w]
                            .copy_from_slice(&u32_tile[src_start..src_start + tile_w]);
                    }
                    drop(dst);

                    completed_tiles.fetch_add(1, Ordering::Relaxed);
                });
            });
            while completed_tiles.load(Ordering::Relaxed) < tile_count {
                if !window.is_open() || window.is_key_down(Key::Escape) {
                    cancel_flag.store(true, Ordering::Relaxed);
                    break;
                }
                let tiles_done = completed_tiles.load(Ordering::Relaxed);
                let progress = format!(
                    "RayTracer | Progress: {:.2}% | Render time: {}                 ",
                    (tiles_done as f32 / tile_count as f32) * 100.0,
                    get_time(now.elapsed().as_secs_f32())
                );
                print!("\r{}", progress);
                let _ = std::io::stdout().flush();

                window.set_title(&progress); //window rendering

                buffer.copy_from_slice(&shared_u32.lock().unwrap());
                let _ = window.update_with_buffer(buffer, width, height);

                thread::sleep(Duration::from_millis(16));
            }
        });
        buffer.copy_from_slice(&shared_u32.lock().unwrap());
        let _ = window.update_with_buffer(buffer, width, height);

        let elapsed = get_time(now.elapsed().as_secs_f32());
        if cancel_flag.load(Ordering::Relaxed) {
            let progess = format!(
                "RayTracer | Render Cancelled | Render time: {}                 ",
                elapsed
            );
            window.set_title(&progess);
            println!("\r{}", progess);
            return Ok(());
        }

        let progess = format!(
            "RayTracer | Progress: Done   | Render time: {}                 ",
            elapsed
        );
        println!("\r{}", progess);
        window.set_title(&progess);

        //write to image.ppm
        let file = File::create("image.ppm")?;
        let mut writer = BufWriter::new(file);
        writeln!(
            writer,
            "P3\n{} {} \n255",
            self.image_width, self.image_height
        )?;

        let pixels = shared_u32.lock().unwrap();
        for j in 0..height {
            for i in 0..width {
                let p = pixels[j * width + i];
                write!(
                    writer,
                    "{}\t{}\t{}\t",
                    (p >> 16) & 0xFF,
                    (p >> 8) & 0xFF,
                    p & 0xFF
                )?;
            }
            writeln!(writer)?;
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
