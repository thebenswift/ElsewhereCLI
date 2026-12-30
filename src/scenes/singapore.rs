use super::{
    Country, Metadata, Scene,
    art::{Art, mix, noise, rgb},
};
use crate::theme::*;

pub const SINGAPORE: Country = Country {
    name: "Singapore",
    greetings: [
        ("Selamat pagi", "Good morning"),
        ("Selamat petang", "Good afternoon"),
        ("Selamat malam", "Good evening"),
        ("Selamat tidur", "Good night"),
    ],
    utc_hours: 8,
    flag: "🇸🇬",
    scenes: &[
        Scene {
            info: Metadata {
                id: "singapore",
                discoveries: &[
                    "Air means water in Malay.",
                    "Can you trace the roof across all three towers?",
                    "Terima kasih means thank you in Malay.",
                    "The SkyPark extends past the last tower.",
                    "Langit means sky in Malay.",
                    "Look for the museum shaped like a lotus.",
                    "Tiga means three in Malay.",
                    "The rooftop deck is called the SkyPark.",
                    "Teluk means bay in Malay.",
                    "Follow the gold line along the roof.",
                    "Cahaya means light in Malay.",
                    "Menara means tower in Malay.",
                ],
                title: "Marina Bay Sands",
                city: "Singapore",
                local: "滨海湾金沙",
                viewpoint: "Marina Bay",
                story: "Follow the roofline of Marina Bay Sands past the last of its three towers. The observation deck stretches out into open air like the bow of a ship.",
                caption: "A line of gold runs along the SkyPark as the bay turns violet.",
            },
            paint: bay,
        },
        Scene {
            info: Metadata {
                id: "supertrees",
                discoveries: &[
                    "Pokok means tree in Malay.",
                    "The light show is called Garden Rhapsody.",
                    "Bunga means flower in Malay.",
                    "Orchids grow on the Supertrees.",
                    "Daun means leaf in Malay.",
                    "Ferns grow alongside the orchids.",
                    "Taman means garden in Malay.",
                    "Look for pink turning to turquoise.",
                    "Malam means night in Malay.",
                    "The grove is part of Gardens by the Bay.",
                    "Orkid means orchid in Malay.",
                    "Trace a branch out to its glowing tip.",
                ],
                title: "Supertree Grove",
                city: "Singapore",
                local: "擎天树丛",
                viewpoint: "Gardens by the Bay",
                story: "Ferns and orchids take root along the sides of the Supertrees. After dark, the branches overhead light up for the Garden Rhapsody show.",
                caption: "Waves of pink and turquoise travel through the grove.",
            },
            paint: grove,
        },
    ],
};

fn bay(a: &mut Art) {
    let shore = a.h * 3 / 4;
    a.sky(shore, rgb(0x232053), rgb(0xea8785));
    a.clouds(shore / 2, PINK);
    a.city(shore, shore / 3, 5);
    let roof = shore / 4;
    let r = (a.w / 16).max(1);
    for center in [a.w / 3, a.w / 2, a.w * 2 / 3] {
        for y in roof + 1..shore {
            let offset = (y - roof) * r / (shore - roof).max(1);
            for i in -r..=r {
                let x = center + i - offset;
                let edge = i.abs() == r;
                let lit = (noise(x, y) as u64 + a.tick / 22) % 13 < 4;
                let (ch, color) = if edge {
                    ('|', CREAM)
                } else if lit {
                    (':', YELLOW)
                } else {
                    ('-', CYAN)
                };
                a.ink(
                    x,
                    y,
                    ch,
                    color,
                    if i < 0 { rgb(0x224564) } else { rgb(0x39365c) },
                );
            }
        }
    }
    let left = a.w * 24 / 100;
    let bow = a.w * 84 / 100;
    for x in left..=bow {
        let end = x == left || x == bow;
        let deck = rgb(0x93514b);
        a.ink(x, roof, if end { '\'' } else { '=' }, YELLOW, deck);
        if x > left + 2 && x < bow - 2 && shore >= 12 {
            a.ink(x, roof + 1, '_', rgb(0xc69b8b), deck);
        }
        if !end {
            a.put(
                x,
                roof - 1,
                if noise(x, 2) % 4 == 0 { '^' } else { '_' },
                GREEN,
            );
        }
    }
    // The lotus silhouette of the ArtScience Museum at the water's edge.
    if a.w >= 54 && a.h >= 14 {
        let x = a.w / 6;
        a.text(x - 5, shore - 4, r"\  \ | /  /", CREAM);
        a.text(x - 5, shore - 3, r" \_\_|_/_/", PINK);
        a.text(x - 3, shore - 2, r"\_____/", CREAM);
        a.text(x - 2, shore - 1, "_|_|_", CYAN);
        a.glow(x, shore - 2, (11, 5), PINK, 0.3);
    }
    a.water(shore, rgb(0x29215d));
}

fn grove(a: &mut Art) {
    a.sky(a.h, rgb(0x090e2b), rgb(0x61366a));
    a.hills(a.h, a.h / 4, rgb(0x143042), 2);
    for (i, (percent, crown, base, spread)) in [
        (8, 38, 77, 10),
        (90, 33, 82, 11),
        (66, 22, 91, 13),
        (34, 15, 99, 15),
    ]
    .into_iter()
    .enumerate()
    {
        let x = a.w * percent / 100;
        let y = (a.h * crown / 100).max(i32::from(a.h >= 7));
        let foot = a.h * base / 100;
        let radius = (a.w * spread / 100).min(a.h).max(2);
        let depth = ((foot - y) / 2).max(1);
        let pulse = (a.tick as f32 / 17. + i as f32).sin() * 0.5 + 0.5;
        let tint = mix(CYAN, PINK, pulse);
        a.glow(
            x,
            y,
            (radius * 2, depth * 2),
            tint,
            0.43 * (1. - a.air.daylight() * 0.75),
        );
        for k in -radius..=radius {
            let rise = ((k as f32 / radius as f32).powi(2) * depth as f32 * 0.32).round() as i32;
            let glint = (a.tick / 3 + k.unsigned_abs() as u64) % 13 < 2;
            a.put(
                x + k,
                y - rise,
                if glint { '*' } else { '.' },
                if glint { CREAM } else { tint },
            );
        }
        for j in y..=foot {
            let t = (1. - (j - y) as f32 / depth as f32).max(0.);
            let r = (t * t * radius as f32) as i32 + 1;
            for k in -r..=r {
                let edge = k.abs() == r;
                let ch = if j == y {
                    if k % 3 == 0 { '*' } else { '_' }
                } else if edge && r > 1 {
                    if k < 0 { '\\' } else { '/' }
                } else if (j + k) % 2 == 0 {
                    'x'
                } else {
                    ':'
                };
                if edge || j == y || (j + k) % 3 != 0 {
                    a.ink(
                        x + k,
                        j,
                        ch,
                        if edge || j == y { tint } else { PURPLE },
                        rgb(0x382043),
                    );
                }
            }
        }
    }
}
