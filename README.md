# Elsewhere

*Take a little trip without leaving your terminal.*

Explore 28 animated postcards across thirteen destinations. Choose a country from the
alphabetical **Destinations** list, then move through its postcards to change the large preview. The scenes
use colored, printable ASCII characters. The interface uses Unicode for flags,
local names, borders, and controls.

| Country | Postcards |
| --- | --- |
| China | Great Wall, Shanghai Bund, and Li River |
| Egypt | Pyramids of Giza |
| England | Big Ben and Westminster |
| France | Eiffel Tower and Mont Saint-Michel |
| Italy | Grand Canal and Tuscan Hills |
| Japan | Tokyo Tower, Mount Fuji, and Dotonbori |
| Mexico | Chichén Itzá |
| Singapore | Marina Bay Sands and the Supertrees |
| South Korea | N Seoul Tower and Busan’s Gwangan Bridge |
| Taiwan | Taipei 101, Maokong Gondola, and Alishan |
| Thailand | Wat Arun, Railay Beach, and Phuket |
| United States | Golden Gate Bridge, Statue of Liberty, and Griffith Park |
| Vietnam | Ha Long Bay and Hoi An |

## Run

Use a recent stable Rust toolchain and a UTF-8 terminal with truecolor and a
monospace font. Flag emoji need a compatible terminal and emoji font. From this directory, run

```sh
cargo run
```

The browser fits in 42 columns by 15 rows. At 80 × 24 or larger there's more
room for the artwork and captions. For the most detail, try 120 × 38 or larger,
press **f**, then **h**. Look for the ferry on the river in Taipei, cabins
gliding over Maokong, the headlight crossing Tokyo's railway, and a small
boat on Lake Kawaguchi.

If the colors are missing, check whether
your shell sets `NO_COLOR`. On macOS or Linux, `env -u NO_COLOR cargo run`
enables colors for that invocation.

Cargo needs the locked dependencies in its cache to build offline. Once they
are available, use `cargo run --offline --locked`. The built executable runs
offline and draws every scene locally.

## Homebrew on macOS

Homebrew installs the prebuilt executable for your Mac, with support for both
Apple Silicon and Intel.

```sh
brew install thebenswift/tap/elsewhere
```

If Elsewhere is already installed, update the tap and upgrade the formula.

```sh
brew update
brew upgrade thebenswift/tap/elsewhere
```

### Publishing a release

Push a tag such as `v0.1.0` that matches the version in `Cargo.toml`. The
**macOS release** workflow tests on both architectures and publishes the two
archives and a ready-to-install `elsewhere.rb` to the GitHub release. To try
the builds without publishing, run the workflow manually from the Actions tab.

For each release, put the generated `elsewhere.rb` in `thebenswift/homebrew-tap` at
`Formula/elsewhere.rb`. The formula pins both archive URLs and SHA-256
checksums. After the tap update, verify with `brew install thebenswift/tap/elsewhere`
and `brew test thebenswift/tap/elsewhere`.

## Start somewhere

Run these from the repository, or substitute `elsewhere` for `cargo run --`
if you installed the binary.

```sh
cargo run -- --list
cargo run -- tokyo --rain --night
cargo run -- fuji --sunrise --season spring
cargo run -- maokong --night --season summer
cargo run -- alishan --sunrise
cargo run -- dotonbori --night
cargo run -- phuket --day
cargo run -- london --fog
cargo run -- chichen-itza --day
cargo run -- giza --sunset
cargo run -- great-wall --sunrise
cargo run -- shanghai --night
cargo run -- guilin --day
cargo run -- sf --fog
cargo run -- ny --sunset
cargo run -- la --night
cargo run -- --wander --interval 90
cargo run -- --favorites --wander
cargo run -- --random --theme monochrome
cargo run -- --daily
cargo run -- --help
```

A place name opens fullscreen. Use **Esc** to return to the browser.
The place IDs are `taipei`, `maokong`, `alishan`, `tokyo`, `fuji`, `dotonbori`,
`seoul`, `busan`, `singapore`, `supertrees`, `bangkok`, `railay`, `phuket`, `halong`, `hoian`, `paris`,
`mont`, `venice`, `tuscany`, `chichen-itza`, `giza`, `great-wall`, `shanghai`,
`guilin`, `sf`, `ny`, `la`, and `london`.
The daily postcard is picked by UTC date. Use `--list --favorites` to
print just the saved places.

**Wander** fades to another postcard every three minutes by default. Its
header disappears after four seconds and returns at each stop. Press **w**
to stop rotating and stay fullscreen. Use **[** and **]** to halve or double
the interval, down to five seconds. Pause and help freeze the countdown.
Wander can cycle through your favorites, or stay on one if only one is saved.

## Light and weather

The clock follows each destination's UTC offset, including the summer-time
change in Egypt, England, France, Italy, and the United States. New York uses Eastern time.
San Francisco and Los Angeles use Pacific time. Automatic lighting blends
through dawn, day, sunset and night on a stylized local schedule. Seasons
follow the local calendar. Try spring blossoms in Tokyo, summer fireflies
over Maokong, autumn leaves by Lake Kawaguchi and snowy rooftops in Seoul.
The clock continues to show local time when you override the lighting.

Weather is simulated offline. Clear skies reveal birds by day and occasional
shooting stars at night. Fog rolls through the middle distance. Storms add
slanted rain and occasional lightning. For calmer motion, use `--clear`
and `--no-transitions`, or pause with **Space**.

## Settings

Press **,** (comma) from the browser, postcard details, or fullscreen.
Use **↑ / ↓** to select a row and **← / →** to change it. **Enter** also
advances the selected value. Changes apply immediately. Press **Esc** or **,**
to return to the same postcard.

Choose **Ambient audio** or **Generative music**. Turning one on turns the
other off. Each has a separate volume. Smaller terminals scroll the menu
as you move through it. You can also set weather, time of day, season,
and theme. Choose **Auto** to restore local lighting or the calendar season.

Postcard previews show the local name and a greeting based on the
destination’s clock. The clock uses your computer’s UTC time and the
destination’s built-in offset, even when you choose different lighting.
All translations and discoveries ship with the app. No connection is needed.

- **Discoveries** shows one local word, fact or detail to look for at a time.
- **Discovery interval** cycles through 30, 60 (default), 90 and 120 seconds.
  Each postcard has its own shuffled set of 12 discoveries. Leaving the
  preview advances to a fresh one for your next visit. Progress is saved
  locally on normal exit. The timer pauses in Settings, help, fullscreen and while paused.
- **Minimal mode** hides supplementary text without changing your discovery preferences.
- **Wander mode** starts fullscreen when you close Settings. Opening Settings
  holds the current postcard while its animation and audio continue unless paused.
  Quit with Wander on to reopen in Wander. Press **Esc** in fullscreen to stop it.
- **Rotation interval** offers presets from 5 seconds to 1 hour. The default
  is 3 minutes. Changing the interval restarts the countdown. Use
  `--interval` for a custom number of seconds.
- **Transitions** switches between fading and instant postcard changes.
- **Reset to defaults** restores all preferences, including turning off Wander
  and audio. Press **Enter** to review, then **Enter** to confirm or **Esc** to
  cancel. Your favorites and current postcard are preserved.

Changes are saved on normal exit. Reset leaves `config.toml` untouched.
Explicit settings in that file still take priority at startup.

## Generative music

Open Settings with **,**, move down to **Generative music** and press
**Enter**. The hint shows the current scene's instrument pairing. Use **m**
to mute or resume the selected source and **−** / **+** to adjust its volume.
The app starts silent on first launch.

```sh
cargo run -- fuji --music --sunrise
cargo run -- tokyo --music --rain
cargo run -- hoian --music-volume 25 --density sparse
cargo run -- --wander --music
```

Each postcard has its own instrument pairing, scale, pulse and accents.
The Rust composer builds original phrases of three to six bars. A melody
can return with a new ending, turn upside down or pass to the other
instrument. The players swell toward a high point and ease back together.
Each note varies slightly in timing, touch and tuning.
Plucked strings ring with independently decaying overtones. Flutes breathe
into the note, and connected phrases carry pitch movement from one note to
the next. Short reflections place the instruments in a shared stereo room.

All voices are synthesized in Rust without recorded samples. They are
interpretations of the instruments in the table, played in the Traditional style.

| Destination | First postcard | Second postcard | Third postcard |
| --- | --- | --- | --- |
| Taiwan | Taipei 101 · guzheng and erhu | Maokong · dizi and guzheng | Alishan · erhu and dizi |
| Japan | Tokyo · koto and electric piano | Fuji · shakuhachi and koto | Dotonbori · electric piano and koto |
| South Korea | Seoul · gayageum and daegeum | Busan · daegeum and gayageum |
| Singapore | Marina Bay · electric piano and mallets | Supertrees · glass bells and soft keys |
| Thailand | Wat Arun · khim and ranat | Railay · bamboo flute and ranat | Phuket · ranat and khim |
| Vietnam | Ha Long · đàn bầu and sáo | Hoi An · đàn tranh and sáo |
| France | Paris · waltz piano and bells | Mont Saint-Michel · bells and soft keys |
| Italy | Venice · bowed strings and piano | Tuscany · flute and plucked strings |
| Mexico | Chichén Itzá · mallets and soft bells |
| Egypt | Giza · flute and plucked strings |
| China | Great Wall · dizi and guzheng | Shanghai · electric piano and erhu | Li River · guzheng and dizi |
| United States | San Francisco · soft keys and bells | New York · electric piano and mallets | Los Angeles · glass bells and electric piano |

- **Music volume** starts at 30%. Ambience retains its own level.
- **Note density** controls how often notes play. Choose Sparse, Balanced or Full.
- **Adaptive music** adjusts tempo, brightness and activity with the scene’s
  lighting and weather. Turn it off or use `--no-adaptive` for a steady feel.

Wander fades the music out before starting the next scene’s arrangement.
No environmental sounds play in music mode, even in rain or storms.

## Ambient sound

Choose **Ambient audio** in Settings or launch with `--audio`. The default
ambience volume is 40%. Use `--mute` for a quiet session or `--volume 25`
to start ambience at 25%.

```sh
cargo run -- tokyo --rain --night --audio
cargo run -- maokong --day --volume 25
cargo run -- railay --storm --audio
cargo run -- --wander --audio
```

Each scene mixes stereo sound in real time. Listen for wheels as Tokyo’s train
crosses the screen, rolling surf at Railay and river engines near Wat Arun.
Change lighting with **l** to hear birds give way to insects after dark.
Weather changes with **e**. Fog softens distant traffic, snow quiets the
landscape, and storms add heavy rain and thunder after each lightning flash.

Layers fade between postcards, including during Wander. Pause and help fade
the sound to silence. Audio uses the default output device. If it’s unavailable,
the visuals continue and **m** retries. The synthesizer uses no recordings,
music files, streaming services, or network requests.

The default build includes CPAL. On Linux, install the ALSA development
headers and pkg-config, or run `cargo run --no-default-features -- --mute`
for a visual-only build.

## Explore

Press **Enter** to move from Destinations to Postcards, again to read the postcard,
and once more to play it fullscreen. Press **h** to leave just the artwork.

| Key | Action |
| --- | --- |
| , | Open or close Settings |
| ↑ / k, ↓ / j | Move up or down in the focused list, wrapping at the ends |
| ← / → | Focus Destinations or Postcards, or change postcards in fullscreen |
| Tab | Switch panels |
| Enter | Focus scenes, open details, or play |
| f | Jump directly to fullscreen from the browser or details |
| Esc | Close help, return to the previous screen, or move back to Destinations |
| Space | Pause or resume the animation, including previews |
| h | Show or hide the fullscreen header |
| m | Mute or resume the selected audio source |
| - / + | Lower or raise the selected source’s volume |
| w | Start or stop Wander |
| [ / ] | Shorten or lengthen the Wander interval |
| s | Save or remove the current favorite |
| v | Toggle favorites-only fullscreen browsing |
| d | Open the postcard of the day |
| e | Cycle weather |
| l | Cycle lighting |
| a | Cycle seasons |
| t | Cycle themes |
| r | Pick a different postcard and stay on the current screen |
| ? | Open or close keyboard help |
| q / Ctrl+C | Quit |

The **LIVE** marker means the local animation is running. Opening help
freezes the scene until the overlay closes. The pause setting carries across
screens and postcards.

## Preferences

On a normal exit, Elsewhere remembers favorites, the last place, discovery
progress, and settings changes in `~/.config/elsewhere/state.toml`. If set,
`$XDG_CONFIG_HOME` replaces `~/.config`.

At startup, Elsewhere loads your saved preferences, applies any keys from
`config.toml` in the same directory, then applies command-line options.
Config values and command-line options apply to the current session. If you
change a setting in the app, that change is saved on exit. A config entry
for the same setting still takes priority on the next launch. Remove the
entry to use the saved value again.

```toml
theme = "dark"       # dark, light, monochrome, oled
weather = "clear"    # clear, rain, fog, snow, storm
light = "auto"       # auto, sunrise, day, sunset, night
season = "auto"      # auto, spring, summer, autumn, winter
wander = false
interval = 180       # seconds, minimum 5
transitions = true
discoveries = true
discovery_interval = 60
minimal = false

[audio]
enabled = false
source = "ambience"  # ambience or music
volume = 40          # 0–100
weather = true       # false keeps clear-weather sound in all conditions

[music]
volume = 30          # 0–100
density = "balanced" # sparse, balanced, full
adaptive = true
```

Use `--theme`, `--weather`, `--light`, `--season`, and `--interval` with the same
values. Named weather and lighting options also work as shortcuts, such as
`--fog` and `--sunset`.

## How it works

- `src/main.rs` runs the Ratatui terminal session and schedules 12 ticks per
  second. It waits for input while paused. Ratatui restores the terminal on
  return and installs a panic hook.
- `src/event.rs` translates Crossterm keys into messages. `src/app.rs` owns
  the current screen, selection, animation clock, and update logic.
- `src/audio/` generates sound from filtered noise, oscillators and moving
  envelopes. The device callback reads a snapshot of the scene mix without
  waiting for the terminal thread.
- `src/ui/` renders the three screens and shortcuts overlay from an immutable
  view of the app. `src/theme.rs` holds the shared palette.
- `src/scenes/mod.rs` registers countries and pairs each scene's metadata with
  a drawing function. `src/scenes/art.rs` provides clipped, cell-based drawing
  helpers. Country modules hold the individual postcards.
- `src/tests.rs` exercises navigation and renders all 28 scenes into
  Ratatui's in-memory terminal at different sizes.

Every view passes its own rectangle to the same drawing function. Fixed
coordinates and seeded patterns keep buildings and terrain steady. The frame
counter drives the moving layers. Ratatui compares successive buffers and
sends changed cells to the terminal.

## Add a postcard

For example, create `src/scenes/japan/kyoto.rs` with a small starting scene.

```rust
use crate::{
    scenes::{Metadata, Scene, art::{Art, rgb}},
    theme::{PINK, PURPLE},
};

pub const KYOTO: Scene = Scene {
    info: Metadata {
        id: "kyoto",
        discoveries: &["寺 · Tera means temple.", "庭 · Niwa means garden."],
        title: "Kyoto",
        viewpoint: "Higashiyama",
        city: "Kyoto",
        local: "京都",
        story: "Add a short story about the location here.",
        caption: "A cloud drifts across the evening sky.",
    },
    paint,
};

fn paint(a: &mut Art) {
    a.sky(a.h, rgb(0x221c42), PINK);
    a.clouds(a.h, PURPLE);
    a.hills(a.h, a.h / 2, rgb(0x332c52), 7);
}
```

Declare `mod kyoto;` in `src/scenes/japan/mod.rs` and append `kyoto::KYOTO`
to the country's `scenes` slice. Counts and navigation update automatically.
For another country, follow the Taiwan module's structure, including its UTC offset and flag emoji. Declare the new
module in `src/scenes/mod.rs`, and add the country to `COUNTRIES`.

Use `a.w` and `a.h` for the current dimensions and `a.tick` for elapsed frames.
Draw the background first, then layer on printable ASCII characters with
`put` and `text`. Use `ink` to give a character a background color or `glow`
to cast soft light over nearby cells. Coordinates start at the top left. Drawing outside
the rectangle is safe. Check the result in the browser as well as fullscreen.

## Checks

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Viewpoints and reading

Each postcard is a hand-built interpretation. Distances are compressed to
keep landmarks legible in a terminal. Tokyo combines the temple view with a
passing train, and Fuji brings the dawn sun into the frame.

- **Chichén Itzá** looks across the plaza toward the stepped pyramid and summit temple. [INAH on El Castillo](https://www.inah.gob.mx/foto-del-dia/el-castillo-de-chichen-itza-arquitectura-astronomia-y-tiempo)
- **Giza** shows the three main pyramids, including Khafre’s pale limestone cap. [Giza Plateau](https://egymonuments.gov.eg/archaeological-sites/giza-plateau) · [Khafre’s Pyramid Complex](https://egymonuments.gov.eg/monuments/pyramid-complex-of-khafre-khefren/)
- **China** includes the watchtowers at Mutianyu, the Pudong skyline from the Bund, and the limestone peaks along the Li River. [Mutianyu](https://english.beijing.gov.cn/travellinginbeijing/attractions/202603/t20260325_4566115.html) · [Shanghai waterfront](https://english.shanghai.gov.cn/en-CityTour/20250527/0ed4212054564179be6a914ba23c32b1.html) · [Li River](https://www.fmprc.gov.cn/web/ziliao_674904/zt_674981/dnzt_674981/qtzt_674981/yw/202310/P020231018367257234614.pdf#page=61)
- **United States** includes the Golden Gate Bridge, the Statue of Liberty from the harbor, and Griffith Observatory above Los Angeles. [Golden Gate Bridge](https://www.goldengate.org/bridge/history-research/statistics-data/design-construction-stats/) · [Statue of Liberty](https://www.nps.gov/stli/learn/statue-of-liberty-facts.htm) · [Griffith Observatory](https://griffithobservatory.org/)
- **Taipei** draws on the [Keelung River view from Rainbow Riverside Park](https://english.heo.gov.taipei/News_Content.aspx?n=336AF6DBC60196E4&s=67C349BB87477AF7&sms=B1ED17A0D42309BD)
  and [the arch of MacArthur Bridge No. 1](https://www-ws.gov.taipei/001/Upload/344/relfile/17078/3132092/9112515221371.pdf#page=16).
  The story comes from [Taipei 101’s wind damper exhibit](https://www.taipei-101.com.tw/en/observatory/feature/damper).
- **Maokong** looks across the tea hills of southern Taipei at sunset.
- **Tokyo** pairs the roof of [Zōjō-ji in Shiba Park](https://www.gotokyo.org/en/spot/47/) with the lights of [Tokyo Tower](https://en.tokyotower.co.jp/plan/towerpedia/).
- **Mount Fuji** takes its composition from the [north shore of Lake Kawaguchi](https://www.japan.travel/en/sports/snow/snow-travel/lake-kawaguchi/),
  where still water can reflect the whole mountain.
- **Alishan** brings the sunrise train and sea of clouds into one frame.
  [Alishan Forest Railway](https://recreation.forest.gov.tw/en/Forestry/FR?typ=11&typ_id=0900041)
- **Dotonbori** centers the Glico Running Man over the canal near Ebisu Bridge.
  [Osaka Tourism](https://osaka-info.jp/en/special/kita-minami/course02/)
- **Phuket** follows the supplied photo, with two long-tail boats in the
  shallows, a limestone ridge, overhanging leaves, and a rocky foreground.
