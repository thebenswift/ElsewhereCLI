use crate::{
    scenes::{
        Metadata, Scene,
        art::{Art, mix, rgb},
    },
    theme::*,
};

pub const TOKYO: Scene = Scene {
    info: Metadata {
        id: "tokyo",
        discoveries: &[
            "電車 · Densha means train.",
            "Look for the train below the tower.",
            "お寺 · Otera means temple.",
            "Hiroshige drew Zōjō-ji before the tower existed.",
            "東京 · Tōkyō means eastern capital.",
            "Six shoguns are buried at Zōjō-ji.",
            "塔 · Tō means tower.",
            "Trace the temple roof below the tower.",
            "空 · Sora means sky.",
            "Spring brings blossoms to this postcard.",
            "駅 · Eki means station.",
            "ありがとう · Arigatō means thank you.",
        ],
        title: "Tokyo Tower",
        viewpoint: "Shiba Park",
        city: "Tokyo",
        local: "東京タワー",
        story: "Six Tokugawa shoguns are buried at Zōjō-ji. The artist Hiroshige drew this temple long before Tokyo Tower rose behind its roof.",
        caption: "Tokyo Tower glows above the tiled roof of Zōjō-ji as the evening train slips past.",
    },
    paint,
};

fn paint(a: &mut Art) {
    let track = a.h - (a.h / 8).max(1);
    a.sky(track, rgb(0x0b1832), rgb(0x536a83));
    a.glow(
        a.w * 2 / 3,
        track * 3 / 4,
        (a.w * 2 / 3, track * 2 / 3),
        rgb(0xf79167),
        0.36,
    );
    if a.h >= 18 && a.w >= 56 {
        // A distant aircraft trails two navigation lights.
        let x = ((a.tick / 12 + a.w as u64 * 4 / 5) % (a.w as u64 + 12)) as i32 - 6;
        a.text(x, track / 5, "-.-", LAVENDER);
        if a.tick % 30 < 6 {
            a.put(x + 2, track / 5, '*', PINK);
        }
    }
    a.city(track, track * 2 / 5, 109);
    let tower_base = track - (track / 10).max(1);
    tower(a, a.w * 68 / 100, tower_base);
    if track >= 8 {
        a.city(track, (track - tower_base).max(1), 92);
    }
    if a.w >= 32 && track >= 6 {
        temple(a, track);
    }
    railway(a, track);
    super::blossoms(a, false, a.h / 3, (a.w / 4).min(a.h));
    super::blossoms(a, true, a.h - 1, (a.w / 6).min(a.h));
    super::petals(a);
    a.fireflies();
}

// The broad, upswept roof of Zojo-ji sits in front of the modern skyline.
fn temple(a: &mut Art, track: i32) {
    let mid = a.w * 34 / 100;
    let span = (a.w * 24 / 100).min(track * 2);
    let eave = track - (track * 31 / 100).max(if track >= 12 { 6 } else { 3 });
    let rise = (track / 5).max(1);
    let top = eave - rise;
    let tile = rgb(0x171a2c);
    let slate = rgb(0x6b6f83);
    let vermilion = rgb(0xcb603e);
    for y in top..=eave {
        let t = (y - top) as f32 / rise as f32;
        let half = (span as f32 * (0.32 + 0.27 * t + 0.41 * t * t)).round() as i32;
        for dx in -half..=half {
            let side = dx.abs();
            let ch = if y == top {
                '='
            } else if y == eave {
                '_'
            } else if side == half || (side * 22 / half) % 3 == 0 {
                if dx < 0 { '/' } else { '\\' }
            } else {
                '.'
            };
            let fg = if y == top || y == eave {
                if a.air.snowy_roofs() {
                    rgb(0xddecff)
                } else {
                    rgb(0xac9885)
                }
            } else if ch == '.' {
                rgb(0x34384c)
            } else {
                slate
            };
            a.ink(mid + dx, y, ch, fg, tile);
        }
    }
    for side in [-1, 1] {
        let x = mid + side * span;
        a.put(x, eave - 1, if side < 0 { '\\' } else { '/' }, YELLOW);
        a.put(mid + side * (span / 3), top - 1, '*', YELLOW);
    }
    let hall = span * 3 / 4;
    let pitch = (hall / 4).max(2);
    for dx in -hall..=hall {
        let col = dx.rem_euclid(pitch);
        for y in eave + 1..track {
            let (ch, fg, bg) = if y == eave + 1 {
                (
                    if dx % 2 == 0 { '=' } else { 'v' },
                    vermilion,
                    rgb(0x49222b),
                )
            } else if y >= track - 2 && track >= 18 {
                ('=', slate, tile)
            } else if col == 0 {
                ('|', vermilion, rgb(0x642a23))
            } else if dx.abs() < pitch {
                (':', rgb(0x925443), tile)
            } else {
                (
                    if (y - eave) % 3 == 0 { '+' } else { '|' },
                    rgb(0xf1b76e),
                    rgb(0x673726),
                )
            };
            a.ink(mid + dx, y, ch, fg, bg);
        }
    }
    if rise >= 3 {
        a.text(mid - 3, eave - 1, r"_.-^-._", YELLOW);
        a.text(mid - 4, eave, r"/=======\", vermilion);
        a.glow(mid, eave + 2, (hall, 6), rgb(0xff963e), 0.18);
    }
}

fn tower(a: &mut Art, x: i32, base: i32) {
    let orange = rgb(0xff9a43);
    let red = rgb(0xe34e21);
    let start = base / 12;
    let height = (base - start).max(1);
    a.glow(x, base * 2 / 3, (height, height * 2 / 3), red, 0.32);
    a.glow(x, start + 1, (9, 6), orange, 0.28);
    for y in start..base {
        let t = (y - start) as f32 / height as f32;
        if t < 0.246 {
            a.put(
                x,
                y,
                if y == start { '*' } else { '|' },
                if y % 2 == 0 { TEXT } else { orange },
            );
            continue;
        }
        let width = ((height as f32 * 0.40 * t.powi(3)) as i32 + 1).min((a.w / 5).max(1));
        let deck =
            y - start == height * 55 / 100 || (height >= 10 && y - start == (height + 3) / 4);
        let edge = width
            + if deck && height >= 17 {
                2
            } else {
                i32::from(deck)
            };
        for i in -edge..=edge {
            if deck {
                let ch = if i.abs() == edge {
                    '+'
                } else if i % 2 == 0 {
                    '='
                } else {
                    ':'
                };
                a.ink(x + i, y, ch, YELLOW, rgb(0xbc402f));
            } else if t > 0.83 && i.abs() < width - 1 {
                if i.abs() == width - 2 {
                    a.put(x + i, y, if i < 0 { '/' } else { '\\' }, orange);
                }
            } else if i.abs() == width {
                a.put(x + i, y, if i < 0 { '/' } else { '\\' }, YELLOW);
            } else {
                let ch = if (i + y) % 2 == 0 { 'X' } else { '+' };
                a.ink(
                    x + i,
                    y,
                    ch,
                    if ch == 'X' { orange } else { YELLOW },
                    mix(red, BG, 0.6),
                );
            }
        }
    }
}

fn railway(a: &mut Art, track: i32) {
    let steel = rgb(0x4a4878);
    for x in 0..a.w {
        a.ink(x, track, '=', LAVENDER, BG);
        for y in track + 1..a.h {
            let beam = match x % 18 {
                0 | 1 => '|',
                2 | 17 if y == track + 1 => 'X',
                _ if y == track + 1 => {
                    if x % 2 == 0 {
                        '/'
                    } else {
                        '\\'
                    }
                }
                _ => ' ',
            };
            a.ink(x, y, beam, steel, rgb(0x10132c));
        }
    }
    if a.h >= 23 {
        for x in [a.w / 15, a.w * 9 / 10] {
            let y = track - 6;
            a.text(x - 2, y, "--+--", LAVENDER);
            for j in y + 1..track {
                a.put(x, j, '|', LAVENDER);
            }
            a.put(x, y - 1, '*', YELLOW);
            a.glow(x, y - 1, (6, 4), rgb(0xffbc66), 0.33);
        }
    }

    // Each carriage is 18 columns long. The headlight leads the cab.
    let (front, length) = crate::scenes::train(a.w, a.tick);
    let windows = b"|[] [] | | [] []| ";
    let wheels = b"'-oo----------oo'-";
    for i in 0..length {
        let x = front - i;
        let col = (17 - i % 18) as usize;
        if a.h >= 16 {
            let window = windows[col] as char;
            let lamp = matches!(window, '[' | ']');
            if a.h >= 22 {
                a.ink(
                    x,
                    track - 4,
                    if col == 17 { ' ' } else { '_' },
                    LAVENDER,
                    BG,
                );
                a.ink(
                    x,
                    track - 3,
                    if col == 17 { ' ' } else { '-' },
                    GREEN,
                    rgb(0x265350),
                );
            } else {
                a.ink(x, track - 3, '_', LAVENDER, BG);
            }
            a.ink(
                x,
                track - 2,
                window,
                if lamp { YELLOW } else { TEXT },
                if lamp { rgb(0x825145) } else { SURFACE },
            );
            a.ink(x, track - 1, wheels[col] as char, SUB, BG);
        } else {
            a.ink(
                x,
                track - 1,
                if i % 3 == 0 { '|' } else { 'o' },
                YELLOW,
                SURFACE,
            );
        }
    }
    if a.h >= 16 {
        a.put(front - 1, track - 2, '\\', TEXT);
    }
    a.glow(front, track - 1, (9, 4), rgb(0xffbc66), 0.44);
    a.put(front, track - 1, '>', YELLOW);
}
