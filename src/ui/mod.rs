mod detail;
mod explore;
mod immersive;
mod settings;

use ratatui::{
    Frame,
    layout::{Constraint::*, Layout, Margin, Rect},
    style::Stylize,
    text::{Line, Span},
    widgets::{Block, Clear, Paragraph},
};

use crate::{
    app::{App, Screen},
    theme::*,
};

fn greeting(app: &App, width: usize) -> Line<'static> {
    let (native, meaning) = app.greeting();
    let mut line = Line::from(native.fg(app.palette().accent));
    if meaning.is_empty() {
        return line;
    }
    let gloss = format!("  ·  {meaning}").fg(app.palette().muted);
    if line.width() + gloss.width() <= width {
        line.push_span(gloss);
    }
    line
}

// Reserve the same space for every discovery so rotation never resizes the art.
fn discovery_lines(app: &App, width: u16) -> u16 {
    if app.discovery().is_none() {
        return 0;
    }
    app.scene()
        .info
        .discoveries
        .iter()
        .map(|&text| {
            Paragraph::new(text)
                .wrap(ratatui::widgets::Wrap { trim: true })
                .line_count(width) as u16
        })
        .max()
        .unwrap_or(0)
}

// Return the actual postcard width for effects tied to on-screen motion.
pub fn render(frame: &mut Frame, app: &App) -> u16 {
    let width;
    let p = app.palette();
    let area = frame.area();
    frame.render_widget(Block::new().bg(p.bg).fg(p.text), area);

    if app.screen == Screen::Immersive {
        width = area.width;
        immersive::render(frame, area, app);
    } else if area.width < 42 || area.height < 15 {
        width = 0;
        frame.render_widget(
            Paragraph::new("Elsewhere\nResize to 42 × 15")
                .centered()
                .fg(p.accent),
            area.centered(Length(22), Length(2)),
        );
    } else {
        let page = area.inner(Margin::new(
            u16::from(area.width >= 80),
            u16::from(area.height >= 28),
        ));
        let bar = if page.height >= 24 { 2 } else { 1 };
        let [top, body, bottom] = Layout::vertical([Length(bar), Fill(1), Length(bar)]).areas(page);
        let title = vec![" ✦ ".fg(p.accent), "Elsewhere".bold().fg(p.strong)];
        frame.render_widget(Line::from(title), top);
        let status = status(app, page.width.saturating_sub(14));
        frame.render_widget(
            Line::from(format!("{status} ")).fg(p.muted).right_aligned(),
            top,
        );
        let save = if app.saved(app.place()) {
            "Unsave"
        } else {
            "Save"
        };
        let hints = match app.screen {
            Screen::Explore => {
                width = explore::render(frame, body, app);
                let action = if app.panel == crate::app::Panel::Destinations {
                    "Select"
                } else {
                    "Open"
                };
                if page.width < 50 {
                    vec![("↑↓", "Move"), ("Enter", action)]
                } else {
                    vec![
                        ("↑↓", "Browse"),
                        ("Enter", action),
                        ("w", "Wander"),
                        ("f", "Play"),
                        ("s", save),
                        (
                            "Space",
                            if app.animation.paused {
                                "Resume"
                            } else {
                                "Pause"
                            },
                        ),
                    ]
                }
            }
            Screen::Detail => {
                width = detail::render(frame, body, app);
                vec![
                    ("Esc", "Back"),
                    ("s", save),
                    ("w", "Wander"),
                    ("r", "Random"),
                ]
            }
            Screen::Immersive => unreachable!(),
        };
        if app.menu.is_none() && !app.help {
            footer(&p, frame, bottom.rows().next_back().unwrap(), &hints);
        }
    }
    if let Some(index) = app.menu {
        settings::render(frame, area, app, index);
    } else if app.help {
        shortcuts(&p, frame, area);
    }
    if app.settings.theme == crate::preferences::Theme::Monochrome {
        for cell in &mut frame.buffer_mut().content {
            cell.fg = gray(cell.fg);
            cell.bg = gray(cell.bg);
        }
    }
    width
}

pub fn status(app: &App, width: u16) -> String {
    let local = app.local();
    let clock = format!("{:02}:{:02}", local.hour(), local.minute());
    if let Some((notice, _)) = &app.notice {
        return notice.clone();
    }
    let city = app.scene().info.city;
    let mut parts = vec![];
    if app.settings.minimal {
        return if app.animation.paused {
            "Paused".into()
        } else {
            String::new()
        };
    }
    if app.animation.paused {
        parts.push("Paused".to_owned());
    }
    if app.saved(app.place()) {
        parts.push("★".into());
    }
    if app.settings.audio.enabled && width >= 54 {
        parts.push(format!(
            "{:?} {}%",
            app.settings.audio.source,
            app.settings.level()
        ));
    }
    if width >= 72 {
        parts.push(format!("{:?}", app.air(app.place()).season));
    }
    if width >= 54 {
        parts.push(format!(
            "{}  ·  {:?}",
            app.air(app.place()).label(),
            app.settings.weather
        ));
    }
    let place_time = format!("{city}  {clock}");
    parts.push(place_time.clone());
    let result = parts.join("   ");
    if result.chars().count() > width as usize {
        if app.animation.paused {
            format!("Paused  {clock}")
        } else if place_time.len() <= width.into() {
            place_time
        } else {
            clock
        }
    } else {
        result
    }
}

fn footer(p: &Palette, frame: &mut Frame, area: Rect, keys: &[(&str, &str)]) {
    let mut left = Line::default();
    if area.width < 54 {
        let mut compact = Line::default();
        for &(key, action) in keys.iter().take(2) {
            compact.push_span(format!("{key} ").fg(p.accent).bold());
            compact.push_span(format!("{action}  ").fg(p.muted));
        }
        frame.render_widget(compact, area);
        frame.render_widget(
            Line::from(vec![
                ", ".fg(p.accent).bold(),
                "Settings  ".fg(p.text),
                "? ".fg(p.accent),
                "Help".fg(p.muted),
            ])
            .right_aligned(),
            area,
        );
        return;
    }
    let end = Line::from(vec![
        ", ".fg(p.accent).bold(),
        "Settings   ".fg(p.text),
        "? ".fg(p.strong),
        "Help   ".fg(p.muted),
        "q ".fg(p.strong),
        "Quit ".fg(p.muted),
    ]);
    for &(key, action) in keys {
        if left.width() + key.chars().count() + action.len() + 4 + end.width() > area.width as usize
        {
            break;
        }
        left.push_span(format!(" {key} ").fg(p.accent).bold());
        left.push_span(format!("{action}  ").fg(p.muted));
    }
    frame.render_widget(left, area);
    frame.render_widget(end.right_aligned(), area);
}

fn shortcuts(p: &Palette, frame: &mut Frame, area: Rect) {
    let keys = [
        ("↑ ↓  j k", "Browse postcards"),
        ("← →  Tab", "Switch panels / scene"),
        ("Enter  f", "Open / fullscreen"),
        ("w   [ ]", "Wander / faster / slower"),
        ("Space  h", "Pause / hide header"),
        ("s   v", "Save / browse favorites"),
        ("r   d", "Random / daily postcard"),
        ("e   l", "Weather / lighting"),
        ("a   t", "Season / theme"),
        ("m   - +", "Audio on/off / volume"),
        (",   Esc", "Settings / go back"),
        ("?   q", "Close help / quit"),
    ];
    let dialog = area.centered(Length(46), Length(16));
    frame.render_widget(Clear, dialog);
    frame.render_widget(
        Block::bordered()
            .border_type(ratatui::widgets::BorderType::Rounded)
            .border_style(p.line)
            .title(" Keyboard shortcuts ".fg(p.accent).bold())
            .fg(p.strong)
            .bg(p.paper),
        dialog,
    );
    let rows = keys
        .into_iter()
        .map(|(key, label)| {
            Line::from(vec![
                Span::styled(format!("{key:12}"), p.accent),
                label.fg(p.text),
            ])
        })
        .collect::<Vec<_>>();
    frame.render_widget(
        Paragraph::new(rows),
        dialog.inner(Margin::new(
            if dialog.width >= 46 { 4 } else { 2 },
            if dialog.height >= 16 { 2 } else { 1 },
        )),
    );
}
