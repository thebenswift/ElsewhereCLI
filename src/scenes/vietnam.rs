use super::{
    Country, Metadata, Scene,
    art::{Art, mix, noise, rgb},
};
use crate::theme::*;

pub const VIETNAM: Country = Country {
    name: "Vietnam",
    greetings: [
        ("Chào buổi sáng", "Good morning"),
        ("Xin chào", "Hello"),
        ("Chào buổi tối", "Good evening"),
        ("Chúc ngủ ngon", "Good night"),
    ],
    utc_hours: 7,
    flag: "🇻🇳",
    scenes: &[
        Scene {
            info: Metadata {
                id: "halong",
                discoveries: &[
                    "Đảo means island in Vietnamese.",
                    "Water slowly dissolves the limestone here.",
                    "Cánh buồm means sail.",
                    "A turn can reveal a hidden passage.",
                    "Vịnh means bay in Vietnamese.",
                    "Watch the sail cross the dark peaks.",
                    "Nước means water in Vietnamese.",
                    "The islands overlap like folded paper.",
                    "Thuyền means boat.",
                    "Hạ Long means descending dragon.",
                    "Núi means mountain.",
                    "Đá vôi means limestone.",
                ],
                title: "Ha Long Bay",
                city: "Ha Long",
                local: "Vịnh Hạ Long",
                viewpoint: "Ha Long Bay",
                story: "From the deck of a boat, the limestone islands seem to form a solid wall. Then the boat turns and a narrow passage opens between two peaks.",
                caption: "A rust-red sail slips across the jade water.",
            },
            paint: bay,
        },
        Scene {
            info: Metadata {
                id: "hoian",
                discoveries: &[
                    "Đèn lồng means lantern.",
                    "Silk stretched over bamboo catches the light.",
                    "Cảm ơn means thank you.",
                    "Lantern makers bend bamboo into ribs.",
                    "Tre means bamboo.",
                    "Look for the ribs inside each lantern.",
                    "Lụa means silk.",
                    "Follow the lanterns above the tiled roofs.",
                    "Phố cổ means old town.",
                    "A lantern’s frame casts shadows on the silk.",
                    "Ánh sáng means light.",
                    "Mái nhà means roof.",
                ],
                title: "Hoi An Lanterns",
                city: "Hoi An",
                local: "Hội An",
                viewpoint: "Ancient Town",
                story: "In the old town, lantern makers bend slender strips of bamboo into frames and stretch silk over the ribs. Once lit, each lantern shows the shape of its frame.",
                caption: "Strings of lanterns sway above the tiled roofs.",
            },
            paint: lanterns,
        },
    ],
};

fn bay(a: &mut Art) {
    let shore = a.h * 2 / 3;
    a.sky(shore, rgb(0x638196), rgb(0xf9dfba));
    a.clouds(shore, CREAM);
    a.hills(shore, shore * 2 / 3, rgb(0x5d8485), 4);
    for (center, height, width) in [(12, 8, 11), (29, 5, 7), (65, 4, 8), (81, 9, 9), (96, 6, 6)] {
        let r = (width * a.w / 100).max(1);
        for dx in -r..=r {
            let curve = (1. - (dx as f32 / r as f32).powi(4)).sqrt();
            let top = shore - (curve * (shore * height) as f32 / 10.) as i32;
            let x = center * a.w / 100 + dx;
            for y in top..shore {
                let c = mix(
                    rgb(0x193c43),
                    rgb(0x51847a),
                    (dx + r) as f32 / (2 * r) as f32,
                );
                a.ink(
                    x,
                    y,
                    if noise(x, y) % 5 == 0 { '|' } else { '.' },
                    mix(c, CREAM, 0.24),
                    c,
                );
            }
        }
    }
    a.water(shore, rgb(0x237778));
    let x = ((a.tick / 7 + a.w as u64 / 2) % (a.w as u64 + 14)) as i32 - 7;
    let depth = a.h - shore;
    let y = shore + depth * 2 / 3;
    let size = (a.h / 5).clamp(1, 8).min((y - shore).max(1));
    for j in 0..size {
        let width = (j * 3 / 2).min(size);
        for k in 0..=width {
            a.ink(
                x + k - size / 2,
                y - size + j,
                if k == 0 {
                    '|'
                } else if k == width {
                    '/'
                } else {
                    '-'
                },
                YELLOW,
                rgb(0xb55836),
            );
        }
    }
    a.text(
        x - size / 2 - 2,
        y,
        &format!("\\{}/", "_".repeat((size + 3) as usize)),
        CREAM,
    );
}

fn lanterns(a: &mut Art) {
    a.sky(a.h, rgb(0x17142c), rgb(0xb54a48));
    let roof = a.h * 3 / 4;
    let street = a.h - (a.h / 8).max(1);
    for x in 0..a.w {
        let col = x % 17;
        let distance = (x - a.w / 2).abs() as f32 / a.w as f32;
        let ridge = roof + a.h / 12 - (distance * a.h as f32 * 0.55) as i32;
        let top = ridge + (col - 8).abs() * a.h / 64;
        let eave = ridge + (a.h / 9).max(1);
        let wall = mix(
            rgb(0x633126),
            rgb(0xb66a36),
            (noise(x / 17, 2) % 6) as f32 / 6.,
        );
        for y in top..street {
            let (ch, fg, bg) = if y == top {
                (if col < 8 { '/' } else { '\\' }, PINK, rgb(0x422738))
            } else if y <= eave {
                ('=', rgb(0xb47860), rgb(0x422738))
            } else if col % 4 == 0 {
                ('|', rgb(0x3c2531), wall)
            } else if (5..12).contains(&col) {
                let shutter = noise(x / 17, 7) % 3 == 0;
                (
                    if shutter { '=' } else { ':' },
                    if shutter { wall } else { YELLOW },
                    rgb(0x462435),
                )
            } else {
                (' ', CREAM, wall)
            };
            a.ink(x, y, ch, fg, bg);
        }
        for y in street..a.h {
            let paving = mix(rgb(0x45353d), rgb(0xab8971), a.air.daylight() * 0.7);
            let lit = if (5..12).contains(&col) { 0.2 } else { 0. };
            let bg = mix(paving, rgb(0xd99961), lit);
            a.ink(
                x,
                y,
                if noise(x, y) % 7 == 0 { '.' } else { ' ' },
                paving,
                bg,
            );
        }
    }
    let (w, h) = (a.w, a.h);
    let large = h >= 16;
    for row in 0..if a.h >= 9 { 2 } else { 1 } {
        let step = if large && row == 0 {
            13
        } else if large {
            9
        } else {
            6
        };
        let cable = |x: i32| {
            let d = x as f32 / w as f32 - 0.5;
            ((0.19 - d * d * 0.52) * h as f32) as i32 + row * h / 3
        };
        for x in 0..a.w {
            let y = cable(x);
            let wire = match cable(x + 1) - cable(x - 1) {
                1.. => '\\',
                0 => '_',
                _ => '/',
            };
            a.put(x, y, wire, rgb(0x956672));
        }
        for x in (step / 2..a.w - 1).step_by(step as usize) {
            let y = cable(x);
            let phase = a.tick as f32 / 14. + x as f32;
            let c = [YELLOW, PINK, rgb(0xff7959), CYAN][((x / step + row) % 4) as usize];
            let cx = x + phase.sin().round() as i32;
            let cy = y + if large && row == 0 { 3 } else { 1 };
            a.glow(cx, cy, (step, step / 2), c, 0.6 + 0.15 * phase.cos());
            if large && row == 0 {
                a.put(x, y + 1, '|', YELLOW);
                a.text(cx - 1, cy - 1, ".-.", c);
                a.text(cx - 2, cy, "(|||)", c);
                a.text(cx - 1, cy + 1, "'-'", c);
                a.put(cx, cy + 2, ':', YELLOW);
            } else {
                a.text(cx - 1, cy, "(o)", c);
            }
        }
    }
}
