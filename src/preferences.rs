use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    io::{Read, Write},
    path::{Path, PathBuf},
};

#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};

const MAX_PREFERENCES_BYTES: usize = 1024 * 1024;

macro_rules! choices {
    ($name:ident, $first:ident $(,$option:ident)*) => {
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all="lowercase")]
        pub enum $name { #[default] $first, $($option),* }
        impl $name {
            pub fn cycle(&mut self, forward:bool) {
                let options=[Self::$first,$(Self::$option),*];
                let step=if forward {1} else {options.len()-1};
                *self=options[(*self as usize+step)%options.len()];
            }
        }
        impl std::str::FromStr for $name {
            type Err=String;
            fn from_str(value:&str)->Result<Self,String>{
                serde::Deserialize::deserialize(serde::de::value::StrDeserializer::<serde::de::value::Error>::new(value)).map_err(|e|e.to_string())
            }
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Ambience,
    Music,
}

choices!(Density, Sparse, Balanced, Full);

// Accept old settings files and always use the traditional arrangement.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
enum LegacyMusicStyle {
    #[default]
    #[serde(
        rename = "traditional",
        alias = "ambient",
        alias = "lofi",
        alias = "minimal"
    )]
    Traditional,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Music {
    pub volume: u8,
    #[serde(rename = "style", skip_serializing)]
    legacy_style: LegacyMusicStyle,
    pub density: Density,
    pub adaptive: bool,
}
impl Default for Music {
    fn default() -> Self {
        Self {
            volume: 30,
            legacy_style: LegacyMusicStyle::Traditional,
            density: Density::Balanced,
            adaptive: true,
        }
    }
}

choices!(Theme, Dark, Light, Monochrome, Oled);
choices!(Weather, Clear, Rain, Fog, Snow, Storm);
choices!(Light, Auto, Sunrise, Day, Sunset, Night);
choices!(Season, Auto, Spring, Summer, Autumn, Winter);

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Audio {
    pub source: Source,
    pub enabled: bool,
    pub volume: u8,
    pub weather: bool,
}
impl Default for Audio {
    fn default() -> Self {
        Self {
            source: Source::Ambience,
            enabled: false,
            volume: 40,
            weather: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub audio: Audio,
    pub music: Music,
    pub theme: Theme,
    pub weather: Weather,
    pub light: Light,
    pub season: Season,
    pub wander: bool,
    pub interval: u32,
    pub transitions: bool,
    pub discoveries: bool,
    pub discovery_interval: u32,
    pub minimal: bool,
}
impl Settings {
    pub fn with_config(&self, dir: &Path) -> io::Result<Self> {
        let mut settings = toml::Table::try_from(self).map_err(io::Error::other)?;
        let mut config = read(&dir.join("config.toml"))?;
        for section in ["audio", "music"] {
            if let Some(toml::Value::Table(overrides)) = config.get_mut(section)
                && let Some(toml::Value::Table(saved)) = settings.remove(section)
            {
                for (key, value) in saved {
                    overrides.entry(key).or_insert(value);
                }
            }
        }
        settings.extend(config);
        settings.try_into().map_err(io::Error::other)
    }

    pub fn level(&self) -> u8 {
        match self.audio.source {
            Source::Music => self.music.volume,
            Source::Ambience => self.audio.volume,
        }
    }
    pub fn enable(&mut self, source: Source) {
        self.audio.enabled = true;
        self.audio.source = source;
    }
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            audio: Audio::default(),
            music: Music::default(),
            theme: Theme::Dark,
            weather: Weather::Clear,
            light: Light::Auto,
            season: Season::Auto,
            wander: false,
            interval: 180,
            transitions: true,
            discoveries: true,
            discovery_interval: 60,
            minimal: false,
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    pub discovery_order: BTreeMap<String, Vec<usize>>,
    pub favorites: BTreeSet<String>,
    pub last: String,
    pub settings: Settings,
}

pub fn directory() -> Option<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))
        .map(|p| p.join("elsewhere"))
}

fn read(path: &Path) -> io::Result<toml::Table> {
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Default::default()),
        Err(e) => return Err(e),
    };
    let mut bytes = Vec::new();
    file.take((MAX_PREFERENCES_BYTES + 1) as u64)
        .read_to_end(&mut bytes)?;
    if bytes.len() > MAX_PREFERENCES_BYTES {
        return Err(preferences_too_large(path));
    }
    let contents = std::str::from_utf8(&bytes).map_err(|e| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{}: {e}", path.display()),
        )
    })?;
    toml::from_str(contents).map_err(|e| io::Error::other(format!("{}: {e}", path.display())))
}

fn preferences_too_large(path: &Path) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("{} exceeds {MAX_PREFERENCES_BYTES} bytes", path.display()),
    )
}

impl State {
    pub fn load(dir: &Path) -> io::Result<Self> {
        read(&dir.join("state.toml"))?
            .try_into()
            .map_err(io::Error::other)
    }
    pub fn save(&self, dir: &Path) -> io::Result<()> {
        let path = dir.join("state.toml");
        let contents = toml::to_string(self).map_err(io::Error::other)?;
        if contents.len() > MAX_PREFERENCES_BYTES {
            return Err(preferences_too_large(&path));
        }

        let mut builder = fs::DirBuilder::new();
        builder.recursive(true);
        #[cfg(unix)]
        builder.mode(0o700);
        builder.create(dir)?;
        #[cfg(unix)]
        if fs::metadata(dir)?.permissions().mode() & 0o022 != 0 {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("{} must not be writable by group or others", dir.display()),
            ));
        }

        let mut random = [0; 16];
        getrandom::fill(&mut random).map_err(|e| io::Error::other(e.to_string()))?;
        let tmp = dir.join(format!(".state-{:032x}.tmp", u128::from_ne_bytes(random)));
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        options.mode(0o600);
        let mut file = options.open(&tmp)?;
        let written = file
            .write_all(contents.as_bytes())
            .and_then(|()| file.sync_all());
        drop(file);

        let result = written.and_then(|()| fs::rename(&tmp, path));
        if result.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferences_accept_the_size_limit_and_reject_larger_files() {
        let dir =
            std::env::temp_dir().join(format!("elsewhere-limit-{}", getrandom::u64().unwrap()));
        State::default().save(&dir).unwrap();
        let mut contents = vec![b' '; MAX_PREFERENCES_BYTES];
        for name in ["config.toml", "state.toml"] {
            let path = dir.join(name);
            fs::write(&path, &contents).unwrap();
            assert!(read(&path).unwrap().is_empty());

            contents.push(b' ');
            fs::write(&path, &contents).unwrap();
            let error = read(&path).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::InvalidData);
            assert!(error.to_string().contains(name));
            contents.pop();
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn saved_state_is_private_and_replaces_previous_state() {
        let dir =
            std::env::temp_dir().join(format!("elsewhere-save-{}", getrandom::u64().unwrap()));
        State::default().save(&dir).unwrap();
        let state = State {
            last: "fuji".into(),
            ..State::default()
        };
        state.save(&dir).unwrap();
        assert_eq!(State::load(&dir).unwrap().last, "fuji");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        for path in [&dir, &dir.join("state.toml")] {
            assert_eq!(fs::metadata(path).unwrap().permissions().mode() & 0o077, 0);
        }
        fs::remove_dir_all(dir).unwrap();
    }
}
