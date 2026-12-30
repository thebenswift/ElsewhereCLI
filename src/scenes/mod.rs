pub mod art;
mod atmosphere;
mod china;
mod egypt;
mod england;
mod europe;
mod japan;
mod korea;
mod mexico;
mod singapore;
mod taiwan;
mod thailand;
mod usa;
mod vietnam;

use art::Art;
use ratatui::{Frame, layout::Rect};
use std::sync::LazyLock;

pub struct Country {
    pub greetings: [(&'static str, &'static str); 4],
    pub utc_hours: i64,
    pub flag: &'static str,
    pub name: &'static str,
    pub scenes: &'static [Scene],
}

pub struct Metadata {
    pub discoveries: &'static [&'static str],
    pub id: &'static str,
    pub title: &'static str,
    pub viewpoint: &'static str,
    pub city: &'static str,
    pub local: &'static str,
    pub story: &'static str,
    pub caption: &'static str,
}

pub struct Scene {
    pub info: Metadata,
    paint: fn(&mut Art),
}

pub type Place = (usize, usize);
pub fn places() -> impl Iterator<Item = Place> {
    COUNTRIES
        .iter()
        .enumerate()
        .flat_map(|(i, c)| (0..c.scenes.len()).map(move |j| (i, j)))
}
pub fn scene((i, j): Place) -> &'static Scene {
    &COUNTRIES[i].scenes[j]
}
pub fn find(id: &str) -> Option<Place> {
    places().find(|&p| scene(p).info.id == id)
}

pub const COUNTRIES: &[Country] = &[
    taiwan::TAIWAN,
    japan::JAPAN,
    korea::KOREA,
    singapore::SINGAPORE,
    thailand::THAILAND,
    vietnam::VIETNAM,
    europe::FRANCE,
    europe::ITALY,
    mexico::MEXICO,
    egypt::EGYPT,
    china::CHINA,
    usa::USA,
    england::ENGLAND,
];

pub static DESTINATIONS: LazyLock<Vec<usize>> = LazyLock::new(|| {
    let mut order: Vec<_> = (0..COUNTRIES.len()).collect();
    order.sort_unstable_by_key(|&i| COUNTRIES[i].name);
    order
});

use crate::app::App;
use atmosphere::Air;
use ratatui::buffer::Buffer;

impl Country {
    pub fn standard_hours(&self, scene_index: usize) -> i64 {
        match self.scenes[scene_index].info.id {
            "ny" => -5,
            _ => self.utc_hours,
        }
    }

    pub fn local(&self, scene_index: usize, utc: time::OffsetDateTime) -> time::OffsetDateTime {
        // British and Central European summer time run from 01:00 UTC on the last
        // Sunday in March to the same hour on the last Sunday in October.
        let mut hours = self.standard_hours(scene_index);
        if matches!(self.name, "England" | "France" | "Italy") {
            let transition = |month| {
                let end = time::Date::from_calendar_date(utc.year(), month, 31).unwrap();
                let sunday =
                    end - time::Duration::days(end.weekday().number_days_from_sunday().into());
                sunday.with_hms(1, 0, 0).unwrap().assume_utc()
            };
            if (transition(time::Month::March)..transition(time::Month::October)).contains(&utc) {
                hours += 1;
            }
        } else if (self.name == "Egypt" && egypt::summer_time(utc))
            || (self.name == "United States" && usa::summer_time(utc, hours))
        {
            hours += 1;
        }
        utc + time::Duration::hours(hours)
    }
}

impl App {
    pub fn air(&self, p: Place) -> Air {
        Air::new(
            &self.settings,
            COUNTRIES[p.0].local(p.1, self.utc),
            matches!(
                COUNTRIES[p.0].name,
                "Japan" | "South Korea" | "England" | "France" | "Italy"
            ) || matches!(scene(p).info.id, "great-wall" | "shanghai" | "ny"),
        )
    }
    fn paint(&self, p: Place, buf: &mut Buffer, area: Rect) {
        let mut art = Art::new(buf, area, self.animation.frame, self.air(p));
        (scene(p).paint)(&mut art);
        art.finish();
    }
    pub fn render_scene(&self, frame: &mut Frame, area: Rect) {
        if area.is_empty() {
            return;
        }
        let buf = frame.buffer_mut();
        self.paint(self.place(), buf, area);
        if let Some((old, start)) = self.fade {
            let mut previous = Buffer::empty(area);
            self.paint(old, &mut previous, area);
            let t = (self.animation.frame - start) as f32 / 12.;
            let t = t * t * (3. - 2. * t);
            for y in area.top()..area.bottom() {
                for x in area.left()..area.right() {
                    let a = &previous[(x, y)];
                    let b = &mut buf[(x, y)];
                    let bg = art::mix(a.bg, b.bg, t);
                    if t < 0.5 {
                        b.set_symbol(a.symbol());
                        b.fg = art::mix(a.fg, bg, t * 2.);
                    } else {
                        b.fg = art::mix(bg, b.fg, t * 2. - 1.);
                    }
                    b.bg = bg;
                }
            }
        }
    }
}

pub fn train(width: i32, tick: u64) -> (i32, i32) {
    let length = (width / 21).clamp(2, 7) * 18;
    let period = (width * 2 + length) as u64;
    (
        ((tick / 2 + (width * 5 / 12) as u64) % period) as i32,
        length,
    )
}

pub fn storm_phase(tick: u64) -> f32 {
    (tick % 247) as f32 - 92.
}
