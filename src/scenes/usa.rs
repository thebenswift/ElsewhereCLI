use super::{
    Country, Metadata, Scene,
    art::{Art, mix, noise, rgb},
};
use crate::theme::{CREAM, YELLOW};
use time::{Date, Duration, Month, OffsetDateTime};

pub const USA: Country = Country {
    name: "United States",
    flag: "🇺🇸",
    utc_hours: -8,
    greetings: [
        ("Morning!", "Good morning"),
        ("Howdy!", "Hello"),
        ("Evening!", "Good evening"),
        ("Good night", "See you tomorrow"),
    ],
    scenes: &[
        Scene {
            info: Metadata {
                id: "sf",
                title: "Golden Gate Bridge",
                city: "San Francisco",
                local: "Golden Gate",
                viewpoint: "Marin Headlands",
                story: "Across the Golden Gate, two orange towers hold the sweeping cables of the bridge. Headlights pass between them while salt air moves over the strait.",
                caption: "Headlights travel across the span above rippling water.",
                discoveries: &[
                    "The Golden Gate is the strait below the bridge.",
                    "Look for two main towers.",
                    "International Orange is the bridge's paint color.",
                    "Follow the main cable through its dip between the towers.",
                    "The Golden Gate Bridge opened to vehicles in 1937.",
                    "The main cables pass over the tops of both towers.",
                    "The strait connects San Francisco Bay to the Pacific.",
                    "Look for the vertical hangers under the main cable.",
                    "The Marin Headlands lie north of the strait.",
                    "The bridge's towers are made of steel.",
                    "Watch tiny headlights cross the deck.",
                    "Climb above the strait for a view down onto the span.",
                ],
            },
            paint: golden_gate,
        },
        Scene {
            info: Metadata {
                id: "ny",
                title: "Statue of Liberty",
                city: "New York City",
                local: "Liberty Island",
                viewpoint: "New York Harbor",
                story: "From the harbor, the Statue of Liberty rises above her pedestal with a torch in one hand and a tablet in the other. Manhattan fills the horizon behind the island.",
                caption: "A ferry crosses the harbor under the statue's torch.",
                discoveries: &[
                    "The statue stands on Liberty Island.",
                    "Look for the tablet held against the statue's body.",
                    "The torch is in the statue's right hand.",
                    "The skyline across the water is Lower Manhattan.",
                    "The island can be reached by ferry.",
                    "Look for the pale pedestal below the green figure.",
                    "The crown has seven rays.",
                    "The statue was a gift from France.",
                    "Watch the ferry pass the island.",
                    "The statue stands in New York Harbor.",
                    "The Battery is at the southern tip of Manhattan.",
                    "The torch and tablet give the statue its silhouette.",
                ],
            },
            paint: liberty,
        },
        Scene {
            info: Metadata {
                id: "la",
                title: "Griffith Park",
                city: "Los Angeles",
                local: "Hollywood Hills",
                viewpoint: "Griffith Observatory",
                story: "High on the slope above Los Angeles, the observatory's domes catch the last light. Below them, the city stretches across the basin.",
                caption: "The observatory overlooks a basin of flickering lights.",
                discoveries: &[
                    "Griffith Observatory opened in 1935.",
                    "Look for the small domes flanking the central dome.",
                    "The observatory overlooks Los Angeles.",
                    "The building sits on the slope of Mount Hollywood.",
                    "A telescope gathers light to help you see distant objects.",
                    "Watch the city lights below the ridge.",
                    "The observatory is in Griffith Park.",
                    "A planetarium can show the sky indoors.",
                    "The hills frame the view over the city.",
                    "Look for the glow above the main entrance.",
                    "A clear night brings stars above the roofline.",
                    "The small domes hold telescopes.",
                ],
            },
            paint: griffith,
        },
    ],
};

pub(super) fn summer_time(utc: OffsetDateTime, standard_hours: i64) -> bool {
    let year = utc.year();
    if year < 2007 {
        return false;
    }
    let first_sunday = |month| {
        let first = Date::from_calendar_date(year, month, 1).unwrap();
        let days = (7 - first.weekday().number_days_from_sunday()) % 7;
        (first + Duration::days(days.into()))
            .midnight()
            .assume_utc()
    };
    // Both changes occur at 02:00 local time, using the offset before the change.
    let start =
        first_sunday(Month::March) + Duration::days(7) + Duration::hours(2 - standard_hours);
    let end = first_sunday(Month::November) + Duration::hours(1 - standard_hours);
    (start..end).contains(&utc)
}

fn golden_gate(a: &mut Art) {
    let shore = a.h * 3 / 4;
    let deck = a.h * 3 / 5;
    let top = a.h / 5;
    a.sky(shore, rgb(0x4b7595), rgb(0xf6be9b));
    a.orb(a.w * 7 / 8, a.h / 6, rgb(0xffcc94));
    a.clouds(shore / 2, CREAM);
    a.hills(shore, a.h / 3, rgb(0x425d69), 16);

    let w = a.w;
    let left = w / 4;
    let right = w * 3 / 4;
    let span = (right - left).max(1);
    let rise = (deck - top - 1).max(0);
    let orange = mix(rgb(0xa34c48), rgb(0xf18255), a.air.daylight());
    let steel = rgb(0x673c4c);
    let cable = |x| {
        if x < left {
            let t = (left - x) as f32 / left.max(1) as f32;
            top + (rise as f32 * (1. - (1. - t).powi(2))).round() as i32
        } else if x > right {
            let t = (x - right) as f32 / (w - right - 1).max(1) as f32;
            top + (rise as f32 * (1. - (1. - t).powi(2))).round() as i32
        } else {
            let t = (x - left) as f32 / span as f32;
            top + (t * (1. - t) * 3.7 * rise as f32).round() as i32
        }
    };
    for x in 0..a.w {
        let y = cable(x);
        let glyph = match cable(x + 1) - cable(x - 1) {
            1.. => '\\',
            0 => '_',
            _ => '/',
        };
        a.put(x, y, glyph, orange);
        if x % 4 == 0 {
            for h in y + 1..deck {
                a.put(x, h, '|', mix(orange, steel, 0.42));
            }
        }
        a.ink(x, deck, '=', orange, steel);
    }
    let separation = (a.w / 34).clamp(1, 5);
    for center in [left, right] {
        for y in top..shore {
            let crossbeam = y == top || y == deck || y == (top + deck) / 2;
            for dx in -separation..=separation {
                if dx.abs() == separation || crossbeam {
                    let glyph = if dx.abs() == separation { '|' } else { '=' };
                    a.ink(center + dx, y, glyph, orange, steel);
                }
            }
        }
        if shore - deck >= 2 {
            for dx in -separation - 1..=separation + 1 {
                a.ink(center + dx, shore - 1, '=', rgb(0xb59b91), steel);
            }
        }
    }
    a.water(shore, rgb(0x315972));
    let headlight = (a.tick / 2 % a.w as u64) as i32;
    a.put(headlight, deck - 1, '.', YELLOW);
    a.put(a.w - headlight - 1, deck + 1, '.', rgb(0xffad85));
}

fn liberty(a: &mut Art) {
    let shore = a.h * 2 / 3;
    a.sky(shore, rgb(0x384c7e), rgb(0xf3a079));
    a.clouds(shore / 2, CREAM);
    a.city(shore, a.h / 2, 42);
    let spire = a.w * 3 / 4;
    let height = shore / 2;
    let glass = rgb(0x495976);
    a.put(spire, height - 2, '!', CREAM);
    for y in height..shore {
        let width = ((y - height) / 6).min(3);
        for dx in -width..=width {
            a.ink(
                spire + dx,
                y,
                if dx.abs() == width { '|' } else { ':' },
                CREAM,
                glass,
            );
        }
    }
    a.water(shore, rgb(0x303c65));

    let x = a.w * 27 / 100;
    let island = shore + (a.h - shore) / 3;
    let span = (a.w / 7).max(2);
    let rock = rgb(0x4c4f51);
    for dx in -span..=span {
        let bank = rgb(0x8c8879);
        let edge = dx.abs() * 4 >= span * 3;
        a.ink(x + dx, island, if edge { '.' } else { '_' }, bank, rock);
        if a.h - island >= 3 && !edge {
            a.ink(
                x + dx,
                island + 1,
                if dx % 3 == 0 { ':' } else { '_' },
                bank,
                rock,
            );
        }
    }
    let pedestal = (a.h / 7).max(1);
    let body = (a.h * 2 / 7).max(2);
    let base = island - pedestal;
    let head = base - body;
    let half = (a.w / 28).min(body / 2).clamp(1, 5);
    let patina = mix(rgb(0x477b79), rgb(0x8bbb9e), a.air.daylight());
    let copper_shadow = rgb(0x315c60);
    let stone = mix(rgb(0x6a6167), rgb(0xb3a591), a.air.daylight());
    for y in base..island {
        let width = half + 1 + (y - base) / 3;
        for dx in -width..=width {
            let ch = if dx.abs() == width {
                '|'
            } else if y == base || y == island - 1 {
                '='
            } else if y == island - 2 && dx == 0 {
                '|'
            } else if noise(x + dx, y) % 6 == 0 {
                '.'
            } else {
                ' '
            };
            a.ink(x + dx, y, ch, CREAM, stone);
        }
    }
    for y in head + 1..base {
        let width = 1 + (y - head) * half / body;
        for dx in -width..=width {
            let ch = if dx < 0 {
                '/'
            } else if dx == 0 {
                '|'
            } else {
                '\\'
            };
            a.ink(x + dx, y, ch, patina, copper_shadow);
        }
    }
    a.ink(x, head, 'o', CREAM, copper_shadow);
    a.text(x - 2, head - 1, "\\^^^/", patina);
    let shoulder = head + 1;
    a.ink(x + 1, shoulder, ']', patina, copper_shadow);
    let reach = (body / 2).max(2).min(half + 3);
    let wrist = (head - reach + 1).max(1);
    let torch = x - reach;
    let mut last = if wrist < shoulder { torch } else { x - 1 };
    for y in wrist..=shoulder {
        let next = torch + (y - wrist) * (reach - 1) / (shoulder - wrist).max(1);
        for col in last..=next {
            a.ink(
                col,
                y,
                if next == last { '|' } else { '\\' },
                patina,
                copper_shadow,
            );
        }
        last = next;
    }
    a.glow(
        torch,
        wrist - 1,
        (7, 3),
        YELLOW,
        0.36 * (1. - a.air.daylight()),
    );
    a.put(torch, wrist - 1, '*', YELLOW);

    let ferry = (a.tick / 6 % (a.w as u64 + 12)) as i32 - 6;
    let y = (island + (a.h - island) / 2).min(a.h - 1);
    a.text(ferry + 1, y - 1, "_[]_", CREAM);
    a.text(ferry, y, r"\____/", rgb(0xf5ba73));
}

fn griffith(a: &mut Art) {
    let distant = a.h * 2 / 3;
    let base = a.h * 4 / 5;
    a.sky(distant, rgb(0x413557), rgb(0xfa9e76));
    a.orb(a.w * 4 / 5, a.h / 4, rgb(0xffbe8a));
    a.clouds(distant / 2, rgb(0xe9b1a4));
    a.hills(distant, a.h / 3, rgb(0x63506c), 6);
    a.city(distant + a.h / 6, a.h / 4, 31);
    a.hills(a.h, a.h / 4, rgb(0x423f43), 19);

    let w = a.w;
    let day = a.air.daylight();
    let plaster = mix(rgb(0x837995), rgb(0xe3d1b4), day);
    let roof = mix(rgb(0x39364c), rgb(0x77757b), day);
    let glass = mix(rgb(0xffcb80), rgb(0x64708a), day);
    let terrace = rgb(0x635568);
    let wall_height = (a.h / 6).max(2);
    let y = base - wall_height;
    for x in w / 5..=w * 4 / 5 {
        for row in 0..wall_height {
            let entry = (x - w / 2).abs() < (w / 18).max(1);
            let window = row > 0 && (entry || x % 6 < 2);
            let ch = if row == 0 {
                '_'
            } else if window {
                ':'
            } else if noise(x, row) % 7 == 0 {
                '.'
            } else {
                ' '
            };
            a.ink(
                x,
                y + row,
                ch,
                if window { glass } else { CREAM },
                if window { roof } else { plaster },
            );
        }
    }
    if a.h - base >= 2 {
        for x in w / 6..=w * 5 / 6 {
            a.ink(x, base, '=', plaster, terrace);
            a.ink(
                x,
                base + 1,
                if x % 6 == 0 { ':' } else { '_' },
                plaster,
                terrace,
            );
        }
        for step in 0..((a.h - base) / 2).min(4) {
            let half = (w / 12).max(2) + step * 2;
            for dx in -half..=half {
                a.ink(w / 2 + dx, base + step + 1, '=', plaster, terrace);
            }
        }
    }
    for (center, scale) in [(29, 19), (71, 19), (50, 11)] {
        let radius = (w / scale).clamp(1, 16);
        let rise = (a.h / (scale - 3)).max(1);
        for row in 0..=rise {
            let curve = (1. - (1. - row as f32 / rise as f32).powi(2)).sqrt();
            let width = (radius as f32 * curve).round() as i32;
            for dx in -width..=width {
                let ch = if row == 0 {
                    '_'
                } else if dx == -width {
                    '/'
                } else if dx == width {
                    '\\'
                } else if row == rise {
                    '='
                } else {
                    ' '
                };
                a.ink(w * center / 100 + dx, y - rise - 1 + row, ch, plaster, roof);
            }
        }
    }
    a.glow(
        w / 2,
        base - 1,
        ((w / 9).max(1), (a.h / 6).max(1)),
        glass,
        (1. - day) * 0.4,
    );
}
