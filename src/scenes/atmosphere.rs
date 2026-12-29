use super::art::{Art, mix, noise, rgb};
use crate::{
    preferences::{Light, Season, Settings, Weather},
    theme::*,
};
use ratatui::style::Color;
use time::OffsetDateTime;

#[derive(Clone, Copy)]
pub struct Air {
    pub hour: f32,
    pub weather: Weather,
    pub season: Season,
    pub temperate: bool,
}

impl Air {
    pub fn new(settings: &Settings, local: OffsetDateTime, temperate: bool) -> Self {
        let hour = match settings.light {
            Light::Auto => local.hour() as f32 + local.minute() as f32 / 60.,
            Light::Sunrise => 6.,
            Light::Day => 12.,
            Light::Sunset => 18.,
            Light::Night => 23.,
        };
        let season = match settings.season {
            Season::Auto => match local.month() as u8 {
                3..=5 => Season::Spring,
                6..=8 => Season::Summer,
                9..=11 => Season::Autumn,
                _ => Season::Winter,
            },
            other => other,
        };
        Self {
            hour,
            weather: settings.weather,
            season,
            temperate,
        }
    }
    pub fn label(self) -> &'static str {
        match self.hour as u8 {
            5..=6 => "Sunrise",
            7..=16 => "Day",
            17..=18 => "Sunset",
            _ => "Night",
        }
    }
    pub fn night(self) -> bool {
        self.hour < 5. || self.hour >= 19.
    }
    pub fn clear(self) -> bool {
        self.weather == Weather::Clear
    }
    pub fn daylight(self) -> f32 {
        ((7.5 - (self.hour - 12.).abs()) / 3.).clamp(0., 1.)
    }
    pub fn snowy_roofs(self) -> bool {
        self.weather == Weather::Snow
            || (self.temperate && self.season == Season::Winter && self.clear())
    }
    pub fn foliage(self) -> Color {
        match self.season {
            Season::Spring => rgb(0x99c875),
            Season::Autumn => rgb(0xdf8047),
            Season::Winter if self.temperate => rgb(0xc0d5e1),
            _ => rgb(0x419978),
        }
    }

    // Interpolate through dawn and dusk, retaining each artist's horizon tint.
    pub fn sky(self, top: Color, bottom: Color) -> (Color, Color) {
        let night = (rgb(0x090f2c), mix(rgb(0x373766), bottom, 0.19));
        let day = (rgb(0x296fa5), mix(rgb(0xbbe4e4), bottom, 0.18));
        let stops = [
            (0., night),
            (4.75, night),
            (6., (rgb(0x6864a0), rgb(0xffbd95))),
            (8., day),
            (16., day),
            (18., (rgb(0x49477b), rgb(0xff9673))),
            (19.5, night),
            (24., night),
        ];
        let pair = stops.windows(2).find(|s| self.hour <= s[1].0).unwrap();
        let [(t0, (a, b)), (t1, (c, d))] = [pair[0], pair[1]];
        let t = (self.hour - t0) / (t1 - t0);
        let haze = match self.weather {
            Weather::Clear => 0.,
            Weather::Storm => 0.8,
            _ => 0.48,
        };
        let overcast = if self.weather == Weather::Storm {
            rgb(0x29324b)
        } else {
            mix(rgb(0x35405a), rgb(0x91aaba), self.daylight())
        };
        let mut upper = mix(mix(a, c, t), top, 0.18);
        let mut lower = mix(mix(b, d, t), bottom, 0.20);
        let tint = match self.season {
            Season::Spring => PINK,
            Season::Autumn => rgb(0xff963e),
            Season::Winter => CYAN,
            _ => GREEN,
        };
        upper = mix(upper, tint, 0.04);
        lower = mix(lower, tint, 0.09);
        (mix(upper, overcast, haze), mix(lower, overcast, haze))
    }
}

impl Art<'_> {
    pub fn orb(&mut self, x: i32, y: i32, tint: Color) {
        if !self.air.clear() {
            return;
        }
        let color = if self.air.night() {
            rgb(0xe0ebff)
        } else {
            tint
        };
        self.sun(x, y, color);
    }

    pub fn sky_details(&mut self, horizon: i32) {
        if !self.air.clear() {
            return;
        }
        let height = horizon.max(1);
        if self.air.night() {
            self.stars(height * 2 / 3);
            let phase = (self.tick + 73) % 510;
            if phase < 25 && self.h >= 12 {
                let x = self.w / 6 + phase as i32 * 2;
                let y = phase as i32 / 5 + 1;
                let glow = (std::f32::consts::PI * phase as f32 / 25.).sin();
                for i in 0..9 {
                    let px = x - i;
                    let py = y - i / 5;
                    if px >= 0 && px < self.w && py >= 0 && py < self.h {
                        let bg = self.colors(px, py).1;
                        self.put(
                            px,
                            py,
                            if i == 0 { '*' } else { '-' },
                            mix(bg, CREAM, glow * (1. - i as f32 / 9.)),
                        );
                    }
                }
            }
        } else if self.h >= 10 {
            let x = ((self.tick / 8 + self.w as u64 / 5) % (self.w as u64 + 24)) as i32 - 10;
            for (i, dx) in [0, 6, -5].into_iter().enumerate() {
                let y = height / 6 + i as i32;
                let wings = if (self.tick / 4 + i as u64).is_multiple_of(3) {
                    "-v-"
                } else {
                    "\\_/"
                };
                self.text(x + dx, y, wings, rgb(0x354156));
            }
        }
    }

    pub fn fireflies(&mut self) {
        if self.air.season != Season::Summer || !self.air.night() || !self.air.clear() {
            return;
        }
        for i in 0..(self.w / 12).max(1) {
            let phase = self.tick as f32 / 24. + (noise(i, 8) % 90) as f32;
            let x = noise(i, 15) % self.w + (phase.cos() * 4.) as i32;
            let y = self.h * 3 / 4 + ((phase * 0.76).sin() * self.h as f32 * 0.19) as i32;
            let pulse = (phase * 1.6).sin().max(0.);
            if pulse > 0.1 {
                self.glow(x, y, (5, 2), GREEN, 0.36 * pulse);
                self.put(x, y, '.', mix(rgb(0x426055), YELLOW, pulse));
            }
        }
    }

    pub fn finish(&mut self) {
        let day = self.air.daylight();
        let weather = self.air.weather;
        let t = self.tick as f32;
        if weather == Weather::Fog || weather == Weather::Storm {
            let flash = if weather == Weather::Storm {
                (1. - (super::storm_phase(self.tick)).abs() / 8.).max(0.)
            } else {
                0.
            };
            let mist = mix(rgb(0x8191ae), rgb(0xdef4eb), day);
            for y in 0..self.h {
                let height = y as f32 / self.h as f32;
                for x in 0..self.w {
                    let (fg, bg) = self.colors(x, y);
                    let alpha = if weather == Weather::Storm {
                        flash * 0.26 * (1. - height)
                    } else {
                        let band = height - 0.52 + 0.09 * (x as f32 * 0.065 - t * 0.018).sin();
                        0.10 + 0.55
                            * (-band * band * 26.).exp()
                            * (0.78 + 0.22 * (x as f32 * 0.11 + t * 0.026 + y as f32 * 0.6).sin())
                    };
                    self.ink(
                        x,
                        y,
                        self.glyph(x, y),
                        mix(fg, mist, alpha),
                        mix(bg, mist, alpha),
                    );
                }
            }
            if flash > 0.28 {
                let x = self.w * 2 / 3;
                self.glow(
                    x,
                    self.h / 6,
                    (self.w / 3, self.h / 2),
                    LAVENDER,
                    flash * 0.48,
                );
                for y in 0..self.h / 3 {
                    let dx = (y % 6 - 3).abs();
                    self.put(
                        x + dx,
                        y,
                        if y % 6 < 3 { '/' } else { '\\' },
                        mix(LAVENDER, CREAM, flash),
                    );
                }
            }
        }
        let density = match weather {
            Weather::Snow => 58,
            Weather::Rain => 36,
            Weather::Storm => 18,
            _ => return,
        };
        for i in 0..(self.w * self.h / density).max(1) {
            let seed = noise(i, 41);
            let snow = weather == Weather::Snow;
            let speed = if snow { 6 + seed % 6 } else { 1 + seed % 2 };
            let fall = (self.tick / speed as u64) as i64;
            let drift = if snow {
                (3. * (t / 16. + i as f32).sin()) as i64
            } else {
                -fall / if weather == Weather::Storm { 2 } else { 5 }
            };
            let x = (seed as i64 + drift).rem_euclid(self.w as i64) as i32;
            let y = (noise(i, 17) as i64 + fall).rem_euclid(self.h as i64) as i32;
            let (fg, bg) = self.colors(x, y);
            if fg == YELLOW || fg == CREAM {
                continue;
            }
            let ch = if snow {
                ['.', '*', '+', '.'][i as usize % 4]
            } else if y == self.h - 1 {
                '_'
            } else if weather == Weather::Storm {
                '/'
            } else {
                '|'
            };
            self.put(
                x,
                y,
                ch,
                mix(
                    bg,
                    if snow { CREAM } else { rgb(0xaccfea) },
                    0.34 + (seed % 5) as f32 * 0.12,
                ),
            );
        }
    }
}
