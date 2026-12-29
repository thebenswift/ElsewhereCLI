mod app;
#[cfg(feature = "audio")]
mod audio;
mod cli;
mod event;
mod preferences;
mod scenes;
mod theme;
mod ui;

use std::{io, time::Instant};

use app::Message;

fn main() -> io::Result<()> {
    let dir = preferences::directory();
    let args = std::env::args().skip(1).collect();
    let Some(mut app) = cli::start(args, dir.as_deref(), &mut io::stdout())? else {
        return Ok(());
    };
    ratatui::run(|terminal| -> io::Result<()> {
        #[cfg(feature = "audio")]
        let mut player = audio::Player::default();
        let mut last = Instant::now();
        let mut next_frame = Instant::now() + event::FRAME;
        while !app.quit {
            let mut width = 0;
            terminal.draw(|frame| {
                width = ui::render(frame, &app);
            })?;
            #[cfg(feature = "audio")]
            player.update(&mut app, width);
            // While motion is suspended we can sleep until a key or resize arrives.
            let deadline = (!app.animation.paused && !app.help).then_some(next_frame);
            let input = event::read_until(deadline)?;
            let now = Instant::now();
            app.advance(now - last);
            last = now;
            if let Some(message) = input {
                app.update(message);
            }
            if !app.help && !app.animation.paused {
                app.utc = time::OffsetDateTime::now_utc();
            }
            if deadline.is_none() {
                next_frame = Instant::now() + event::FRAME;
            } else if Instant::now() >= next_frame {
                app.update(Message::Tick);
                next_frame += event::FRAME;
                // Don't race through missed frames after a slow resize or system sleep.
                if next_frame <= Instant::now() {
                    next_frame = Instant::now() + event::FRAME;
                }
            }
        }
        Ok(())
    })?;
    app.state.last = app.scene().info.id.into();
    if let Some(dir) = dir {
        app.state.save(&dir)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
