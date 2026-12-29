use ratatui::{
    Frame,
    layout::{Constraint::*, Layout, Margin, Rect},
    style::Stylize,
    text::Line,
    widgets::{Block, Borders, Paragraph, Wrap},
};

use crate::{
    app::{App, Panel},
    scenes::{COUNTRIES, DESTINATIONS},
    theme::*,
};

pub fn render(frame: &mut Frame, area: Rect, app: &App) -> u16 {
    let p = app.palette();
    let destinations = app.panel == Panel::Destinations;
    frame.render_widget(Block::new().bg(p.paper), area);
    let inner = area.inner(Margin::new(0, 1));
    let [mut left, right] = Layout::horizontal([
        Length(if area.width < 48 {
            19
        } else {
            (area.width / 4).clamp(21, 26)
        }),
        Fill(1),
    ])
    .areas(inner);
    // Give the destination list the full height when there is no room for padding.
    if usize::from(left.height) <= DESTINATIONS.len() {
        left.y = area.y;
        left.height = area.height;
    }
    frame.render_widget(
        Block::new().borders(Borders::RIGHT).border_style(p.line),
        left,
    );
    let compact = right.width < 25;
    for (panel, title, focused) in [
        (left, "Destinations", destinations),
        (right, "Postcards", !destinations),
    ] {
        frame.render_widget(
            (if compact && panel == right {
                title.to_owned()
            } else {
                format!(" {title} ")
            })
            .bold()
            .fg(if focused { p.accent } else { p.muted }),
            Rect::new(
                panel.x + u16::from(!compact || panel == left),
                area.y,
                panel.width - 2,
                1,
            ),
        );
    }
    let mut right = right;
    if !app.settings.minimal {
        let native = Line::from(app.scene().info.local)
            .fg(p.strong)
            .right_aligned();
        if native.width() + 11 + usize::from(!compact) <= right.width.into() {
            frame.render_widget(native, Rect::new(right.x + 10, area.y, right.width - 11, 1));
        } else {
            frame.render_widget(
                native.left_aligned(),
                Rect::new(right.x, right.y, right.width, 1),
            );
            right.y += 1;
            right.height -= 1;
        }
    }
    let spacing = if left.height as usize >= COUNTRIES.len() * 2 {
        2
    } else {
        1
    };
    let start = u16::from(left.height >= 10);
    let capacity = (left.height - start).div_ceil(spacing) as usize;
    let first = app.destination_row().saturating_sub(capacity - 1);
    for (row, &index) in DESTINATIONS.iter().skip(first).take(capacity).enumerate() {
        let country = &COUNTRIES[index];
        let rect = Rect::new(
            left.x,
            left.y + start + row as u16 * spacing,
            left.width - 1,
            1,
        );
        let selected = index == app.country_index;
        let mut line = Line::from(vec![
            if selected && destinations {
                "›".fg(p.accent)
            } else {
                " ".into()
            },
            if rect.width >= 20 {
                " ".into()
            } else {
                "".into()
            },
            country.flag.into(),
            " ".into(),
            country.name.into(),
        ]);
        let count = country.scenes.len().to_string();
        let gap = (rect.width as usize)
            .saturating_sub(line.width() + count.len() + usize::from(rect.width >= 20));
        line.push_span(format!("{}{count}", " ".repeat(gap)).fg(p.muted));
        row_label(&p, frame, rect, line, selected, destinations);
    }

    let right = right.inner(Margin::new(
        u16::from(right.width >= 26),
        u16::from(right.height >= 18),
    ));
    let scenes = app.country().scenes;
    let spacious = right.height >= 16;
    let stride = if spacious { 2 } else { 1 };
    let visible = scenes
        .len()
        .min(((right.height - 6) / stride).max(1) as usize);
    let first = app.scene_index.saturating_sub(visible - 1);
    let insight = Paragraph::new(app.discovery().unwrap_or_default())
        .wrap(Wrap { trim: true })
        .fg(p.text);
    let lines = super::discovery_lines(app, right.width);
    let [art, greeting, description, list] = Layout::vertical([
        Fill(1),
        Length(u16::from(!app.settings.minimal)),
        Length(lines),
        Length(visible as u16 * stride),
    ])
    .areas(right);
    app.render_scene(frame, art);
    if !app.settings.minimal {
        frame.render_widget(super::greeting(app, right.width.into()), greeting);
        frame.render_widget(insight, description);
    }
    for (row, scene) in scenes.iter().skip(first).take(visible).enumerate() {
        let rect = Rect::new(
            list.x,
            list.y + (row as u16 + 1) * stride - 1,
            list.width,
            1,
        );
        let selected = first + row == app.scene_index;
        let marker = match (selected, destinations) {
            (true, false) => "› ".fg(p.accent),
            (true, true) => "· ".fg(p.accent),
            _ => "  ".into(),
        };
        let mut line = Line::from(vec![marker, scene.info.title.into()]);
        if app.saved((app.country_index, first + row)) {
            line.push_span(" ★".fg(p.accent));
        }
        let view = scene.info.viewpoint.fg(p.muted);
        let gap = (rect.width as usize).saturating_sub(line.width() + view.width() + 1);
        if gap >= 2 {
            line.push_span(" ".repeat(gap));
            line.push_span(view);
        }
        row_label(&p, frame, rect, line, selected, !destinations);
    }
    art.width
}

fn row_label(
    p: &Palette,
    frame: &mut Frame,
    rect: Rect,
    line: Line,
    selected: bool,
    focused: bool,
) {
    if selected {
        frame.render_widget(
            Block::new().bg(if focused { p.focus } else { p.surface }),
            rect,
        );
        frame.render_widget(line.fg(p.strong).bold(), rect);
    } else {
        frame.render_widget(line.fg(p.text), rect);
    }
}
