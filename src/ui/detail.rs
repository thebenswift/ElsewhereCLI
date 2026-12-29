use ratatui::{
    Frame,
    layout::{Constraint::*, Layout, Margin, Rect},
    style::Stylize,
    text::Line,
    widgets::{Block, BorderType, Paragraph, Wrap},
};

use crate::app::App;

pub fn render(frame: &mut Frame, area: Rect, app: &App) -> u16 {
    let p = app.palette();
    let scene = app.scene();
    let info = &scene.info;
    let mut title = Line::from(format!(" {} ", info.title).fg(p.strong).bold());
    if !app.settings.minimal {
        title.push_span(format!("{} ", info.local).fg(p.accent));
    }
    frame.render_widget(
        Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(p.line)
            .bg(p.paper)
            .title(title),
        area,
    );
    let body = area.inner(Margin::new(1, 1));
    let width = (body.width - 2).min(76);
    let story = Paragraph::new(info.story)
        .wrap(Wrap { trim: true })
        .fg(p.text);
    let caption = Paragraph::new(app.discovery().unwrap_or(info.caption))
        .wrap(Wrap { trim: true })
        .italic()
        .fg(p.muted);
    let lines = if app.settings.minimal {
        0
    } else {
        story.line_count(width) as u16
    };
    let caption_lines = super::discovery_lines(app, width).max(caption.line_count(width) as u16);
    let gap = u16::from(body.height >= lines + caption_lines + 13);
    let show_caption = !app.settings.minimal && body.height >= lines + caption_lines + 4;
    let [art, place, bio, description, action] = Layout::vertical([
        Fill(1),
        Length(1),
        Length(lines),
        Length(if show_caption { caption_lines } else { 0 }),
        Length(1),
    ])
    .spacing(gap)
    .areas(body);
    app.render_scene(frame, art);
    let column = |rect: Rect| Rect {
        x: rect.x + (rect.width - width) / 2,
        width,
        ..rect
    };
    let place_name = if info.city == app.country().name {
        info.city.to_owned()
    } else {
        format!("{}, {}", info.city, app.country().name)
    };
    let mut location = Line::from(place_name.fg(p.strong).bold());
    let viewpoint = format!("{}  ·  ", info.viewpoint).fg(p.accent);
    let greeting = super::greeting(app, (width as usize).saturating_sub(location.width() + 2));
    let available = if app.settings.minimal {
        width as usize
    } else {
        (width as usize).saturating_sub(greeting.width() + 2)
    };
    if location.width() > available {
        location = Line::from(info.city.fg(p.strong).bold());
    }
    if location.width() + viewpoint.width() <= available {
        location.spans.insert(0, viewpoint);
    }
    if !app.settings.minimal && location.width() <= available {
        frame.render_widget(greeting.right_aligned(), column(place));
    }
    frame.render_widget(location, column(place));
    frame.render_widget(story, column(bio));
    frame.render_widget(caption, column(description));
    frame.render_widget(
        Line::from(vec![
            " ▶ Play Fullscreen ".bg(p.accent).fg(p.bg).bold(),
            "  Enter".fg(p.muted),
        ]),
        column(action),
    );
    art.width
}
