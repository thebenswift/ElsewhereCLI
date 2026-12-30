use super::{
    Country, Metadata, Scene,
    art::{Art, mix, rgb},
};
use crate::theme::{CREAM, YELLOW};
use ratatui::style::Color;

pub const ENGLAND: Country = Country {
    name: "England",
    flag: "🏴\u{e0067}\u{e0062}\u{e0065}\u{e006e}\u{e0067}\u{e007f}",
    utc_hours: 0,
    greetings: [
        ("Good morning", ""),
        ("Good afternoon", ""),
        ("Good evening", ""),
        ("Good night", ""),
    ],
    scenes: &[Scene {
        info: Metadata {
            id: "london",
            title: "Big Ben",
            viewpoint: "South Bank",
            city: "London",
            local: "Westminster",
            story: "Across the Thames, Elizabeth Tower stands at the bridge end of the Palace of Westminster. Big Ben is the Great Bell inside. Its note carries across the river while boats pass beneath Westminster Bridge.",
            caption: "The clock face glows above the Thames as a riverboat passes the bridge.",
            discoveries: &[
                "Big Ben is the bell inside Elizabeth Tower.",
                "Look for the clock face below the pointed roof.",
                "The tower has four clock faces.",
                "The Palace of Westminster is home to the UK Parliament.",
                "Victoria Tower marks the far end of the Palace.",
                "Westminster Bridge reaches across the Thames.",
                "Look for the green iron arches on the right.",
                "Four smaller bells ring the quarters.",
                "Big Ben first rang in 1859.",
                "Watch the riverboat’s wake break up the reflections.",
                "Look for the pointed pinnacles along the roofline.",
                "The Ayrton Light shines when Parliament is sitting.",
            ],
        },
        paint,
    }],
};

fn paint(a: &mut Art) {
    let shore = (a.h * 7 / 10).max(1);
    let bank = shore - i32::from(shore >= 6);
    let clock = a.w * 64 / 100;
    let day = a.air.daylight();
    a.sky(shore, rgb(0x35465e), rgb(0xd1a6a0));
    a.clouds(shore / 2, rgb(0xd2c9c6));
    a.city(bank, bank / 4, 56);

    let stone = mix(rgb(0x69545e), rgb(0xbca788), day);
    let trim = mix(stone, rgb(0xf6d9ab), 0.53);
    let recess = mix(stone, rgb(0x272932), 0.64);
    let window = mix(rgb(0xfac67c), rgb(0x675e62), day);
    let roof = (bank * 5 / 8).max(1);
    let bay = (a.w / 26).clamp(3, 6);
    let west = a.w * 12 / 100;
    let east = a.w * 69 / 100;
    for x in west..=east {
        let col = (x - west) % bay;
        if col == 0 && roof >= 2 {
            a.put(x, roof - 1, '^', trim);
        }
        for y in roof..bank {
            let (ch, fg, bg) = if y == roof || y == bank - 1 {
                ('=', trim, stone)
            } else if col == 0 {
                ('|', trim, stone)
            } else if (y - roof) % 4 == 1 {
                ('^', trim, recess)
            } else if (y - roof) % 4 != 0 {
                (':', window, recess)
            } else {
                ('_', trim, stone)
            };
            a.ink(x, y, ch, fg, bg);
        }
    }

    let victoria = a.w / 5;
    let half = (a.w / 25).min(bank / 3).max(1);
    let crown = bank / 3;
    if bank >= 9 && a.w >= 30 {
        for x in victoria - half..=victoria + half {
            let edge = (x - victoria).abs() == half;
            if edge {
                a.put(x, crown - 1, '^', trim);
            }
            for y in crown..bank {
                let ch = if y == crown {
                    if x % 2 == 0 { '+' } else { '=' }
                } else if edge {
                    '|'
                } else if y % 4 == 0 {
                    '_'
                } else {
                    ':'
                };
                a.ink(
                    x,
                    y,
                    ch,
                    if ch == ':' { window } else { trim },
                    if edge { recess } else { stone },
                );
            }
        }
    }

    clock_tower(a, clock, bank, stone, trim);

    for y in bank..shore {
        for x in 0..=east {
            let ch = if x % 6 == 0 { '+' } else { '_' };
            a.ink(x, y, ch, trim, mix(stone, recess, 0.55));
        }
    }
    a.water(shore, rgb(0x344b56));
    if a.w >= 30 && shore >= 6 {
        bridge(a, east, shore);
    }
    if a.w >= 22 && a.h - shore >= 3 {
        boat(a, shore);
    }
}

fn clock_tower(a: &mut Art, x: i32, base: i32, stone: Color, trim: Color) {
    let top = base / 10;
    let half = (a.w / 30).min(base / 5).max(1);
    let roof_end = (top + (base / 5).max(2)).min(base - 1).max(top + 1);
    let dial = (top + base / 3).max(roof_end + 1).min(base - 1);
    let dial_half = i32::from(half >= 2);
    let dark = mix(stone, rgb(0x242430), 0.62);
    let day = a.air.daylight();
    let clock = mix(rgb(0xffda90), CREAM, day);
    a.glow(x, dial, (half * 3, 3), clock, (1. - day) * 0.3);
    a.put(x, top, '+', trim);
    for y in top + 1..roof_end {
        let width = (half * (y - top) / (roof_end - top)).max(1);
        for dx in -width..=width {
            let ch = if dx == -width {
                '/'
            } else if dx == width {
                '\\'
            } else {
                '|'
            };
            a.ink(x + dx, y, ch, trim, dark);
        }
    }
    for y in roof_end..base {
        for dx in -half..=half {
            let edge = dx.abs() == half;
            if y == dial && dx.abs() <= dial_half {
                let (ch, fg, bg) = match (dx, dial_half) {
                    (_, 0) => ('O', clock, dark),
                    (-1, _) => ('(', dark, clock),
                    (1, _) => (')', dark, clock),
                    _ => ('+', dark, clock),
                };
                a.ink(x + dx, y, ch, fg, bg);
                continue;
            }
            let ch = if y == roof_end || y == dial + 1 {
                '='
            } else if edge {
                '|'
            } else if dx == 0 || y < dial {
                ':'
            } else {
                ' '
            };
            let bg = if edge || y == dial { dark } else { stone };
            a.ink(x + dx, y, ch, trim, bg);
        }
    }
}

fn bridge(a: &mut Art, start: i32, shore: i32) {
    let deck = shore - (shore / 8).max(1);
    let stone = rgb(0x645962);
    let green = mix(rgb(0x34605b), rgb(0x6e9781), a.air.daylight());
    let span = ((a.w - start) / 3).max(4);
    let rise = (shore / 10).max(1);
    for x in start..a.w {
        let col = (x - start) % span;
        let t = 2. * col as f32 / span as f32 - 1.;
        let arch = (1. - t * t) * rise as f32;
        let bottom = deck + rise + 1 - arch.round() as i32;
        a.ink(x, deck, '=', green, stone);
        for y in deck + 1..bottom {
            a.ink(x, y, if y == bottom - 1 { '_' } else { ':' }, green, stone);
        }
        if col == 0 {
            for y in bottom..=(shore + 1).min(a.h - 1) {
                a.ink(x, y, '|', green, stone);
            }
            if shore >= 12 {
                a.put(x, deck - 2, '*', YELLOW);
                a.put(x, deck - 1, '|', green);
            }
        }
    }
}

fn boat(a: &mut Art, shore: i32) {
    let x = ((a.tick / 6 + a.w as u64 / 3) % (a.w as u64 + 18)) as i32 - 12;
    let y = shore + (a.h - shore) * 2 / 3;
    let cabin = if a.h >= 18 { "[:::::]" } else { "[:]" };
    let hull = if a.h >= 18 {
        r"\_________/"
    } else {
        r"\_____/"
    };
    a.text(x - 5, y + 1, "~--", rgb(0x9bbec4));
    a.text(x + 2, y - 1, cabin, YELLOW);
    for (dx, ch) in hull.chars().enumerate() {
        a.ink(x + dx as i32, y, ch, CREAM, rgb(0x3d4853));
    }
}
