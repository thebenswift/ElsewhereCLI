use crate::{
    scenes::{
        Metadata, Scene,
        art::{Art, mix, noise, rgb},
    },
    theme::*,
};

pub const TAIPEI: Scene = Scene {
    info: Metadata {
        id: "taipei",
        discoveries: &[
            "河 · Hé means river in Mandarin.",
            "Look for the gold arch in the water.",
            "謝謝 · Xièxie means thank you.",
            "A swinging steel ball steadies Taipei 101.",
            "橋 · Qiáo means bridge.",
            "The river below is the Keelung.",
            "Count the tiers above the rooftops.",
            "光 · Guāng means light.",
            "Visitors can see the damper inside Taipei 101.",
            "台北 · Táiběi is the city’s name.",
            "Look for the tower’s narrow spire.",
            "北 · Běi means north.",
        ],
        title: "Taipei 101",
        viewpoint: "Keelung River",
        city: "Taipei",
        local: "台北一〇一",
        story: "A 660-tonne steel ball hangs near the top of Taipei 101. When the wind picks up, the ball swings to steady the tower. Visitors can watch it move.",
        caption: "The gold arch of the MacArthur Bridge ripples in the Keelung River beneath Taipei 101.",
    },
    paint,
};

fn paint(a: &mut Art) {
    let shore = a.h - ((a.h + 2) / 4).max(1);
    let x = a.w * 63 / 100;
    a.sky(shore, rgb(0x0c1033), rgb(0x675b86));
    a.glow(x, shore * 3 / 4, (a.w / 2, shore / 2), rgb(0xad86a5), 0.35);
    a.clouds(shore * 2 / 3, rgb(0x7774a3));
    let moon = a.w / 5;
    let y = shore / 4;
    if !a.air.night() {
        a.orb(moon, y, YELLOW);
    } else if a.air.clear() {
        a.glow(moon, y, (18, 9), rgb(0xffeac5), 0.23);
        if shore >= 18 {
            a.text(moon - 2, y - 2, "_.-'", YELLOW);
            a.text(moon - 3, y - 1, "/ :'", YELLOW);
            a.text(moon - 3, y, "| |", YELLOW);
            a.text(moon - 3, y + 1, "\\ `.  .", YELLOW);
            a.text(moon - 2, y + 2, "`-..-'", YELLOW);
        } else if shore >= 10 {
            a.text(moon - 1, y - 1, ".-'", YELLOW);
            a.text(moon - 1, y, "( (", YELLOW);
            a.text(moon - 1, y + 1, "`-.)", YELLOW);
        } else {
            a.put(moon, y, '(', YELLOW);
        }
    }
    a.hills(shore, shore * 2 / 5, rgb(0x534478), 7);
    a.hills(shore, shore * 3 / 10, rgb(0x302a54), 2);
    a.city(shore, (shore + 2) / 3, 42);
    let bank = if shore >= 7 { 1 + shore / 20 } else { 0 };
    let street = shore - bank;
    // The tower and the surrounding blocks share a street level behind the levee.
    a.city(street, (street / 7).max(1), 78);
    tower(a, x, street);
    for y in street..shore {
        let concrete = mix(rgb(0x39384d), rgb(0x807a75), a.air.daylight());
        let coping = mix(concrete, LAVENDER, 0.35);
        for col in 0..a.w {
            let joint = (col + (y - street) * 3) % 9 == 0;
            let ch = if joint {
                '+'
            } else if y == street {
                '_'
            } else {
                '-'
            };
            a.ink(col, y, ch, coping, concrete);
        }
    }
    if shore >= 6 && a.w >= 30 {
        bridge(a, shore);
    }
    a.water(shore, rgb(0x141f48));
    river(a, shore, x);
}

// The long steel arch and vertical hangers of MacArthur Bridge No. 1.
fn bridge(a: &mut Art, base: i32) {
    let deck = base - if base >= 13 { 3 } else { 1 };
    let span = a.w * 45 / 100;
    let rise = (span / 6).min(base / 4).max(1);
    let gold = rgb(0xffc071);
    let arch = |x: i32| {
        let u = 2. * x as f32 / span as f32 - 1.;
        deck - (rise as f32 * (1. - u * u)).round() as i32
    };
    for x in 0..=span + 3 {
        if x <= span {
            let y = arch(x);
            let ch = match arch(x + 1) - arch(x - 1) {
                0 => '-',
                1.. => '\\',
                _ => '/',
            };
            a.put(x, y, ch, YELLOW);
            if rise > 3 {
                a.put(x, y - 1, if ch == '-' { '_' } else { ch }, gold);
            }
            if x % 3 == 0 {
                for j in y + 1..deck {
                    a.put(x, j, '|', mix(CYAN, LAVENDER, 0.5));
                }
            }
        }
        a.ink(x, deck, '=', gold, rgb(0x5a3937));
        if base >= 13 {
            a.ink(
                x,
                deck + 1,
                if x % 4 == 0 { 'X' } else { '-' },
                LAVENDER,
                BG,
            );
            a.ink(
                x,
                deck + 2,
                if x < 3 || (x - span).abs() < 2 {
                    '|'
                } else {
                    '_'
                },
                EDGE,
                BG,
            );
        }
    }
    a.glow(span / 2, deck - rise, (span / 2, rise + 3), gold, 0.14);
    let car = (a.tick / 3 % span as u64) as i32;
    a.text(car, deck - 1, "..", TEXT);
}

fn river(a: &mut Art, shore: i32, tower: i32) {
    let depth = a.h - shore;
    for x in (1..a.w).step_by(4) {
        let (lamp, _) = a.colors(x, (shore - 1).max(0));
        let tint = mix(lamp, CYAN, 0.16);
        a.put(x, shore, '.', tint);
        if depth >= 4 {
            a.glow(x, shore, (5, depth), tint, 0.13);
        }
    }
    // Amber reflections along the span break up in the current.
    let span = a.w * 45 / 100;
    if shore >= 6 && a.w >= 30 {
        for d in 0..depth {
            for x in 0..span {
                let p = x as f32 * 0.62 + d as f32 * 2.1 + a.tick as f32 * 0.07;
                let strength = (1. - d as f32 / depth as f32)
                    * (0.58 + 0.42 * p.sin())
                    * ((span - x) as f32 / 7.).min(1.);
                let (_, water) = a.colors(x, shore + d);
                let amber = rgb(0xffb367);
                let ch = if p.cos() > 0.4 {
                    '~'
                } else if strength > 0.45 {
                    '-'
                } else {
                    '.'
                };
                a.ink(
                    x,
                    shore + d,
                    ch,
                    mix(water, YELLOW, strength),
                    mix(water, amber, strength * 0.3),
                );
            }
        }
    }
    // The tower casts a wider, broken band of light than the streetlamps.
    for d in 1..depth {
        let t = d as f32 / depth as f32;
        let width = (shore / 5).max(2) + d / 3;
        for i in -width..=width {
            let wave = (d as f32 * 3.4 + i as f32 * 0.65 + a.tick as f32 * 0.09).sin();
            if wave > 0. || noise(i, d) % 5 == 0 {
                let shade = mix(
                    mix(CYAN, rgb(0x487481), a.air.daylight() * 0.78),
                    rgb(0x243968),
                    t * 0.75 + i.abs() as f32 / width as f32 * 0.25,
                );
                a.put(
                    tower + i,
                    shore + d,
                    if wave > 0.7 { '=' } else { '~' },
                    shade,
                );
            }
        }
    }
    if depth >= 5 && a.w >= 55 {
        let period = (a.w + 28) as u64;
        let x = ((a.tick / 8 + a.w as u64 * 4 / 5 + 14) % period) as i32 - 14;
        let y = shore + depth * 2 / 3;
        a.glow(x + 5, y, (8, 3), YELLOW, 0.22);
        a.text(x + 4, y - 2, "_|_", LAVENDER);
        a.text(x + 2, y - 1, "|[][]|", YELLOW);
        a.text(x, y, r"\________/", TEXT);
        a.text(
            x - 5,
            y + 1,
            if (a.tick / 6).is_multiple_of(2) {
                "~ --~~   ~-"
            } else {
                " -- ~-  ~--"
            },
            CYAN,
        );
    }
}

fn tower(a: &mut Art, x: i32, base: i32) {
    let top = base / 12;
    let spire = (base / 6).max(1);
    let width = (base / 7).clamp(1, (a.w / 10).max(1));
    let foot = (base / 6).max(1);
    let body = (base - top - spire - foot).max(1);

    a.glow(x, top + spire, (width * 4, spire * 3), CYAN, 0.17);
    for y in top..top + spire {
        a.put(
            x,
            y,
            if y == top { '*' } else { '|' },
            if y == top { PINK } else { CYAN },
        );
    }
    if spire >= 3 {
        a.text(x - 1, top + spire - 1, "[=]", YELLOW);
        a.put(x, top + spire - 2, '+', CYAN);
        let beacon = 0.5 + 0.5 * (a.tick as f32 * 0.15).cos();
        a.glow(x, top, (5, 3), PINK, 0.35 * beacon);
    }
    for y in top + spire..base {
        let floor = (y - top - spire) * 8;
        let rim = if body < 15 {
            floor % 16 == 0
        } else {
            floor == 0 || floor / body != (floor - 8) / body
        };
        let lower = y >= base - foot;
        let podium = lower && base >= 5 && y >= base - (foot / 2).max(1);
        let half = if podium {
            width + (width / 2).max(1)
        } else if lower {
            width
        } else if rim && body >= 5 {
            width + 1
        } else {
            width
        };
        for i in -half..=half {
            let (ch, color) = if podium && i.abs() < (width / 2).max(1) {
                (if i == 0 { '|' } else { ':' }, YELLOW)
            } else if lower && i.abs() == half {
                ('|', LAVENDER)
            } else if rim && !lower && body >= 5 {
                (
                    if i == -half {
                        '\\'
                    } else if i == half {
                        '/'
                    } else {
                        '='
                    },
                    CYAN,
                )
            } else if i.abs() == half {
                (if i < 0 { '\\' } else { '/' }, CYAN)
            } else if i == 0 && y == base - foot {
                ('O', YELLOW)
            } else {
                (
                    if lower { '|' } else { ':' },
                    if i % 2 == 0 { CYAN } else { LAVENDER },
                )
            };
            let glass = if i < 0 { rgb(0x155461) } else { rgb(0x143340) };
            let shade = if podium {
                mix(glass, rgb(0x565969), 0.55)
            } else if rim && !lower {
                mix(glass, CYAN, 0.23)
            } else {
                glass
            };
            let highlight = if i == 0 && !rim && !lower {
                TEXT
            } else {
                color
            };
            a.ink(x + i, y, ch, highlight, shade);
        }
    }
}
