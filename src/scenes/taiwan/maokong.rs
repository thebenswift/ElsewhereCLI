use crate::{
    scenes::{
        Metadata, Scene,
        art::{Art, rgb},
    },
    theme::*,
};

pub const MAOKONG: Scene = Scene {
    info: Metadata {
        id: "maokong",
        discoveries: &[
            "茶 · Chá means tea in Mandarin.",
            "The gondola starts at Taipei Zoo.",
            "山 · Shān means mountain.",
            "Some gondola cabins have glass floors.",
            "貓 · Māo means cat.",
            "Tea grows on the slopes of Maokong.",
            "纜車 · Lǎnchē means cable car.",
            "Watch a cabin slip over the treetops.",
            "綠茶 · Lǜchá means green tea.",
            "Look for fireflies on summer nights.",
            "樹 · Shù means tree.",
            "Try saying 一杯茶 · Yì bēi chá · a cup of tea.",
        ],
        title: "Maokong Gondola",
        viewpoint: "Wenshan",
        city: "Taipei",
        local: "貓空纜車",
        story: "The gondola climbs from Taipei Zoo into the tea hills of Maokong. Through the glass floor of a crystal cabin, you can watch the treetops pass beneath your feet.",
        caption: "The last light catches the windows of a cabin high over the valley.",
    },
    paint,
};

fn paint(a: &mut Art) {
    let sun = a.w / 4;
    a.sky(a.h * 3 / 4, rgb(0x424879), rgb(0xffad78));
    a.orb(sun, a.h / 2, YELLOW);
    a.clouds(a.h / 2, rgb(0xffbfaa));
    a.hills(a.h, a.h * 2 / 3, rgb(0x68617c), 3);
    a.hills(a.h, a.h / 2, rgb(0x24505a), 8);
    a.hills(a.h, a.h / 3, rgb(0x143239), 1);
    if a.h >= 14 {
        // Curved rows of tea bushes follow the slope in the foreground.
        for x in 0..a.w {
            let ridge = ((x as f32 * 0.065).sin() * a.h as f32 * 0.035) as i32;
            for y in a.h * 7 / 8 + ridge..a.h {
                if (y - ridge) % 2 == 0 {
                    a.ink(
                        x,
                        y,
                        if x % 3 == 0 { '^' } else { '~' },
                        crate::scenes::art::mix(BG, a.air.foliage(), 0.55),
                        rgb(0x112e30),
                    );
                }
            }
        }
    }
    let large = a.h >= 14;
    let (w, h) = (a.w, a.h);
    let cable = |x: i32| {
        let t = x as f32 / w as f32;
        h / 10 + ((1. - t) * h as f32 / 3. + t * (1. - t) * h as f32 / 4.).round() as i32
    };
    if h >= 12 {
        let x = w * 4 / 5;
        let y = cable(x);
        let steel = rgb(0x36535a);
        for j in y + 1..h * 4 / 5 {
            a.text(x - 1, j, if j % 3 == 0 { "|X|" } else { "| |" }, steel);
        }
        a.text(x - 3, y, "o==+==o", steel);
    }
    for x in 0..w {
        a.put(
            x,
            cable(x),
            if cable(x + 1) < cable(x) { '/' } else { '_' },
            BG,
        );
    }
    let period = (w / 2).max(18);
    let shift = (a.tick / 5 % period as u64) as i32;
    for i in -1..=w / period + 1 {
        let x = i * period + period / 3 + shift;
        let y = cable(x);
        a.put(x, y, 'o', BG);
        a.put(x, y + 1, '|', BG);
        if large {
            for (j, row) in [" .-----.", "/__|_|__\\", "|[]| |[]|", "'======='"]
                .iter()
                .enumerate()
            {
                for (k, ch) in row.chars().enumerate() {
                    if ch != ' ' {
                        a.ink(
                            x + k as i32 - 4,
                            y + 2 + j as i32,
                            ch,
                            if j == 2 { YELLOW } else { CYAN },
                            rgb(0x163643),
                        );
                    }
                }
            }
        } else {
            a.text(x - 2, y + 1, "._|_.", BG);
            a.text(x - 2, y + 2, "[o|o]", YELLOW);
            a.text(x - 2, y + 3, "'---'", CYAN);
        }
    }
    a.fireflies();
}
