pub(crate) mod music;
pub(super) mod synth;

use crate::{app::App, preferences::Source};
use cpal::{
    Device, FromSample, SampleFormat, SizedSample, Stream, StreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use music::{Composer, Score};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use synth::{Mix, Synth};

#[derive(Clone, Copy, Default)]
struct Target {
    ambience: Mix,
    score: Option<Score>,
    volume: f32,
}
impl Target {
    fn from_app(app: &App, width: u16) -> Self {
        let settings = &app.settings;
        let volume = if settings.audio.enabled && !app.animation.paused && !app.help && !app.quit {
            settings.level() as f32 / 100.
        } else {
            0.
        };
        match settings.audio.source {
            Source::Ambience => Self {
                volume,
                ambience: Mix::from_app(app, width),
                score: None,
            },
            Source::Music => Self {
                volume,
                score: Some(Score::from_app(app)),
                ambience: Mix::default(),
            },
        }
    }
}

// Switch at silence. There is never a frame containing both music and ambience.
struct Output {
    ambience: Synth,
    music: Composer,
    current: Target,
    gain: f32,
    dt: f32,
}

impl Output {
    fn new(rate: u32, seed: u32) -> Self {
        Self {
            ambience: Synth::new(rate),
            music: Composer::new(rate, seed),
            current: Target::default(),
            gain: 0.,
            dt: 1. / rate as f32,
        }
    }
    fn frame(&mut self, target: Target) -> [f32; 2] {
        let switching = self.current.score.map(|s| s.scene) != target.score.map(|s| s.scene);
        if switching && self.gain > 0. {
            self.gain = (self.gain - self.dt * if target.volume == 0. { 10. } else { 2.6 }).max(0.);
        } else {
            if switching {
                self.music.restart();
            }
            self.current = target;
            let delta = target.volume - self.gain;
            self.gain += delta.clamp(-10. * self.dt, 3. * self.dt);
        }
        if self.gain == 0. {
            return [0.; 2];
        }
        let signal = if let Some(score) = self.current.score {
            self.music.frame(score)
        } else {
            let mut mix = self.current.ambience;
            mix.volume = 1.;
            self.ambience.frame(mix)
        };
        signal.map(|x| x * self.gain)
    }
}

#[derive(Default)]
pub struct Player {
    stream: Option<Stream>,
    target: Arc<Mutex<Target>>,
    failed: Arc<AtomicBool>,
}

impl Player {
    pub fn update(&mut self, app: &mut App, width: u16) {
        if self.stream.is_none() && !app.settings.audio.enabled {
            return;
        }
        let mix = Target::from_app(app, width);
        if self.failed.swap(false, Ordering::Relaxed) {
            self.stream = None;
            app.settings.audio.enabled = false;
            app.notify("Audio lost · m to retry");
            return;
        }
        if self.stream.is_none() && mix.volume == 0. {
            return;
        }
        *self.target.lock().unwrap() = mix;
        if self.stream.is_none() {
            match self.open() {
                Ok(stream) => self.stream = Some(stream),
                Err(_) => {
                    app.settings.audio.enabled = false;
                    app.notify("No audio · m to retry");
                }
            }
        }
    }

    fn open(&self) -> Result<Stream, Box<dyn std::error::Error>> {
        let device = cpal::default_host()
            .default_output_device()
            .ok_or("No output device")?;
        let output = device.default_output_config()?;
        let config = output.config();
        let stream = match output.sample_format() {
            SampleFormat::F32 => self.build::<f32>(&device, &config)?,
            SampleFormat::I16 => self.build::<i16>(&device, &config)?,
            SampleFormat::U16 => self.build::<u16>(&device, &config)?,
            SampleFormat::I32 => self.build::<i32>(&device, &config)?,
            SampleFormat::F64 => self.build::<f64>(&device, &config)?,
            _ => return Err("Unsupported output format".into()),
        };
        stream.play()?;
        Ok(stream)
    }

    fn build<T: SizedSample + FromSample<f32>>(
        &self,
        device: &Device,
        config: &StreamConfig,
    ) -> Result<Stream, cpal::BuildStreamError> {
        let target = self.target.clone();
        let failed = self.failed.clone();
        let channels = config.channels as usize;
        let mut synth = Output::new(config.sample_rate.0, getrandom::u32().unwrap_or(81857));
        let mut mix = Target::default();
        device.build_output_stream(
            config,
            move |buffer: &mut [T], _| {
                // Never wait for the UI thread in the device callback.
                if let Ok(latest) = target.try_lock() {
                    mix = *latest;
                }
                for frame in buffer.chunks_exact_mut(channels) {
                    let [left, right] = synth.frame(mix);
                    if channels == 1 {
                        frame[0] = T::from_sample((left + right) * 0.5)
                    } else {
                        frame[0] = T::from_sample(left);
                        frame[1] = T::from_sample(right);
                        frame[2..].fill(T::EQUILIBRIUM);
                    }
                }
            },
            move |_| failed.store(true, Ordering::Relaxed),
            None,
        )
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        if self.stream.is_some() {
            let mut mix = self.target.lock().unwrap();
            if mix.volume > 0. {
                mix.volume = 0.;
                drop(mix);
                std::thread::sleep(Duration::from_millis(160));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        app::Message,
        preferences::{Density, Light, Weather},
        scenes,
    };

    #[test]
    fn all_music_profiles_render_distinct_bounded_stereo() {
        let mut app = App::default();
        app.settings.enable(Source::Music);
        app.settings.music.volume = 100;
        app.settings.light = Light::Day;
        let mut fingerprints = vec![];
        for place in scenes::places() {
            (app.country_index, app.scene_index) = place;
            let target = Target::from_app(&app, 80);
            assert_eq!(target.ambience.volume, 0.);
            let mut output = Output::new(24000, 943);
            let mut energy = 0.;
            let mut stereo = 0.;
            let mut fingerprint = vec![];
            for i in 0..48000 {
                let [l, r] = output.frame(target);
                assert!(l.abs() < 1. && r.abs() < 1.);
                energy += l * l + r * r;
                stereo += (l - r).abs();
                if i % 3000 == 0 {
                    fingerprint.push(l.to_bits());
                }
            }
            assert!(energy > 0.5 && stereo > 0.1, "{}", app.scene().info.id);
            assert!(!fingerprints.contains(&fingerprint));
            fingerprints.push(fingerprint);
        }
        assert_eq!(fingerprints.len(), scenes::places().count());
    }

    #[test]
    fn music_switches_at_silence_and_respects_pause_and_help() {
        let mut app = App::default();
        let mut out = Output::new(44100, 12);
        app.settings.enable(Source::Music);
        let first = Target::from_app(&app, 80);
        for _ in 0..12000 {
            out.frame(first);
        }
        for event in [Message::Pause, Message::Pause, Message::Help, Message::Back] {
            app.update(event);
            let target = Target::from_app(&app, 80);
            for _ in 0..5000 {
                out.frame(target);
            }
            if app.animation.paused || app.help {
                assert_eq!(out.frame(target), [0.; 2]);
            } else {
                assert!(out.gain > 0.);
            }
        }
        app.country_index = 1;
        let second = Target::from_app(&app, 80);
        assert_ne!(first.score, second.score);
        for _ in 0..20000 {
            out.frame(second);
        }
        assert_eq!(out.current.score, second.score);
        app.settings.enable(Source::Ambience);
        let ambient = Target::from_app(&app, 80);
        let mut silent = false;
        for _ in 0..20000 {
            out.frame(ambient);
            silent |= out.gain == 0.;
            if out.current.score.is_none() {
                assert!(silent);
            }
        }
        assert!(out.current.score.is_none());
        assert_eq!(out.gain, 0.4);
    }

    #[test]
    fn density_and_optional_weather_adaptation_change_the_score() {
        let mut app = App::default();
        app.settings.light = Light::Day;
        let day = Score::from_app(&app);
        app.settings.light = Light::Night;
        let night = Score::from_app(&app);
        assert_ne!(day, night);
        app.settings.weather = Weather::Rain;
        assert_ne!(Score::from_app(&app), night);
        app.settings.music.adaptive = false;
        let steady = Score::from_app(&app);
        app.settings.light = Light::Day;
        app.settings.weather = Weather::Clear;
        assert_eq!(Score::from_app(&app), steady);
        app.settings.music.density = Density::Full;
        assert_ne!(Score::from_app(&app), steady);
    }
}
