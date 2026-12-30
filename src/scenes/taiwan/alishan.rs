use crate::{
    scenes::{
        Metadata, Scene,
        art::{Art, mix, noise, rgb},
        train,
    },
    theme::{BG, CREAM, YELLOW},
};

pub const ALISHAN: Scene = Scene {
    info: Metadata {
        id: "alishan",
        title: "Alishan",
        viewpoint: "Zhushan Line",
        city: "Chiayi County",
        local: "阿里山",
        story: "Before dawn, the Zhushan train climbs through the forest toward a sunrise lookout. On some mornings, the mountain ridges poke through a sea of clouds.",
        caption: "A red train crosses the slope as clouds drift through the valley.",
        discoveries: &[
            "火車 · Huǒchē means train.",
            "Red locomotives still pull trains through Alishan.",
            "雲海 · Yúnhǎi means sea of clouds.",
            "The Zhushan line carries visitors to a sunrise lookout.",
            "日出 · Rìchū means sunrise.",
            "Look for the headlamp at the front of the train.",
            "森林 · Sēnlín means forest.",
            "The railway climbs from the plains of Chiayi.",
            "櫻花 · Yīnghuā means cherry blossom.",
            "Cherry trees bloom around Zhaoping in spring.",
            "山 · Shān means mountain.",
            "Alishan has trails past centuries-old cypress trees.",
        ],
    },
    paint,
};

fn paint(a: &mut Art) {
    let track = a.h * 4 / 5;
    a.sky(track, rgb(0x5b618f), rgb(0xf9b78f));
    a.orb(a.w * 2 / 3, a.h / 4, YELLOW);
    a.hills(track, a.h * 2 / 3, rgb(0x575879), 5);
    a.hills(track, a.h / 2, rgb(0x364c66), 9);

    let mist = mix(rgb(0x7e829e), rgb(0xffeada), a.air.daylight());
    let drift = a.tick as f32 / 28.;
    for y in a.h / 2..track {
        for x in 0..a.w {
            let wave = (x as f32 * 0.11 - drift).sin() + (x as f32 * 0.045 + y as f32).cos();
            let (_, bg) = a.colors(x, y);
            if wave > -0.6 {
                let shade = mix(bg, mist, 0.36 + wave * 0.18);
                a.ink(x, y, if wave > 1.1 { '~' } else { ' ' }, mist, shade);
            }
        }
    }

    a.hills(a.h, a.h / 4, rgb(0x254e42), 2);
    for x in 0..a.w {
        a.ink(
            x,
            track,
            if x % 3 == 0 { '+' } else { '=' },
            rgb(0xa59988),
            BG,
        );
        if a.h >= 8 {
            a.ink(
                x,
                track + 1,
                if x % 3 == 0 { '/' } else { '_' },
                rgb(0x77666a),
                BG,
            );
        }
    }
    railway(a, track);

    // Near trunks frame the valley and briefly obscure the carriages.
    if a.h >= 10 {
        for (x, height) in [
            (a.w / 16, a.h * 3 / 5),
            (a.w / 6, a.h / 3),
            (a.w * 9 / 10, a.h / 2),
            (a.w - 3, a.h * 4 / 5),
        ] {
            let foot = a.h - 1;
            let top = foot - height;
            for y in top..=foot {
                let branch = y - top;
                let spread = if branch * 4 > height * 3 {
                    0
                } else {
                    (branch * 2 / 3 - branch.rem_euclid(3)).max(0).min(a.w / 13)
                };
                for dx in -spread..=spread {
                    let n = noise(x + dx, y);
                    if dx == 0 || n % 5 != 0 {
                        let ch = if dx == 0 {
                            '|'
                        } else {
                            ['/', '^', '\\'][(n % 3) as usize]
                        };
                        let leaf = mix(rgb(0x122c32), a.air.foliage(), 0.2 + (n % 5) as f32 * 0.1);
                        a.ink(x + dx, y, ch, leaf, rgb(0x122c32));
                    }
                }
            }
        }
    }
    a.fireflies();
}

fn railway(a: &mut Art, track: i32) {
    let (front, length) = train(a.w, a.tick);
    let tall = a.h >= 12;
    let red = rgb(0xbf4141);
    let window = mix(YELLOW, rgb(0xb5e4e5), a.air.daylight());
    for x in (front - length).max(0)..front.min(a.w) {
        let part = (front - 1 - x) % 18;
        if part == 17 {
            continue;
        }
        a.ink(
            x,
            track - 1,
            if part % 5 == 2 { 'o' } else { '=' },
            CREAM,
            red,
        );
        if tall {
            let glass = (3..15).contains(&part) && part % 4 != 2;
            a.ink(
                x,
                track - 2,
                if glass { '#' } else { '|' },
                if glass { window } else { red },
                red,
            );
            a.ink(x, track - 3, if part == 0 { '\\' } else { '_' }, CREAM, red);
        }
    }
    let lamp = track - if tall { 2 } else { 1 };
    if (1..=a.w).contains(&front) {
        a.glow(front - 1, lamp, (7, 2), YELLOW, 0.45);
        a.put(front - 1, lamp, '*', YELLOW);
    }
}
