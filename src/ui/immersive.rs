use ratatui::{
    Frame,
    layout::Rect,
    style::Stylize,
    text::Line,
    widgets::{Block, Clear},
};

use crate::app::App;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let p = app.palette();
    let scene = app.scene();
    if area.is_empty() || area.height < 5 {
        app.render_scene(frame, area);
        return;
    }

    app.render_scene(
        frame,
        Rect::new(area.x, area.y + 1, area.width, area.height - 1),
    );
    if app.hide_header || (app.settings.wander && app.idle.as_secs() >= 4) {
        // Extend the sky through the header row without shifting the scene.
        let buf = frame.buffer_mut();
        for x in area.left()..area.right() {
            let bg = buf[(x, area.y + 1)].bg;
            buf[(x, area.y)].set_bg(bg);
        }
        return;
    }

    let bar = Rect::new(area.x, area.y, area.width, 1);
    frame.render_widget(Clear, bar);
    frame.render_widget(Block::new().bg(p.bg), bar);
    let status = if app.animation.paused {
        "Ⅱ PAUSED".to_string()
    } else if app.settings.wander {
        format!(
            "{}Wander  {}s",
            if app.favorites_only { "★ " } else { "" },
            app.settings.interval
        )
    } else if app.favorites_only {
        "★ Favorites".into()
    } else {
        "● LIVE".into()
    };
    let mut right = Line::from(vec![status.fg(p.accent), "   Esc ".fg(p.strong)]);
    if bar.width >= 42 {
        right.spans.insert(1, "   , Settings".fg(p.text));
    }
    if bar.width >= 66 || app.notice.is_some() {
        let detail = super::status(app, bar.width.saturating_sub(right.width() as u16 + 24));
        right.spans.insert(0, format!("{detail}   ").fg(p.muted));
    }
    let left = Rect::new(
        bar.x,
        bar.y,
        bar.width.saturating_sub(right.width() as u16 + 1),
        1,
    );
    let mut title = Line::from(vec![
        " ✦ ".fg(p.accent),
        "Elsewhere".bold().fg(p.strong),
        "  ".into(),
    ]);
    if left.width < 32 {
        title = Line::from(" ");
    }
    title.push_span(scene.info.title.fg(p.text));
    let viewpoint = format!("  ·  {}", scene.info.viewpoint).fg(p.muted);
    if title.width() + viewpoint.width() <= left.width.into() {
        title.push_span(viewpoint);
    }
    frame.render_widget(title, left);
    frame.render_widget(right.right_aligned(), bar);
}
