mod dotonbori;
mod fuji;
mod tokyo;

use super::Country;

pub const JAPAN: Country = Country {
    utc_hours: 9,
    flag: "🇯🇵",
    name: "Japan",
    greetings: [
        ("おはようございます", "Good morning"),
        ("こんにちは", "Hello"),
        ("こんばんは", "Good evening"),
        ("おやすみなさい", "Good night"),
    ],
    scenes: &[tokyo::TOKYO, fuji::FUJI, dotonbori::DOTONBORI],
};

use crate::{
    scenes::art::{Art, mix, noise, rgb},
    theme::*,
};

// A bough curves inward, breaking into smaller sprays at the tips.
fn blossoms(a: &mut Art, right: bool, base: i32, reach: i32) {
    if reach < 2 {
        return;
    }
    let sign = if right { -1 } else { 1 };
    let offset = if right { a.w - 1 } else { 0 };
    let branch = |i: i32| {
        let t = i as f32 / reach as f32;
        base - ((0.48 * t - 0.22 * t * t) * reach as f32 + (i as f32 * 0.31).sin() * 0.75).round()
            as i32
    };
    let bark = rgb(0x8b5276);
    let radius = (reach / 10).clamp(1, 4);
    for i in 0..reach {
        let x = offset + sign * i;
        let y = branch(i);
        let slant = if right { '\\' } else { '/' };
        let ch = if branch(i + 1) < y {
            slant
        } else if i < reach / 3 {
            '='
        } else {
            '_'
        };
        a.ink(x, y, ch, bark, rgb(0x241936));
        if i < reach / 4 {
            a.ink(x, y + 1, '-', rgb(0x623751), rgb(0x16162e));
        }
        if i % 7 == 2 {
            for j in 1..=radius {
                a.put(x + sign * j, y - j, slant, bark);
            }
        }
    }
    if a.air.season == crate::preferences::Season::Winter {
        return;
    }
    for i in (0..reach).step_by(4) {
        let x = offset + sign * i;
        let r = (radius - noise(x, 3) % 2).max(if reach >= 14 { 2 } else { 1 });
        let y = branch(i) + if i % 12 == 0 { r } else { -r };
        for dy in -r..=r {
            for dx in -2 * r..=2 * r {
                let fleck = noise(x + dx, y + dy);
                let d = (dx * dx + dy * dy * 4) as f32 / (4 * r * r) as f32;
                if dy + y == branch(i + dx * sign)
                    || d > 0.65 + (fleck % 9) as f32 * 0.08
                    || fleck % 7 == 0
                {
                    continue;
                }
                let lit = 0.44 - dy as f32 / (r * 3) as f32 + (fleck % 5) as f32 * 0.08;
                let color = if a.air.season == crate::preferences::Season::Spring {
                    mix(rgb(0xa55287), rgb(0xffdae8), lit)
                } else {
                    mix(BG, a.air.foliage(), lit)
                };
                let petal = if d > 0.76 {
                    if fleck % 2 == 0 { '.' } else { '\'' }
                } else {
                    ['*', '*', 'o', '+', '.', ':', '@'][(fleck / 7 % 7) as usize]
                };
                let (_, bg) = a.colors((x + dx).clamp(0, a.w - 1), (y + dy).clamp(0, a.h - 1));
                a.ink(
                    x + dx,
                    y + dy,
                    petal,
                    color,
                    mix(bg, rgb(0xb24872), 0.35 * (1. - d)),
                );
            }
        }
    }
}

fn petals(a: &mut Art) {
    use crate::preferences::Season;
    if !matches!(a.air.season, Season::Spring | Season::Autumn) {
        return;
    }
    for i in 0..(a.w * a.h / 180).max(2) {
        let t = a.tick as f32 / (5 + i % 5) as f32;
        let y = (t as i32 + noise(i, 1) % a.h) % a.h;
        let x = ((t * 0.65 + 2.5 * (t * 0.4 + i as f32).sin()) as i32 + noise(i, 76) % a.w)
            .rem_euclid(a.w);
        let (fg, _) = a.colors(x, y);
        if fg == PINK || fg == CYAN || fg == YELLOW {
            continue;
        }
        let ch = [',', '\'', '*', '`'][((a.tick / 8 + i as u64) % 4) as usize];
        a.put(
            x,
            y,
            ch,
            if a.air.season == Season::Autumn {
                a.air.foliage()
            } else if i % 2 == 0 {
                PINK
            } else {
                rgb(0xf195be)
            },
        );
    }
}
