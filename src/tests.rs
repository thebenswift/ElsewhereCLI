use ratatui::{Terminal, backend::TestBackend, buffer::Buffer};

use crate::{
    app::{App, Message::*, Panel, Screen, Setting},
    scenes::COUNTRIES,
    ui,
};

fn draw(app: &App, w: u16, h: u16) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
    terminal
        .draw(|frame| {
            ui::render(frame, app);
        })
        .unwrap();
    terminal.backend().buffer().clone()
}

fn text(buffer: &Buffer) -> String {
    buffer.content().iter().map(|cell| cell.symbol()).collect()
}

#[test]
fn navigation_wraps_and_preserves_the_route_back() {
    let mut app = start("great-wall");
    app.update(Back);
    app.update(Previous);
    assert_eq!(app.country().name, "Vietnam");
    app.update(Select);
    assert_eq!(app.panel, Panel::Scenes);
    app.update(Previous);
    assert_eq!(app.scene().info.title, "Hoi An Lanterns");
    app.update(Select);
    assert_eq!(app.screen, Screen::Detail);
    app.update(Select);
    assert_eq!(app.screen, Screen::Immersive);
    app.update(Back);
    assert_eq!(app.screen, Screen::Detail);
    app.update(Back);
    assert_eq!(app.screen, Screen::Explore);
    assert_eq!(app.scene_index, 1);
    app.update(Switch);
    app.update(Next);
    assert_eq!(app.scene_index, 0);
    app.update(Play);
    app.update(Back);
    assert_eq!(app.screen, Screen::Explore);
}

#[test]
fn help_is_modal_and_preserves_pause() {
    let mut app = App::default();
    app.update(Play);
    app.update(Pause);
    app.update(Help);
    app.update(Random);
    app.update(Tick);
    assert!(text(&draw(&app, 80, 24)).contains("Keyboard shortcuts"));
    app.update(Back);
    assert!(!app.help);
    assert!(app.animation.paused);
    assert_eq!(app.scene_index, 0);
    assert_eq!(app.country_index, 0);
    assert_eq!(app.screen, Screen::Immersive);
    app.update(Pause);
    app.update(Tick);
    assert_eq!(app.animation.frame, 1);
}

#[test]
fn random_always_changes_the_selected_scene() {
    let mut app = App::default();
    for _ in 0..16 {
        let current = app.scene().info.title;
        app.update(Random);
        assert_ne!(current, app.scene().info.title);
        assert_eq!(app.panel, Panel::Scenes);
    }
}

#[test]
fn all_postcards_animate_pause_and_hide_the_header() {
    let mut app = App::default();
    app.update(Play);
    for (i, country) in COUNTRIES.iter().enumerate() {
        app.country_index = i;
        for j in 0..country.scenes.len() {
            app.scene_index = j;
            let live = draw(&app, 80, 24);
            assert!(text(&live).contains("LIVE"));
            app.update(Header);
            let hidden = draw(&app, 80, 24);
            assert!(!text(&hidden).contains("Elsewhere"));
            assert_eq!(&live.content()[80..], &hidden.content()[80..]);
            for _ in 0..36 {
                app.update(Tick);
            }
            app.update(Pause);
            let paused = draw(&app, 80, 24);
            assert_ne!(hidden, paused);
            app.update(Tick);
            assert_eq!(paused, draw(&app, 80, 24));
            app.update(Header);
            assert!(text(&draw(&app, 80, 24)).contains("PAUSED"));
            app.update(Pause);
        }
    }
}

#[test]
fn responsive_screens_keep_titles_and_actions_visible() {
    let mut app = App::default();
    for (i, country) in COUNTRIES.iter().enumerate() {
        app.country_index = i;
        for (j, scene) in country.scenes.iter().enumerate() {
            app.scene_index = j;
            for (w, h) in [
                (1, 1),
                (20, 8),
                (42, 15),
                (48, 18),
                (80, 24),
                (120, 40),
                (160, 52),
            ] {
                for screen in [Screen::Explore, Screen::Detail, Screen::Immersive] {
                    app.screen = screen;
                    let screen_text = text(&draw(&app, w, h));
                    if w >= 42 && screen != Screen::Immersive {
                        assert!(screen_text.contains(scene.info.title), "{w}×{h} {screen:?}");
                        if screen == Screen::Detail {
                            assert!(screen_text.contains("Play Fullscreen"));
                            assert!(screen_text.contains(scene.info.city));
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn explore_fits_flags_and_counts_and_uses_the_terminal_width() {
    let app = App::default();
    for (width, height, margin) in [(42, 15, 0), (80, 24, 1), (180, 50, 1)] {
        let buffer = draw(&app, width, height);
        let rows: Vec<String> = buffer
            .content()
            .chunks(width as usize)
            .map(|row| row.iter().map(|cell| cell.symbol()).collect())
            .collect();
        let y = rows
            .iter()
            .position(|row| row.contains("Destinations"))
            .unwrap();
        let border = &rows[y];
        assert_eq!(border.find("Destinations"), Some(margin + 2));
        assert!(border.contains("Postcards"));
        assert_eq!(
            buffer[(width - 1 - margin as u16, y as u16)].bg,
            app.palette().paper
        );
        // The compact browser scrolls to reveal the last destination.
        let visible = COUNTRIES.len() - usize::from(width == 42);
        for &index in crate::scenes::DESTINATIONS.iter().take(visible) {
            let entry = &COUNTRIES[index];
            let (flag, name) = (entry.flag, entry.name);
            let row = rows
                .iter()
                .find(|row| row.contains(flag))
                .unwrap_or_else(|| panic!("Missing {name} at {width}×{height}: {rows:?}"));
            let country = row.split('│').next().unwrap();
            assert!(
                country.contains(name)
                    && country
                        .trim_end()
                        .ends_with(&entry.scenes.len().to_string())
            );
        }
        let names: Vec<_> = rows
            .iter()
            .filter_map(|row| {
                let label = row.split('│').next().unwrap();
                COUNTRIES
                    .iter()
                    .find(|entry| label.contains(entry.flag))
                    .map(|entry| entry.name)
            })
            .collect();
        assert_eq!(
            names,
            [
                "China",
                "Egypt",
                "England",
                "France",
                "Italy",
                "Japan",
                "Mexico",
                "Singapore",
                "South Korea",
                "Taiwan",
                "Thailand",
                "United States",
                "Vietnam"
            ][..visible]
        );
    }
}

#[test]
fn artwork_uses_only_printable_ascii_at_every_scale() {
    let mut app = App::default();
    for p in crate::scenes::places() {
        (app.country_index, app.scene_index) = p;
        let scene = app.scene();
        for (w, h) in [(24, 4), (74, 12), (120, 40), (128, 6), (12, 70)] {
            let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
            for tick in [0, 37, 601] {
                app.animation.frame = tick;
                terminal
                    .draw(|frame| app.render_scene(frame, frame.area()))
                    .unwrap();
                let art = text(terminal.backend().buffer());
                assert!(!art.trim().is_empty());
                assert!(
                    art.bytes().all(|b| (b' '..=b'~').contains(&b)),
                    "{}",
                    scene.info.title
                );
            }
        }
    }
}

#[test]
fn one_focus_marker_and_place_names_follow_the_selected_postcard() {
    let mut app = App::default();
    for (country_index, country) in COUNTRIES.iter().enumerate() {
        app.country_index = country_index;
        app.scene_index = 0;
        app.utc = time::OffsetDateTime::UNIX_EPOCH + time::Duration::hours(12 - country.utc_hours);
        app.panel = Panel::Destinations;
        let browser = text(&draw(&app, 120, 38));
        assert_eq!(browser.matches('›').count(), 1);
        app.update(Switch);
        for (index, scene) in country.scenes.iter().enumerate() {
            app.scene_index = index;
            let focused = text(&draw(&app, 120, 38));
            assert_eq!(focused.matches('›').count(), 1);
            assert!(focused.contains(&format!("› {}", scene.info.title)));
            assert!(focused.contains(scene.info.viewpoint));
            app.update(Select);
            assert!(
                text(&draw(&app, 120, 38)).contains(scene.info.viewpoint),
                "{} detail should show {}",
                scene.info.title,
                scene.info.viewpoint
            );
            app.update(Play);
            assert!(text(&draw(&app, 120, 38)).contains(scene.info.viewpoint));
            app.update(Back);
            app.update(Back);
        }
    }
}

#[test]
fn compact_browser_shows_all_titles_and_navigation() {
    let mut app = start("great-wall");
    app.update(Back);
    let mut countries: Vec<_> = COUNTRIES.iter().collect();
    countries.sort_unstable_by_key(|country| country.name);
    for country in countries {
        assert_eq!(app.country().name, country.name);
        let browser = text(&draw(&app, 42, 15));
        for scene in country.scenes {
            assert!(browser.contains(scene.info.title));
        }
        assert!(browser.contains("↑↓ Move"));
        assert!(browser.contains("Enter Select"));
        app.update(Select);
        for scene in country.scenes {
            let focused = text(&draw(&app, 42, 15));
            assert!(focused.contains(&format!("› {}", scene.info.title)));
            app.update(Next);
        }
        app.update(Back);
        app.update(Next);
    }
    assert_eq!(app.country().name, "China");
}

fn run_cli(
    args: &str,
    dir: Option<&std::path::Path>,
    output: &mut Vec<u8>,
) -> std::io::Result<Option<App>> {
    crate::cli::start(
        args.split_whitespace().map(String::from).collect(),
        dir,
        output,
    )
}

fn start(args: &str) -> App {
    run_cli(args, None, &mut Vec::new()).unwrap().unwrap()
}

#[test]
fn cli_checks_ids_and_keeps_overrides_temporary() {
    use crate::preferences;
    for p in crate::scenes::places() {
        let id = crate::scenes::scene(p).info.id;
        assert_eq!(start(id).place(), p);
    }
    let app = start("fuji --sunrise --season spring --rain --theme oled");
    assert_eq!(app.screen, Screen::Immersive);
    assert_eq!(app.settings.weather, preferences::Weather::Rain);
    assert_eq!(app.settings.light, preferences::Light::Sunrise);
    assert_eq!(app.settings.theme, preferences::Theme::Oled);
    assert_eq!(app.settings.season, preferences::Season::Spring);
    assert_eq!(app.state.settings.light, preferences::Light::Auto);
    for args in [
        "--favorites",
        "--interval 0",
        "--interval",
        "--weather wind",
        "--theme vivid",
        "--daily --random",
        "fuji tokyo",
        "missing",
    ] {
        assert!(run_cli(args, None, &mut Vec::new()).is_err(), "{args}");
    }
}

#[test]
fn help_skips_preferences_and_list_keeps_validation_and_favorites() {
    use crate::preferences::State;
    let dir =
        std::env::temp_dir().join(format!("elsewhere-commands-{}", getrandom::u64().unwrap()));
    let mut state = State::default();
    state.favorites.insert("fuji".into());
    state.save(&dir).unwrap();
    let mut output = Vec::new();
    let state_file = dir.join("state.toml");
    assert!(
        run_cli("--help", Some(&state_file), &mut output)
            .unwrap()
            .is_none()
    );
    assert!(String::from_utf8_lossy(&output).contains("Usage: elsewhere"));
    assert!(run_cli("--list", Some(&state_file), &mut Vec::new()).is_err());

    output.clear();
    assert!(
        run_cli("--list", Some(&dir), &mut output)
            .unwrap()
            .is_none()
    );
    let listing = String::from_utf8_lossy(&output);
    assert_eq!(listing.lines().count(), crate::scenes::places().count());
    assert!(
        listing
            .lines()
            .any(|line| line.starts_with("fuji ") && line.ends_with("★"))
    );

    output.clear();
    assert!(
        run_cli("--list --favorites", Some(&dir), &mut output)
            .unwrap()
            .is_none()
    );
    let listing = String::from_utf8_lossy(&output);
    assert_eq!(listing.lines().count(), 1);
    assert!(listing.starts_with("fuji ") && listing.trim_end().ends_with("★"));
    assert!(run_cli("--list --interval 0", Some(&dir), &mut Vec::new()).is_err());
    assert!(run_cli("--list --unknown", Some(&dir), &mut Vec::new()).is_err());
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn wander_hides_reveals_freezes_and_returns() {
    use std::time::Duration;
    let mut app = start("tokyo --wander --interval 5");
    let first = app.place();
    app.advance(Duration::from_secs(4));
    assert!(!text(&draw(&app, 80, 24)).contains("Wander"));
    app.update(Header);
    assert!(text(&draw(&app, 80, 24)).contains("Wander"));
    app.update(Pause);
    app.advance(Duration::from_secs(20));
    app.update(Pause);
    app.update(Help);
    app.advance(Duration::from_secs(20));
    app.update(Back);
    assert_eq!(first, app.place());
    app.advance(Duration::from_secs(1));
    assert_ne!(first, app.place());
    assert!(text(&draw(&app, 80, 24)).contains(app.scene().info.title));
    assert!(app.fade.is_some());
    for _ in 0..12 {
        app.update(Tick);
    }
    assert!(app.fade.is_none());
    app.update(Slower);
    assert_eq!(app.settings.interval, 10);
    app.update(Faster);
    assert_eq!(app.settings.interval, 5);
    app.update(Back);
    assert_eq!(app.screen, Screen::Explore);
    assert!(!app.settings.wander);
}

#[test]
fn favorites_filter_and_persistence() {
    use crate::preferences::{State, Theme as Style};
    let mut app = start("tokyo");
    app.update(Save);
    app.update(Next);
    app.update(Save);
    app.update(Next);
    app.update(Favorites);
    for _ in 0..5 {
        app.update(Random);
        assert!(app.saved(app.place()));
        assert_eq!(app.country().name, "Japan");
    }
    app.update(Save);
    assert!(app.saved(app.place()));
    app.update(Theme);
    app.state.last = app.scene().info.id.to_owned();
    let dir = std::env::temp_dir().join(format!("elsewhere-test-{}", getrandom::u64().unwrap()));
    app.state.save(&dir).unwrap();
    let state = State::load(&dir).unwrap();
    assert_eq!(state.settings.theme, Style::Light);
    assert_eq!(state.favorites.len(), 1);
    assert_eq!(
        run_cli("", Some(&dir), &mut Vec::new())
            .unwrap()
            .unwrap()
            .place(),
        app.place()
    );
    std::fs::remove_dir_all(dir).unwrap();
    app.update(Save);
    assert!(!app.favorites_only);
}

#[test]
fn startup_overrides_leave_saved_preferences_intact_across_restarts() {
    use crate::preferences::{Settings, State, Theme, Weather};
    let dir =
        std::env::temp_dir().join(format!("elsewhere-overrides-{}", getrandom::u64().unwrap()));
    let state = State {
        last: "fuji".into(),
        favorites: ["fuji".into()].into(),
        settings: Settings {
            theme: Theme::Oled,
            wander: true,
            ..Settings::default()
        },
        ..State::default()
    };
    state.save(&dir).unwrap();
    let config = dir.join("config.toml");
    let pinned = "theme='dark'\nwander=false\ninterval=42";
    std::fs::write(&config, pinned).unwrap();

    let launch = |args| run_cli(args, Some(&dir), &mut Vec::new()).unwrap().unwrap();
    let mut app = launch("fuji --theme monochrome --rain");
    assert_eq!(app.settings.theme, Theme::Monochrome);
    assert_eq!(app.settings.weather, Weather::Rain);
    assert_eq!(app.settings.interval, 42);
    assert!(!app.settings.wander);
    app.update(Back);
    app.state.save(&dir).unwrap();
    assert_eq!(State::load(&dir).unwrap().settings, state.settings);

    let mut app = launch("--rain");
    assert_eq!(app.settings.theme, Theme::Dark);
    app.update(Menu);
    select_row(&mut app, Setting::Theme);
    app.update(Select);
    assert_eq!(app.settings.theme, Theme::Light);
    app.state.save(&dir).unwrap();
    let saved = State::load(&dir).unwrap().settings;
    assert_eq!(saved.theme, Theme::Light);
    assert_eq!(saved.weather, Weather::Clear);
    assert_eq!(launch("").settings.theme, Theme::Dark);

    std::fs::remove_file(&config).unwrap();
    assert_eq!(launch("").settings, saved);
    std::fs::write(&config, pinned).unwrap();
    let mut app = launch("");
    let place = app.place();
    let discoveries = app.state.discovery_order.clone();
    app.update(Menu);
    select_row(&mut app, Setting::Reset);
    app.update(Select);
    app.update(Select);
    assert_eq!(app.settings, Settings::default());
    app.state.save(&dir).unwrap();
    let reopened = launch("");
    assert_eq!(reopened.settings.interval, 42);
    assert_eq!(reopened.state.settings, Settings::default());
    assert!(reopened.saved(place));
    assert_eq!(reopened.place(), place);
    assert_eq!(reopened.state.discovery_order, discoveries);
    assert_eq!(std::fs::read_to_string(config).unwrap(), pinned);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_clock_rollover_and_daily_selection() {
    let mut app = start("tokyo");
    app.utc = time::OffsetDateTime::UNIX_EPOCH + time::Duration::hours(15);
    assert_eq!((app.local().day(), app.local().hour()), (2, 0));
    app.country_index = 4;
    assert_eq!((app.local().day(), app.local().hour()), (1, 22));
    app.update(Daily);
    let daily = app.place();
    app.update(Random);
    app.update(Daily);
    assert_eq!(daily, app.place());
}

#[test]
fn every_scene_supports_weather_light_and_monochrome() {
    use crate::preferences::{Light, Theme as Style, Weather as Sky};
    use ratatui::style::Color;
    let mut app = start("taipei --night");
    app.update(Header);
    for p in crate::scenes::places() {
        (app.country_index, app.scene_index) = p;
        app.settings.weather = Sky::Clear;
        app.settings.light = Light::Night;
        let night = draw(&app, 64, 18);
        app.settings.light = Light::Day;
        let day = draw(&app, 64, 18);
        assert_ne!(night, day);
        for sky in [Sky::Rain, Sky::Snow, Sky::Fog, Sky::Storm] {
            app.settings.weather = sky;
            app.animation.frame = 92;
            assert_ne!(day, draw(&app, 64, 18));
            for (w, h) in [(1, 1), (20, 6), (80, 24)] {
                let art = draw(&app, w, h);
                assert!(text(&art).is_ascii());
            }
        }
    }
    app.settings.theme = Style::Monochrome;
    for cell in draw(&app, 80, 24).content() {
        for color in [cell.fg, cell.bg] {
            if let Color::Rgb(r, g, b) = color {
                assert!(r == g && g == b);
            }
        }
    }
}

#[test]
fn seasons_change_foliage_and_snow_without_changing_the_clock() {
    let mut app = start("fuji --season spring --sunrise");
    let clock = app.local();
    app.update(Header);
    let mut views = vec![];
    for _ in 0..4 {
        let view = draw(&app, 100, 32);
        assert!(!views.contains(&view));
        views.push(view);
        app.update(Season);
    }
    assert_eq!(app.local(), clock);
}

#[test]
fn transitions_blend_the_art_and_respect_instant_switches() {
    let mut app = start("tokyo --night");
    app.update(Header);
    let original = draw(&app, 80, 24);
    app.update(Next);
    assert_eq!(draw(&app, 80, 24), original);
    for _ in 0..6 {
        app.update(Tick);
    }
    let middle = draw(&app, 80, 24);
    assert_ne!(middle, original);
    app.update(Pause);
    assert!(app.fade.is_none());
    assert_ne!(middle, draw(&app, 80, 24));
    let mut instant = start("tokyo --no-transitions");
    instant.update(Next);
    assert!(instant.fade.is_none());
}

#[cfg(feature = "audio")]
#[test]
fn audio_is_opt_in_and_respects_pause_help_and_session_overrides() {
    let mut app = start("tokyo --audio --volume 30");
    assert!(!app.state.settings.audio.enabled);
    assert_eq!(app.state.settings.audio.volume, 40);
    let volume = |app: &App| crate::audio::synth::Mix::from_app(app, 80).volume;
    assert_eq!(volume(&app), 0.30);
    app.update(Pause);
    assert_eq!(volume(&app), 0.);
    app.update(Pause);
    app.update(Help);
    assert_eq!(volume(&app), 0.);
    app.update(Back);
    app.update(Louder);
    assert_eq!(volume(&app), 0.35);
    app.update(Audio);
    assert_eq!(volume(&app), 0.);
    app.update(Audio);
    assert!(app.state.settings.audio.enabled);
    for _ in 0..25 {
        app.update(Quieter);
    }
    assert_eq!(app.settings.audio.volume, 0);
    assert!(run_cli("--volume 101", None, &mut Vec::new()).is_err());
    assert!(!start("--audio --mute").settings.audio.enabled);
}

#[test]
fn menu_keeps_the_scene_and_previews_settings() {
    use crate::preferences::{Light, Season as TimeOfYear, Theme as Style, Weather as Sky};
    let mut app = start("fuji --wander --interval 5");
    let place = app.place();
    app.update(Menu);
    app.advance(std::time::Duration::from_secs(12));
    app.update(Tick);
    app.update(Random);
    assert_eq!(app.animation.frame, 1);
    assert_eq!(app.place(), place);
    assert!(app.settings.wander);
    select_row(&mut app, Setting::Theme);
    app.update(Focus(Panel::Destinations));
    assert_eq!(app.settings.theme, Style::Oled);
    app.update(Focus(Panel::Scenes));
    assert_eq!(app.settings.theme, Style::Dark);
    app.update(Previous);
    app.update(Select);
    assert_eq!(app.state.settings.season, TimeOfYear::Spring);
    app.update(Previous);
    app.update(Focus(Panel::Destinations));
    assert_eq!(app.state.settings.light, Light::Night);
    app.update(Previous);
    app.update(Focus(Panel::Scenes));
    assert_eq!(app.state.settings.weather, Sky::Rain);
    app.update(Back);
    assert!(app.menu.is_none());
    assert_eq!(app.screen, Screen::Immersive);
    assert_eq!(app.place(), place);
    app.advance(std::time::Duration::from_secs(5));
    assert_ne!(app.place(), place);
}

#[cfg(feature = "audio")]
#[test]
fn menu_adjusts_all_audio_controls_and_keeps_pause() {
    let mut app = App::default();
    app.update(Pause);
    app.update(Menu);
    app.update(Select);
    app.update(Next);
    app.update(Focus(Panel::Destinations));
    app.update(Next);
    app.update(Select);
    app.update(Menu);
    assert!(app.animation.paused);
    assert!(app.state.settings.audio.enabled);
    assert_eq!(app.state.settings.audio.volume, 35);
    assert!(!app.state.settings.audio.weather);
    assert_eq!(app.panel, Panel::Destinations);
}

#[test]
fn menu_fits_all_supported_views() {
    let mut app = App::default();
    for screen in [Screen::Explore, Screen::Detail, Screen::Immersive] {
        app.screen = screen;
        for (w, h) in [(42, 15), (80, 24), (120, 40)] {
            assert!(text(&draw(&app, w, h)).contains(", Settings"));
            app.update(Menu);
            let mut menu = text(&draw(&app, w, h));
            app.update(Previous);
            menu.push_str(&text(&draw(&app, w, h)));
            assert!(!menu.contains("Music style"));
            for label in [
                "Ambient audio",
                "Ambient volume",
                "Generative music",
                "Music volume",
                "Note density",
                "Adaptive music",
                "Weather sounds",
                "Time of day",
                "Season",
                "Theme",
                "Wander mode",
                "Rotation interval",
                "Transitions",
                "Discoveries",
                "Discovery interval",
                "Minimal mode",
                "Reset to defaults",
                "←→ Change",
                "Esc Done",
            ] {
                assert!(menu.contains(label), "{label} {screen:?} {w}");
            }
            app.update(Back);
            assert_eq!(app.screen, screen);
        }
    }
}

fn select_row(app: &mut App, target: Setting) {
    for _ in Setting::ROWS {
        if app.menu.map(|i| Setting::ROWS[i]) == Some(target) {
            return;
        }
        app.update(Next);
    }
    panic!("Missing menu row {target:?}");
}

#[test]
fn menu_starts_wander_on_close_and_controls_transitions() {
    use std::time::Duration;
    let mut app = App::default();
    app.update(Select);
    app.update(Select);
    assert_eq!(app.screen, Screen::Detail);
    app.update(Menu);
    select_row(&mut app, Setting::Wander);
    app.update(Select);
    select_row(&mut app, Setting::Interval);
    app.update(Focus(Panel::Scenes));
    assert_eq!(app.settings.interval, 300);
    for _ in 0..16 {
        app.update(Focus(Panel::Destinations));
    }
    assert_eq!(app.state.settings.interval, 5);
    select_row(&mut app, Setting::Transitions);
    app.update(Select);
    assert!(!app.state.settings.transitions);
    let first = app.place();
    app.advance(Duration::from_secs(30));
    assert_eq!(app.place(), first);
    app.update(Back);
    assert_eq!(app.screen, Screen::Immersive);
    app.advance(Duration::from_secs(4));
    assert_eq!(app.place(), first);
    app.advance(Duration::from_secs(1));
    assert_ne!(app.place(), first);
    assert!(app.fade.is_none());
    assert!(app.state.settings.wander);
    app.update(Menu);
    select_row(&mut app, Setting::Wander);
    app.update(Select);
    app.update(Menu);
    let second = app.place();
    app.advance(Duration::from_secs(20));
    assert_eq!(app.place(), second);
    app.update(Back);
    assert_eq!(app.screen, Screen::Detail);
    assert!(!app.state.settings.wander);
}

#[test]
fn reset_needs_confirmation_and_keeps_favorites() {
    let mut app = start("fuji --wander --interval 42 --no-transitions --theme oled --fog");
    app.update(Save);
    app.update(Season);
    app.update(Menu);
    select_row(&mut app, Setting::Reset);
    let original = app.settings.clone();
    let saved = app.state.settings.clone();
    let place = app.place();
    app.update(Focus(Panel::Scenes));
    assert!(!app.confirming_reset);
    app.update(Select);
    assert!(text(&draw(&app, 42, 15)).contains("Reset all settings?"));
    app.update(Back);
    assert!(!app.confirming_reset);
    assert_eq!(app.settings, original);
    assert_eq!(app.state.settings, saved);
    app.update(Select);
    app.update(Select);
    assert_eq!(app.settings, crate::preferences::Settings::default());
    assert_eq!(app.state.settings, app.settings);
    assert!(app.saved(place));
    assert_eq!(app.place(), place);
    assert!(text(&draw(&app, 42, 15)).contains("Defaults restored"));
}

#[cfg(feature = "audio")]
#[test]
fn music_menu_keeps_source_levels_and_settings_independent() {
    use crate::preferences::{Density, Source};
    let mut app = App::default();
    app.update(Menu);
    app.update(Select);
    assert_eq!(app.settings.audio.source, Source::Ambience);
    select_row(&mut app, Setting::Music);
    app.update(Select);
    assert!(app.settings.audio.enabled);
    assert_eq!(app.settings.audio.source, Source::Music);
    for row in [Setting::MusicVolume, Setting::Density, Setting::Adaptive] {
        select_row(&mut app, row);
        app.update(Select);
    }
    assert_eq!(app.settings.music.density, Density::Full);
    assert!(!app.settings.music.adaptive);
    assert_eq!(app.settings.level(), 35);
    app.update(Back);
    app.update(Quieter);
    app.update(Audio);
    assert!(!app.settings.audio.enabled);
    app.update(Audio);
    assert_eq!(app.settings.level(), 30);
    assert_eq!(app.settings.audio.volume, 40);
    app.update(Menu);
    select_row(&mut app, Setting::Audio);
    app.update(Select);
    assert!(app.settings.audio.enabled);
    assert_eq!(app.settings.audio.source, Source::Ambience);
    assert_eq!(app.settings.level(), 40);
    assert_eq!(app.settings.music, app.state.settings.music);
    assert_eq!(app.state.settings.audio.source, Source::Ambience);
}

#[cfg(feature = "audio")]
#[test]
fn music_cli_and_legacy_audio_config() {
    use crate::preferences::{Density, Source, State};
    let app = start(
        "hoian --music --music-volume 21 --music-style traditional --density sparse --no-adaptive",
    );
    assert_eq!(app.settings.audio.source, Source::Music);
    assert_eq!(app.settings.level(), 21);
    assert_eq!(app.settings.music.density, Density::Sparse);
    assert!(!app.settings.music.adaptive);
    assert!(!app.state.settings.audio.enabled);
    assert!(run_cli("--music-volume 101", None, &mut Vec::new()).is_err());
    for style in ["lofi", "ambient", "minimal"] {
        assert!(run_cli(&format!("--music-style {style}"), None, &mut Vec::new()).is_err());
    }
    let dir = std::env::temp_dir().join(format!("elsewhere-music-{}", getrandom::u64().unwrap()));
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(
        dir.join("state.toml"),
        "[settings.audio]\nenabled=true\nvolume=23\n[settings.music]\nstyle='lofi'",
    )
    .unwrap();
    let mut state = State::load(&dir).unwrap();
    assert_eq!(state.settings.audio.source, Source::Ambience);
    assert_eq!(state.settings.level(), 23);
    state.settings.enable(Source::Music);
    state.settings.music.volume = 61;
    state.save(&dir).unwrap();
    assert!(
        !std::fs::read_to_string(dir.join("state.toml"))
            .unwrap()
            .contains("style")
    );
    std::fs::write(
        dir.join("config.toml"),
        "[music]\nstyle='minimal'\n[audio]\nweather=false",
    )
    .unwrap();
    let app = run_cli("", Some(&dir), &mut Vec::new()).unwrap().unwrap();
    assert_eq!(app.settings.audio.source, Source::Music);
    assert_eq!(app.settings.level(), 61);
    assert_eq!(app.settings.audio.volume, 23);
    assert!(!app.settings.audio.weather);
    assert_eq!(app.state.settings, state.settings);
    let mut app = start("--volume 100");
    app.update(Louder);
    assert_eq!(
        app.state.settings.audio.volume,
        State::default().settings.audio.volume
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn offline_previews_follow_the_destination_clock() {
    use time::{Duration, OffsetDateTime};
    let mut app = App::default();
    app.settings.light = crate::preferences::Light::Night;
    for p in crate::scenes::places() {
        (app.country_index, app.scene_index) = p;
        let info = &app.scene().info;
        for (index, hour) in [5, 12, 17, 22].into_iter().enumerate() {
            app.utc = OffsetDateTime::UNIX_EPOCH
                + Duration::hours(hour - app.country().standard_hours(p.1));
            assert_eq!(app.greeting(), app.country().greetings[index]);
            for screen in [Screen::Explore, Screen::Detail] {
                app.screen = screen;
                let small = text(&draw(&app, 42, 15)).replace(' ', "");
                for expected in [info.local, app.greeting().0] {
                    assert!(
                        small.contains(&expected.replace(' ', "")),
                        "{} {screen:?} {expected}",
                        info.id
                    );
                }
                let view = text(&draw(&app, 100, 28)).replace(' ', "");
                for expected in [
                    info.local,
                    app.greeting().0,
                    app.greeting().1,
                    app.discovery().unwrap(),
                    &format!("{hour:02}:00"),
                ] {
                    assert!(
                        view.contains(&expected.replace(' ', "")),
                        "{} {screen:?} {expected}",
                        info.id
                    );
                }
            }
        }
    }
}

#[test]
fn discoveries_rotate_only_during_active_preview_and_settings_persist() {
    use std::time::Duration;
    let mut app = App::default();
    app.update(Menu);
    select_row(&mut app, Setting::DiscoveryInterval);
    app.update(Focus(Panel::Destinations));
    assert_eq!(app.settings.discovery_interval, 30);
    app.update(Back);
    for p in crate::scenes::places() {
        (app.country_index, app.scene_index) = p;
        let mut seen = std::collections::HashSet::new();
        assert_eq!(app.scene().info.discoveries.len(), 12);
        for _ in app.scene().info.discoveries {
            let item = app.discovery().unwrap();
            assert!(seen.insert(item));
            app.advance(Duration::from_secs(29));
            app.update(Menu);
            app.advance(Duration::from_secs(90));
            app.update(Back);
            assert_eq!(app.discovery(), Some(item));
            app.advance(Duration::from_secs(1));
            assert_ne!(app.discovery(), Some(item));
        }
    }
    app.update(Menu);
    select_row(&mut app, Setting::Discoveries);
    app.update(Select);
    assert!(app.discovery().is_none());
    app.update(Select);
    select_row(&mut app, Setting::Minimal);
    app.update(Select);
    app.update(Back);
    assert!(app.discovery().is_none());
    assert!(app.settings.discoveries);
    assert_eq!(app.settings, app.state.settings);
    let view = text(&draw(&app, 80, 24));
    assert!(!view.contains(app.scene().info.local));
    assert!(!view.contains(app.greeting().0));
}

#[test]
fn shuffled_discoveries_survive_revisits_and_normal_exit() {
    let mut app = App::default();
    let mut seen = std::collections::HashSet::new();
    for _ in 0..6 {
        assert!(seen.insert(app.discovery().unwrap()));
        app.update(Next);
        app.update(Previous);
    }
    for _ in 0..6 {
        assert!(seen.insert(app.discovery().unwrap()));
        app.update(Quit);
        let saved = toml::to_string(&app.state).unwrap();
        let state: crate::preferences::State = toml::from_str(&saved).unwrap();
        let settings = state.settings.clone();
        app = App::new(state, settings);
    }
    assert_eq!(seen.len(), 12);
}

#[test]
fn european_clocks_and_lighting_change_together() {
    use time::{Date, Month};
    for id in ["london", "paris", "mont", "venice", "tuscany"] {
        let standard = u8::from(id != "london");
        let mut app = start(id);
        for (month, day, before, after) in [(Month::March, 29, 0, 2), (Month::October, 25, 1, 1)] {
            app.utc = Date::from_calendar_date(2026, month, day)
                .unwrap()
                .with_hms(0, 59, 0)
                .unwrap()
                .assume_utc();
            assert_eq!(app.local().hour(), before + standard);
            app.utc += time::Duration::minutes(1);
            assert_eq!(app.local().hour(), after + standard);
            assert_eq!(app.air(app.place()).hour, (after + standard) as f32);
        }
    }
}

#[test]
fn egypt_and_yucatan_use_their_local_clock_rules() {
    use time::{Date, Month};
    let mut giza = start("giza");
    let mut mexico = start("chichen-itza");
    for (month, day, hour, egypt_offset) in [
        (Month::April, 23, 21, 2),
        (Month::April, 23, 22, 3),
        (Month::October, 29, 20, 3),
        (Month::October, 29, 21, 2),
    ] {
        let utc = Date::from_calendar_date(2026, month, day)
            .unwrap()
            .with_hms(hour, 0, 0)
            .unwrap()
            .assume_utc();
        giza.utc = utc;
        mexico.utc = utc;
        assert_eq!(giza.local(), utc + time::Duration::hours(egypt_offset));
        assert_eq!(mexico.local(), utc - time::Duration::hours(6));
    }
}

#[test]
fn us_daylight_saving_changes_at_each_coasts_local_time() {
    use time::{Date, Duration, Month};

    for (id, standard_offset) in [("sf", -8), ("ny", -5), ("la", -8)] {
        let mut app = start(id);
        for (month, day, transition, before, after) in [
            (
                Month::March,
                8,
                2 - standard_offset,
                standard_offset,
                standard_offset + 1,
            ),
            (
                Month::November,
                1,
                1 - standard_offset,
                standard_offset + 1,
                standard_offset,
            ),
        ] {
            let utc = Date::from_calendar_date(2026, month, day)
                .unwrap()
                .with_hms(transition as u8, 0, 0)
                .unwrap()
                .assume_utc();
            app.utc = utc - Duration::minutes(1);
            assert_eq!(
                app.local(),
                app.utc + Duration::hours(before),
                "{id} before {utc}"
            );
            app.utc = utc;
            assert_eq!(
                app.local(),
                app.utc + Duration::hours(after),
                "{id} after {utc}"
            );
        }
    }
}

#[test]
fn eiffel_tower_lighting_stays_steady() {
    let mut app = start("paris --night --clear");
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    let mut render_lights = |app: &App| {
        terminal
            .draw(|frame| app.render_scene(frame, frame.area()))
            .unwrap();
        let buffer = terminal.backend().buffer();
        // Sample empty sky along the former beam and a light on the ironwork.
        (buffer[(75, 4)].bg, buffer[(60, 13)].fg)
    };
    let steady = render_lights(&app);
    for frame in (3..120).step_by(3) {
        app.animation.frame = frame;
        assert_eq!(render_lights(&app), steady);
    }
}
