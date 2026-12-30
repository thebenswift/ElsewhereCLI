use super::{
    Country, Metadata, Scene,
    art::{Art, mix, noise, rgb},
};
use crate::theme::{CREAM, YELLOW};

pub const CHINA: Country = Country {
    name: "China",
    flag: "🇨🇳",
    utc_hours: 8,
    greetings: [
        ("早上好", "Good morning"),
        ("下午好", "Good afternoon"),
        ("晚上好", "Good evening"),
        ("晚安", "Good night"),
    ],
    scenes: &[
        Scene {
            info: Metadata {
                id: "great-wall",
                title: "Great Wall",
                city: "Beijing",
                local: "慕田峪长城",
                viewpoint: "Mutianyu",
                story: "At Mutianyu, the Great Wall climbs a wooded ridge. A watchtower marks the crest before the stone path drops away and climbs again.",
                caption: "Clouds drift over a line of watchtowers.",
                discoveries: &[
                    "长城 (chángchéng) means Great Wall.",
                    "Mutianyu is a section of the Great Wall near Beijing.",
                    "Follow the wall down the ridge and up the next slope.",
                    "山 (shān) means mountain.",
                    "The Mutianyu section has battlements on both sides.",
                    "Look for the openings in the watchtowers.",
                    "云 (yún) means cloud.",
                    "This section of the wall dates to the Ming dynasty.",
                    "石 (shí) means stone.",
                    "Watch the far hills change color at sunset.",
                    "风 (fēng) means wind.",
                    "The towers punctuate the wall where it follows the ridge.",
                ],
            },
            paint: wall,
        },
        Scene {
            info: Metadata {
                id: "shanghai",
                title: "Shanghai Bund",
                city: "Shanghai",
                local: "外滩",
                viewpoint: "Huangpu River",
                story: "Look east from the Bund across the Huangpu River. The spheres of the Oriental Pearl Tower rise above the Pudong waterfront, reflected in the river between passing boats.",
                caption: "A ferry crosses the colored reflections of Pudong.",
                discoveries: &[
                    "外滩 (Wàitān) is the Chinese name for the Bund.",
                    "The Huangpu River separates Pudong and Puxi.",
                    "Look for the spheres on the Oriental Pearl Tower.",
                    "江 (jiāng) means river.",
                    "Pudong lies east of the Huangpu River.",
                    "Follow the ferry as it breaks up the reflections.",
                    "东 (dōng) means east.",
                    "The Bund is a protected historic waterfront.",
                    "西 (xī) means west.",
                    "Look for the narrow tower above the distant buildings.",
                    "船 (chuán) means boat.",
                    "The opposite bank is close enough to reflect in the river.",
                ],
            },
            paint: bund,
        },
        Scene {
            info: Metadata {
                id: "guilin",
                title: "Li River",
                city: "Guilin",
                local: "漓江",
                viewpoint: "Xingping",
                story: "Near Xingping, steep limestone peaks overlap along the Li River. As a raft moves across the water, the ripples pull their green reflections into long ribbons.",
                caption: "A bamboo raft drifts beneath layers of limestone peaks.",
                discoveries: &[
                    "漓江 (Líjiāng) is the Chinese name for the Li River.",
                    "Limestone forms the steep hills along the river.",
                    "Look for the raft below the nearest peak.",
                    "竹 (zhú) means bamboo.",
                    "The farthest peaks are the palest.",
                    "水 (shuǐ) means water.",
                    "The Li River flows through Guilin.",
                    "Watch the reflected peaks break into ripples.",
                    "倒影 (dàoyǐng) means reflection.",
                    "Notice the different shapes of the peak tops.",
                    "兴坪 (Xīngpíng) is the name of the town in this view.",
                    "Follow the curve of the river between the peaks.",
                ],
            },
            paint: li_river,
        },
    ],
};

fn wall(a: &mut Art) {
    let horizon = a.h * 3 / 4;
    a.sky(horizon, rgb(0x42647d), rgb(0xf4c4a2));
    a.orb(a.w * 4 / 5, a.h / 6, rgb(0xffcf9c));
    a.clouds(horizon / 2, CREAM);
    a.hills(horizon, a.h / 2, rgb(0x536f7a), 6);
    a.hills(a.h, a.h / 2, rgb(0x274e45), 3);
    let w = a.w;
    let h = a.h;
    let ridge = |x: i32| {
        let p = x as f32 / w as f32;
        ((0.74 - 0.34 * p + 0.11 * (p * 10.).cos() + 0.05 * (p * 19.).sin()) * h as f32) as i32
    };
    let wall_depth = |x: i32| (h * (17 * w - 10 * x) / (180 * w)).max(1);
    let canopy = mix(
        rgb(0x233c40),
        a.air.foliage(),
        0.16 + a.air.daylight() * 0.25,
    );
    let valley = rgb(0x192e38);
    for x in 0..w {
        let crest = ridge(x) + wall_depth(x);
        for y in crest..h {
            let distance = (y - crest) as f32 / (h - crest).max(1) as f32;
            let n = noise(x / 2 + y / 4, y);
            let bg = mix(canopy, valley, distance * 0.5 + (n % 5) as f32 * 0.06);
            let ch = if n % 11 < 2 {
                '^'
            } else if n % 11 < 4 {
                '.'
            } else {
                ' '
            };
            a.ink(x, y, ch, mix(bg, canopy, 0.55), bg);
        }
    }

    let stone = mix(rgb(0x56556c), rgb(0xc2b39b), a.air.daylight());
    let mortar = mix(stone, rgb(0x332d41), 0.58);
    let rim = mix(stone, CREAM, 0.46);
    for x in 0..w {
        let y = ridge(x);
        let depth = wall_depth(x);
        for dy in 0..depth {
            let glyph = if dy == 0 {
                match ridge(x + 1) - ridge(x - 1) {
                    1.. => '\\',
                    0 => '_',
                    _ => '/',
                }
            } else if (x + dy * 2) % 6 == 0 {
                ':'
            } else {
                ' '
            };
            a.ink(x, y + dy, glyph, rim, stone);
        }
        if x % 4 < 2 {
            a.ink(x, y - 1, '_', rim, mortar);
        }
    }
    for (percent, scale) in [(81, 9), (52, 7), (21, 5)] {
        let x = w * percent / 100;
        let y = ridge(x) + wall_depth(x) - 1;
        let half = (w / (scale * 2)).clamp(2, 8);
        let top = y - (h / scale).max(2);
        for dy in top..=y {
            for dx in -half..=half {
                if dy == top && (dx + half) % 3 == 2 {
                    continue;
                }
                let (ch, bg) = if dy == top {
                    ('_', mortar)
                } else if dx.abs() == half {
                    ('|', mortar)
                } else if dx % 3 == 0 && dy == top + 1 {
                    (':', mortar)
                } else {
                    (' ', stone)
                };
                a.ink(x + dx, dy, ch, rim, bg);
            }
        }
    }
}

fn bund(a: &mut Art) {
    let shore = a.h * 7 / 10;
    a.sky(shore, rgb(0x262750), rgb(0xd07885));
    a.clouds(shore / 2, rgb(0xd1a6c7));
    a.city(shore, a.h / 3, 24);
    let light = mix(rgb(0xff8ebe), rgb(0xd9bac1), a.air.daylight());
    let steel = rgb(0x504661);
    let pearl = a.w * 3 / 8;
    let top = shore / 7;
    for y in top..shore {
        let stem = y > top + (shore - top) / 3;
        a.ink(pearl, y, if stem { ':' } else { '|' }, light, steel);
        if shore >= 13 && stem {
            for dx in [-2i32, 2] {
                let flare = if y > shore * 4 / 5 {
                    (y - shore * 4 / 5) / 2
                } else {
                    0
                };
                a.ink(pearl + dx.signum() * flare + dx, y, '|', light, steel);
            }
        }
    }
    for (y, radius) in [
        (top + (shore - top) / 3, 2),
        (top + (shore - top) * 2 / 3, 3),
    ] {
        let radius = radius.min((a.w / 12).max(1));
        a.glow(pearl, y, (radius * 4, radius * 2), light, 0.31);
        for dx in -radius..=radius {
            let glyph = if dx == -radius {
                '('
            } else if dx == radius {
                ')'
            } else {
                '='
            };
            a.ink(pearl + dx, y, glyph, CREAM, light);
        }
    }
    for (center, roof, width) in [(67, 15, 5), (77, 26, 4)] {
        let width = (a.w / 30).clamp(1, width);
        for y in a.h * roof / 100..shore {
            let x = a.w * center / 100 + (shore - y) / 12;
            let taper = if center == 67 {
                ((shore - y) / 7).min(width - 1)
            } else {
                0
            };
            let half = width - taper;
            for dx in -half..=half {
                let lit = (u64::from((noise(x + dx, y) % 19) as u32) + a.tick / 13) % 19 < 5;
                let glyph = if dx.abs() == half {
                    '|'
                } else if lit {
                    ':'
                } else {
                    '-'
                };
                a.ink(x + dx, y, glyph, if lit { YELLOW } else { light }, steel);
            }
        }
    }
    a.water(shore, rgb(0x403354));
    let ferry = (a.tick / 5 % (a.w as u64 + 12)) as i32 - 6;
    let y = shore + (a.h - shore) / 2;
    a.text(ferry, y - 1, " _[]_ ", CREAM);
    a.text(ferry, y, r"\____/", light);
    a.text(ferry - 6, y + 1, "~--", CREAM);
}

fn li_river(a: &mut Art) {
    let shore = a.h * 3 / 5;
    a.sky(shore, rgb(0x6c8aa2), rgb(0xe6dfbf));
    a.clouds(shore / 2, CREAM);
    let day = a.air.daylight();
    for (center, peak, span, color) in [
        (36, 37, 16, 0x678184),
        (66, 45, 15, 0x5c797d),
        (96, 62, 14, 0x406a64),
        (12, 77, 16, 0x285a52),
        (25, 52, 11, 0x376c5d),
        (81, 71, 12, 0x2d6658),
    ] {
        let radius = (a.w * span / 100).max(1);
        let stone = mix(rgb(0x29384b), rgb(color), 0.44 + day * 0.56);
        for dx in -radius..=radius {
            let t = dx as f32 / radius as f32;
            let profile = ((1. - t.abs().powf(if t < 0. { 2.2 } else { 3.4 })).max(0.)).sqrt()
                * (0.94 + 0.06 * (t * 5. + center as f32).sin());
            let top = shore - (profile * (shore * peak / 100) as f32).round() as i32;
            let x = a.w * center / 100 + dx;
            let face = mix(
                stone,
                rgb(0x283548),
                ((dx + radius) as f32 / (radius * 2) as f32) * 0.4,
            );
            for y in top..shore {
                let glyph = if y == top {
                    '.'
                } else if noise(x + y / 3, y / 4) % 11 == 0 {
                    ':'
                } else {
                    ' '
                };
                a.ink(x, y, glyph, mix(face, CREAM, 0.22), face);
            }
        }
    }
    a.water(shore, rgb(0x275a62));
    let raft = (a.tick / 8 % (a.w as u64 + 12)) as i32 - 6;
    let y = shore + (a.h - shore) * 2 / 3;
    a.text(raft - 5, y + 1, "~--", CREAM);
    a.text(raft, y, r"\====/", rgb(0xc3ae70));
    a.text(raft + 1, y - 1, "o/", CREAM);
}
