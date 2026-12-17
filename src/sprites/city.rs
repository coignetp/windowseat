use super::*;
impl Sprite {
    pub(super) fn cyberpunk_tower(self, c: &mut Canvas, light: Light, key: u64) {
        let width = 16 + (key % 9) as i32;
        let height = 58 + ((key >> 8) % 44) as i32;
        let wall = light.haze(mix(rgb(0x554056), rgb(0x241d32), light.night * 0.35), 0.18);
        let side = light.haze(rgb(0x302438), 0.12);
        let roof = light.haze(rgb(0x8a6c85), 0.18);
        self.rect(c, -width, -height, width * 2, height, wall);
        self.rect(c, -width, -height, 5, height, side);
        self.rect(c, -width + 4, -height - 5, width * 2 - 8, 5, roof);
        match (key >> 16) % 3 {
            0 => self.rect(c, -width + 8, -height - 10, width, 5, side),
            1 => self.rect(c, 1, -height - 9, width - 4, 4, wall),
            _ => {}
        }
        self.rect(c, -width - 1, -2, width * 2 + 2, 2, side);
        // Reduce window work before individual pixels begin to shimmer at
        // distance. The coarser passes retain the building silhouette.
        let floor_step = if self.scale < 0.38 {
            4
        } else if self.scale < 0.7 {
            2
        } else {
            1
        };
        let room_step = if self.scale < 0.38 {
            3
        } else if self.scale < 0.7 {
            2
        } else {
            1
        };
        for floor in (0..height / 5).step_by(floor_step) {
            for room in (0..(width * 2 - 8) / 5).step_by(room_step) {
                let id = crate::random::hash(key ^ (floor * 37 + room * 101) as u64);
                let occupancy = hash(key ^ (floor as u64) << 32);
                let lit = id % 100 < 12 + occupancy % 54;
                let window = if lit {
                    let color = match (id >> 9) % 7 {
                        0 => 0xf05eaa,
                        1 => 0xb577dc,
                        _ => 0xffb45f,
                    };
                    let dusk = crate::world::smooth(f64::from(light.night - 0.20) / 0.22) as f32;
                    mix(light.haze(rgb(0x342a3d), 0.08), rgb(color), dusk)
                } else {
                    light.haze(rgb(0x342a3d), 0.08)
                };
                let x = -width + 5 + room * 5;
                let y = -height + 5 + floor * 5;
                self.rect(c, x, y, 3, 2, side);
                self.rect(c, x + 1, y, 2, 1, window);
            }
        }
        if key % 2 == 0 {
            let sign = light.haze(rgb(if key & 8 == 0 { 0xf02c86 } else { 0xff7f3f }), 0.02);
            self.rect(c, width - 12, -height / 2, 10, 27, side);
            self.rect(c, width - 11, -height / 2 + 2, 8, 21, sign);
            self.rect(c, width - 10, -height / 2 + 6, 6, 2, rgb(0xffdfa0));
            self.rect(c, width - 10, -height / 2 + 14, 6, 2, rgb(0xffdfa0));
        }
        if key % 4 == 0 {
            self.rect(c, -2, -height - 12, 1, 8, side);
            self.rect(c, -2, -height - 13, 1, 1, light.haze(rgb(0xf05c9d), 0.08));
        }
    }
}
