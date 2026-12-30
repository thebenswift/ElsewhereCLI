// Continuous layers share their phase across scene changes. Only their gains
// move, so reversing direction halfway through a crossfade stays click-free.
use crate::{
    app::App,
    preferences::{Season, Weather},
    scenes,
};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Default)]
pub struct Mix {
    pub volume: f32,
    wind: f32,
    city: f32,
    water: f32,
    surf: f32,
    birds: f32,
    insects: f32,
    motor: f32,
    train: f32,
    rain: f32,
    thunder: f32,
}

impl Mix {
    pub fn from_app(app: &App, width: u16) -> Self {
        let audio = &app.settings.audio;
        let air = app.air(app.place());
        let tick = app.animation.frame;
        let day = air.daylight();
        let weather = if audio.weather {
            air.weather
        } else {
            Weather::Clear
        };
        // Wind, traffic, lapping water, breakers, birds, insects, engines.
        let id = app.scene().info.id;
        let [wind, city, water, surf, birds, insects, motor] = match id {
            "taipei" => [0.25, 0.78, 0.75, 0.0, 0.18, 0.18, 0.35],
            "maokong" => [0.86, 0.10, 0.0, 0.0, 0.92, 0.85, 0.04],
            "alishan" => [0.69, 0.0, 0.0, 0.0, 0.73, 0.54, 0.0],
            "tokyo" => [0.23, 0.72, 0.0, 0.0, 0.24, 0.12, 0.0],
            "fuji" => [0.42, 0.0, 0.68, 0.0, 0.77, 0.46, 0.0],
            "dotonbori" => [0.16, 0.94, 0.56, 0.0, 0.06, 0.04, 0.62],
            "seoul" => [0.62, 0.53, 0.0, 0.0, 0.62, 0.51, 0.0],
            "busan" => [0.42, 0.30, 0.15, 0.93, 0.12, 0.0, 0.52],
            "singapore" => [0.21, 0.69, 0.60, 0.18, 0.12, 0.10, 0.18],
            "supertrees" => [0.68, 0.21, 0.0, 0.0, 0.84, 1.0, 0.0],
            "bangkok" => [0.18, 0.35, 0.78, 0.0, 0.36, 0.22, 0.90],
            "railay" => [0.39, 0.0, 0.14, 1.0, 0.43, 0.56, 0.27],
            "phuket" => [0.34, 0.0, 0.67, 0.45, 0.31, 0.25, 0.12],
            "halong" => [0.56, 0.0, 0.83, 0.28, 0.24, 0.08, 0.08],
            "hoian" => [0.38, 0.15, 0.51, 0.0, 0.45, 0.97, 0.13],
            "london" => [0.34, 0.64, 0.61, 0., 0.36, 0.03, 0.36],
            "paris" => [0.26, 0.69, 0.52, 0., 0.23, 0.07, 0.31],
            "mont" => [0.88, 0., 0.43, 0.57, 0.39, 0.05, 0.],
            "venice" => [0.17, 0.25, 0.92, 0., 0.33, 0.04, 0.26],
            "tuscany" => [0.49, 0., 0., 0., 0.88, 0.95, 0.],
            "chichen-itza" => [0.35, 0., 0., 0., 0.96, 0.71, 0.],
            "giza" => [0.96, 0., 0., 0., 0.12, 0.05, 0.],
            "great-wall" => [0.78, 0.0, 0.0, 0.0, 0.64, 0.35, 0.0],
            "shanghai" => [0.21, 0.83, 0.49, 0.0, 0.12, 0.07, 0.69],
            "guilin" => [0.38, 0.0, 0.71, 0.0, 0.84, 0.82, 0.02],
            "sf" => [0.65, 0.53, 0.34, 0.57, 0.35, 0.0, 0.18],
            "ny" => [0.36, 0.87, 0.5, 0.03, 0.26, 0.01, 0.45],
            "la" => [0.43, 0.48, 0.0, 0.0, 0.23, 0.58, 0.0],
            _ => [0.5, 0.0, 0.0, 0.0, 0.3, 0.3, 0.0],
        };
        let (rain, gust, clarity) = match weather {
            Weather::Clear => (0., 0., 1.),
            Weather::Fog => (0., 0., 0.50),
            Weather::Snow => (0., 0.26, 0.25),
            Weather::Rain => (0.55, 0.15, 0.36),
            Weather::Storm => (1., 0.68, 0.12),
        };
        let train = if matches!(id, "tokyo" | "alishan") {
            let w = i32::from(width.max(1));
            let (front, length) = scenes::train(w, tick);
            let distance = (front - length / 2 - w / 2).abs() as f32;
            (1. - distance * 2. / (w + length) as f32).max(0.)
        } else {
            0.
        };
        // Start the rolling thunder a little over a second after the flash.
        let delay = (scenes::storm_phase(tick) - 15.) / 12.;
        let thunder = if weather == Weather::Storm && delay >= 0. {
            (-delay * 0.84).exp()
        } else {
            0.
        };
        let cold = air.temperate && air.season == Season::Winter;
        Self {
            volume: if audio.enabled && !app.animation.paused && !app.help && !app.quit {
                audio.volume as f32 / 100.
            } else {
                0.
            },
            wind: wind * (0.6 + 0.4 * clarity) + gust,
            city: city * (0.48 + day * 0.52) * clarity,
            water: water * (0.5 + clarity * 0.5),
            surf: surf * (1. + gust * 0.4),
            birds: birds * day * clarity * if cold { 0.28 } else { 1. },
            insects: insects * (1. - day) * clarity * if cold { 0. } else { 1. },
            motor: motor * (0.32 + 0.68 * day) * clarity,
            train: train * clarity.sqrt(),
            rain,
            thunder,
        }
    }
    fn approach(&mut self, target: Self, slow: f32, fast: f32) {
        macro_rules! ramp {
            ($k:expr,$($field:ident),*)=>{$(self.$field+=(target.$field-self.$field)*$k;)*}
        }
        ramp!(slow, wind, city, water, surf, birds, insects, motor, rain);
        ramp!(fast, train, thunder);
    }
}

// A pair of one-pole filters isolates one band of the noise spectrum.
struct Band {
    lo: f32,
    hi: f32,
    a: f32,
    b: f32,
}
impl Band {
    fn new(rate: f32, low: f32, high: f32) -> Self {
        let coefficient = |hz: f32| 1. - (-TAU * hz / rate).exp();
        Self {
            lo: 0.,
            hi: 0.,
            a: coefficient(low),
            b: coefficient(high),
        }
    }
    fn sample(&mut self, n: f32) -> f32 {
        self.lo += self.a * (n - self.lo);
        self.hi += self.b * (n - self.hi);
        self.hi - self.lo
    }
}

#[derive(Default)]
struct Osc(f32);
impl Osc {
    fn wave(&mut self, hz: f32, dt: f32) -> f32 {
        self.0 += hz * dt;
        self.0 -= self.0.floor();
        (TAU * self.0).sin()
    }
}

struct Channel {
    seed: u32,
    wind: Band,
    rumble: Band,
    foam: Band,
    rain: Band,
    gust: Osc,
    swell: Osc,
    ripple: Osc,
    drop: Osc,
    drop_level: f32,
    drop_hz: f32,
    bird: Osc,
    call: f32,
    pitch: f32,
    cricket: Osc,
    pulse: Osc,
    side: f32,
}

impl Channel {
    fn new(rate: f32, seed: u32, side: f32) -> Self {
        Self {
            seed,
            side,
            wind: Band::new(rate, 120., 820.),
            rumble: Band::new(rate, 32., 165.),
            foam: Band::new(rate, 420., 2800.),
            rain: Band::new(rate, 1200., 5800.),
            gust: Osc(side * 0.12),
            swell: Osc(side * 0.04),
            ripple: Osc(side * 0.15),
            drop: Osc::default(),
            drop_level: 0.,
            drop_hz: 0.,
            bird: Osc::default(),
            call: -1.8 - side * 1.5,
            pitch: 2100.,
            cricket: Osc::default(),
            pulse: Osc::default(),
        }
    }
    fn random(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / 16777216.
    }
    fn sample(&mut self, m: &Mix, dt: f32, clack: f32, passing: f32) -> f32 {
        let n = self.random() * 2. - 1.;
        let wind = self.wind.sample(n);
        let low = self.rumble.sample(n);
        let hiss = self.random() * 2. - 1.;
        let foam = self.foam.sample(hiss);
        let rain = self.rain.sample(hiss);
        let gust = 0.63 + 0.26 * self.gust.wave(0.087 + self.side * 0.014, dt);
        let swell = 0.5 + 0.5 * self.swell.wave(0.132 + gust * 0.05, dt);
        let ripple = self.ripple.wave(0.69 + gust * 0.25, dt);
        let breeze = m.wind * gust * (wind * 0.56 + low * 0.83 + foam * 0.038);
        let traffic = m.city * (low * 1.38 + wind * 0.18 + foam * 0.055 * passing);
        let shore = m.surf * (0.19 + swell * swell) * (low + wind * 0.46 + foam * 0.30);
        let lap = m.water * (0.55 + 0.24 * ripple + 0.20 * swell) * (wind * 0.26 + foam * 0.15);
        let railway = m.train * (low * 1.7 + foam * 0.12 + clack * (wind * 0.95 + foam * 0.52));
        let storm =
            m.thunder * (2.8 + ripple) * low + m.rain * (0.26 * foam + 0.18 * rain + 0.30 * wind);

        // Individual droplets excite short decaying resonances above the wash.
        if self.random() < (m.water * 5. + m.rain * 65.) * dt {
            self.drop_hz = 450. + self.random() * 1700. + m.rain * 1250.;
            self.drop_level = (0.2 + self.random() * 0.8) * (m.water * 0.036 + m.rain * 0.075);
            self.drop.0 = 0.;
        }
        self.drop_level *= (1. - dt * 115.).max(0.);
        if self.drop_level < 0.00001 {
            self.drop_level = 0.;
        }
        let drops = self.drop_level * self.drop.wave(self.drop_hz, dt);

        // Irregular paired chirps in daylight, pulsing insects at dusk.
        self.call += dt;
        let mut bird = 0.;
        if self.call >= 0.42 {
            self.call = -2. - self.random() * 8.;
            self.pitch = 1650. + self.random() * 1100.;
        } else if self.call >= 0. {
            let u = (self.call % 0.21) / 0.21;
            let env = (std::f32::consts::PI * u).sin().powi(4);
            bird = m.birds * 0.046 * env * self.bird.wave(self.pitch + u * 680. - u * u * 910., dt);
        }
        let pulse = self.pulse.wave(17.3 + self.side * 1.8, dt).max(0.);
        let bugs = m.insects
            * 0.016
            * pulse
            * swell.powi(3)
            * self
                .cricket
                .wave(3880. + self.side * 173. + ripple * 40., dt);
        breeze + traffic + shore + lap + railway + storm + drops + bird + bugs
    }
}

pub struct Synth {
    dt: f32,
    channels: [Channel; 2],
    mix: Mix,
    volume: f32,
    engine: Osc,
    pass: Osc,
    wheels: Osc,
    slow: f32,
    fast: f32,
    fade: f32,
}

impl Synth {
    pub fn new(rate: u32) -> Self {
        let rate = rate as f32;
        Self {
            dt: 1. / rate,
            channels: [
                Channel::new(rate, 0x798df251, 0.),
                Channel::new(rate, 0xb8e63125, 1.),
            ],
            mix: Mix::default(),
            volume: 0.,
            engine: Osc::default(),
            pass: Osc::default(),
            wheels: Osc::default(),
            slow: 1. - (-2.4 / rate).exp(),
            fast: 1. - (-14. / rate).exp(),
            fade: 1. - (-60. / rate).exp(),
        }
    }
    pub fn frame(&mut self, target: Mix) -> [f32; 2] {
        self.volume += (target.volume - self.volume) * self.fade;
        if target.volume == 0. && self.volume < 0.0001 {
            self.volume = 0.;
            return [0.; 2];
        }
        self.mix.approach(target, self.slow, self.fast);
        let passing = (0.5 + 0.5 * self.pass.wave(0.043, self.dt)).powi(3);
        let clack = self.wheels.wave(4.9, self.dt).powi(12);
        let motor = self.engine.wave(64. + passing * 9., self.dt);
        let motor = self.mix.motor * passing * (motor * 0.046 + motor.powi(3) * 0.047);
        self.channels.each_mut().map(|c| {
            let sample = (motor + c.sample(&self.mix, self.dt, clack, passing)) * self.volume;
            sample / (1. + sample.abs())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preferences::Light;

    #[test]
    fn all_postcards_have_distinct_audible_stereo_profiles() {
        let mut app = App::default();
        app.settings.audio.enabled = true;
        app.settings.audio.volume = 100;
        app.settings.light = Light::Day;
        let mut profiles = vec![];
        for p in scenes::places() {
            (app.country_index, app.scene_index) = p;
            let mix = Mix::from_app(&app, 100);
            let profile = [
                mix.wind, mix.city, mix.water, mix.surf, mix.birds, mix.motor,
            ];
            assert!(!profiles.contains(&profile));
            profiles.push(profile);
            let mut synth = Synth::new(48000);
            let mut power = 0.;
            let mut stereo = 0.;
            for _ in 0..24000 {
                let [l, r] = synth.frame(mix);
                assert!(l.abs() < 1. && r.abs() < 1.);
                power += l * l + r * r;
                stereo += (l - r).abs();
            }
            assert!(power > 0.1 && stereo > 0.1, "{}", app.scene().info.id);
        }
    }

    #[test]
    fn climate_tracks_light_weather_and_animation() {
        let mut app = App::default();
        app.settings.season = Season::Summer;
        app.settings.light = Light::Day;
        let day = Mix::from_app(&app, 80);
        app.settings.light = Light::Night;
        let night = Mix::from_app(&app, 80);
        assert!(night.birds < day.birds && night.insects > day.insects && night.city < day.city);
        app.settings.weather = Weather::Fog;
        assert!(Mix::from_app(&app, 80).city < night.city);
        app.settings.weather = Weather::Snow;
        assert!(Mix::from_app(&app, 80).wind > night.wind);
        app.settings.weather = Weather::Rain;
        let rain = Mix::from_app(&app, 80);
        assert!(rain.rain > 0.);
        app.settings.weather = Weather::Storm;
        app.animation.frame = 92;
        assert_eq!(Mix::from_app(&app, 80).thunder, 0.);
        app.animation.frame += 15;
        let storm = Mix::from_app(&app, 80);
        assert!(storm.thunder > 0.9 && storm.rain > rain.rain);
        app.settings.audio.weather = false;
        assert_eq!(Mix::from_app(&app, 80).rain, 0.);
        (app.country_index, app.scene_index) = scenes::find("tokyo").unwrap();
        app.animation.frame = 68;
        assert!(Mix::from_app(&app, 80).train > 0.9);
        app.animation.frame = 280;
        assert_eq!(Mix::from_app(&app, 80).train, 0.);
    }

    #[test]
    fn changes_fade_and_mute_reaches_silence() {
        let mut synth = Synth::new(44100);
        let target = Mix {
            volume: 1.,
            rain: 1.,
            thunder: 1.,
            ..Mix::default()
        };
        synth.frame(target);
        assert!(synth.mix.rain > 0. && synth.mix.rain < 0.001);
        for _ in 0..44100 {
            assert!(synth.frame(target).iter().all(|s| s.abs() < 1.));
        }
        assert!(synth.mix.rain > 0.90);
        synth.frame(Mix::default());
        assert!(synth.volume > 0.99);
        for _ in 0..9000 {
            synth.frame(Mix::default());
        }
        assert_eq!(synth.frame(Mix::default()), [0.; 2]);
    }
}
