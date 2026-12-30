use crate::{
    scenes::{
        Metadata, Scene,
        art::{Art, mix, noise, rgb},
    },
    theme::{BG, CREAM, CYAN, PINK, YELLOW},
};

pub const DOTONBORI: Scene = Scene {
    info: Metadata {
        id: "dotonbori",
        title: "Dotonbori",
        viewpoint: "Ebisu Bridge",
        city: "Osaka",
        local: "道頓堀",
        story: "People stop on Ebisu Bridge to copy the Glico Running Man's victory pose. Below them, sightseeing boats carry passengers past the illuminated signs along the canal.",
        caption: "The Glico runner raises both arms over the rippling canal.",
        discoveries: &[
            "橋 · Hashi means bridge.",
            "The Glico runner raises both arms at the finish line.",
            "川 · Kawa means river.",
            "The Glico sign stands at the south end of Ebisu Bridge.",
            "たこ焼き · Takoyaki are round octopus snacks.",
            "Sightseeing boats pass under Ebisu Bridge.",
            "看板 · Kanban means signboard.",
            "Look for the pink and blue streaks moving across the canal.",
            "かに · Kani means crab.",
            "A giant crab sign hangs over a nearby restaurant.",
            "南 · Minami means south.",
            "Dotonbori is in Osaka's Minami district.",
        ],
    },
    paint,
};

fn paint(a: &mut Art) {
    let quay = a.h * 3 / 4;
    a.sky(quay, rgb(0x282345), rgb(0xdc7c96));
    a.city(quay, (quay * 3 / 4).max(1), 19);
    let lit = 1. - a.air.daylight() * 0.45;
    for (i, (label, tint)) in [
        ("RAMEN", PINK),
        ("TAKO", YELLOW),
        ("OSAKA", CYAN),
        ("NANIWA", PINK),
    ]
    .into_iter()
    .enumerate()
    {
        if a.w < 36 && i % 2 == 1 {
            continue;
        }
        let x = (a.w * [3, 18, 73, 89][i] / 100).min(a.w - label.len() as i32);
        let y = (quay * [2, 1, 1, 2][i] / 3).min(quay - 3);
        for dx in -1..=label.len() as i32 {
            a.ink(x + dx, y, ' ', tint, rgb(0x342450));
        }
        a.glow(x + 2, y, (9, 4), tint, lit * 0.52);
        a.text(x, y, label, mix(BG, tint, lit));
    }

    billboard(a, quay, lit);

    for x in 0..a.w {
        let n = noise(x, 18);
        if n % 7 < 2 {
            a.put(x, quay - 2, 'o', rgb(0xb0a1ab));
        }
        a.ink(
            x,
            quay - 1,
            if x % 4 == 0 { '+' } else { '=' },
            rgb(0xe8b19a),
            rgb(0x453449),
        );
    }
    a.water(quay, rgb(0x3c3e75));

    if a.h - quay >= 3 {
        let x = ((a.tick / 3 + a.w as u64 / 5) % (a.w as u64 + 26)) as i32 - 14;
        let y = quay + (a.h - quay) / 2;
        a.text(x + 2, y - 1, "._o_o_o_.", YELLOW);
        for (dx, ch) in r"\_________/".chars().enumerate() {
            a.ink(x + dx as i32, y, ch, CREAM, rgb(0x282745));
        }
        a.text(x - 6, y + 1, "~ ---", CYAN);
    }
}

fn billboard(a: &mut Art, quay: i32, lit: f32) {
    let runner: &[&str] = if quay >= 16 {
        &[
            r"\       /",
            r" \  O  /",
            r"  \_|_/",
            r"    #",
            r"   / \_",
            r"  /    \",
            r" _|",
        ]
    } else if quay >= 9 {
        &[r"\  O  /", r" \_|_/", "   #", r"  / \_"]
    } else {
        &[r"\o/", r" /\ "]
    };
    let width = if quay >= 16 { 21 } else { 13 }.min(a.w);
    let height = runner.len() as i32 + 3;
    let left = (a.w / 2 - width / 2).clamp(0, a.w - width);
    let top = (quay - height - 2).max(0);
    for y in top + height..quay - 1 {
        a.ink(left + 1, y, '|', PINK, rgb(0x352947));
        a.ink(left + width - 2, y, '|', PINK, rgb(0x352947));
    }
    let panel = mix(rgb(0x2149b0), rgb(0x567fd4), a.air.daylight());
    for row in 0..height {
        for dx in 0..width {
            let (ch, bg, fg) = if row == 0 || row == height - 1 {
                ('=', rgb(0x943652), PINK)
            } else if dx == 0 || dx == width - 1 {
                ('|', rgb(0x943652), PINK)
            } else if row == height - 2 {
                (' ', rgb(0xbd3154), CREAM)
            } else {
                (' ', panel, CREAM)
            };
            a.ink(left + dx, top + row, ch, mix(bg, fg, lit), bg);
        }
    }
    let figure_width = runner[0].len() as i32;
    for (row, line) in runner.iter().enumerate() {
        a.text(
            left + (width - figure_width) / 2,
            top + row as i32 + 1,
            line,
            CREAM,
        );
    }
    a.text(left + (width - 5) / 2, top + height - 2, "GLICO", CREAM);
    a.glow(
        left + width / 2,
        top + height / 2,
        (width, height),
        CYAN,
        lit * 0.23,
    );
}
