// Short, unequal paths with a lossless scattering junction. Each reflection
// loses more treble than bass, replacing the old discrete 310 ms repeat.
struct Path {
    samples: Vec<f32>,
    cursor: usize,
    valid: usize,
    low: f32,
    loss: f32,
}

impl Path {
    fn new(rate: u32, seconds: f32) -> Self {
        let length = ((rate as f32 * seconds).round() as usize).max(1);
        Self {
            samples: vec![0.; length],
            cursor: 0,
            valid: 0,
            low: 0.,
            loss: 0.001_f32.powf(seconds / 1.55),
        }
    }
    fn read(&self) -> f32 {
        if self.valid == self.samples.len() {
            self.samples[self.cursor]
        } else {
            0.
        }
    }
    fn write(&mut self, input: f32, reflected: f32, damping: f32) {
        self.low += damping * (reflected - self.low);
        self.samples[self.cursor] = input + self.loss * (0.28 * reflected + 0.72 * self.low);
        self.cursor += 1;
        if self.cursor == self.samples.len() {
            self.cursor = 0;
        }
        self.valid = (self.valid + 1).min(self.samples.len());
    }
}

pub(super) struct Room {
    paths: [Path; 8],
    damping: f32,
}

impl Room {
    pub fn new(rate: u32) -> Self {
        Self {
            paths: [
                0.0113, 0.0179, 0.0233, 0.0297, 0.0329, 0.0371, 0.0437, 0.0521,
            ]
            .map(|t| Path::new(rate, t)),
            damping: 1. - (-std::f32::consts::TAU * 4300. / rate as f32).exp(),
        }
    }
    pub fn reset(&mut self) {
        // Invalidate old samples in constant time on a destination change.
        for path in &mut self.paths {
            path.valid = 0;
            path.low = 0.;
        }
    }
    pub fn frame(&mut self, [left, right]: [f32; 2], wet: f32) -> [f32; 2] {
        let taps = self.paths.each_ref().map(Path::read);
        let sum = taps.iter().sum::<f32>() * 0.25;
        let input = [left, right, -right, left, -left, right, -left, -right];
        for ((path, tap), source) in self.paths.iter_mut().zip(taps).zip(input) {
            path.write(source * 0.32, sum - tap, self.damping);
        }
        let [a, b, c, d, e, f, g, h] = taps;
        [left + wet * (a + c - e + g), right + wet * (b + d - f - h)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn room_diffuses_an_impulse_then_clears_on_scene_change() {
        let mut room = Room::new(24000);
        assert_eq!(room.frame([1., 0.], 0.5), [1., 0.]);
        let mut early = [0.; 2];
        let mut late = 0.;
        for i in 0..48000 {
            let tail = room.frame([0.; 2], 0.5);
            for channel in 0..2 {
                if i < 12000 {
                    early[channel] += tail[channel].powi(2);
                }
                if i > 36000 {
                    late += tail[channel].powi(2);
                }
            }
        }
        assert!(early.iter().all(|&e| e > 0.001));
        assert!(late < 0.00001);
        room.frame([1., 1.], 0.5);
        room.reset();
        for _ in 0..5000 {
            assert_eq!(room.frame([0.; 2], 0.5), [0.; 2]);
        }
    }
}
