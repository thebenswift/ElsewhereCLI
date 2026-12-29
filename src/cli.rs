use crate::{
    app::{App, Screen},
    preferences::{Settings, Source, State},
    scenes::{self, find, places},
};
use std::{
    io::{self, Write},
    path::Path,
};

const HELP: &str = "Elsewhere  ·  A little window into the world

Usage: elsewhere [place] [options]
  --list                    Print available places
  --random | --daily        Open a surprise or today's postcard
  --favorites               Browse saved scenes with the arrow keys
  --wander [--interval N]   Rotate every N seconds (default 180, minimum 5)
  --theme NAME              dark, light, monochrome, oled
  --weather NAME            clear, rain, fog, snow, storm (also --rain, etc.)
  --light NAME              auto, sunrise, day, sunset, night (also --sunrise, etc.)
  --season NAME             auto, spring, summer, autumn, winter
  --audio | --music | --mute  Choose ambience, generative music, or silence
  --music-volume N          Enable music at a level from 0 to 100
  --density NAME            sparse, balanced, full
  --no-adaptive             Ignore weather and light when composing
  --volume N                Set ambience level (0–100) and enable audio
  --no-transitions          Switch instantly
  -h, --help                Print this guide

Try elsewhere tokyo --rain or elsewhere fuji --sunrise
Press comma for Settings, ? for controls, Esc to go back, q to quit.";

struct Options {
    target: Option<String>,
    list: bool,
    favorites_only: bool,
}

pub fn start(
    args: Vec<String>,
    dir: Option<&Path>,
    output: &mut impl Write,
) -> io::Result<Option<App>> {
    if args.iter().any(|v| matches!(v.as_str(), "-h" | "--help")) {
        writeln!(output, "{HELP}")?;
        return Ok(None);
    }
    let state = dir.map(State::load).transpose()?.unwrap_or_default();
    let mut settings = match dir {
        Some(dir) => state.settings.with_config(dir)?,
        None => state.settings.clone(),
    };
    let options = parse(args, &mut settings).map_err(io::Error::other)?;
    if options.list {
        for (i, j) in places() {
            let country = &scenes::COUNTRIES[i];
            let info = &country.scenes[j].info;
            let saved = state.favorites.contains(info.id);
            if !options.favorites_only || saved {
                let marker = if saved { "★" } else { "" };
                writeln!(
                    output,
                    "{:12} {:12} {} {marker}",
                    info.id, country.name, info.title
                )?;
            }
        }
        return Ok(None);
    }
    launch(options, state, settings)
        .map(Some)
        .map_err(io::Error::other)
}

fn parse(args: Vec<String>, settings: &mut Settings) -> Result<Options, String> {
    let mut args = args.into_iter();
    let mut target = None;
    let mut list = false;
    let mut favorites_only = false;
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--list" => list = true,
            "--favorites" => favorites_only = true,
            "--wander" => settings.wander = true,
            "--interval" => {
                settings.interval = value()?
                    .parse()
                    .map_err(|_| "Use a whole number of seconds")?
            }
            "--theme" => settings.theme = value()?.parse()?,
            "--weather" => settings.weather = value()?.parse()?,
            "--season" => settings.season = value()?.parse()?,
            "--light" => settings.light = value()?.parse()?,
            "--audio" => settings.enable(Source::Ambience),
            "--music" => settings.enable(Source::Music),
            "--music-volume" => {
                settings.music.volume =
                    value()?.parse().map_err(|_| "Use a volume from 0 to 100")?;
                settings.enable(Source::Music);
            }
            "--music-style" => {
                if value()? != "traditional" {
                    return Err("Traditional is the only generative music style".into());
                }
            }
            "--density" => settings.music.density = value()?.parse()?,
            "--no-adaptive" => settings.music.adaptive = false,
            "--mute" => settings.audio.enabled = false,
            "--volume" => {
                settings.audio.volume =
                    value()?.parse().map_err(|_| "Use a volume from 0 to 100")?;
                settings.enable(Source::Ambience);
            }
            "--no-transitions" => settings.transitions = false,
            "--rain" | "--snow" | "--fog" | "--storm" | "--clear" => {
                settings.weather = arg[2..].parse()?
            }
            "--sunrise" | "--day" | "--night" | "--sunset" => settings.light = arg[2..].parse()?,
            "--random" | "--daily" => {
                if target.replace(arg).is_some() {
                    return Err("Choose one starting place".into());
                }
            }
            _ if arg.starts_with('-') => return Err(format!("Unknown option {arg}. Try --help")),
            _ => {
                if target.replace(arg.to_lowercase()).is_some() {
                    return Err("Choose one starting place".into());
                }
            }
        }
    }
    if settings.audio.volume > 100 || settings.music.volume > 100 {
        return Err("Use a volume from 0 to 100".into());
    }
    if !cfg!(feature = "audio") && settings.audio.enabled {
        return Err(
            "Audio support is disabled in this build. Use --mute or rebuild with --features audio"
                .into(),
        );
    }
    if settings.interval < 5 {
        return Err("Wander interval must be at least 5 seconds".into());
    }
    Ok(Options {
        target,
        list,
        favorites_only,
    })
}

fn launch(options: Options, state: State, settings: Settings) -> Result<App, String> {
    let mut app = App::new(state, settings);
    app.favorites_only = options.favorites_only;
    let pool: Vec<_> = places().filter(|&p| app.allowed(p)).collect();
    if pool.is_empty() {
        return Err("No favorites yet. Press s on a postcard to save it.".into());
    }
    if options.target.is_some() || app.settings.wander || app.favorites_only {
        let p = match options.target.as_deref() {
            Some("--daily") => app.daily(&pool),
            Some("--random") => pool[getrandom::u32().unwrap_or_default() as usize % pool.len()],
            Some(id) => find(id)
                .filter(|p| pool.contains(p))
                .ok_or_else(|| format!("Unavailable place '{id}'. Try --list"))?,
            None => {
                if pool.contains(&app.place()) {
                    app.place()
                } else {
                    pool[0]
                }
            }
        };
        (app.country_index, app.scene_index) = p;
        app.screen = Screen::Immersive;
    }
    Ok(app)
}
