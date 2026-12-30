use crate::{
    scenes::{
        Metadata, Scene,
        art::{Art, mix, noise, rgb},
    },
    theme::{BG, CREAM, CYAN},
};

pub const PHUKET: Scene = Scene {
    info: Metadata {
        id: "phuket",
        title: "Phuket",
        viewpoint: "Andaman Shore",
        city: "Phuket",
        local: "ภูเก็ต",
        story: "Viewed from the rocks, the shallows are clear enough to see the sand beneath the boats. The long wooden hulls rise and fall while ribbons flutter from their upturned bows.",
        caption: "Two long-tail boats bob in turquoise shallows below the limestone cliffs.",
        discoveries: &[
            "เรือหางยาว · Ruea hang yao means long-tail boat.",
            "Look for the bright ribbons on the bows.",
            "ทะเล · Thale means sea.",
            "Phuket lies off Thailand's Andaman coast.",
            "หิน · Hin means rock.",
            "Look for pale streaks on the limestone faces.",
            "เกาะ · Ko means island.",
            "The boat's long propeller shaft gives it its name.",
            "น้ำใส · Nam sai means clear water.",
            "Look for the pale sand tones beneath the shallows.",
            "คลื่น · Khluean means wave.",
            "หัวเรือ · Hua ruea means the bow of a boat.",
        ],
    },
    paint,
};

fn paint(a: &mut Art) {
    let horizon = a.h / 2;
    let day = a.air.daylight();
    a.sky(horizon, rgb(0x278ee2), rgb(0x98e1ff));
    a.clouds(horizon, rgb(0xc4e4f3));
    cliffs(a, horizon);
    a.water(horizon, rgb(0x007b96));

    for y in horizon..a.h {
        let depth = (y - horizon) as f32 / (a.h - horizon) as f32;
        for x in 0..a.w {
            let (fg, bg) = a.colors(x, y);
            let shallows = mix(rgb(0x0289a7), rgb(0x91d6b5), depth.powf(1.2));
            let shade = mix(bg, shallows, day * 0.76);
            let ripple = a.glyph(x, y);
            a.ink(
                x,
                y,
                ripple,
                mix(fg, rgb(0xb7ebdf), day * (0.3 + depth * 0.2)),
                shade,
            );
        }
    }

    let phase = a.tick as f32 * 0.14;
    let bob = |offset: f32| ((phase + offset).sin() * 1.1).round() as i32;
    let far = (a.h * 67 / 100 + bob(2.)).clamp(horizon, a.h - 1);
    let near = (a.h * 79 / 100 + bob(0.)).clamp(horizon, a.h - 1);
    if a.w >= 30 && near >= far + 2 {
        draw_long_tail(a, a.w * 64 / 100, far, false);
    }
    long_tail(a, a.w / 4, near);

    // Sunlit boulders enter from the lower right, with foam at the waterline.
    for x in a.w * 43 / 100..a.w {
        let slope = (x - a.w * 43 / 100) * a.h * 27 / (a.w * 57);
        let edge = a.h - slope + noise(x / 4, 77) % 3;
        if edge >= a.h {
            continue;
        }
        a.put(
            x,
            edge - 1,
            if noise(x, a.tick as i32 / 4) % 3 == 0 {
                '~'
            } else {
                '.'
            },
            CREAM,
        );
        for y in edge..a.h {
            let fleck = noise(x / 4 + y / 2, y / 2);
            let stone = mix(
                rgb(0x4d4c47),
                rgb(0xc8baa0),
                (fleck % 10) as f32 * (0.04 + day * 0.065),
            );
            a.ink(
                x,
                y,
                ['_', '/', '.', '\\'][fleck as usize % 4],
                mix(stone, CREAM, 0.32),
                stone,
            );
        }
    }

    if a.h >= 10 {
        bough(a, a.w - 1, a.w * 2 / 5, 0, a.h / 7);
        bough(a, a.w - 1, a.w / 5, a.h / 7, a.h / 8);
    }
}

fn cliffs(a: &mut Art, horizon: i32) {
    // Each overlapping peak has a steep, exposed face and a forested shoulder.
    for (position, width, height) in [(23, 13, 29), (42, 20, 47), (72, 30, 83), (92, 19, 65)] {
        let center = a.w * position / 100;
        let radius = (a.w * width / 100).max(1);
        for x in (center - radius).max(0)..(center + radius).min(a.w) {
            let distance = (x - center).abs() as f32 / radius as f32;
            let face = (1. - distance.powf(1.7)) * height as f32 / 100.;
            let top =
                horizon - (face * horizon as f32 + (noise(x / 2, center) % 3) as f32 * 0.45) as i32;
            for y in top..horizon {
                let n = noise(x * 2 + y / 3, y / 3);
                let lit = 0.3 + a.air.daylight() * 0.55;
                let exposed = distance < 0.6 && y > top + (horizon - top) / 4 && n % 13 < 7;
                let base = if exposed {
                    rgb(0x87a4ae)
                } else {
                    rgb(0x3c7552)
                };
                let rock = mix(rgb(0x102c3e), base, lit * (0.4 + (n % 9) as f32 * 0.07));
                let ch = if exposed {
                    ['|', ':', '/'][(n % 3) as usize]
                } else {
                    ['^', '.', '*'][(n % 3) as usize]
                };
                a.ink(x, y, ch, mix(rock, base, 0.38), rock);
            }
        }
    }
}

pub(super) fn long_tail(a: &mut Art, center: i32, y: i32) {
    draw_long_tail(a, center, y, a.w >= 82 && a.h >= 18);
}

fn draw_long_tail(a: &mut Art, center: i32, y: i32, large: bool) {
    let wood = rgb(0x664a30);
    let rail = rgb(0xf2bc73);
    let rows: &[&str] = if large {
        &[
            "      .------.      /",
            "  _  /_______/     /",
            "_//__|______|_____/!",
            "   \\_______________/!",
        ]
    } else {
        &["   __    /", "__|__|__/!", "  \\_____/!"]
    };
    let left = center - rows[rows.len() - 2].len() as i32 / 2;
    for (row, line) in rows.iter().enumerate() {
        for (dx, ch) in line.chars().enumerate().filter(|&(_, ch)| ch != ' ') {
            let color = match ch {
                '!' => rgb(0xef6554),
                _ if row < rows.len() - 2 && dx < line.len() - 2 => CREAM,
                _ => rail,
            };
            a.ink(
                left + dx as i32,
                y + row as i32 + 1 - rows.len() as i32,
                ch,
                color,
                wood,
            );
        }
    }
    a.text(left + 2, y + 1, "~  --  ~", CYAN);
}

fn bough(a: &mut Art, start: i32, reach: i32, top: i32, drop: i32) {
    let sway = (a.tick as f32 / 21.).sin();
    let leaf = mix(rgb(0x254c3d), rgb(0xb2ca51), a.air.daylight() * 0.75);
    for i in 0..reach {
        let fraction = i as f32 / reach as f32;
        let x = start - i;
        let y = top + (fraction * (drop as f32 + sway * 1.3)) as i32;
        if i % 3 == 0 {
            a.put(x, y, '=', rgb(0x4c5136));
        }
        if noise(i / 3, start) % 5 < 3 {
            for dy in -1..=1 {
                let n = noise(i, y + dy);
                if n % 4 != 0 {
                    a.ink(
                        x,
                        y + dy,
                        ['o', '@', '*'][(n % 3) as usize],
                        mix(BG, leaf, 0.5 + (n % 5) as f32 * 0.12),
                        rgb(0x173f36),
                    );
                }
            }
        }
    }
}
