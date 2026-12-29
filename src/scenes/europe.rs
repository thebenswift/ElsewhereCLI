use super::{
    Country, Metadata, Scene,
    art::{Art, mix, noise, rgb},
};
use crate::theme::*;

pub const FRANCE: Country = Country {
    name: "France",
    flag: "🇫🇷",
    utc_hours: 1,
    greetings: [
        ("Bonjour", "Good morning"),
        ("Bon après-midi", "Good afternoon"),
        ("Bonsoir", "Good evening"),
        ("Bonne nuit", "Good night"),
    ],
    scenes: &[
        Scene {
            info: Metadata {
                id: "paris",
                title: "Eiffel Tower",
                local: "Tour Eiffel",
                city: "Paris",
                viewpoint: "Seine",
                story: "From the riverbank, the tower’s iron legs frame a little piece of Paris. A boat glides by and breaks the gold reflection into dashes.",
                caption: "A light sweeps over the rooftops of Paris.",
                discoveries: &[
                    "Tour means tower in French.",
                    "The river below is the Seine.",
                    "Watch the beacon sweep across the sky.",
                    "Un bateau is a boat.",
                    "Look through the arch between the legs.",
                    "La lumière means light.",
                    "The tower takes its name from Gustave Eiffel.",
                    "A riverside quay is called a quai.",
                    "Look for the boat’s wake in the gold.",
                    "Merci means thank you.",
                    "Trace the crisscross pattern of the iron.",
                    "Le ciel means the sky.",
                ],
            },
            paint: paris,
        },
        Scene {
            info: Metadata {
                id: "mont",
                title: "Mont Saint-Michel",
                local: "Le Mont-Saint-Michel",
                city: "Normandy",
                viewpoint: "Tidal bay",
                story: "An abbey crowns this rocky island in Normandy. As the tide slips away, ribbons of water wind across the exposed sand.",
                caption: "Gulls wheel above a needle of gold.",
                discoveries: &[
                    "La marée means the tide.",
                    "The abbey sits above the village.",
                    "Follow the gulls across the bay.",
                    "Une île is an island.",
                    "The outline changes as the tide falls.",
                    "Sable means sand.",
                    "Look for the spire above the roofs.",
                    "Une abbaye is an abbey.",
                    "The abbey shares its island with a village.",
                    "La baie means the bay.",
                    "Watch the waterline move up the shore.",
                    "Une mouette is a gull.",
                ],
            },
            paint: mont,
        },
    ],
};

pub const ITALY: Country = Country {
    name: "Italy",
    flag: "🇮🇹",
    utc_hours: 1,
    greetings: [
        ("Buongiorno", "Good morning"),
        ("Buon pomeriggio", "Good afternoon"),
        ("Buonasera", "Good evening"),
        ("Buonanotte", "Good night"),
    ],
    scenes: &[
        Scene {
            info: Metadata {
                id: "venice",
                title: "Grand Canal",
                local: "Canal Grande",
                city: "Venice",
                viewpoint: "Rialto",
                story: "A single arch carries the Rialto Bridge over the Grand Canal. Below it, a gondolier leans into an oar and the boat noses past the waterfront windows.",
                caption: "A black gondola cuts through bands of reflected light.",
                discoveries: &[
                    "Venezia is the Italian name for Venice.",
                    "Look for the gondolier at the stern.",
                    "Ponte means bridge.",
                    "Rialto Bridge spans the Grand Canal.",
                    "Un remo is an oar.",
                    "A gondolier rows standing up.",
                    "Finestra means window.",
                    "Watch the arch ripple in the water.",
                    "Acqua means water.",
                    "A vaporetto is a water bus.",
                    "Grazie means thank you.",
                    "Count the colors along the waterfront.",
                ],
            },
            paint: venice,
        },
        Scene {
            info: Metadata {
                id: "tuscany",
                title: "Tuscan Hills",
                local: "Colline toscane",
                city: "Tuscany",
                viewpoint: "Val d’Orcia",
                story: "A pale road bends through the hills of the Val d’Orcia. Dark cypresses mark the last stretch to a farmhouse with a terracotta roof.",
                caption: "A flock floats over the folds of the valley.",
                discoveries: &[
                    "Toscana is Italian for Tuscany.",
                    "Trace the pale road to the farmhouse.",
                    "Cipresso means cypress.",
                    "The valley takes its name from the Orcia.",
                    "Una collina is a hill.",
                    "Watch the flock drift over the ridge.",
                    "Strada means road.",
                    "The cypresses stand like dark brushstrokes.",
                    "Un tetto is a roof.",
                    "Look for the warm glow in the windows.",
                    "Valle means valley.",
                    "Terracotta literally means baked earth.",
                ],
            },
            paint: tuscany,
        },
    ],
};

fn birds(a: &mut Art, height: i32) {
    for (i, dy) in [(0, 0), (5, -1), (10, 0)] {
        let x = ((a.tick / 4) % (a.w + 16) as u64) as i32 + i - 13;
        a.text(
            x,
            (height + dy).max(0),
            if (a.tick / 6 + i as u64).is_multiple_of(2) {
                "v"
            } else {
                "-"
            },
            CREAM,
        );
    }
}

fn paris(a: &mut Art) {
    let shore = (a.h * 4 / 5).max(1);
    a.sky(shore, rgb(0x272443), rgb(0xf4a795));
    a.clouds(shore / 2, LAVENDER);
    a.city(shore, shore / 4, 16);
    let cx = a.w * 3 / 5;
    let top = shore / 9;
    let height = (shore - top).max(1);
    let gold = rgb(0xffb754);
    let beam = (a.tick as f32 / 32.).sin();
    for d in 1..a.w / 2 {
        let x = cx + (beam * d as f32) as i32;
        let y = top + d / 7;
        a.glow(x, y, (3, 2), CREAM, 0.08 * (1. - a.air.daylight()));
    }
    let base = (height * 2 / 3).min(a.w / 4).max(2);
    for y in top..shore {
        let t = (y - top) as f32 / height as f32;
        let r = (t.powf(2.6) * base as f32).round() as i32;
        let platform = y == top + height * 2 / 3 || y == top + height * 4 / 9;
        for dx in -r..=r {
            if t > 0.79 && dx.abs() < ((t - 0.79).sqrt() * base as f32 * 1.15) as i32 {
                continue;
            }
            let edge = dx.abs() == r;
            let ch = if platform {
                '='
            } else if r == 0 {
                '|'
            } else if edge {
                if dx < 0 { '/' } else { '\\' }
            } else if (dx + y) % 2 == 0 {
                'X'
            } else {
                '.'
            };
            let sparkle = (noise(dx, y) as u64 + a.tick / 3).is_multiple_of(19);
            a.ink(
                cx + dx,
                y,
                ch,
                if sparkle || platform { CREAM } else { gold },
                rgb(0x56303b),
            );
        }
        if platform {
            for x in [cx - r - 1, cx + r + 1] {
                a.put(x, y, '=', gold);
            }
        }
    }
    a.glow(cx, top, (6, 3), gold, 0.6);
    a.put(cx, top, '*', CREAM);
    a.water(shore, rgb(0x233562));
    let x = ((a.tick / 3) % (a.w + 13) as u64) as i32 - 12;
    let y = shore + (a.h - shore) / 2;
    a.text(x + 2, y - 1, "[::::]", YELLOW);
    a.text(x, y, r"\________/", CREAM);
}

fn mont(a: &mut Art) {
    let shore = (a.h * 3 / 4).max(1);
    a.sky(shore, rgb(0x273657), rgb(0xf1cc9b));
    a.clouds(shore / 2, CREAM);
    a.orb(a.w / 5, shore / 3, YELLOW);
    let cx = a.w / 2;
    let radius = (a.w / 3).min(shore * 2).max(1);
    for dx in -radius..=radius {
        let slope = dx.abs() as f32 / radius as f32;
        let roof = shore
            - ((1. - slope.sqrt()) * shore as f32 * 0.6) as i32
            - 1
            - noise(dx.div_euclid(4), 3) % ((shore / 8).max(1));
        for y in roof..shore {
            let n = noise(dx, y);
            let stone = mix(
                rgb(0x38405b),
                rgb(0xbb956f),
                0.17 + (dx > 0) as u8 as f32 * 0.25,
            );
            let ch = if y == roof {
                if dx.rem_euclid(4) == 1 { '^' } else { '_' }
            } else if n % 5 == 0 {
                ':'
            } else {
                '#'
            };
            a.ink(
                cx + dx,
                y,
                ch,
                if ch == ':' {
                    YELLOW
                } else {
                    mix(stone, LAVENDER, 0.43)
                },
                stone,
            );
        }
    }
    let roof = shore / 3;
    for dx in -shore / 4..=shore / 4 {
        let gable = roof + dx.abs() / 2;
        for y in gable..=shore * 3 / 5 {
            a.ink(
                cx + dx,
                y,
                if y == gable {
                    '^'
                } else if dx % 2 == 0 {
                    '|'
                } else {
                    ':'
                },
                if dx % 2 == 0 { CREAM } else { YELLOW },
                rgb(0x574957),
            );
        }
    }
    for y in shore / 10..=roof {
        a.put(cx, y, '|', CREAM);
    }
    a.put(cx, shore / 10, '+', YELLOW);
    a.glow(cx, shore / 10, (4, 2), YELLOW, 0.55);
    let tide = ((a.tick as f32 / 97.).sin() * 0.5 + 0.5) * ((a.h - shore) / 2) as f32;
    let edge = shore + tide.round() as i32;
    for y in shore..edge {
        for x in 0..a.w {
            a.ink(
                x,
                y,
                if noise(x, y) % 7 == 0 { '~' } else { '.' },
                LAVENDER,
                rgb(0x806762),
            );
        }
    }
    a.water(edge, rgb(0x364c72));
    birds(a, shore / 4);
}

fn venice(a: &mut Art) {
    let shore = (a.h * 2 / 3).max(1);
    a.sky(shore, rgb(0x3a337e), rgb(0xffa16e));
    a.clouds(shore / 3, CREAM);
    let mut x = 0;
    while x < a.w {
        let n = noise(x, 23);
        let width = 5 + n % 8;
        let roof = shore / 5 + n % (shore / 3).max(1);
        let plaster = [0xc76552, 0xcc9157, 0x957188, 0x658594][n as usize % 4];
        let wall = mix(BG, rgb(plaster), 0.48 + 0.46 * a.air.daylight());
        for u in 0..width {
            for y in roof..shore {
                let window = u % 3 == 1 && (y - roof) % 3 != 0;
                let (ch, fg) = if y == roof {
                    ('_', PINK)
                } else if window {
                    (
                        '|',
                        if (noise(x + u, y) as u64 + a.tick / 25) % 9 < 4 {
                            YELLOW
                        } else {
                            BG
                        },
                    )
                } else {
                    (' ', wall)
                };
                a.ink(x + u, y, ch, fg, wall);
            }
        }
        x += width;
    }
    let radius = (a.w / 3).max(1);
    for dx in -radius..=radius {
        let t = dx as f32 / radius as f32;
        let rise = (shore as f32 * 0.36 * (1. - t * t).sqrt()) as i32;
        let y = shore - rise;
        for j in y - 2..y {
            a.ink(
                a.w / 2 + dx,
                j,
                if j == y - 2 { '_' } else { '=' },
                CREAM,
                rgb(0xaa7965),
            );
        }
    }
    a.water(shore, rgb(0x125868));
    let x = ((a.tick / 4) % (a.w + 22) as u64) as i32 - 19;
    let y = shore + (a.h - shore) * 2 / 3;
    a.text(x + 3, y - 2, "o", CREAM);
    a.text(x + 2, y - 1, "/|", YELLOW);
    a.text(x, y, r"\_____________/", BG);
    a.text(
        x + 1,
        y + 1,
        if (a.tick / 10).is_multiple_of(2) {
            "/"
        } else {
            "|"
        },
        CREAM,
    );
}

fn tuscany(a: &mut Art) {
    a.sky(a.h, rgb(0x376190), rgb(0xf4ba66));
    a.orb(a.w / 4, a.h / 4, YELLOW);
    a.clouds(a.h / 3, CREAM);
    for (i, color) in [0x667683, 0x72804c, 0xa57436].into_iter().enumerate() {
        a.hills(a.h, a.h * (9 - i as i32 * 2) / 10, rgb(color), i as i32 + 1);
    }
    let cx = a.w * 3 / 5;
    let y = a.h * 3 / 4;
    let mut last = cx;
    for j in y..a.h {
        let t = (j - y) as f32 / (a.h - y) as f32;
        let x = cx - (t * (0.14 + 0.18 * (t * 5.).sin()) * a.w as f32) as i32;
        let r = (t * a.w as f32 / 28.) as i32;
        for dx in last.min(x) - r..=last.max(x) + r {
            a.ink(dx, j, '.', CREAM, rgb(0xcbab74));
        }
        last = x;
    }
    for i in [-3, -2, -1, 1, 2, 3] {
        let x = cx + i * (a.w / 14).max(2);
        let h = (a.h / 5 + noise(i, 8) % 3).max(2);
        for j in 0..h {
            let r = (j.min(h - j) * 2 / 5).min(2);
            for dx in -r..=r {
                a.ink(x + dx, y - j, '|', rgb(0x284b42), rgb(0x122e2a));
            }
        }
    }
    for (row, facade) in [r"/^^^^^\", "|:| :|:", "|__|__|"].iter().enumerate() {
        for (col, ch) in facade.chars().enumerate() {
            let tile = row == 0;
            let color = if tile { rgb(0xb75236) } else { rgb(0xc48f59) };
            a.ink(
                cx - 3 + col as i32,
                y - 2 + row as i32,
                ch,
                if ch == ':' { YELLOW } else { CREAM },
                color,
            );
        }
    }
    birds(a, a.h / 4);
}
