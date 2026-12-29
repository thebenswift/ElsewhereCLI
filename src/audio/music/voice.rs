use super::{Random, VoiceKind, VoiceKind::*};
use std::f32::consts::{PI, TAU};

// A voice contains independently damped vibration modes. The wavetable is
// shared by all notes and created before the device callback starts.
const SIZE: usize = 2048;
pub(super) struct Sine(Vec<f32>);
impl Sine {
    pub fn new() -> Self {
        Self(
            (0..=SIZE)
                .map(|i| (TAU * i as f32 / SIZE as f32).sin())
                .collect(),
        )
    }
    fn read(&self, phase: f32) -> f32 {
        let pos = phase * SIZE as f32;
        let i = pos as usize;
        let a = self.0[i];
        a + (self.0[i + 1] - a) * (pos - i as f32)
    }
}

#[derive(Clone, Copy, Default)]
struct Mode {
    phase: f32,
    step: f32,
    level: f32,
    decay: f32,
}

#[derive(Default)]
struct Modes {
    bank: [Mode; 20],
    count: usize,
}

impl Modes {
    fn add(&mut self, dt: f32, hz: f32, level: f32, decay: f32, phase: f32) {
        if hz * dt > 0.43 || level.abs() < 0.0001 {
            return;
        }
        self.bank[self.count] = Mode {
            phase,
            step: hz * dt,
            level,
            decay: (-dt / decay).exp(),
        };
        self.count += 1;
    }
    fn sample(&mut self, table: &Sine, speed: f32, color: f32) -> f32 {
        let mut value = 0.;
        for (i, m) in self.bank[..self.count].iter_mut().enumerate() {
            m.phase += m.step * speed;
            if m.phase >= 1. {
                m.phase -= 1.;
            }
            value += m.level * table.read(m.phase) * if i == 0 { 1. } else { color };
            m.level *= m.decay;
            if m.level.abs() < 1e-12 {
                m.level = 0.;
            }
        }
        value
    }
}

// A band-pass resonator colors the contact transient or the air column.
// Constant peak gain keeps excitation levels stable at different device rates.
struct Band {
    b: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}
impl Band {
    fn new(dt: f32, hz: f32, q: f32) -> Self {
        let w = TAU * (hz * dt).min(0.42);
        let alpha = w.sin() / (2. * q);
        let norm = 1. / (1. + alpha);
        Self {
            b: alpha * norm,
            a1: 2. * w.cos() * norm,
            a2: (alpha - 1.) * norm,
            z1: 0.,
            z2: 0.,
        }
    }
    fn sample(&mut self, x: f32) -> f32 {
        let y = x * self.b + self.z1;
        self.z1 = self.a1 * y + self.z2;
        self.z2 = self.a2 * y - x * self.b;
        y
    }
}

impl VoiceKind {
    pub(super) fn solo(self) -> bool {
        matches!(self, Erhu | Shakuhachi | Daegeum | Sao | Dizi | DanBau)
    }
    fn air(self) -> bool {
        matches!(self, Shakuhachi | Daegeum | Sao | Dizi)
    }
}

pub(super) struct Strike {
    pub kind: VoiceKind,
    pub hz: f32,
    pub previous: Option<f32>,
    pub level: f32,
    pub duration: f32,
    pub pan: f32,
    pub brightness: f32,
}

pub(super) struct Note {
    pub kind: VoiceKind,
    pitch: f32,
    modes: Modes,
    time: f32,
    attack: f32,
    hold: f32,
    level: f32,
    release: f32,
    pan: [f32; 2],
    bend: f32,
    vibrato: f32,
    rate: f32,
    drift: f32,
    inflection: f32,
    resonator: Band,
    drift_filter: f32,
    body: Band,
    contact: Band,
    contact_gain: f32,
    rng: Random,
}

impl Note {
    pub fn new(strike: Strike, dt: f32, rng: &mut Random) -> Self {
        let Strike {
            kind,
            hz,
            previous,
            level,
            duration,
            pan,
            brightness,
        } = strike;
        let touch = rng.next();
        let pitch = hz;
        let connected = previous.is_some() && (kind.air() || kind == Erhu);
        // Give the winds their own register above the accompaniment.
        let register = if matches!(kind, Dizi | Sao | Daegeum | Shakuhachi) {
            2.
        } else {
            1.
        };
        let hz = hz * register * (1. + 0.0024 * (rng.next() - 0.5));
        let bright = (brightness * 0.65 + 0.23 + 0.24 * touch).min(1.);
        let mut modes = Modes::default();
        // Attack, fundamental decay, initial pitch offset, peak vibrato,
        // body resonance, contact band and amount of excitation.
        let (attack, decay, bend, vibrato, body, contact, amount) = match kind {
            Guzheng => (0.003, 1.05, 0.006, 0.002, 340., 3400., 0.30),
            Koto => (0.002, 0.77, 0.011, 0.001, 270., 4200., 0.45),
            Gayageum => (0.004, 0.57, 0.016, 0.009, 310., 1700., 0.32),
            DanTranh => (0.002, 0.81, 0.009, 0.004, 450., 4700., 0.38),
            Khim => (0.002, 1.14, 0.002, 0., 540., 3000., 0.26),
            DanBau => (0.018, 1.6, -0.075, 0.010, 620., 2000., 0.09),
            Erhu => (0.095, 4.3, -0.027, 0.007, 910., 2200., 0.11),
            Dizi => (0.041, 3.5, -0.012, 0.003, 1280., 3800., 0.21),
            Daegeum => (0.087, 3.9, -0.032, 0.006, 790., 2480., 0.33),
            Shakuhachi => (0.118, 4.2, -0.036, 0.005, 680., 1760., 0.46),
            Sao => (0.057, 3.5, -0.017, 0.004, 1160., 3200., 0.26),
            Ranat => (0.002, 0.28, 0.004, 0., 430., 1350., 0.80),
            Bell => (0.005, 1.4, 0., 0., 1400., 4100., 0.10),
            Keys => (0.009, 1.08, 0.002, 0., 320., 1750., 0.18),
        };
        let sustain = decay * (0.92 + 0.16 * rng.next());
        match kind {
            Guzheng | Koto | Gayageum | DanTranh | Khim | DanBau | Keys => {
                // The plucking point creates spectral notches. Stiffness
                // stretches upper modes; bridge losses damp them first.
                let (position, stiffness, loss) = match kind {
                    Koto => (0.108, 0.00015, 0.17),
                    Gayageum => (0.225, 0.00007, 0.25),
                    DanTranh => (0.087, 0.00011, 0.13),
                    Khim => (0.14, 0.00023, 0.09),
                    DanBau => (0.32, 0.000025, 0.42),
                    Keys => (0.245, 0.00032, 0.22),
                    _ => (0.165, 0.00009, 0.14),
                };
                let pick = PI * position * (0.88 + touch * 0.24);
                let course = matches!(kind, Khim | Keys);
                for i in 1..=if course { 9 } else { 16 } {
                    let n = i as f32;
                    let freq = hz * n * (1. + stiffness * (n * n - 1.)).sqrt();
                    let mut amp = (n * pick).sin() / pick.sin() / n.powf(1.32);
                    if i > 1 {
                        amp *= bright
                            * if kind == Keys || kind == DanBau {
                                0.39
                            } else {
                                0.68
                            };
                    }
                    let tail = sustain / (1. + loss * (n - 1.).powf(1.65));
                    let phase = rng.next() * 0.19;
                    if course {
                        let split = if kind == Khim { 0.0032 } else { 0.0016 };
                        modes.add(dt, freq, amp * 0.64, tail, phase);
                        modes.add(
                            dt,
                            freq * (1. + split),
                            amp * 0.36,
                            tail * 0.83,
                            phase + 0.06,
                        );
                    } else {
                        modes.add(dt, freq, amp, tail, phase);
                    }
                }
                // The same wood rings under different strings. Its short, fixed
                // resonances give a pluck an audible body before the tail settles.
                let knock = if matches!(kind, Keys | DanBau) {
                    0.08
                } else {
                    0.26
                };
                modes.add(dt, body * 0.76, knock, 0.029, 0.15);
                modes.add(dt, body * 1.68, knock * 0.78, 0.016, 0.33);
            }
            Shakuhachi | Dizi | Daegeum | Sao | Erhu => {
                let weights: &[f32] = match kind {
                    Dizi => &[0.83, 0.36, 0.15, 0.13, 0.07, 0.045, 0.03],
                    Daegeum => &[0.82, 0.18, 0.24, 0.075, 0.095, 0.046],
                    Shakuhachi => &[0.81, 0.105, 0.19, 0.045, 0.062, 0.018],
                    Sao => &[0.86, 0.23, 0.092, 0.04, 0.022],
                    _ => &[
                        0.73, 0.40, 0.33, 0.17, 0.135, 0.10, 0.105, 0.07, 0.055, 0.06, 0.04, 0.032,
                    ],
                };
                for (i, &amp) in weights.iter().enumerate() {
                    let freq = hz * (i + 1) as f32;
                    let resonance = 1. + 0.36 / (1. + ((freq - body) / 240.).powi(2));
                    let color = if i == 0 { 1. } else { bright * resonance };
                    modes.add(
                        dt,
                        freq,
                        amp * color,
                        sustain / (1. + i as f32 * 0.14),
                        rng.next(),
                    );
                }
            }
            Ranat | Bell => {
                let modeset: &[(f32, f32, f32)] = match kind {
                    Ranat => &[
                        (1., 1., 1.),
                        (3.95, 0.39, 0.28),
                        (9.63, 0.12, 0.11),
                        (1.011, 0.12, 0.7),
                    ],
                    Bell => &[
                        (1., 0.80, 1.),
                        (1.004, 0.24, 0.9),
                        (2.69, 0.28, 0.53),
                        (4.15, 0.12, 0.25),
                        (5.43, 0.054, 0.13),
                    ],
                    _ => unreachable!(),
                };
                for &(ratio, amp, tail) in modeset {
                    modes.add(
                        dt,
                        hz * ratio,
                        amp * if ratio > 1.1 { bright } else { 1. },
                        tail * sustain,
                        rng.next() * 0.17,
                    );
                }
            }
        }
        let pan = pan + 0.045 * (touch - 0.5);
        let release = if kind.solo() { 0.067 } else { 0.16 };
        let length = if kind.solo() || duration < 0.36 {
            duration
        } else {
            duration.max(sustain * 1.7)
        };
        let approach = if connected {
            // A small approach from the direction of the preceding pitch.
            let limit = if kind == Erhu { 0.079 } else { 0.024 };
            (previous.unwrap_or(pitch) / pitch - 1.).clamp(-limit, limit)
        } else {
            bend
        };
        Self {
            kind,
            pitch,
            modes,
            time: -rng.next() * 0.022
                - if pan > 0. {
                    0.041
                } else if pan < -0.14 {
                    0.018
                } else {
                    0.
                },
            attack: attack * (1.25 - touch * 0.5) * if connected { 0.5 } else { 1. },
            hold: length * (0.92 + 0.15 * rng.next()),
            level: level * (0.76 + 0.34 * touch),
            release: (-dt / release).exp(),
            pan: [(0.5 - pan).sqrt(), (0.5 + pan).sqrt()],
            bend: approach * (0.52 + rng.next() * 0.67),
            vibrato: vibrato * (0.68 + 0.54 * rng.next()),
            rate: 4.6 + 1.05 * rng.next(),
            drift: 0.,
            inflection: match kind {
                Gayageum => 0.055 * touch,
                Guzheng | DanTranh if touch > 0.48 => 0.034 * touch,
                Koto if touch > 0.68 => 0.019 * touch,
                DanBau => 0.067 * (touch - 0.33),
                _ => 0.,
            },
            resonator: Band::new(
                dt,
                if kind.air() { hz * 1.98 } else { body * 1.57 },
                if kind.air() { 5. } else { 12. },
            ),
            drift_filter: 1. - (-TAU * 9. * dt).exp(),
            body: Band::new(dt, body, 2.3),
            contact: Band::new(dt, contact, 1.15),
            contact_gain: amount * bright * if connected { 0.64 } else { 1. },
            rng: Random(rng.0),
        }
    }
    pub fn release(&mut self) -> Option<f32> {
        if self.time >= self.hold {
            return None;
        }
        self.hold = self.time.max(0.);
        Some(self.pitch)
    }
    pub fn finished(&self) -> bool {
        self.level < 0.00004
    }
    pub fn sample(&mut self, dt: f32, table: &Sine, air_noise: f32) -> [f32; 2] {
        self.time += dt;
        let t = self.time;
        if t < 0. {
            return [0.; 2];
        }
        if t > self.hold {
            self.level *= self.release;
        }
        let noise = self.rng.next() * 2. - 1.;
        self.drift += self.drift_filter * (noise - self.drift);
        let vibrato = (TAU * (self.rate * t + 0.043 * (t * 7.2).sin())).sin()
            * ((t - 0.10) * 3.6).clamp(0., 1.);
        let pitch_decay = match self.kind {
            DanBau => 7.,
            _ => 17.,
        };
        // Finger pressure after the pluck bends the string up, then lets it settle.
        let gesture = ((t - 0.09) * 1.9).clamp(0., 1.);
        let pressure = self.inflection * (PI * gesture).sin().powi(2);
        let speed = 1.
            + pressure
            + self.bend * (-t * pitch_decay).exp()
            + self.vibrato * (vibrato + 6. * self.drift);
        let attack = (t / self.attack).min(1.);
        let finish = ((self.hold - t) / 0.21).clamp(0., 1.);
        let sustained = self.kind.air() || self.kind == Erhu;
        let color = if sustained {
            // Overtones bloom as the jet or bow catches, and fade before the fundamental.
            (0.37 + 0.63 * attack)
                * (0.45 + 0.55 * finish)
                * (0.86 + 0.12 * vibrato + 2. * self.drift)
        } else {
            1.
        };
        let x = self.modes.sample(table, speed, color);
        let air = self.contact.sample(noise * 0.91 + air_noise * 0.35) * self.contact_gain;
        let body = self.body.sample(x);
        let envelope = attack * (2. - attack);
        let sound = if sustained {
            // Air precedes the stable tone. As pressure falls near a breath
            // boundary the upper harmonics and edge noise change together.
            let breath = (t / 0.025).min(1.);
            let pressure = (0.71 + 0.29 * finish) * (0.93 + self.drift * 2.9 + 0.077 * vibrato);
            let column = self.resonator.sample(noise);
            let edge = air * (0.49 + 1.5 * (1. - attack)) * (1. + 0.39 * x);
            let texture = if self.kind.air() {
                column * (0.28 + 0.58 * (1. - attack))
            } else {
                column * 0.115
            };
            let tone = (x + 0.17 * body) * pressure * envelope;
            ((texture + edge) * breath + tone) * if self.kind.air() { 0.79 } else { 0.98 }
        } else {
            // A short impact excites the bridge independently of the string.
            let impulse = self.resonator.sample(air * (-t * 150.).exp());
            let finger = air * (-t * 112.).exp() * 1.8 + impulse * 2.1;
            (x + 0.22 * body + finger) * envelope
        };
        self.pan.map(|g| g * sound * self.level)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strike(kind: VoiceKind) -> Strike {
        Strike {
            kind,
            hz: 330.,
            level: 0.15,
            duration: 0.6,
            pan: 0.,
            brightness: 1.,
            previous: None,
        }
    }

    #[test]
    fn repeated_plucks_vary_and_high_partials_decay_first() {
        let mut rng = Random(54);
        let dt = 1. / 44100.;
        let a = Note::new(strike(Koto), dt, &mut rng);
        let b = Note::new(strike(Koto), dt, &mut rng);
        assert_ne!(a.time, b.time);
        assert_ne!(a.modes.bank[2].level, b.modes.bank[2].level);
        assert!(a.modes.bank[5].decay < a.modes.bank[0].decay);
    }
    #[test]
    fn solo_voices_release_and_approach_from_the_previous_note() {
        let mut rng = Random(999);
        let mut a = Note::new(strike(Erhu), 1. / 48000., &mut rng);
        let mut next = strike(Erhu);
        next.previous = a.release();
        next.hz = 294.;
        let b = Note::new(next, 1. / 48000., &mut rng);
        assert!(a.bend < 0. && b.bend > 0.);
        assert!(b.attack < a.attack);
    }
    #[test]
    fn instruments_have_finite_output_at_multiple_rates() {
        let mut rng = Random(78);
        let table = Sine::new();
        for rate in [22050, 48000, 96000] {
            let dt = 1. / rate as f32;
            for kind in [
                Guzheng, Koto, Gayageum, DanTranh, Khim, Keys, DanBau, Erhu, Shakuhachi, Sao, Dizi,
                Daegeum, Ranat, Bell,
            ] {
                let mut note = Note::new(strike(kind), dt, &mut rng);
                let mut power = 0.;
                for _ in 0..rate / 4 {
                    let [l, r] = note.sample(dt, &table, rng.next() * 2. - 1.);
                    power += l * l + r * r;
                }
                assert!(power.is_finite() && power > 0.001, "{kind:?} {rate}");
            }
        }
    }
}
