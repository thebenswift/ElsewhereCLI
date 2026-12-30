mod phuket;

use super::{
    Country, Metadata, Scene,
    art::{Art, mix, noise, rgb},
};
use crate::theme::*;

pub const THAILAND: Country = Country {
    name: "Thailand",
    greetings: [
        ("สวัสดีตอนเช้า", "Good morning"),
        ("สวัสดีตอนบ่าย", "Good afternoon"),
        ("สวัสดีตอนเย็น", "Good evening"),
        ("ฝันดี", "Sweet dreams"),
    ],
    utc_hours: 7,
    flag: "🇹🇭",
    scenes: &[
        Scene {
            info: Metadata {
                id: "bangkok",
                discoveries: &[
                    "วัด · Wat means temple.",
                    "Wat Arun is the Temple of Dawn.",
                    "เรือ · Ruea means boat.",
                    "Porcelain flowers cover the towers.",
                    "อรุณ · Arun means dawn.",
                    "Look for a boat crossing the temple’s glow.",
                    "แม่น้ำ · Mae nam means river.",
                    "The river here is the Chao Phraya.",
                    "ดอกไม้ · Dok mai means flower.",
                    "The tallest spire stands in the middle.",
                    "เช้า · Chao means morning.",
                    "ขอบคุณ · Khop khun means thank you.",
                ],
                title: "Wat Arun",
                city: "Bangkok",
                local: "วัดอรุณ",
                viewpoint: "Chao Phraya River",
                story: "From across the river, Wat Arun looks like a single pale silhouette. Up close, its towers break into thousands of little flowers made from pieces of porcelain.",
                caption: "The first boats cross the reflection of the Temple of Dawn.",
            },
            paint: temple,
        },
        Scene {
            info: Metadata {
                id: "railay",
                discoveries: &[
                    "ทะเล · Thale means sea.",
                    "Long-tail boats land in the shallows.",
                    "หาด · Hat means beach.",
                    "Cliffs keep roads from reaching Railay.",
                    "เกาะ · Ko means island.",
                    "Railay sits on a peninsula.",
                    "น้ำ · Nam means water.",
                    "Look for the gap between the headlands.",
                    "ทราย · Sai means sand.",
                    "A long-tail boat has a long propeller shaft.",
                    "ฟ้า · Fa means sky.",
                    "คลื่น · Khluean means wave.",
                ],
                title: "Railay Beach",
                city: "Krabi",
                local: "ไร่เลย์",
                viewpoint: "Phra Nang Peninsula",
                story: "Cliffs cut the Railay peninsula off from the road. Long-tail boats pull up to the beach and passengers step straight into the shallows.",
                caption: "A lone boat drifts between the limestone headlands.",
            },
            paint: railay,
        },
        phuket::PHUKET,
    ],
};

fn temple(a: &mut Art) {
    let shore = a.h * 3 / 4;
    a.sky(shore, rgb(0x55446b), rgb(0xffac76));
    a.orb(a.w / 4, shore / 3, YELLOW);
    a.clouds(shore / 2, PINK);
    a.hills(shore, shore / 4, rgb(0x663f51), 4);
    let day = a.air.daylight();
    let stone = mix(rgb(0x743c42), rgb(0xbdad94), day * 0.86);
    let trim = mix(YELLOW, rgb(0xf3ddba), day);
    let plinth = shore - (shore / 11).max(1);
    for x in a.w / 6..a.w * 5 / 6 {
        for y in plinth..shore {
            a.ink(x, y, if y == plinth { '_' } else { ':' }, trim, stone);
        }
    }
    for i in [-2i32, 2, -1, 1, 0] {
        let x = a.w / 2 + i * a.w / 8;
        let height = (plinth * 9 / (10 + i.abs() * 7)).max(1);
        for j in 0..height {
            let r = ((j * j / height + j / 3) / 2).min(a.w / 9);
            for k in -r..=r {
                let (ch, fg) = if r == 0 {
                    ('|', trim)
                } else if j % 3 == 0 {
                    ('=', trim)
                } else if k.abs() == r {
                    ('^', CREAM)
                } else {
                    (':', PINK)
                };
                a.ink(x + k, plinth - height + j, ch, fg, stone);
            }
        }
    }
    a.water(shore, rgb(0x734660));
    boat(a, shore);
}

fn boat(a: &mut Art, shore: i32) {
    let x = ((a.tick / 4 + a.w as u64 / 3) % (a.w as u64 + 16)) as i32 - 8;
    let y = (shore + a.h) / 2;
    a.text(x, y - 1, "  .----.    /", YELLOW);
    a.text(x, y, "\\__________/", CREAM);
    a.text(x - 4, y + 1, "~ --  ---", CYAN);
}

fn railay(a: &mut Art) {
    let shore = a.h * 2 / 3;
    a.sky(shore, rgb(0x25628a), rgb(0xffdaaa));
    a.clouds(shore, CREAM);
    a.hills(shore, a.h / 4, rgb(0x407a82), 3);
    for x in 0..a.w {
        let d = x.min(a.w - 1 - x);
        let width = if x < a.w / 2 { a.w / 4 } else { a.w / 6 };
        if d > width {
            continue;
        }
        let top = shore / 6 + d * shore / a.w + (noise(x / 3, 5) % 3);
        for y in top..shore {
            let n = noise(x, y / 4);
            let (ch, c) = if y == top {
                ('*', GREEN)
            } else if n % 4 == 0 {
                ('|', rgb(0xc69c82))
            } else {
                (':', rgb(0x427366))
            };
            a.ink(x, y, ch, c, rgb(0x203e44));
        }
    }
    // Trailing vines hang down the face of each cliff.
    for side in [0, 1] {
        for i in 0..a.w / 8 {
            let x = if side == 0 { i } else { a.w - 1 - i };
            let n = noise(i, side);
            let start = shore / 6 + i * shore / a.w + noise(x / 3, 5) % 3;
            for j in 0..n % (shore / 3).max(1) {
                a.put(
                    x,
                    start + j,
                    if j % 2 == 0 { 'v' } else { ':' },
                    a.air.foliage(),
                );
            }
        }
    }
    a.water(shore, rgb(0x058e91));
    // A narrow strip of wet sand curves out from the nearest headland.
    let beach = a.w * 4 / 11;
    for x in 0..beach {
        let t = 1. - x as f32 / beach as f32;
        let edge = a.h - 1 - ((a.h - shore - 1) as f32 * t.powf(1.6)).round() as i32;
        let sand = mix(rgb(0x4f4d55), rgb(0xd9bea1), a.air.daylight());
        a.put(
            x,
            edge - 1,
            if noise(x, edge) % 3 == 0 { '~' } else { '.' },
            CREAM,
        );
        for y in edge..a.h {
            a.ink(
                x,
                y,
                if noise(x, y) % 5 == 0 { '.' } else { ' ' },
                CREAM,
                sand,
            );
        }
    }
    let y = shore + (a.h - shore) / 2;
    let center = a.w * 3 / 5 + (a.tick as f32 * 0.045).sin().round() as i32;
    phuket::long_tail(a, center, y);
}
