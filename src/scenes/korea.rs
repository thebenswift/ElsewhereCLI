use super::{
    Country, Metadata, Scene,
    art::{Art, mix, noise, rgb},
};
use crate::theme::*;

pub const KOREA: Country = Country {
    name: "South Korea",
    greetings: [
        ("좋은 아침이에요", "Good morning"),
        ("안녕하세요", "Hello"),
        ("좋은 저녁 보내세요", "Have a nice evening"),
        ("좋은 꿈 꾸세요", "Sweet dreams"),
    ],
    utc_hours: 9,
    flag: "🇰🇷",
    scenes: &[
        Scene {
            info: Metadata {
                id: "seoul",
                discoveries: &[
                    "사랑 · Sarang means love.",
                    "Watch for a red blink above Seoul.",
                    "산 · San means mountain.",
                    "Couples leave padlocks on the railings.",
                    "서울 · Seoul is written in two blocks.",
                    "The tower stands on Namsan.",
                    "남 · Nam means south.",
                    "Look for a band of lights below the peak.",
                    "하늘 · Haneul means sky.",
                    "Each padlock can carry a tiny message.",
                    "밤 · Bam means night.",
                    "감사합니다 · Gamsahamnida means thank you.",
                ],
                title: "N Seoul Tower",
                city: "Seoul",
                local: "남산서울타워",
                viewpoint: "Namsan",
                story: "On Namsan, couples fasten padlocks to the railings around the tower. From a few steps back, the hundreds of tiny messages merge into a band of bright color.",
                caption: "A red beacon blinks above the lights of Seoul.",
            },
            paint: seoul,
        },
        Scene {
            info: Metadata {
                id: "busan",
                discoveries: &[
                    "바다 · Bada means sea.",
                    "Look for ribbons of gold on the bay.",
                    "다리 · Dari means bridge.",
                    "Gwangan Bridge has two decks.",
                    "파도 · Pado means wave.",
                    "This view looks out from Gwangalli.",
                    "빛 · Bit means light.",
                    "Follow a car across the water.",
                    "해변 · Haebyeon means beach.",
                    "Look for the dip between the towers.",
                    "부산 · Busan is written in two blocks.",
                    "대교 · Daegyo means large bridge.",
                ],
                title: "Gwangan Bridge",
                city: "Busan",
                local: "광안대교",
                viewpoint: "Gwangalli Beach",
                story: "From the sand at Gwangalli, the two decks of Gwangan Bridge appear to float just above the sea. A passing car becomes a single point of light.",
                caption: "The bridge casts long ribbons of blue and gold across the bay.",
            },
            paint: busan,
        },
    ],
};

fn seoul(a: &mut Art) {
    let (x, h) = (a.w * 3 / 5, a.h);
    a.sky(h, rgb(0x10183f), rgb(0xe58f99));
    a.orb(a.w / 5, h / 4, CREAM);
    a.hills(h, h / 2, rgb(0x393659), 6);
    a.city(h, h / 3, 27);
    let base = h * 2 / 3;
    for i in 0..a.w {
        let slope = ((i - x).abs() as f32 / a.w as f32).powf(1.5);
        let top = (base + (slope * h as f32 * 0.85) as i32 + noise(i / 3, 14) % 2).min(h);
        for j in top..h {
            let n = noise(i, j);
            let shade = mix(
                rgb(0x101e32),
                a.air.foliage(),
                0.04 + (n % 7) as f32 * 0.016,
            );
            let leaf = if j == top {
                '^'
            } else if n % 9 == 0 {
                '.'
            } else {
                ' '
            };
            a.ink(i, j, leaf, mix(shade, a.air.foliage(), 0.45), shade);
        }
    }
    // Stairs and pools of warm light wind down Namsan.
    if h >= 14 {
        for j in base..h {
            let d = (j - base) as f32;
            let t = d / (h - base) as f32;
            let path = x + (t * t * (0.10 * (t * 6.).sin() - 0.10) * a.w as f32) as i32;
            let half = 1 + (t * 3.) as i32;
            for dx in -half..=half {
                a.ink(path + dx, j, '_', rgb(0x717986), rgb(0x333948));
            }
            if j % 3 == 0 {
                a.glow(path + 2, j, (6, 3), YELLOW, 0.32);
                a.put(path + 2, j, 'o', YELLOW);
            }
        }
    }
    let deck = h / 3;
    for y in h / 10..=base {
        a.put(x, y, '|', if y < deck { PINK } else { CREAM });
        if y > deck && h >= 18 {
            a.text(x - 1, y, "|:|", CYAN);
        }
    }
    let r = (h / 6).clamp(2, 8);
    for i in -r..=r {
        a.ink(x + i, deck, '=', YELLOW, rgb(0x944253));
        a.put(x + i, deck - 1, '_', CREAM);
        if h >= 14 && i.abs() < r {
            a.ink(x + i, deck + 1, '|', CYAN, BG);
        }
    }
    let pulse = (a.tick as f32 / 7.).cos() * 0.5 + 0.5;
    a.glow(x, h / 10, (6, 3), PINK, pulse);
    a.put(x, h / 10, '*', mix(PURPLE, CREAM, pulse));
}

fn busan(a: &mut Art) {
    let shore = a.h * 7 / 10;
    let deck = shore - (shore / 6).max(1);
    let tower_top = deck / 5;
    let cable_top = tower_top + 1;
    let span = (a.w / 2).max(1);
    a.sky(shore, rgb(0x0c1233), rgb(0x55528b));
    a.city(shore, shore / 3, 15);
    for x in 0..a.w {
        let d = (x - a.w / 2) as f32 * 2. / span as f32;
        let t = if d.abs() > 1. { 2. - d.abs() } else { d.abs() };
        let cable_rise = (deck - 1 - cable_top).max(0);
        let y = deck - 1 - (t.powi(2) * cable_rise as f32).round() as i32;
        if x % 3 == 0 {
            for j in y..deck {
                a.put(x, j, '|', rgb(0x8596d8));
            }
        }
        a.put(x, y, '.', CYAN);
        let car = (x as u64 + a.tick / 2).is_multiple_of(17);
        a.ink(
            x,
            deck,
            if car { 'o' } else { '=' },
            if car { YELLOW } else { LAVENDER },
            BG,
        );
    }
    if shore - deck >= 2 {
        for x in 0..a.w {
            a.ink(
                x,
                deck + 1,
                if x % 4 == 0 { '+' } else { '-' },
                LAVENDER,
                BG,
            );
        }
    }
    for x in [a.w / 2 - span / 2, a.w / 2 + span / 2] {
        for y in tower_top..shore {
            a.text(x - 1, y, "| |", CYAN);
        }
        a.text(x - 1, tower_top, "+-+", CREAM);
        a.text(x - 1, deck / 2, "|-|", CYAN);
    }
    a.water(shore, rgb(0x193468));
    if a.h >= 16 {
        let ferry = ((a.tick / 6 + a.w as u64 / 4) % (a.w as u64 + 16)) as i32 - 8;
        let y = (shore + a.h) / 2;
        a.text(ferry - 2, y - 1, ".o.o.", YELLOW);
        a.text(ferry - 4, y, r"\=======/", CREAM);
        a.glow(ferry, y, (9, 3), YELLOW, 0.2);
        a.text(
            ferry - 9,
            y + 1,
            if a.tick % 24 < 12 { "~~ --" } else { "- ~~ " },
            CYAN,
        );
    }
}
