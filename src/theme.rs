use ratatui::style::Color;

pub const BG: Color = Color::from_u32(0x0E151F);
pub const TEXT: Color = Color::from_u32(0xD5E1EC);
pub const SUB: Color = Color::from_u32(0xA6ADC8);
pub const LAVENDER: Color = Color::from_u32(0xB4BEFE);
pub const CYAN: Color = Color::from_u32(0x89DCEB);
pub const GREEN: Color = Color::from_u32(0xA6E3A1);
pub const YELLOW: Color = Color::from_u32(0xF9E2AF);
pub const PINK: Color = Color::from_u32(0xF5C2E7);
pub const PURPLE: Color = Color::from_u32(0xCBA6F7);
pub const EDGE: Color = Color::from_u32(0x585B78);
pub const SURFACE: Color = Color::from_u32(0x233242);

// A quieter palette for the paper and ink around each postcard.
pub const PAPER: Color = Color::from_u32(0x151F2C);
pub const CREAM: Color = Color::from_u32(0xF4F6F3);
pub const MUTED: Color = Color::from_u32(0xACBFD1);
pub const LINE: Color = Color::from_u32(0x43576C);
pub const ACCENT: Color = Color::from_u32(0x83E1CF);

use crate::{app::App, preferences::Theme, scenes::art::rgb};

pub struct Palette {
    pub bg: Color,
    pub paper: Color,
    pub text: Color,
    pub strong: Color,
    pub muted: Color,
    pub line: Color,
    pub focus: Color,
    pub surface: Color,
    pub accent: Color,
}
impl App {
    pub fn palette(&self) -> Palette {
        let accent = match self.scene().info.id {
            "tokyo" | "hoian" => PINK,
            "maokong" | "bangkok" => YELLOW,
            "fuji" | "busan" => CYAN,
            "singapore" | "supertrees" => PURPLE,
            "seoul" => LAVENDER,
            "railay" | "halong" => GREEN,
            _ => ACCENT,
        };
        match self.settings.theme {
            Theme::Light => Palette {
                bg: rgb(0xf2f3ef),
                paper: rgb(0xfafbfa),
                text: rgb(0x233346),
                strong: rgb(0x101f30),
                muted: rgb(0x45576b),
                line: rgb(0xa9b7bf),
                focus: rgb(0xcde6e2),
                surface: rgb(0xe2e9ed),
                accent: match accent {
                    PINK => rgb(0x913959),
                    YELLOW => rgb(0x804609),
                    PURPLE | LAVENDER => rgb(0x594895),
                    _ => rgb(0x00665c),
                },
            },
            theme => {
                let oled = theme == Theme::Oled;
                Palette {
                    bg: if oled { rgb(0) } else { BG },
                    paper: if oled { rgb(0) } else { PAPER },
                    text: TEXT,
                    strong: CREAM,
                    muted: MUTED,
                    line: LINE,
                    focus: crate::scenes::art::mix(if oled { rgb(0) } else { PAPER }, accent, 0.22),
                    surface: SURFACE,
                    accent,
                }
            }
        }
    }
}

pub fn gray(color: Color) -> Color {
    if let Color::Rgb(r, g, b) = color {
        let v = ((54 * r as u16 + 183 * g as u16 + 19 * b as u16) / 256) as u8;
        Color::Rgb(v, v, v)
    } else {
        color
    }
}
