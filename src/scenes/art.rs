use ratatui::{buffer::Buffer, layout::Rect, style::Color};

use crate::theme::*;

pub struct Art<'a> {
    buf: &'a mut Buffer,
    area: Rect,
    pub w: i32,
    pub h: i32,
    pub tick: u64,
    pub air: super::atmosphere::Air,
}

impl<'a> Art<'a> {
    pub fn new(buf: &'a mut Buffer, area: Rect, tick: u64, air: super::atmosphere::Air) -> Self {
        Self {
            buf,
            area,
            w: area.width.into(),
            h: area.height.into(),
            tick,
            air,
        }
    }
}

pub const fn rgb(hex: u32) -> Color {
    Color::from_u32(hex)
}

// Fixed spatial noise keeps the same rooflines, windows and stars between frames.
pub fn noise(x: i32, y: i32) -> i32 {
    let mut n = (x as u32)
        .wrapping_mul(374761393)
        .wrapping_add((y as u32).wrapping_mul(668265263));
    n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    ((n ^ (n >> 16)) & 0x7fff_ffff) as i32
}

pub fn mix(a: Color, b: Color, amount: f32) -> Color {
    let (Color::Rgb(r, g, b), Color::Rgb(x, y, z)) = (a, b) else {
        return a;
    };
    let blend = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * amount.clamp(0., 1.)) as u8;
    Color::Rgb(blend(r, x), blend(g, y), blend(b, z))
}

impl Art<'_> {
    // All scene coordinates are local. Clipping here lets a cloud, train, or tree
    // extend beyond the edge without overwriting the rest of the interface.
    pub fn put(&mut self, x: i32, y: i32, ch: char, fg: Color) {
        debug_assert!(ch.is_ascii_graphic() || ch == ' ');
        if (0..self.w).contains(&x) && (0..self.h).contains(&y) {
            self.buf[(self.area.x + x as u16, self.area.y + y as u16)]
                .set_char(ch)
                .set_fg(fg);
        }
    }

    // A shaded character can obscure a more distant layer.
    pub fn ink(&mut self, x: i32, y: i32, ch: char, fg: Color, bg: Color) {
        if (0..self.w).contains(&x) && (0..self.h).contains(&y) {
            self.put(x, y, ch, fg);
            self.buf[(self.area.x + x as u16, self.area.y + y as u16)].set_bg(bg);
        }
    }

    // Light falls off towards the edge of an ellipse measured in terminal cells.
    pub fn glow(&mut self, x: i32, y: i32, radii: (i32, i32), tint: Color, strength: f32) {
        let (rx, ry) = radii;
        if rx <= 0 || ry <= 0 {
            return;
        }
        for j in (y - ry).max(0)..=(y + ry).min(self.h - 1) {
            let dy = (j - y) as f32 / ry as f32;
            for i in (x - rx).max(0)..=(x + rx).min(self.w - 1) {
                let dx = (i - x) as f32 / rx as f32;
                let falloff = 1. - dx * dx - dy * dy;
                if falloff > 0. {
                    let cell = &mut self.buf[(self.area.x + i as u16, self.area.y + j as u16)];
                    cell.set_bg(mix(cell.bg, tint, strength * falloff.powi(3)));
                }
            }
        }
    }

    pub fn colors(&self, x: i32, y: i32) -> (Color, Color) {
        let cell = &self.buf[(self.area.x + x as u16, self.area.y + y as u16)];
        (cell.fg, cell.bg)
    }

    // Scene drawing uses single-column ASCII throughout.
    pub fn glyph(&self, x: i32, y: i32) -> char {
        let cell = &self.buf[(self.area.x + x as u16, self.area.y + y as u16)];
        cell.symbol().as_bytes()[0] as char
    }

    pub fn text(&mut self, x: i32, y: i32, s: &str, fg: Color) {
        for (i, ch) in s.chars().enumerate() {
            if ch != ' ' {
                self.put(x + i as i32, y, ch, fg);
            }
        }
    }

    pub fn sky(&mut self, horizon: i32, top: Color, bottom: Color) {
        let (top, bottom) = self.air.sky(top, bottom);
        for y in 0..self.h {
            let sunset = mix(top, bottom, (y as f32 / horizon.max(1) as f32).powf(1.6));
            // Keep a quiet wash of color behind the glyphs, fading below the skyline.
            let below = (y - horizon).max(0) as f32 / (self.h - horizon).max(1) as f32;
            let shade = mix(BG, sunset, 0.90 - below * 0.62);
            for x in 0..self.w {
                self.buf[(self.area.x + x as u16, self.area.y + y as u16)]
                    .set_char(' ')
                    .set_fg(shade)
                    .set_bg(shade);
            }
        }
        self.sky_details(horizon);
    }

    pub fn stars(&mut self, height: i32) {
        for y in 0..height {
            for x in 0..self.w {
                let n = noise(x, y + 27);
                if n % 47 == 0 {
                    let pulse = (self.tick as f32 / 13. + (n % 19) as f32).sin();
                    let color = mix(
                        rgb(0x666293),
                        if n % 2 == 0 { YELLOW } else { LAVENDER },
                        0.58 + pulse * 0.4,
                    );
                    self.put(
                        x,
                        y,
                        match n % 16 {
                            0 => '*',
                            1 => '+',
                            2..5 => '\'',
                            _ => '.',
                        },
                        color,
                    );
                }
            }
        }
    }

    pub fn clouds(&mut self, height: i32, color: Color) {
        let period = self.w + 32;
        for i in 0..=(self.w / 46).max(1) {
            let drift = self.tick / (19 + (i % 3) as u64 * 9);
            let x = (i * 48 + 21 + (drift % period as u64) as i32) % period - 31;
            let y = height * [7, 4, 6, 3][(i % 4) as usize] / 10;
            let shadow = mix(color, BG, 0.32);
            if self.h >= 20 && i % 2 == 0 {
                self.text(x + 9, y - 2, "_.--.", shadow);
                self.text(x + 3, y - 1, "_..-''     `--.._", color);
                self.text(x, y, "--'   ... ---.._   `---...    -", shadow);
                self.text(x + 4, y + 1, "-    ----    ---", shadow);
            } else if self.h > 12 {
                self.text(x + 4, y - 1, "_.---.._", color);
                self.text(x, y, ". -'   _    `--...  -", shadow);
            } else {
                self.text(x, y, "_ .-~-. __", color);
            }
        }
    }

    pub fn hills(&mut self, base: i32, height: i32, color: Color, seed: i32) {
        if height < 1 {
            return;
        }
        let color = mix(color, self.air.foliage(), 0.09 + 0.31 * self.air.daylight());
        let width = self.w.max(48) as f32;
        let ridge = |x: i32| {
            let p = x as f32 * 8. / width + seed as f32;
            let shape = 0.54 + 0.18 * p.sin() + 0.13 * (p * 2.3).cos() + 0.06 * (p * 5.2).sin();
            base - (shape * height as f32).round() as i32
        };
        for x in 0..self.w {
            let top = ridge(x);
            let contour = match ridge(x + 1) - ridge(x - 1) {
                0 => '_',
                1.. => '\\',
                _ => '/',
            };
            for y in top..base {
                let n = noise(x, y);
                let ch = match n % 14 {
                    0 => ':',
                    1..=4 => '.',
                    5 if y == top => '^',
                    _ => ' ',
                };
                let shade = mix(color, BG, 0.19 + 0.45 * (y - top) as f32 / height as f32);
                self.ink(x, y, ch, mix(shade, LAVENDER, 0.25), shade);
            }
            self.put(x, top - 1, contour, mix(color, LAVENDER, 0.36));
        }
    }

    // Distant pinpricks, mid-rise apartments and a darker row along the waterfront.
    pub fn city(&mut self, base: i32, height: i32, seed: i32) {
        for layer in 0..3 {
            let mut start = -layer;
            while start < self.w {
                let n = noise(start, seed + layer);
                let width = 3 + n % 5 + layer * 2;
                let floors = 1 + (n / 19 % height.max(1)) * (5 - layer * 2) / 5;
                let roof = base - floors;
                let wall = mix(
                    rgb(0x483c68),
                    rgb(0x10132b),
                    layer as f32 * 0.42 + (n % 7) as f32 * 0.026,
                );
                let wall = mix(wall, rgb(0x476080), self.air.daylight() * 0.46);
                let rim = mix(wall, LAVENDER, 0.38);
                let tint = [YELLOW, CYAN, PINK, LAVENDER, rgb(0xffaa85)][(n / 7 % 5) as usize];
                if n % 4 == 0 && height >= 4 {
                    self.put(start + 1, roof - 2, '|', rim);
                    self.put(start + 1, roof - 3, '.', PINK);
                }
                for i in 0..width {
                    let x = start + i;
                    let edge = i == 0 || i == width - 1;
                    self.put(
                        x,
                        roof - 1,
                        if edge { '.' } else { '_' },
                        if self.air.snowy_roofs() && !edge {
                            rgb(0xc1d7ea)
                        } else if n % 5 == 0 {
                            tint
                        } else {
                            rim
                        },
                    );
                    for y in roof..base {
                        let light = noise(x, y + seed);
                        // Keep most apartments stable. Only a few lights change at a time.
                        let occupied = light % 47 > 5 + (self.air.daylight() * 35.) as i32;
                        let lit = occupied
                            && (light % 29 != 0
                                || !(light as u64 + self.tick / 90).is_multiple_of(7));
                        let window = i % 2 == 1 && (y - roof) % 3 != 2;
                        let (ch, fg) = if edge {
                            ('|', rim)
                        } else if !window {
                            (' ', wall)
                        } else if layer == 0 {
                            (
                                if light % 3 == 0 { ':' } else { '.' },
                                mix(wall, tint, if lit { 0.55 } else { 0.14 }),
                            )
                        } else if light % 5 < 3 && lit {
                            let ch = [':', '+', 'o', '='][(n / 13 % 4) as usize];
                            (ch, mix(wall, tint, 0.58 + (light % 7) as f32 * 0.07))
                        } else {
                            ('.', rim)
                        };
                        self.ink(x, y, ch, fg, wall);
                    }
                }
                start += width;
            }
        }
    }

    pub fn water(&mut self, shore: i32, deep: Color) {
        let shore = shore.clamp(1, self.h);
        let Color::Rgb(r, g, b) = deep else { return };
        let seed = i32::from(r) + i32::from(g) * 3 + i32::from(b) * 7;
        let roughness = if self.air.clear() { 1. } else { 1.5 };
        let deep = mix(deep, rgb(0x398194), self.air.daylight() * 0.45);
        let sky = self.colors(self.w / 2, 0);
        for y in shore..self.h {
            let d = y - shore;
            let depth = d as f32 / (self.h - shore) as f32;
            let shade = mix(deep, BG, 0.15 + depth * 0.7);
            for x in 0..self.w {
                let spacing = 1. + depth * 2.;
                let p = x as f32 * 0.39 / spacing + d as f32 * 2.9 + self.tick as f32 * 0.055;
                let wave = p.sin() + (p * 0.61 + seed as f32 * 0.13).cos();
                let dx = (wave * depth * 2. * roughness).round() as i32;
                let source = shore - 1 - d;
                let (light, reflection) = if source >= 0 {
                    self.colors((x + dx).clamp(0, self.w - 1), source)
                } else {
                    sky
                };
                let glint = mix(mix(reflection, light, 0.62), LAVENDER, 0.10);
                let ripples = wave + (noise(x / 3, d + seed) % 13) as f32 * 0.075;
                let ch = if ripples > 2. {
                    '~'
                } else if ripples > 1.1 {
                    '-'
                } else if ripples > 0.6 {
                    '_'
                } else if ripples > 0. {
                    '.'
                } else {
                    ' '
                };
                let bg = mix(shade, reflection, 0.64 - 0.49 * depth);
                self.ink(x, y, ch, mix(bg, glint, 0.48 + depth * 0.13), bg);
            }
        }
    }
}

impl Art<'_> {
    pub fn sun(&mut self, x: i32, y: i32, color: Color) {
        let r = (self.h / 13).min(self.w / 12);
        self.glow(x, y, (r * 7 + 6, r * 4 + 3), color, 0.5);
        if r == 0 {
            self.put(x, y, 'O', color);
            return;
        }
        for dy in -r..=r {
            let width = (4. * ((r * r - dy * dy) as f32) + 1.).sqrt() as i32;
            for dx in -width..=width {
                self.ink(
                    x + dx,
                    y + dy,
                    if dx.abs() == width { '.' } else { ' ' },
                    CREAM,
                    color,
                );
            }
        }
    }
}
