use super::{
    Country, Metadata, Scene,
    art::{Art, mix, noise, rgb},
};
use time::{Date, Duration, Month, OffsetDateTime, Weekday};

pub const EGYPT: Country = Country {
    name: "Egypt",
    greetings: [
        ("صباح الخير", "Good morning"),
        ("مرحبا", "Hello"),
        ("مساء الخير", "Good evening"),
        ("تصبح على خير", "Good night"),
    ],
    utc_hours: 2,
    flag: "🇪🇬",
    scenes: &[Scene {
        info: Metadata {
            id: "giza",
            title: "Pyramids of Giza",
            city: "Giza",
            local: "أهرامات الجيزة",
            viewpoint: "Giza Plateau",
            story: "From the plateau, three peaks mark the pyramid complexes of Khufu, Khafre, and Menkaure. Khafre's pyramid still wears a cap of smooth limestone near its summit.",
            caption: "Drifting sand traces the foot of the three pyramids.",
            discoveries: &[
                "Haram is Arabic for pyramid.",
                "Khufu's Great Pyramid is the largest at Giza.",
                "Khafre's pyramid stands on higher ground than Khufu's.",
                "Menkaure's pyramid is the smallest of the three main pyramids.",
                "Look for the pale casing near Khafre's summit.",
                "Raml means sand in Arabic.",
                "The Great Pyramid was built with local limestone.",
                "The main pyramids are surrounded by smaller monuments.",
                "Shams means sun in Arabic.",
                "Causeways linked temples in the pyramid complexes.",
                "Compare the light and shaded faces of each pyramid.",
                "Follow the broken lines of sand across the foreground.",
            ],
        },
        paint,
    }],
};

pub(super) fn summer_time(utc: OffsetDateTime) -> bool {
    let year = utc.year();
    if year < 2023 {
        return false;
    }
    let last_weekday = |month, day, weekday: Weekday| {
        let end = Date::from_calendar_date(year, month, day).unwrap();
        let back = (i64::from(end.weekday().number_days_from_monday())
            - i64::from(weekday.number_days_from_monday()))
        .rem_euclid(7);
        (end - Duration::days(back)).midnight().assume_utc()
    };
    // The clock advances at 00:00 standard time on April's last Friday
    // and falls back at the end of October's last Thursday in daylight time.
    let start = last_weekday(Month::April, 30, Weekday::Friday) - Duration::hours(2);
    let end = last_weekday(Month::October, 31, Weekday::Thursday) + Duration::hours(21);
    (start..end).contains(&utc)
}

fn paint(a: &mut Art) {
    let horizon = a.h * 3 / 5;
    let base = a.h * 4 / 5;
    let daylight = a.air.daylight();
    a.sky(horizon, rgb(0x586889), rgb(0xffb979));
    a.orb(a.w * 4 / 5, a.h / 5, rgb(0xffca91));
    a.clouds(horizon, rgb(0xffd8ad));

    let sand = mix(rgb(0x3b334a), rgb(0xb99366), daylight);
    let ridge = mix(sand, rgb(0xfce0aa), 0.33);
    let drift = ((a.tick / 4) % 41) as i32;
    for y in horizon..a.h {
        for x in 0..a.w {
            let n = noise(x, y);
            let ripple = (x + y * 7 + n % 4 - drift).rem_euclid(41);
            let ch = if y >= base && a.air.clear() && ripple < 4 {
                '-'
            } else if n % 16 < 3 {
                '.'
            } else {
                ' '
            };
            let ground = mix(sand, ridge, (y - horizon) as f32 / a.h as f32 * 0.5);
            a.ink(x, y, ch, ridge, ground);
        }
    }

    for (center, foot, height, width, casing) in [
        (55, base - a.h / 12, a.h * 11 / 20, 20, true),
        (25, base, a.h * 3 / 5, 23, false),
        (81, base + a.h / 16, a.h / 3, 14, false),
    ] {
        let x = a.w * center / 100;
        let half = (a.w * width / 100).min(height * 2).max(1);
        for dy in 0..(height / 8).max(1) {
            let spread = half - dy * 3;
            for dx in -spread..=spread {
                let shade = mix(sand, rgb(0x594553), 0.45 - dy as f32 / height.max(1) as f32);
                let fleck = if noise(x + dx, foot + dy) % 9 == 0 {
                    '.'
                } else {
                    ' '
                };
                a.ink(x + half / 3 + dy + dx, foot + dy, fleck, shade, shade);
            }
        }
        pyramid(a, x, foot, height, half, casing);
    }
}

fn pyramid(a: &mut Art, x: i32, base: i32, height: i32, half: i32, casing: bool) {
    let height = height.max(1);
    let half = half.min(height * 2).max(1);
    let daylight = a.air.daylight();
    let light = mix(rgb(0x61566c), rgb(0xe1bc86), daylight);
    let dark = mix(rgb(0x39354f), rgb(0x947354), daylight);
    let cap = mix(light, rgb(0xffeac8), 0.45);
    for row in 0..height {
        let y = base - height + row;
        let left = half * row / height;
        let right = left * 5 / 4;
        let seam = left / 4;
        for dx in -left..=right {
            let (ch, face) = if row == 0 {
                ('^', light)
            } else if dx == -left {
                ('/', light)
            } else if dx == right {
                ('\\', dark)
            } else if dx == seam {
                ('\\', mix(light, dark, 0.65))
            } else {
                let face = if dx < seam { light } else { dark };
                let ch = if (!casing || row >= height / 4) && row % 3 == 2 && dx % 5 != 0 {
                    '-'
                } else if noise(x + dx, y) % 13 == 0 {
                    '.'
                } else {
                    ' '
                };
                (ch, face)
            };
            let face = if casing && row < (height / 4).max(1) {
                mix(face, cap, 0.5)
            } else {
                face
            };
            a.ink(x + dx, y, ch, mix(face, cap, 0.4), face);
        }
    }
}
