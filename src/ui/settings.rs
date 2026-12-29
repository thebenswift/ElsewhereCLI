use crate::{
    app::{App, Setting},
    preferences::Source,
};
use ratatui::{
    Frame,
    layout::{Constraint::Length, Rect},
    style::Stylize,
    text::Line,
    widgets::{Block, BorderType, Clear},
};

fn value(app: &App, row: Setting) -> (&'static str, String) {
    let s = &app.settings;
    let toggle = |on| {
        if on {
            "On".to_owned()
        } else {
            "Off".to_owned()
        }
    };
    match row {
        Setting::Audio => (
            "Ambient audio",
            toggle(s.audio.enabled && s.audio.source == Source::Ambience),
        ),
        Setting::Music => (
            "Generative music",
            toggle(s.audio.enabled && s.audio.source == Source::Music),
        ),
        Setting::Volume | Setting::MusicVolume => {
            let (label, level) = if row == Setting::Volume {
                ("Ambient volume", s.audio.volume)
            } else {
                ("Music volume", s.music.volume)
            };
            let n = (level as usize + 5) / 10;
            (
                label,
                format!("{}{} {level:3}%", "━".repeat(n), "─".repeat(10 - n)),
            )
        }
        Setting::Density => ("Note density", format!("{:?}", s.music.density)),
        Setting::Adaptive => ("Adaptive music", toggle(s.music.adaptive)),
        Setting::WeatherSounds => ("Weather sounds", toggle(s.audio.weather)),
        Setting::Weather => ("Weather", format!("{:?}", s.weather)),
        Setting::Lighting => ("Time of day", format!("{:?}", s.light)),
        Setting::Season => ("Season", format!("{:?}", s.season)),
        Setting::Theme => ("Theme", format!("{:?}", s.theme)),
        Setting::Wander => ("Wander mode", toggle(s.wander)),
        Setting::Interval => {
            let seconds = s.interval;
            let duration = match (seconds / 60, seconds % 60) {
                (0, sec) => format!("{sec} sec"),
                (min, 0) => format!("{min} min"),
                (_, _) if seconds > 86400 => format!("{seconds}s"),
                (min, sec) => format!("{min}m {sec}s"),
            };
            ("Rotation interval", duration)
        }
        Setting::Transitions => ("Transitions", toggle(s.transitions)),
        Setting::Discoveries => ("Discoveries", toggle(s.discoveries)),
        Setting::DiscoveryInterval => (
            "Discovery interval",
            format!("{} sec", s.discovery_interval),
        ),
        Setting::Minimal => ("Minimal mode", toggle(s.minimal)),
        Setting::Reset => ("Reset to defaults", "Enter".into()),
    }
}

pub fn render(frame: &mut Frame, area: Rect, app: &App, index: usize) {
    let p = app.palette();
    let mut dialog = area.centered(Length(42), Length(30));
    // Keep the right side of the animation in view on larger terminals.
    if area.width >= 78 {
        dialog.x = area.x + 2;
    }
    frame.render_widget(Clear, dialog);
    frame.render_widget(
        Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(p.line)
            .title(" Settings ".fg(p.accent).bold())
            .bg(p.paper),
        dialog,
    );
    if dialog.width < 40 || dialog.height < 15 {
        if dialog.height >= 3 {
            frame.render_widget(
                Line::from("Esc to close").fg(p.text),
                Rect::new(
                    dialog.x + 1,
                    dialog.y + 1,
                    dialog.width.saturating_sub(2),
                    1,
                ),
            );
        }
        return;
    }
    let line = |y| Rect::new(dialog.x + 2, dialog.y + y, dialog.width - 4, 1);
    if app.confirming_reset {
        let mid = dialog.height / 2;
        frame.render_widget(
            Line::from("Reset all settings?")
                .bold()
                .fg(p.strong)
                .centered(),
            line(mid - 3),
        );
        frame.render_widget(
            Line::from("Wander and audio will turn off.")
                .fg(p.text)
                .centered(),
            line(mid - 1),
        );
        frame.render_widget(
            Line::from("Your favorites will stay saved.")
                .fg(p.text)
                .centered(),
            line(mid),
        );
        frame.render_widget(
            Line::from(vec![
                "Enter ".fg(p.accent).bold(),
                "Reset     ".fg(p.text),
                "Esc ".fg(p.accent).bold(),
                "Cancel".fg(p.text),
            ])
            .centered(),
            line(mid + 3),
        );
        return;
    }
    let capacity = (dialog.height - 4) as usize;
    let count = Setting::ROWS.len();
    let first = index
        .saturating_sub(capacity / 2)
        .min(count.saturating_sub(capacity));
    let spacious = capacity >= count + 5;
    let padding = u16::from(capacity >= count + 7);
    if capacity < count {
        let position = format!(" {} / {count} ", index + 1);
        frame.render_widget(Line::from(position).right_aligned().fg(p.muted), line(0));
    }
    let mut y = 1 + padding;
    for (i, &row) in Setting::ROWS.iter().enumerate().skip(first).take(capacity) {
        if spacious
            && matches!(
                row,
                Setting::Music
                    | Setting::Weather
                    | Setting::Wander
                    | Setting::Discoveries
                    | Setting::Reset
            )
        {
            y += 1;
        }
        let rect = line(y);
        y += 1;
        let (name, mut value) = value(app, row);
        let active = i == index;
        let disabled = !cfg!(feature = "audio") && row.audio_control();
        if disabled {
            value = "Unavailable".into();
        }
        let color = if disabled {
            p.muted
        } else if active {
            p.accent
        } else {
            p.text
        };
        if active {
            frame.render_widget(Block::new().bg(p.focus), rect);
        }
        let label = if active {
            format!(" › {name}").fg(p.strong).bold()
        } else {
            format!("   {name}").fg(p.text)
        };
        frame.render_widget(label, rect);
        let suffix = if active && !disabled && row != Setting::Reset {
            format!("‹ {value} › ")
        } else {
            format!("{value}   ")
        };
        frame.render_widget(Line::from(suffix.fg(color)).right_aligned(), rect);
    }
    let hint = match Setting::ROWS[index] {
        Setting::Audio => "Switches off generative music",
        #[cfg(feature = "audio")]
        Setting::Music => crate::audio::music::ensemble(app.scene().info.id).name,
        #[cfg(not(feature = "audio"))]
        Setting::Music => "Audio unavailable in this build",
        Setting::MusicVolume => "Independent of ambience volume",
        Setting::Density => "Space between musical phrases",
        Setting::Adaptive => "Follow weather and time of day",
        Setting::Volume
            if !app.settings.audio.enabled || app.settings.audio.source != Source::Ambience =>
        {
            "Ambient audio is off"
        }
        Setting::Volume => "Adjust in steps of 5%",
        Setting::WeatherSounds => "Match sound to the weather",
        Setting::Weather => "Applies to all postcards",
        Setting::Lighting => "Auto follows the local clock",
        Setting::Season => "Auto follows the local calendar",
        Setting::Theme => "Changes the interface palette",
        Setting::Wander if app.settings.wander => "Starts when you close Settings",
        Setting::Wander => "Play postcards in rotation",
        Setting::Interval => "Time between postcards in Wander",
        Setting::Transitions => "Fade between postcards",
        Setting::Discoveries if app.settings.minimal => "Hidden in minimal mode",
        Setting::Discoveries => "Show one local insight at a time",
        Setting::DiscoveryInterval => "Time between local insights",
        Setting::Minimal => "Hide extra postcard information",
        Setting::Reset => "Press Enter to review before reset",
    };
    let hint = app.notice.as_ref().map_or(hint, |(text, _)| text.as_str());
    frame.render_widget(
        Line::from(hint).centered().fg(p.muted),
        line(dialog.height - 3 - padding),
    );
    frame.render_widget(
        Line::from(vec![
            "↑↓ ".fg(p.accent),
            "Move   ".fg(p.text),
            "←→ ".fg(p.accent),
            "Change   ".fg(p.text),
            "Esc ".fg(p.accent),
            "Done".fg(p.text),
        ])
        .centered(),
        line(dialog.height - 2),
    );
}
