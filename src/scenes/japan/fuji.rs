use crate::{
    scenes::{
        Metadata, Scene,
        art::{Art, mix, noise, rgb},
    },
    theme::*,
};

pub const FUJI: Scene = Scene {
    info: Metadata {
        id: "fuji",
        discoveries: &[
            "湖 · Mizuumi means lake.",
            "A breeze can erase the second snowcap.",
            "雪 · Yuki means snow.",
            "Sakasa Fuji means upside-down Fuji.",
            "山 · Yama means mountain.",
            "The lake here is Kawaguchiko.",
            "鏡 · Kagami means mirror.",
            "Find the point where sky meets water.",
            "風 · Kaze means wind.",
            "Fuji-san is the Japanese name for Fuji.",
            "水 · Mizu means water.",
            "Watch for autumn leaves by the lake.",
        ],
        title: "Mount Fuji",
        viewpoint: "Lake Kawaguchi",
        city: "Fujikawaguchiko",
        local: "富士山",
        story: "The Japanese call this reflection Sakasa Fuji, or upside-down Fuji. On a calm morning, the lake repeats the mountain almost perfectly until a breeze stirs the water.",
        caption: "From the north shore, a second snowcap appears in the still water at dawn.",
    },
    paint,
};

fn paint(a: &mut Art) {
    let shore = ((a.h * 57 + 50) / 100).max(1);
    let east = a.w / 6;
    a.sky(shore, rgb(0x526598), rgb(0xf5ba9d));
    if !a.air.night() && a.air.clear() {
        a.glow(east, shore * 2 / 3, (a.w / 2, shore), rgb(0xff9467), 0.53);
    }
    a.clouds(shore * 2 / 3, rgb(0xeabac4));
    if a.air.night() {
        a.orb(east, shore / 3, CREAM);
    } else if a.air.clear() {
        sun(a, east, shore);
    }
    if shore >= 7 {
        a.hills(shore, shore / 3, rgb(0xb07494), 4);
    }
    mountain(a, shore);
    if shore >= 6 {
        a.hills(shore, (shore / 6).max(1), rgb(0x63507c), 5);
        lakeside(a, shore);
    }
    reflection(a, east, shore);
    if !a.air.night() && a.h >= 19 && a.w >= 52 {
        let flight = (a.tick / 14 + a.w as u64 * 2 / 3) % (a.w as u64 + 26);
        for (i, (dx, dy)) in [(0, 0), (6, 1), (-5, 2)].into_iter().enumerate() {
            let wings = if (a.tick / 5 + i as u64).is_multiple_of(4) {
                r"\_/"
            } else {
                "-v-"
            };
            a.text(
                flight as i32 - 10 + dx,
                shore / 7 + dy,
                wings,
                rgb(0xffddc7),
            );
        }
    }
    let reach = (a.w / 4).min(a.h * 2);
    super::blossoms(a, true, a.h / 4, reach);
    if a.h >= 12 {
        super::blossoms(a, false, a.h - 1, reach * 2 / 3);
    }
    super::petals(a);
    a.fireflies();
}

fn sun(a: &mut Art, x: i32, shore: i32) {
    let radius = (shore as f32 / 9.).clamp(1., (a.w as f32 / 10.).max(1.));
    // A slow arc lets the sun rise and settle without a jump at the loop point.
    let altitude = if a.air.daylight() >= 1. { 0.34 } else { 0.64 };
    let y = shore as f32 * (altitude - 0.06 * (a.tick as f32 / 220.).sin());
    let r = radius.ceil() as i32;
    a.glow(x, y as i32, (r * 7, r * 4), rgb(0xffcf83), 0.60);
    for j in 0..shore {
        for i in x - r * 2..=x + r * 2 {
            let dx = (i - x) as f32 * 0.5;
            let dy = j as f32 - y;
            let d = dx.hypot(dy) / radius;
            if d < 1. {
                let tint = mix(rgb(0xfffbd7), YELLOW, 0.5 + dy / (2. * radius));
                let ch = if dy > 0. && j % 2 == 1 {
                    '='
                } else if d < 0.68 {
                    '@'
                } else if d < 0.9 {
                    'O'
                } else {
                    'o'
                };
                a.ink(i, j, ch, tint, mix(rgb(0xffc469), rgb(0xef8662), d));
            }
        }
    }
}

fn mountain(a: &mut Art, shore: i32) {
    let mid = a.w * 53 / 100;
    let peak = if shore < 5 { 0 } else { shore / 5 };
    let h = (shore - peak).max(1);
    use crate::preferences::Season;
    let snowline = match a.air.season {
        Season::Winter => 0.49,
        Season::Summer => 0.08,
        Season::Autumn => 0.21,
        _ => 0.33,
    };
    let span = (a.w as f32 * 0.43).min(h as f32 * 3.8);
    for y in peak..shore {
        let t = (y - peak) as f32 / h as f32;
        let half = (span * (0.076 + 0.42 * t + 0.504 * t * t)).round() as i32;
        for i in -half..=half {
            let slope = i as f32 / half.max(1) as f32;
            // Creases fan out from the summit. Snow lingers in the gullies.
            let crease = (slope * 19. + t * 2.).sin() * 0.5 + (slope * 41.).sin() * 0.3;
            let snow = t < snowline + crease * 0.14 - slope.abs() * 0.055;
            let lit = (0.42 - 0.47 * slope + crease * 0.2).clamp(0., 1.);
            let (shadow, light) = if snow {
                (rgb(0x8e89bc), rgb(0xffcfbb))
            } else {
                (rgb(0x424371), rgb(0xad7398))
            };
            let shade = mix(
                mix(shadow, light, lit),
                rgb(0x1e2550),
                0.48 * (1. - a.air.daylight()),
            );
            let ink = mix(
                shade,
                if snow { rgb(0xfff9ed) } else { PINK },
                if snow { 0.82 } else { 0.37 },
            );
            let stroke = if i < 0 { '/' } else { '\\' };
            let ch = if i.abs() == half {
                stroke
            } else if y == peak {
                '_'
            } else if snow {
                match noise(i, y) % 6 {
                    0 | 1 => stroke,
                    2 => ':',
                    3 => '\'',
                    _ => '.',
                }
            } else if crease > 0.38 && t < 0.83 {
                stroke
            } else {
                match noise(i, y) % 10 {
                    0 => ':',
                    1..=3 => '.',
                    _ => ' ',
                }
            };
            if i.abs() == half {
                a.put(mid + i, y, ch, ink);
            } else {
                a.ink(mid + i, y, ch, ink, shade);
            }
        }
    }
}

fn lakeside(a: &mut Art, shore: i32) {
    // A thin, inhabited strip separates the foothills from the water.
    let trees = rgb(0x262e47);
    for x in 0..a.w {
        let n = noise(x / 4, 9);
        let town = n % 5 < 3 && shore >= 10;
        let height = if town { 1 + (n % 3).min(shore / 13) } else { 1 };
        for i in 0..height {
            let lamp = town && noise(x, i) % 4 == 0;
            let ch = if lamp {
                '.'
            } else if town {
                '|'
            } else {
                '^'
            };
            a.ink(
                x,
                shore - 1 - i,
                ch,
                if lamp { YELLOW } else { rgb(0x675d7c) },
                trees,
            );
        }
        if town {
            a.put(x, shore - height - 1, '_', rgb(0x997992));
        }
    }
}

// Reflections use the actual silhouette above the shore. A light breeze
// increasingly breaks the image into short horizontal marks near the viewer.
fn reflection(a: &mut Art, x: i32, shore: i32) {
    let depth = a.h - shore;
    for d in 0..depth {
        let t = d as f32 / depth as f32;
        let source = (shore - 1 - d).max(0);
        let sway = (d as f32 * 2.7 + a.tick as f32 * 0.054).sin();
        for col in 0..a.w {
            let p = col as f32 * 0.28 + d as f32 * 1.1 + a.tick as f32 * 0.062;
            let ripple = p.cos() + sway * 0.8;
            let sample = (col + (ripple * t * 1.8).round() as i32).clamp(0, a.w - 1);
            let (fg, bg) = a.colors(sample, source);
            let water = mix(bg, rgb(0x262f53), 0.34 + 0.22 * t);
            let reflected = match a.glyph(sample, source) {
                '/' => '\\',
                '\\' => '/',
                '^' => 'v',
                '_' => '-',
                c => c,
            };
            let flicker = noise(col / 4, d) % 9;
            let ch = if ripple > 1.1 || flicker == 0 {
                '~'
            } else if ripple < -0.9 {
                '-'
            } else if flicker <= 2 {
                '.'
            } else if d < shore {
                reflected
            } else {
                ' '
            };
            let gleam = (1. - ((col - x) as f32 / (a.w as f32 * 0.095)).abs()).max(0.)
                * (0.62 + 0.36 * ripple);
            let gleam = if a.air.clear() { gleam } else { 0. };
            let reflection = if a.air.night() { CYAN } else { YELLOW };
            let light = mix(mix(water, fg, 0.57), reflection, gleam);
            a.ink(
                col,
                shore + d,
                ch,
                light,
                mix(water, reflection, gleam * 0.46),
            );
        }
    }
    if a.w >= 62 && depth >= 8 {
        let boat = a.w * 3 / 4 + (2. * (a.tick as f32 / 100.).sin()) as i32;
        let y = shore + depth / 3;
        a.put(boat, y - 1, 'o', YELLOW);
        a.text(boat - 3, y, r"\__|__/", TEXT);
        a.text(
            boat - 4,
            y + 1,
            if a.tick % 24 < 12 {
                "~~  --~~"
            } else {
                "- ~~ -  ~"
            },
            LAVENDER,
        );
    }
}
