// Plan one bar at a time on a sixteenth-note grid. Each part shares the
// player's tempo curve. The voice model adds small differences in attack.
use super::{Random, Score, VoiceKind, VoiceKind::*};
use std::f32::consts::PI;

const MAX_STEPS: usize = 24;

#[derive(Clone, Copy, Debug)]
pub(super) struct Event {
    pub instrument: VoiceKind,
    pub degree: i32,
    pub level: f32,
    pub hold: f32,
    pub pan: f32,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Step {
    pub seconds: f32,
    pub lead: Option<Event>,
    pub answer: Option<Event>,
    pub bass: Option<Event>,
}

impl Random {
    fn choose<T: Copy>(&mut self, items: &[T]) -> T {
        items[(self.next() * items.len() as f32) as usize]
    }
    fn range(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.next()
    }
}

#[derive(Default)]
pub(super) struct Performance {
    steps: [Step; MAX_STEPS],
    cursor: usize,
    length: usize,
    bar: usize,
    bars: usize,
    motif: [i32; 7],
    motif_len: usize,
    previous: i32,
    root: i32,
    dynamic: f32,
    peak: f32,
    pace: f32,
    pace_target: f32,
}

impl Performance {
    pub fn next(&mut self, score: Score, rng: &mut Random) -> Step {
        if self.cursor == self.length {
            self.plan(score, rng);
        }
        let step = self.steps[self.cursor];
        self.cursor += 1;
        step
    }

    fn phrase(&mut self, rng: &mut Random) {
        let first = self.bars == 0;
        self.bar = 0;
        self.bars = rng.choose(&[3, 4, 4, 5, 6]);
        self.peak = rng.range(0.40, 0.76);
        self.dynamic = rng.range(0.84, 1.14);
        self.pace_target = rng.range(0.95, 1.05);
        if first {
            self.pace = 1.;
        }
        // Sometimes recall the previous idea, but change its ending.
        let keep = if !first && rng.next() < 0.36 { 3 } else { 0 };
        self.motif_len = rng.choose(&[4, 5, 6, 7]);
        let mut degree = if keep > 0 {
            self.motif[keep - 1]
        } else {
            rng.choose(&[0, 2, 3, 5])
        };
        for i in keep..self.motif_len {
            if i > 0 {
                let interval = rng.choose(&[-2, -1, -1, 1, 1, 2, 3]);
                degree += if (-2..=6).contains(&(degree + interval)) {
                    interval
                } else {
                    -interval
                };
            }
            self.motif[i] = degree;
        }
    }

    fn plan(&mut self, s: Score, rng: &mut Random) {
        if self.bar == self.bars {
            self.phrase(rng);
        }
        let n = s.ensemble.beats as usize * 2;
        let ending = self.bar + 1 == self.bars;
        self.cursor = 0;
        self.length = n;
        self.steps.fill(Step::default());
        // Approach a new bass note by a short step, then return home at
        // the cadence. Leave space for the other player on quieter bars.
        let old = self.root;
        self.root = if ending || self.bar == 0 {
            0
        } else {
            let candidate = rng.choose(&[-3, -2, -2, -1, 0, 1, 2]);
            if (candidate - old).abs() > 3 {
                0
            } else if candidate == old {
                if old == 0 { -2 } else { 0 }
            } else {
                candidate
            }
        };
        let mut energy = [0.; MAX_STEPS];
        let mut durations = [0.; MAX_STEPS + 1];
        for (i, step) in self.steps[..n].iter_mut().enumerate() {
            let progress = (self.bar as f32 + i as f32 / n as f32) / self.bars as f32;
            let arc = if progress < self.peak {
                progress / self.peak
            } else {
                (1. - progress) / (1. - self.peak)
            };
            let swell = (arc * PI * 0.5).sin();
            energy[i] = self.dynamic * (0.71 + 0.41 * swell);
            self.pace += (self.pace_target - self.pace) * 0.055;
            let ease = if ending {
                (i as f32 / n as f32).powi(3)
            } else {
                0.
            };
            let timing = self.pace * (1.035 - 0.073 * swell + 0.18 * ease);
            step.seconds = 15. / s.tempo * timing * rng.range(0.975, 1.025);
            durations[i + 1] = durations[i] + step.seconds;
        }
        let density = s.activity;
        let mut strikes = [false; MAX_STEPS];
        let exchange = self.bar > 0 && !ending && rng.next() < 0.24;
        let start = if self.bar == 0 || ending {
            0
        } else {
            rng.choose(&[0, 0, 1, 2, 3, n / 2])
        };
        // Leave a breath at the cadence without losing the pulse in slow meters.
        let end = if ending {
            (n / 2).max(n.saturating_sub((2.8 / self.steps[0].seconds) as usize))
        } else {
            n
        };
        strikes[start] = true;
        let mut last = start;
        for (i, strike) in strikes.iter_mut().enumerate().take(end).skip(start + 2) {
            let accent = s.ensemble.accents & (1 << (i / 2)) != 0;
            let weight = if i % 2 == 1 {
                0.12
            } else if accent {
                0.84
            } else {
                0.26
            };
            if i - last >= 2
                && (durations[i] - durations[last] >= 3.2 || rng.next() < weight * density)
            {
                *strike = true;
                last = i;
            }
        }
        if ending && durations[n] - durations[last] > 4.0 {
            strikes[end] = true;
        }
        // An occasional soft pickup leads into an accented note.
        if !ending && rng.next() < 0.38 * density {
            for i in 3..n {
                if strikes[i] && !strikes[i - 1] && !strikes[i - 2] {
                    strikes[i - 1] = true;
                    break;
                }
            }
        }
        let invert = self.bar > 0 && rng.next() < 0.36;
        let offset = if self.bar == 0 {
            0
        } else {
            rng.choose(&[0, 0, 1, 2])
        };
        let mut ordinal = 0;
        let (lead, reply) = if exchange {
            (s.ensemble.reply, s.ensemble.lead)
        } else {
            (s.ensemble.lead, s.ensemble.reply)
        };
        for i in 0..n {
            if !strikes[i] {
                continue;
            }
            let next = (i + 1..n).find(|&j| strikes[j]).unwrap_or(n);
            let pickup = next == i + 1 && next < n;
            let motif = self.motif[(ordinal + offset) % self.motif_len];
            let mut degree = if ending && next == n {
                rng.choose(&[0, 0, 5])
            } else if i == 0 {
                self.root + if motif < 2 { 0 } else { 3 }
            } else if pickup {
                self.previous + rng.choose(&[-1, 1])
            } else {
                self.root + if invert { 4 - motif } else { motif }
            };
            // Use octave equivalents for big jumps, and ornament repeated pitches.
            if degree - self.previous > 4 {
                degree -= 5;
            }
            if self.previous - degree > 4 {
                degree += 5;
            }
            if degree == self.previous && i != 0 && !ending {
                degree += rng.choose(&[-1, 1]);
            }
            degree = degree.clamp(-3, 7);
            self.previous = degree;
            ordinal += 1;
            let stress = if pickup {
                0.50
            } else if i % 2 == 1 {
                0.73
            } else if i == start {
                1.10
            } else {
                0.94
            };
            let gate = if ending && next == n {
                0.8
            } else if pickup {
                0.65
            } else if rng.next() < 0.34 {
                rng.range(0.52, 0.82)
            } else {
                rng.range(0.94, 1.14)
            };
            let hold = ((durations[next] - durations[i]) * gate).min(2.15);
            self.steps[i].lead = Some(Event {
                instrument: lead,
                degree,
                level: 0.14 * stress * energy[i],
                hold,
                pan: if exchange { 0.19 } else { -0.16 },
            });
        }
        if self.bar == 0 || ending || rng.next() < 0.86 {
            let at = if self.bar == 0 || ending {
                0
            } else {
                rng.choose(&[0, 0, 0, 2, n / 2])
            };
            self.steps[at].bass = Some(Event {
                instrument: Keys,
                degree: self.root - 5,
                level: 0.10 * energy[at],
                hold: (durations[n] - durations[at]) * rng.range(0.55, 0.93),
                pan: -0.11,
            });
        }
        let at = if start >= 2 {
            0
        } else {
            rng.choose(&[0, 1, 2, n / 2])
        };
        if !ending || at < n / 2 {
            self.steps[at].answer = Some(Event {
                instrument: reply,
                degree: self.root + if ending { 3 } else { 2 },
                level: 0.071 * energy[at],
                hold: durations[n] * rng.range(0.23, 0.54),
                pan: if exchange { -0.16 } else { 0.24 },
            });
        }
        if !ending && rng.next() < density {
            for i in (n / 2..n - 1).rev() {
                if i > at + 2 && !strikes[i - 1..=i + 1].contains(&true) {
                    self.steps[i].answer = Some(Event {
                        instrument: reply,
                        degree: self.root + rng.choose(&[0, 1, 3, 4]),
                        level: 0.078 * energy[i],
                        hold: durations[n] - durations[i],
                        pan: 0.19,
                    });
                    break;
                }
            }
        }
        self.bar += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{app::App, preferences::Density, scenes};
    use std::collections::HashSet;

    #[test]
    fn phrases_vary_across_every_destination() {
        let mut app = App::default();
        app.settings.music.adaptive = false;
        for place in scenes::places() {
            (app.country_index, app.scene_index) = place;
            let score = Score::from_app(&app);
            let mut player = Performance::default();
            let mut rng = Random(89165);
            let mut lengths = HashSet::new();
            let mut rhythms = HashSet::new();
            let mut melodies = HashSet::new();
            let mut quiet = f32::MAX;
            let mut loud = 0f32;
            let mut slow = 0f32;
            let mut fast = f32::MAX;
            for _ in 0..96 {
                let mut rhythm = 0u32;
                let mut melody = Vec::new();
                for i in 0..score.ensemble.beats * 2 {
                    let step = player.next(score, &mut rng);
                    assert!((0.1..0.5).contains(&step.seconds));
                    slow = slow.max(step.seconds);
                    fast = fast.min(step.seconds);
                    if let Some(note) = step.lead {
                        rhythm |= 1 << i;
                        melody.push(note.degree);
                        quiet = quiet.min(note.level);
                        loud = loud.max(note.level);
                        assert!(note.hold > 0. && (-3..=7).contains(&note.degree));
                    }
                }
                lengths.insert(player.bars);
                rhythms.insert(rhythm);
                melodies.insert(melody);
            }
            assert!(lengths.len() >= 3);
            assert!(rhythms.len() > 20 && melodies.len() > 30, "{}", score.scene);
            assert!(loud > 2. * quiet && slow > fast * 1.1);
        }
    }

    #[test]
    fn density_changes_note_count_without_losing_the_pulse() {
        let mut app = App::default();
        app.settings.music.adaptive = false;
        for place in scenes::places() {
            (app.country_index, app.scene_index) = place;
            let [sparse, full] = [Density::Sparse, Density::Full].map(|density| {
                app.settings.music.density = density;
                let mut score = Score::from_app(&app);
                // Exercise slow, foggy nights.
                score.tempo = score.ensemble.bpm * 0.88 * 0.69_f32.sqrt();
                let mut rng = Random(42345);
                let mut player = Performance::default();
                let mut count = 0;
                let mut gap = 0.;
                for _ in 0..4096 {
                    let step = player.next(score, &mut rng);
                    if step.lead.is_some() {
                        count += 1;
                    }
                    if step.lead.or(step.answer).or(step.bass).is_some() {
                        gap = 0.;
                    }
                    gap += step.seconds;
                    assert!(gap < 6., "{} {gap}", score.scene);
                }
                count
            });
            assert!(full > sparse, "{}", app.scene().info.id);
        }
    }
}
