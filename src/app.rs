use crate::{
    preferences::{Settings, Source, State},
    scenes::{COUNTRIES, Country, DESTINATIONS, Place, Scene, find, places, scene},
};
use std::time::Duration;
use time::OffsetDateTime;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Panel {
    #[default]
    Destinations,
    Scenes,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Screen {
    #[default]
    Explore,
    Detail,
    Immersive,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Setting {
    Audio,
    Volume,
    WeatherSounds,
    Music,
    MusicVolume,
    Density,
    Adaptive,
    Weather,
    Lighting,
    Season,
    Theme,
    Wander,
    Interval,
    Transitions,
    Discoveries,
    DiscoveryInterval,
    Minimal,
    Reset,
}

impl Setting {
    pub fn audio_control(self) -> bool {
        matches!(
            self,
            Self::Audio
                | Self::Volume
                | Self::WeatherSounds
                | Self::Music
                | Self::MusicVolume
                | Self::Density
                | Self::Adaptive
        )
    }

    pub const ROWS: &[Self] = &[
        Self::Audio,
        Self::Volume,
        Self::WeatherSounds,
        Self::Music,
        Self::MusicVolume,
        Self::Density,
        Self::Adaptive,
        Self::Weather,
        Self::Lighting,
        Self::Season,
        Self::Theme,
        Self::Wander,
        Self::Interval,
        Self::Transitions,
        Self::Discoveries,
        Self::DiscoveryInterval,
        Self::Minimal,
        Self::Reset,
    ];
}

pub enum Message {
    Menu,
    Tick,
    Previous,
    Next,
    Focus(Panel),
    Switch,
    Select,
    Back,
    Play,
    Pause,
    Header,
    Random,
    Help,
    Wander,
    Save,
    Favorites,
    Weather,
    Lighting,
    Season,
    Theme,
    Faster,
    Slower,
    Daily,
    Audio,
    Louder,
    Quieter,
    Quit,
}

#[derive(Default)]
pub struct Animation {
    pub frame: u64,
    pub paused: bool,
}

pub struct App {
    pub screen: Screen,
    pub panel: Panel,
    pub country_index: usize,
    pub scene_index: usize,
    pub animation: Animation,
    pub hide_header: bool,
    pub help: bool,
    pub menu: Option<usize>,
    pub quit: bool,
    return_to: Screen,
    pub settings: Settings,
    pub state: State,
    pub utc: OffsetDateTime,
    pub confirming_reset: bool,
    pub favorites_only: bool,
    pub idle: Duration,
    pub elapsed: Duration,
    discovery_elapsed: Duration,
    pub fade: Option<(Place, u64)>,
    pub notice: Option<(String, u64)>,
}

// The last index is on display. Save the unused portion between sessions.
fn shuffled(count: usize, previous: Option<usize>) -> Vec<usize> {
    let mut deck: Vec<_> = (0..count).collect();
    for i in (1..count).rev() {
        let j = getrandom::u32().unwrap_or_default() as usize % (i + 1);
        deck.swap(i, j);
    }
    if count > 1 && deck.last().copied() == previous {
        deck.swap(0, count - 1);
    }
    deck
}

#[cfg(test)]
impl Default for App {
    fn default() -> Self {
        Self::new(State::default(), Settings::default())
    }
}
impl App {
    pub fn new(mut state: State, settings: Settings) -> Self {
        for place in places() {
            let info = &scene(place).info;
            let deck = state.discovery_order.entry(info.id.into()).or_default();
            if deck.is_empty()
                || deck
                    .iter()
                    .enumerate()
                    .any(|(i, &n)| n >= info.discoveries.len() || deck[..i].contains(&n))
            {
                *deck = shuffled(info.discoveries.len(), None);
            }
        }
        let (country_index, scene_index) = find(&state.last).unwrap_or_default();
        Self {
            country_index,
            scene_index,
            settings,
            state,
            utc: OffsetDateTime::now_utc(),
            confirming_reset: false,
            favorites_only: false,
            idle: Duration::ZERO,
            elapsed: Duration::ZERO,
            discovery_elapsed: Duration::ZERO,
            fade: None,
            notice: None,
            screen: Screen::Explore,
            panel: Panel::Destinations,
            animation: Animation::default(),
            hide_header: false,
            help: false,
            menu: None,
            quit: false,
            return_to: Screen::Explore,
        }
    }
    pub fn place(&self) -> Place {
        (self.country_index, self.scene_index)
    }
    pub fn saved(&self, p: Place) -> bool {
        self.state.favorites.contains(scene(p).info.id)
    }
    pub fn allowed(&self, p: Place) -> bool {
        !self.favorites_only || self.saved(p)
    }
    pub fn local(&self) -> OffsetDateTime {
        self.country().local(self.scene_index, self.utc)
    }
    pub fn greeting(&self) -> (&'static str, &'static str) {
        let period = match self.local().hour() {
            5..=11 => 0,
            12..=16 => 1,
            17..=21 => 2,
            _ => 3,
        };
        self.country().greetings[period]
    }

    pub fn discovery(&self) -> Option<&'static str> {
        if self.settings.minimal || !self.settings.discoveries {
            return None;
        }
        let info = &self.scene().info;
        let index = self.state.discovery_order.get(info.id)?.last()?;
        info.discoveries.get(*index).copied()
    }

    fn next_discovery(&mut self, place: Place) {
        let info = &scene(place).info;
        if let Some(deck) = self.state.discovery_order.get_mut(info.id) {
            let previous = deck.pop();
            if deck.is_empty() {
                *deck = shuffled(info.discoveries.len(), previous);
            }
        }
        self.discovery_elapsed = Duration::ZERO;
    }

    pub fn advance(&mut self, delta: Duration) {
        if self.help || self.animation.paused || self.menu.is_some() {
            return;
        }
        if self.screen != Screen::Immersive && self.discovery().is_some() {
            self.discovery_elapsed += delta;
            if self.discovery_elapsed.as_secs()
                >= u64::from(self.settings.discovery_interval.max(1))
            {
                self.next_discovery(self.place());
            }
        }
        self.idle += delta;
        self.elapsed += delta;
        if self.settings.wander && self.elapsed.as_secs() >= self.settings.interval as u64 {
            self.update(Message::Random);
            self.elapsed = Duration::ZERO;
        }
    }
    pub fn daily(&self, pool: &[Place]) -> Place {
        let day = self.utc.unix_timestamp().div_euclid(86400);
        pool[crate::scenes::art::noise(day as i32, 71) as usize % pool.len()]
    }
    fn enter(&mut self) {
        if self.screen != Screen::Immersive {
            self.return_to = self.screen;
        }
        self.screen = Screen::Immersive;
        self.elapsed = Duration::ZERO;
        self.hide_header = false;
    }
    fn move_to(&mut self, p: Place) {
        (self.country_index, self.scene_index) = p;
        self.panel = Panel::Scenes;
    }
    pub fn notify(&mut self, text: impl Into<String>) {
        self.notice = Some((text.into(), self.animation.frame + 30));
    }
    fn toggle_saved(&mut self) {
        let id = self.scene().info.id;
        if self.state.favorites.remove(id) {
            self.notify("Removed from favorites");
            if self.favorites_only {
                if let Some(p) = places().find(|&p| self.saved(p)) {
                    self.move_to(p)
                } else {
                    self.favorites_only = false;
                }
            }
        } else {
            self.state.favorites.insert(id.to_string());
            self.notify("Saved to favorites");
        }
    }
    fn toggle_favorites(&mut self) {
        if self.favorites_only {
            self.favorites_only = false;
            return;
        }
        let Some(first) = places().find(|&p| self.saved(p)) else {
            self.notify("Press s to save a favorite");
            return;
        };
        self.favorites_only = true;
        if !self.saved(self.place()) {
            self.move_to(first);
        }
        self.enter();
    }
    fn step(&mut self, forward: bool) {
        let pool: Vec<_> = places().filter(|&p| self.allowed(p)).collect();
        let i = pool
            .iter()
            .position(|&p| p == self.place())
            .unwrap_or_default();
        let offset = if forward { 1 } else { pool.len() - 1 };
        self.move_to(pool[(i + offset) % pool.len()]);
    }

    pub fn country(&self) -> &'static Country {
        &COUNTRIES[self.country_index]
    }

    pub fn destination_row(&self) -> usize {
        DESTINATIONS
            .iter()
            .position(|&index| index == self.country_index)
            .unwrap()
    }

    pub fn scene(&self) -> &'static Scene {
        &self.country().scenes[self.scene_index]
    }

    fn set_interval(&mut self, seconds: u32) {
        self.settings.interval = seconds;
        self.state.settings.interval = seconds;
        self.elapsed = Duration::ZERO;
    }

    fn set_wander(&mut self, enabled: bool) {
        if self.settings.wander != enabled {
            self.settings.wander = enabled;
            self.state.settings.wander = enabled;
        }
        self.elapsed = Duration::ZERO;
    }

    fn adjust(&mut self, row: Setting, forward: bool) {
        if row.audio_control() && !cfg!(feature = "audio") {
            self.notify("Audio unavailable in build");
            return;
        }
        let s = &mut self.settings;
        let saved = &mut self.state.settings;
        match row {
            Setting::Audio | Setting::Music => {
                let source = if row == Setting::Music {
                    Source::Music
                } else {
                    Source::Ambience
                };
                if s.audio.enabled && s.audio.source == source && s.level() > 0 {
                    s.audio.enabled = false;
                } else {
                    s.enable(source);
                    if s.level() == 0 {
                        match source {
                            Source::Music => {
                                s.music.volume = crate::preferences::Music::default().volume;
                                saved.music.volume = s.music.volume;
                            }
                            Source::Ambience => {
                                s.audio.volume = crate::preferences::Audio::default().volume;
                                saved.audio.volume = s.audio.volume;
                            }
                        }
                    }
                }
                saved.audio.enabled = s.audio.enabled;
                saved.audio.source = source;
            }
            Setting::Volume | Setting::MusicVolume => {
                let (level, persist) = if row == Setting::MusicVolume {
                    (&mut s.music.volume, &mut saved.music.volume)
                } else {
                    (&mut s.audio.volume, &mut saved.audio.volume)
                };
                let next = if forward {
                    (*level + 5).min(100)
                } else {
                    level.saturating_sub(5)
                };
                if next != *level {
                    *level = next;
                    *persist = next;
                }
            }
            Setting::WeatherSounds => {
                s.audio.weather = !s.audio.weather;
                saved.audio.weather = s.audio.weather;
            }
            Setting::Density => {
                s.music.density.cycle(forward);
                saved.music.density = s.music.density;
            }
            Setting::Adaptive => {
                s.music.adaptive = !s.music.adaptive;
                saved.music.adaptive = s.music.adaptive;
            }
            Setting::Wander => self.set_wander(!self.settings.wander),
            Setting::Interval => {
                // Step to a familiar duration even from an arbitrary CLI interval.
                const TIMES: &[u32] = &[
                    5, 10, 15, 30, 45, 60, 90, 120, 180, 300, 600, 900, 1800, 3600,
                ];
                let current = self.settings.interval;
                let next = if forward {
                    TIMES.iter().copied().find(|&n| n > current)
                } else {
                    TIMES.iter().rev().copied().find(|&n| n < current)
                };
                if let Some(seconds) = next {
                    self.set_interval(seconds);
                }
            }
            Setting::Transitions => {
                self.settings.transitions = !self.settings.transitions;
                self.state.settings.transitions = self.settings.transitions;
                if !self.settings.transitions {
                    self.fade = None;
                }
            }
            Setting::Discoveries => {
                s.discoveries = !s.discoveries;
                saved.discoveries = s.discoveries;
            }
            Setting::DiscoveryInterval => {
                let choices = [30, 60, 90, 120];
                let i = choices
                    .iter()
                    .position(|&n| n == s.discovery_interval)
                    .unwrap_or(1);
                s.discovery_interval = choices[(i + if forward { 1 } else { 3 }) % choices.len()];
                saved.discovery_interval = s.discovery_interval;
                self.discovery_elapsed = Duration::ZERO;
            }
            Setting::Minimal => {
                s.minimal = !s.minimal;
                saved.minimal = s.minimal;
            }
            Setting::Reset => self.confirming_reset = true,
            Setting::Weather => {
                self.settings.weather.cycle(forward);
                self.state.settings.weather = self.settings.weather;
                self.notify(format!("Weather  ·  {:?}", self.settings.weather));
            }
            Setting::Lighting => {
                self.settings.light.cycle(forward);
                self.state.settings.light = self.settings.light;
                self.notify(format!("Lighting  ·  {:?}", self.settings.light));
            }
            Setting::Season => {
                self.settings.season.cycle(forward);
                self.state.settings.season = self.settings.season;
                self.notify(format!("Season  ·  {:?}", self.settings.season));
            }
            Setting::Theme => {
                self.settings.theme.cycle(forward);
                self.state.settings.theme = self.settings.theme;
                self.notify(format!("Theme  ·  {:?}", self.settings.theme));
            }
        }
        if row.audio_control() && self.menu.is_none() {
            let s = &self.settings;
            let name = if !s.audio.enabled || s.level() == 0 {
                "Muted"
            } else if s.audio.source == Source::Music {
                "Music"
            } else {
                "Ambience"
            };
            self.notify(format!("{name}  ·  {}%", s.level()));
        }
    }

    fn menu_input(&mut self, index: usize, message: Message) {
        use Message::*;
        if self.confirming_reset {
            match message {
                Select => {
                    self.settings = Settings::default();
                    self.discovery_elapsed = Duration::ZERO;
                    self.state.settings = self.settings.clone();
                    self.elapsed = Duration::ZERO;
                    self.fade = None;
                    self.confirming_reset = false;
                    self.menu = Some(0);
                    self.notify("Defaults restored");
                }
                Back | Menu => self.confirming_reset = false,
                _ => {}
            }
            return;
        }
        let len = Setting::ROWS.len();
        match message {
            Menu | Back => {
                self.menu = None;
                if self.settings.wander && self.screen != Screen::Immersive {
                    self.enter();
                }
            }
            Focus(_) if Setting::ROWS[index] == Setting::Reset => {}
            Previous => self.menu = Some((index + len - 1) % len),
            Next | Switch => self.menu = Some((index + 1) % len),
            Focus(_) | Select => {
                self.adjust(
                    Setting::ROWS[index],
                    !matches!(message, Focus(Panel::Destinations)),
                );
                // The new value is already visible in the menu.
                self.notice = None;
            }
            _ => {}
        }
    }

    pub fn update(&mut self, message: Message) {
        use Message::*;
        use Panel::*;
        use Screen::*;
        let before = self.place();
        let preview =
            self.screen != Immersive && !self.settings.minimal && self.settings.discoveries;
        let auto_hidden = self.settings.wander && self.idle.as_secs() >= 4;
        if !matches!(message, Tick) {
            self.idle = Duration::ZERO;
            self.notice = None;
        }
        if let Some(index) = self.menu
            && !matches!(message, Tick | Quit)
        {
            self.menu_input(index, message);
            return;
        }
        match message {
            Quit => self.quit = true,
            Help => self.help = !self.help,
            Back if self.help => self.help = false,
            _ if self.help => {}
            Tick if !self.animation.paused => {
                self.animation.frame += 1;
                if self
                    .fade
                    .is_some_and(|(_, start)| self.animation.frame - start >= 12)
                {
                    self.fade = None
                }
                if self
                    .notice
                    .as_ref()
                    .is_some_and(|(_, end)| self.animation.frame >= *end)
                {
                    self.notice = None
                }
            }
            Menu => self.menu = Some(0),
            Audio | Louder | Quieter => {
                let row = match (self.settings.audio.source, matches!(message, Audio)) {
                    (Source::Music, true) => Setting::Music,
                    (Source::Music, false) => Setting::MusicVolume,
                    (Source::Ambience, true) => Setting::Audio,
                    (Source::Ambience, false) => Setting::Volume,
                };
                self.adjust(row, matches!(message, Louder));
            }
            Save => self.toggle_saved(),
            Favorites => self.toggle_favorites(),
            Daily => {
                let pool: Vec<_> = places().filter(|&p| self.allowed(p)).collect();
                self.move_to(self.daily(&pool));
                self.enter();
                self.notify("Postcard of the day");
            }
            Wander => {
                self.set_wander(!self.settings.wander);
                self.enter();
            }
            Faster | Slower => {
                let interval = if matches!(message, Faster) {
                    (self.settings.interval / 2).max(5)
                } else {
                    self.settings.interval.saturating_mul(2)
                };
                self.set_interval(interval);
                self.notify(format!("Wander  ·  {interval}s"));
            }
            Weather => self.adjust(Setting::Weather, true),
            Lighting => self.adjust(Setting::Lighting, true),
            Season => self.adjust(Setting::Season, true),
            Theme => self.adjust(Setting::Theme, true),
            Previous | Next | Focus(_) if self.screen == Immersive => {
                self.step(matches!(message, Next | Focus(Scenes)))
            }
            Pause => {
                self.fade = None;
                self.animation.paused = !self.animation.paused;
            }
            Random => self.random_scene(),
            Back => match self.screen {
                Immersive => {
                    self.screen = self.return_to;
                    self.set_wander(false);
                    self.favorites_only = false;
                    self.hide_header = false;
                }
                Detail => self.screen = Explore,
                Explore => self.panel = Destinations,
            },
            Header if self.screen == Immersive => {
                self.hide_header = !auto_hidden && !self.hide_header
            }
            Select if self.screen == Explore => match self.panel {
                Destinations => self.panel = Scenes,
                Scenes => self.screen = Detail,
            },
            Select | Play if self.screen != Immersive => {
                self.enter();
            }
            _ if self.screen != Explore => {}
            Focus(panel) => self.panel = panel,
            Switch => {
                self.panel = if self.panel == Destinations {
                    Scenes
                } else {
                    Destinations
                }
            }
            Previous | Next => {
                let step = if matches!(message, Next) { 1 } else { -1 };
                let cycle =
                    |i: usize, len: usize| (i as isize + step).rem_euclid(len as isize) as usize;
                match self.panel {
                    Destinations => {
                        self.country_index =
                            DESTINATIONS[cycle(self.destination_row(), DESTINATIONS.len())];
                        self.scene_index = 0;
                    }
                    Scenes => {
                        self.scene_index = cycle(self.scene_index, self.country().scenes.len())
                    }
                }
            }
            _ => {}
        }
        if preview && (self.quit || before != self.place() || self.screen == Immersive) {
            self.next_discovery(before);
        }
        if before != self.place() {
            self.discovery_elapsed = Duration::ZERO;
            self.elapsed = Duration::ZERO;
            self.fade = (self.settings.transitions && !self.animation.paused)
                .then_some((before, self.animation.frame));
        }
    }
    fn random_scene(&mut self) {
        let pool: Vec<_> = places()
            .filter(|&p| p != self.place() && self.allowed(p))
            .collect();
        if !pool.is_empty() {
            self.move_to(pool[getrandom::u32().unwrap_or_default() as usize % pool.len()]);
        }
    }
}
