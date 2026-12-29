// Original phrases share a flexible musical clock. All synthesis and
// scheduling use device samples, independently of the terminal redraw rate.
use crate::{
    app::App,
    preferences::{Density, Weather},
};
mod performance;
mod room;
mod voice;
use room::Room;
use voice::{Note, Sine, Strike};

#[derive(Clone, Copy, Debug, PartialEq)]
enum VoiceKind {
    Guzheng,
    Erhu,
    Dizi,
    Koto,
    Shakuhachi,
    Gayageum,
    Daegeum,
    Khim,
    Ranat,
    Sao,
    DanBau,
    DanTranh,
    Keys,
    Bell,
}
use VoiceKind::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Ensemble {
    pub name: &'static str,
    lead: VoiceKind,
    reply: VoiceKind,
    root: i32,
    scale: [i32; 5],
    bpm: f32,
    // Accents and duration of one bar, in eighth notes.
    beats: u8,
    accents: u16,
}

pub(crate) fn ensemble(id: &str) -> Ensemble {
    let major = [0, 2, 4, 7, 9];
    let minor = [0, 3, 5, 7, 10];
    let open = [0, 2, 5, 7, 9];
    let (name, lead, reply, root, scale, bpm, beats, accents) = match id {
        "taipei" => (
            "Guzheng & erhu",
            Guzheng,
            Erhu,
            60,
            major,
            70.,
            8,
            0b01011001,
        ),
        "maokong" => ("Dizi & guzheng", Dizi, Guzheng, 62, open, 58., 6, 0b001101),
        "alishan" => ("Erhu & dizi", Erhu, Dizi, 55, major, 55., 8, 0b00100101),
        "tokyo" => (
            "Koto & electric piano",
            Koto,
            Keys,
            61,
            [0, 2, 3, 7, 8],
            78.,
            8,
            0b10100101,
        ),
        "fuji" => (
            "Shakuhachi & koto",
            Shakuhachi,
            Koto,
            57,
            [0, 1, 5, 7, 8],
            52.,
            8,
            0b00100001,
        ),
        "dotonbori" => (
            "Electric piano & koto",
            Keys,
            Koto,
            65,
            open,
            89.,
            8,
            0b01011011,
        ),
        "seoul" => (
            "Gayageum & daegeum",
            Gayageum,
            Daegeum,
            60,
            open,
            66.,
            6,
            0b011001,
        ),
        "busan" => (
            "Daegeum & gayageum",
            Daegeum,
            Gayageum,
            58,
            minor,
            63.,
            12,
            0b010001001001,
        ),
        "singapore" => (
            "Electric piano & mallets",
            Keys,
            Ranat,
            63,
            major,
            76.,
            8,
            0b01001011,
        ),
        "supertrees" => (
            "Glass bells & soft keys",
            Bell,
            Keys,
            65,
            open,
            60.,
            6,
            0b100101,
        ),
        "bangkok" => ("Khim & ranat", Khim, Ranat, 62, major, 82., 8, 0b01101101),
        "railay" => (
            "Bamboo flute & ranat",
            Dizi,
            Ranat,
            59,
            open,
            64.,
            6,
            0b001011,
        ),
        "phuket" => ("Ranat & khim", Ranat, Khim, 65, major, 69., 6, 0b010101),
        "halong" => (
            "Đàn bầu & sáo flute",
            DanBau,
            Sao,
            57,
            minor,
            54.,
            8,
            0b01000001,
        ),
        "hoian" => (
            "Đàn tranh & sáo flute",
            DanTranh,
            Sao,
            64,
            major,
            68.,
            6,
            0b101001,
        ),
        "paris" => (
            "Waltz piano & bells",
            Keys,
            Bell,
            62,
            major,
            76.,
            6,
            0b010101,
        ),
        "mont" => (
            "Abbey bells & soft keys",
            Bell,
            Keys,
            55,
            open,
            53.,
            8,
            0b01001001,
        ),
        "venice" => (
            "Bowed strings & piano",
            Erhu,
            Keys,
            62,
            minor,
            64.,
            6,
            0b001001,
        ),
        "tuscany" => (
            "Flute & plucked strings",
            Sao,
            DanTranh,
            60,
            major,
            67.,
            8,
            0b00101101,
        ),
        "chichen-itza" => (
            "Mallets & soft bells",
            Ranat,
            Bell,
            63,
            major,
            73.,
            6,
            0b010011,
        ),
        "giza" => (
            "Flute & plucked strings",
            Sao,
            DanTranh,
            55,
            minor,
            57.,
            8,
            0b01001001,
        ),
        "great-wall" => (
            "Dizi & guzheng",
            Dizi,
            Guzheng,
            55,
            open,
            57.,
            8,
            0b01000101,
        ),
        "shanghai" => (
            "Electric piano & erhu",
            Keys,
            Erhu,
            66,
            major,
            85.,
            8,
            0b01101001,
        ),
        "guilin" => ("Guzheng & dizi", Guzheng, Dizi, 58, major, 62., 6, 0b001011),
        "sf" => ("Soft keys & bells", Keys, Bell, 59, open, 68., 6, 0b010011),
        "ny" => (
            "Electric piano & mallets",
            Keys,
            Ranat,
            65,
            minor,
            86.,
            8,
            0b01011001,
        ),
        "la" => (
            "Glass bells & electric piano",
            Bell,
            Keys,
            67,
            major,
            64.,
            8,
            0b01001001,
        ),
        _ => ("Soft keys", Keys, Bell, 60, major, 64., 8, 0b01010001),
    };
    Ensemble {
        name,
        lead,
        reply,
        root,
        scale,
        bpm,
        beats,
        accents,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Score {
    pub scene: &'static str,
    ensemble: Ensemble,
    activity: f32,
    tempo: f32,
    brightness: f32,
}

impl Score {
    pub fn from_app(app: &App) -> Self {
        let settings = app.settings.music;
        let ensemble = ensemble(app.scene().info.id);
        let air = app.air(app.place());
        let (day, weather) = if settings.adaptive {
            (air.daylight(), air.weather)
        } else {
            (0.7, Weather::Clear)
        };
        let weather_factor = match weather {
            Weather::Clear => 1.,
            Weather::Rain => 0.86,
            Weather::Fog => 0.69,
            Weather::Storm => 0.77,
            Weather::Snow => 0.73,
        };
        let density = match settings.density {
            Density::Sparse => 0.46,
            Density::Balanced => 0.78,
            Density::Full => 1.22,
        };
        Self {
            scene: app.scene().info.id,
            ensemble,
            activity: density * (0.72 + 0.28 * day) * weather_factor,
            tempo: ensemble.bpm * (0.88 + 0.16 * day) * weather_factor.sqrt(),
            brightness: (0.48 + 0.52 * day) * weather_factor,
        }
    }
}

struct Random(u32);
impl Random {
    fn next(&mut self) -> f32 {
        let mut n = self.0;
        n ^= n << 13;
        n ^= n >> 17;
        n ^= n << 5;
        self.0 = n;
        (n >> 8) as f32 / 16777216.
    }
}

pub(super) struct Composer {
    dt: f32,
    rng: Random,
    notes: [Option<Note>; 16],
    performance: performance::Performance,
    noise: Random,
    remaining: f32,
    articulation: Random,
    table: Sine,
    room: Room,
}

impl Composer {
    pub fn new(rate: u32, seed: u32) -> Self {
        Self {
            dt: 1. / rate as f32,
            rng: Random(seed.max(1)),
            notes: std::array::from_fn(|_| None),
            performance: Default::default(),
            noise: Random((seed ^ 0x9546b071).max(1)),
            remaining: 0.,
            articulation: Random((seed ^ 0x76bc2a49).max(1)),
            table: Sine::new(),
            room: Room::new(rate),
        }
    }

    pub fn restart(&mut self) {
        self.performance = Default::default();
        self.remaining = 0.;
        self.notes.fill_with(|| None);
        self.room.reset();
    }

    fn play(&mut self, score: Score, event: performance::Event) {
        let performance::Event {
            instrument: kind,
            degree,
            level,
            hold,
            pan,
        } = event;
        let e = score.ensemble;
        let midi = e.root + degree.div_euclid(5) * 12 + e.scale[degree.rem_euclid(5) as usize];
        let hz = 440. * 2f32.powf((midi - 69) as f32 / 12.);

        // A flautist or bow player releases the previous pitch as the next begins.
        let mut previous = None;
        if kind.solo() {
            for note in self.notes.iter_mut().flatten().filter(|n| n.kind == kind) {
                previous = note.release().or(previous);
            }
        }
        if let Some(slot) = self.notes.iter_mut().find(|n| n.is_none()) {
            let strike = Strike {
                kind,
                hz,
                previous,
                level,
                duration: hold,
                pan,
                brightness: score.brightness * (0.70 + level * 2.6),
            };
            *slot = Some(Note::new(strike, self.dt, &mut self.articulation));
        }
    }

    pub fn frame(&mut self, score: Score) -> [f32; 2] {
        if self.remaining <= 0. {
            let step = self.performance.next(score, &mut self.rng);
            for event in [step.bass, step.answer, step.lead].into_iter().flatten() {
                self.play(score, event);
            }
            self.remaining += step.seconds;
        }
        self.remaining -= self.dt;
        let air = self.noise.next() * 2. - 1.;
        let mut out = [0.; 2];
        for slot in &mut self.notes {
            if let Some(note) = slot {
                let [l, r] = note.sample(self.dt, &self.table, air);
                out[0] += l;
                out[1] += r;
                if note.finished() {
                    *slot = None;
                }
            }
        }
        self.room.frame(out, 0.36).map(|x| x / (1. + x.abs()))
    }
}
