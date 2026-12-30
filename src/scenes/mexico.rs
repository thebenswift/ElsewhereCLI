use super::{
    Country, Metadata, Scene,
    art::{Art, mix, noise, rgb},
};

pub const MEXICO: Country = Country {
    name: "Mexico",
    greetings: [
        ("Buenos días", "Good morning"),
        ("Buenas tardes", "Good afternoon"),
        ("Buenas noches", "Good evening"),
        ("Buenas noches", "Good night"),
    ],
    utc_hours: -6,
    flag: "🇲🇽",
    scenes: &[Scene {
        info: Metadata {
            id: "chichen-itza",
            title: "Chichén Itzá",
            city: "Yucatán",
            local: "El Castillo",
            viewpoint: "Great Plaza",
            story: "From the plaza, a wide staircase climbs the terraces of El Castillo to the temple of Kukulcán. Near the equinoxes, triangles of light and shadow suggest a serpent descending the north stairway.",
            caption: "Clouds drift above the temple and the green edge of the plaza.",
            discoveries: &[
                "Escalera means staircase in Spanish.",
                "El Castillo means the castle in Spanish.",
                "El Castillo has nine stepped terraces.",
                "Kukulcán is associated with the feathered serpent.",
                "The pyramid has a stairway on each side.",
                "Look for the doorway at the top of the stairs.",
                "Sombra means shade or shadow in Spanish.",
                "The temple crowns the square base of the pyramid.",
                "Chichén Itzá was a Maya city.",
                "Serpent heads flank the base of the north stairway.",
                "Piedra means stone in Spanish.",
                "Follow the terrace lines out from the stairs.",
            ],
        },
        paint,
    }],
};

fn paint(a: &mut Art) {
    let horizon = a.h * 2 / 3;
    let base = a.h * 4 / 5;
    let daylight = a.air.daylight();
    a.sky(horizon, rgb(0x286b83), rgb(0xffd7a2));
    a.orb(a.w * 4 / 5, a.h / 5, rgb(0xffd391));
    a.clouds(horizon, rgb(0xffe5c3));
    a.hills(horizon + 1, a.h / 3, rgb(0x376d58), 3);
    a.hills(base, a.h / 4, rgb(0x21524b), 8);

    let grass = mix(rgb(0x182e30), rgb(0x62775c), daylight);
    let plaza = mix(rgb(0x42384b), rgb(0xb6aa82), daylight);
    for y in base..a.h {
        for x in 0..a.w {
            let depth = (y - base) as f32 / (a.h - base) as f32;
            let path = (x - a.w / 2).abs() < (a.w as f32 * (0.13 + 0.30 * depth)) as i32;
            let color = if path { plaza } else { grass };
            let n = noise(x, y);
            let glyph = match n % 13 {
                0 if !path => '\'',
                0..=2 => '.',
                3 => ',',
                _ => ' ',
            };
            a.ink(x, y, glyph, mix(color, rgb(0xd9cbaa), 0.27), color);
        }
    }

    let center = a.w / 2;
    let rise = (a.h * 9 / 20).max(1);
    let half = (a.w / 3).min(a.h * 2).max(2);
    let summit = (half / 5).max(1);
    let stone = mix(rgb(0x575166), rgb(0xd2be92), daylight);
    let shade = mix(rgb(0x332e45), rgb(0x88775e), daylight);
    let edge = mix(stone, rgb(0xffe4b2), 0.32);
    let top = base - rise;
    for row in 0..rise {
        let level = row * 9 / rise;
        let ledge = row == 0 || level != (row - 1) * 9 / rise;
        let width = summit + (half - summit) * (level + 1) / 9;
        let stairs = (summit / 2).max(1) + row * half / (rise * 6);
        for dx in -width..=width {
            let y = top + row;
            let x = center + dx;
            let (ch, fg, bg) = if dx.abs() == stairs {
                ('|', edge, shade)
            } else if dx.abs() < stairs {
                ('=', stone, shade)
            } else {
                let face = if dx < 0 {
                    stone
                } else {
                    mix(stone, shade, 0.45)
                };
                let ch = if ledge {
                    '_'
                } else if noise(x, y) % 8 == 0 {
                    ':'
                } else {
                    ' '
                };
                (ch, mix(face, edge, 0.65), face)
            };
            a.ink(x, y, ch, fg, bg);
        }
    }

    let roof_height = (a.h / 9).max(2).min(top);
    for y in top - roof_height..top {
        for dx in -summit..=summit {
            let (ch, fg, bg) = if y == top - roof_height {
                ('_', edge, shade)
            } else if roof_height >= 3 && y == top - roof_height + 1 {
                ('=', edge, stone)
            } else if dx.abs() < (summit / 3).max(1) {
                (' ', shade, rgb(0x26253a))
            } else {
                (if dx.abs() == summit { '|' } else { ':' }, edge, stone)
            };
            a.ink(center + dx, y, ch, fg, bg);
        }
    }
}
