pub const WIDTH: i32 = 480;
pub const HEIGHT: i32 = 270;

pub type Color = [u8; 3];

pub fn rgb(hex: u32) -> Color {
    [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8]
}

pub fn mix(a: Color, b: Color, amount: f32) -> Color {
    let t = amount.clamp(0.0, 1.0);
    std::array::from_fn(|i| {
        (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t).round() as u8
    })
}

pub struct Canvas {
    pub pixels: Vec<Color>,
    layer_buffer: Vec<Color>,
    terrain_depth: Vec<f32>,
    water: Vec<bool>,
    pub passes: Option<Vec<(&'static str, Vec<u8>)>>,
    sprite_depth: Option<f32>,
    record_occluders: bool,
}

impl Canvas {
    pub fn new() -> Self {
        Self {
            pixels: vec![[0; 3]; (WIDTH * HEIGHT) as usize],
            layer_buffer: Vec::new(),
            terrain_depth: Vec::new(),
            water: Vec::new(),
            passes: None,
            sprite_depth: None,
            record_occluders: false,
        }
    }

    pub fn checkpoint(&mut self, label: &'static str) {
        if let Some(passes) = &mut self.passes {
            passes.push((label, self.pixels.as_flattened().to_vec()));
        }
    }

    pub fn dissolve_from(&mut self, source: &[Color], progress: f32) {
        debug_assert_eq!(source.len(), self.pixels.len());
        for (pixel, &old) in self.pixels.iter_mut().zip(source) {
            *pixel = mix(old, *pixel, progress);
        }
    }

    /// Move the rendered view by a few pixels while extending edge pixels.
    /// `layer_buffer` retains the scratch allocation across live frames.
    pub fn offset_view(&mut self, dx: i32, dy: i32, bounds: (i32, i32, i32, i32)) {
        if dx == 0 && dy == 0 {
            return;
        }
        let (x, y, width, height) = bounds;
        let left = x.clamp(0, WIDTH);
        let top = y.clamp(0, HEIGHT);
        let right = (x + width).clamp(0, WIDTH);
        let bottom = (y + height).clamp(0, HEIGHT);
        if left >= right || top >= bottom {
            return;
        }
        let area_width = (right - left) as usize;
        let area_height = (bottom - top) as usize;
        self.layer_buffer.resize(area_width * area_height, [0; 3]);
        for row in 0..area_height {
            let source = ((top as usize + row) * WIDTH as usize + left as usize)
                ..((top as usize + row) * WIDTH as usize + right as usize);
            self.layer_buffer[row * area_width..(row + 1) * area_width]
                .copy_from_slice(&self.pixels[source]);
        }
        for y in top..bottom {
            let source_y = (y - dy).clamp(top, bottom - 1);
            for x in left..right {
                let source_x = (x - dx).clamp(left, right - 1);
                let destination = (y * WIDTH + x) as usize;
                let source = (source_y - top) as usize * area_width + (source_x - left) as usize;
                self.pixels[destination] = self.layer_buffer[source];
            }
        }
    }

    /// Composite a small animated layer without allocating a full second frame.
    pub fn layer(
        &mut self,
        bounds: (i32, i32, i32, i32),
        opacity: f32,
        paint: impl FnOnce(&mut Self),
    ) {
        if opacity <= 0.0 {
            return;
        }
        if opacity >= 1.0 {
            paint(self);
            return;
        }
        let (x, y, w, h) = bounds;
        let left = x.clamp(0, WIDTH);
        let right = (x + w).clamp(0, WIDTH);
        let rows = y.clamp(0, HEIGHT)..(y + h).clamp(0, HEIGHT);
        if left >= right || rows.is_empty() {
            return;
        }
        let range = |row| (row * WIDTH + left) as usize..(row * WIDTH + right) as usize;
        let mut saved = std::mem::take(&mut self.layer_buffer);
        saved.clear();
        saved.reserve(rows.len() * (right - left) as usize);
        for row in rows.clone() {
            saved.extend_from_slice(&self.pixels[range(row)]);
        }
        paint(self);
        for (row, old) in rows.zip(saved.chunks_exact((right - left) as usize)) {
            for (pixel, &before) in self.pixels[range(row)].iter_mut().zip(old) {
                if *pixel != before {
                    *pixel = mix(before, *pixel, opacity);
                }
            }
        }
        self.layer_buffer = saved;
    }

    pub fn begin_terrain(&mut self) {
        self.sprite_depth = None;
        self.terrain_depth.resize(self.pixels.len(), f32::INFINITY);
        self.water.resize(self.pixels.len(), false);
        self.water.fill(false);
        self.terrain_depth.fill(f32::INFINITY);
    }

    // Each worker owns disjoint row slices across all three buffers.
    pub fn terrain_stripes(&mut self, count: usize) -> Vec<TerrainStripe<'_>> {
        assert_eq!(WIDTH as usize % count, 0);
        let width = WIDTH as usize / count;
        let mut stripes: Vec<_> = (0..count)
            .map(|i| TerrainStripe {
                start: i * width,
                width,
                rows: Vec::with_capacity(HEIGHT as usize),
            })
            .collect();
        for (i, ((pixels, depth), water)) in self
            .pixels
            .chunks_exact_mut(width)
            .zip(self.terrain_depth.chunks_exact_mut(width))
            .zip(self.water.chunks_exact_mut(width))
            .enumerate()
        {
            stripes[i % count].rows.push(TerrainRow {
                pixels,
                depth,
                water,
            });
        }
        stripes
    }

    #[cfg(test)]
    pub fn terrain_column(
        &mut self,
        x: i32,
        top: i32,
        bottom: i32,
        distance: f32,
        color: Option<Color>,
    ) {
        self.terrain_stripes(1)[0].terrain_column(x as usize, top, bottom, distance, color);
    }

    /// Reflections lie on the water surface, closer than the hull. Draw
    /// before sprites so nearer objects still cover the reflected pixels.
    pub fn ripple(&mut self, x: i32, y: i32, color: Color, strength: f32) {
        if (0..WIDTH).contains(&x) && (0..HEIGHT).contains(&y) {
            let i = (y * WIDTH + x) as usize;
            if self.water[i] {
                self.pixels[i] = mix(self.pixels[i], color, strength);
            }
        }
    }

    pub fn sprite_depth(&mut self, depth: Option<f32>) {
        self.sprite_depth = depth.map(|d| d - (d * 0.009).max(0.28));
    }

    /// During a cab encounter, retain the nearest painted object for
    /// testing later train strips. Holes between posts remain transparent.
    pub fn record_occluders(&mut self, enabled: bool) {
        self.record_occluders = enabled;
    }

    fn visible(&mut self, index: usize) -> bool {
        let Some(depth) = self.sprite_depth else {
            return true;
        };
        if depth > self.terrain_depth[index] {
            return false;
        }
        if self.record_occluders {
            self.terrain_depth[index] = depth;
        }
        true
    }

    pub fn dot(&mut self, x: i32, y: i32, color: Color) {
        if (0..WIDTH).contains(&x) && (0..HEIGHT).contains(&y) {
            let i = (y * WIDTH + x) as usize;
            if self.visible(i) {
                self.pixels[i] = color;
            }
        }
    }

    pub fn blend(&mut self, x: i32, y: i32, color: Color, amount: f32) {
        if (0..WIDTH).contains(&x) && (0..HEIGHT).contains(&y) {
            let i = (y * WIDTH + x) as usize;
            if self.visible(i) {
                let pixel = &mut self.pixels[i];
                *pixel = mix(*pixel, color, amount);
            }
        }
    }

    pub fn span(&mut self, x0: i32, x1: i32, y: i32, color: Color) {
        let start = x0.clamp(0, WIDTH);
        let end = x1.clamp(0, WIDTH);
        if (0..HEIGHT).contains(&y) && start < end {
            let start = (y * WIDTH + start) as usize;
            let end = (y * WIDTH + end) as usize;
            if self.sprite_depth.is_none() {
                self.pixels[start..end].fill(color);
            } else {
                for i in start..end {
                    if self.visible(i) {
                        self.pixels[i] = color;
                    }
                }
            }
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        for row in y.max(0)..(y + h).min(HEIGHT) {
            self.span(x, x + w, row, color);
        }
    }

    pub fn line(&mut self, a: (i32, i32), b: (i32, i32), color: Color) {
        let (mut x, mut y) = a;
        let dx = (b.0 - x).abs();
        let dy = -(b.1 - y).abs();
        let sx = if x < b.0 { 1 } else { -1 };
        let sy = if y < b.1 { 1 } else { -1 };
        let mut error = dx + dy;
        loop {
            self.dot(x, y, color);
            if (x, y) == b {
                break;
            }
            let twice = 2 * error;
            if twice >= dy {
                error += dy;
                x += sx;
            }
            if twice <= dx {
                error += dx;
                y += sy;
            }
        }
    }

    pub fn polygon(&mut self, points: &[(i32, i32)], color: Color) {
        let first = points.iter().map(|p| p.1).min().unwrap_or(0).max(0);
        let last = points.iter().map(|p| p.1).max().unwrap_or(0).min(HEIGHT);
        let mut cuts = Vec::with_capacity(points.len());
        for y in first..last {
            cuts.clear();
            for i in 0..points.len() {
                let (x0, y0) = points[i];
                let (x1, y1) = points[(i + 1) % points.len()];
                if (y0.min(y1)..y0.max(y1)).contains(&y) {
                    cuts.push(
                        x0 as f32
                            + (y as f32 + 0.5 - y0 as f32) * (x1 - x0) as f32 / (y1 - y0) as f32,
                    );
                }
            }
            cuts.sort_unstable_by(f32::total_cmp);
            for pair in cuts.chunks_exact(2) {
                self.span(pair[0].ceil() as i32, pair[1].ceil() as i32, y, color);
            }
        }
    }

    pub fn ellipse(&mut self, x: i32, y: i32, rx: i32, ry: i32, color: Color) {
        for dy in -ry..=ry {
            let width = ((1.0 - (dy as f32 / ry.max(1) as f32).powi(2)).sqrt() * rx as f32) as i32;
            self.span(x - width, x + width + 1, y + dy, color);
        }
    }

    pub fn scale_into(&self, width: u32, height: u32, target: &mut Vec<u8>) {
        let stride = width as usize * 3;
        let (w, h) = if u64::from(width) * HEIGHT as u64 > u64::from(height) * WIDTH as u64 {
            ((height * WIDTH as u32 / HEIGHT as u32).max(1), height)
        } else {
            (width, (width * HEIGHT as u32 / WIDTH as u32).max(1))
        };
        target.resize(stride * height as usize, 0);
        let x0 = ((width - w) / 2) as usize * 3;
        let y0 = ((height - h) / 2) as usize;
        if (w, h) != (width, height) {
            target.fill(18);
        }
        if (w, h) == (WIDTH as u32, HEIGHT as u32) && (width, height) == (w, h) {
            target.copy_from_slice(self.pixels.as_flattened());
            return;
        }
        // The default terminal resolution doubles both axes exactly.
        if (width, height) == (2 * WIDTH as u32, 2 * HEIGHT as u32) {
            for (row, pair) in self
                .pixels
                .chunks_exact(WIDTH as usize)
                .zip(target.chunks_exact_mut(2 * stride))
            {
                let (top, bottom) = pair.split_at_mut(stride);
                for (&[r, g, b], out) in row.iter().zip(top.chunks_exact_mut(6)) {
                    out.copy_from_slice(&[r, g, b, r, g, b]);
                }
                bottom.copy_from_slice(top);
            }
            return;
        }
        let mut prev = usize::MAX;
        for dy in 0..h as usize {
            let y = y0 + dy;
            let start = y * stride + x0;
            let source = dy * HEIGHT as usize / h as usize;
            if source == prev {
                target.copy_within(start - stride..start - stride + w as usize * 3, start);
                continue;
            }
            prev = source;
            let row = &self.pixels[source * WIDTH as usize..(source + 1) * WIDTH as usize];
            for (dx, pixel) in target[start..start + w as usize * 3]
                .chunks_exact_mut(3)
                .enumerate()
            {
                pixel.copy_from_slice(&row[dx * WIDTH as usize / w as usize]);
            }
        }
    }
}

pub struct TerrainStripe<'a> {
    pub start: usize,
    pub width: usize,
    pub rows: Vec<TerrainRow<'a>>,
}

pub struct TerrainRow<'a> {
    pub pixels: &'a mut [Color],
    pub depth: &'a mut [f32],
    pub water: &'a mut [bool],
}

impl TerrainStripe<'_> {
    pub fn terrain_column(
        &mut self,
        column: usize,
        top: i32,
        bottom: i32,
        distance: f32,
        color: Option<Color>,
    ) {
        for line in &mut self.rows[top as usize..bottom as usize] {
            line.depth[column] = distance;
            line.water[column] = color.is_none();
            if let Some(v) = color {
                line.pixels[column] = v;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approach_respects_posts_and_gaps_by_depth() {
        let mut c = Canvas::new();
        c.begin_terrain();
        c.record_occluders(true);
        c.sprite_depth(Some(12.));
        c.rect(1, 0, 1, 6, rgb(0xff0000));
        c.sprite_depth(Some(40.));
        c.dot(3, 0, rgb(0xff0000));
        c.record_occluders(false);
        c.sprite_depth(Some(25.));
        c.span(0, 4, 0, rgb(0x0000ff));
        assert_eq!(
            &c.pixels[..4],
            &[rgb(255), rgb(0xff0000), rgb(255), rgb(255)]
        );
    }

    #[test]
    fn offset_view_shifts_pixels_and_extends_the_edges() {
        let mut canvas = Canvas::new();
        for (index, pixel) in canvas.pixels.iter_mut().enumerate() {
            *pixel = [(index % 256) as u8, 0, 0];
        }
        canvas.offset_view(1, -1, (0, 0, WIDTH, HEIGHT));
        assert_eq!(canvas.pixels[0], [(WIDTH as usize % 256) as u8, 0, 0]);
        assert_eq!(canvas.pixels[1], [(WIDTH as usize % 256) as u8, 0, 0]);
        assert_eq!(
            canvas.pixels[(HEIGHT as usize - 1) * WIDTH as usize],
            canvas.pixels[(HEIGHT as usize - 1) * WIDTH as usize + 1]
        );
        let moved = canvas.pixels.clone();
        canvas.offset_view(0, 0, (0, 0, WIDTH, HEIGHT));
        assert_eq!(canvas.pixels, moved);
    }

    #[test]
    fn bounded_view_offset_leaves_the_carriage_frame_untouched() {
        let mut canvas = Canvas::new();
        for (index, pixel) in canvas.pixels.iter_mut().enumerate() {
            *pixel = [(index % 251) as u8, 0, 0];
        }
        let original = canvas.pixels.clone();
        canvas.offset_view(1, 0, (10, 10, 20, 20));
        assert_eq!(
            canvas.pixels[(10 * WIDTH + 9) as usize],
            original[(10 * WIDTH + 9) as usize]
        );
        assert_eq!(
            canvas.pixels[(10 * WIDTH + 11) as usize],
            original[(10 * WIDTH + 10) as usize]
        );
        assert_eq!(
            canvas.pixels[(11 * WIDTH + 30) as usize],
            original[(11 * WIDTH + 30) as usize]
        );
    }
}
