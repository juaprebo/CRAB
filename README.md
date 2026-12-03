<p align="center"><img src="docs/logo.jpg" alt="CRAB - Rust Audio Box" width="280"></p>

# CRAB - Rust Audio Box

A terminal audio player written in Rust. It plays local files, internet radio and Spotify, and draws a live spectrum analyzer of whatever is playing.

![CRAB playing a local library](docs/library.png)

## Features

- Local library with automatic reload when files are added or removed, a built-in folder browser, tag reading (title, artist, album, track number), sorting and a live filter
- Embedded cover art (or `cover.jpg` and similar next to the files) drawn in the player as colored half blocks
- Favorites: `f` adds or removes a ♥, `F` shows only your favorites
- Repeat modes, a play queue ("up next"), a sleep timer and a key help overlay (`?`)
- Gapless playback, optional crossfade, a ten band equalizer with presets and ReplayGain
- Synced (`.lrc`) and plain lyrics, shown in an overlay
- Scrobbling to ListenBrainz
- Media keys and desktop media controls (MPRIS) on Linux
- A library cache for fast starts and `crab ctl` to control a running player from scripts
- Playback state (shuffle, repeat, volume, last track and position) restored on the next start
- English and Spanish interfaces with a saved language selector
- A `vim` key preset, a `:` command line, keys you can remap and a CPU and memory readout
- Mouse support: click rows and tabs, double click to play, click the progress bar to seek, scroll wheel
- Playlists that mix tracks from any folder, including files that are not in your library
- Internet radio with live track titles (ICY metadata) and automatic reconnection
- Spotify through Spotify Connect (optional, see the notice below)
- A mini player with seven faceplates (an LCD car-stereo style, classic, slim, stage, digits, cassette and cover), automatic in very small windows
- Six live visualizers (bars, mirror, line, dots, waveform and spectrogram), switchable with a key
- Themes: fourteen built-in ones plus your own, made in the built-in theme editor or defined in a TOML file
- Volume follows the system output volume, so changes made outside CRAB show up

## Install

You need Rust 1.89 or newer and the ALSA development headers.

| Distribution | Packages |
| --- | --- |
| Debian / Ubuntu | `libasound2-dev pkg-config` |
| Fedora | `alsa-lib-devel` |
| Arch | `alsa-lib` |

Then build and install it to `~/.local/bin`:

    make
    make install

On Linux, an interactive `make install` asks whether to register CRAB for double-click opening. The default is No. If you accept, choose individual types such as `mp3`, a combination such as `mp3,flac`, or `all`. The default selection is MP3 only: WAV and all other unselected types keep their current default applications. The launcher uses Kitty when available or the desktop default terminal otherwise. With Kitty, double-clicking a song while CRAB is open plays it in the open window without showing a new terminal; with the default terminal a window may flash briefly before it closes. Files opened from the desktop start playing automatically.

For unattended installs, use `make install ASSOCIATE=yes AUDIO_TYPES=mp3` to associate only MP3, `AUDIO_TYPES=mp3,flac` for a combination, or `AUDIO_TYPES=all` for every currently available audio type. Use `ASSOCIATE=no` to skip associations. Without a terminal, `ASSOCIATE=ask` skips the question. `make desktop AUDIO_TYPES=mp3` enables integration later. Root and staged `DESTDIR` installs never change desktop defaults. Desktop integration requires `xdg-mime` from `xdg-utils`. It also installs the CRAB icon (`assets/crab.svg`) so launchers such as walker, rofi or the desktop menu show it.

Or only build it and run it from the repository:

    make
    ./target/release/crab ~/Music

Spotify support is a Cargo feature that is on by default. Pass `SPOTIFY=0` to `make` to leave it out. `PREFIX` changes the install location, so a system-wide install is `make && sudo make install PREFIX=/usr/local`, and `make uninstall` removes the binary. `make test` runs the tests and `make help` lists the targets. `make` wraps plain `cargo build --release --locked`, which works too.

## Usage

![Keys help overlay](docs/help.png)

    crab [PATH...]   start the player scanning the given folders or files
    crab login       sign in to Spotify (Premium account required)
    crab --formats  list available audio formats
    crab --version
    crab --help

Without arguments CRAB opens the folders you used last time, or `~/Music` the first time. Passing an audio file, including by double-clicking it in the file manager, starts that file automatically from the beginning after scanning. Passing only folders does not start playback. When CRAB is already open (Linux and macOS), audio files passed on the command line or opened from the file manager play in that window and the new process exits at once, so double-clicking a song never starts a second player. Set `single_instance = false` in `config.toml` to always start a new one. Only audio files are forwarded; passing a folder always starts a new CRAB. The same thing is available as `crab ctl open FILE...`.

| Key | Action |
| --- | --- |
| Up / Down, `j` / `k` | select |
| Enter | play |
| Space | pause or resume |
| `n` / `p` | next / previous |
| Left / Right | seek 5 seconds (local files) |
| `+` / `-` | volume |
| `m` | mute |
| `s` | shuffle |
| `R` | repeat: off, all, one |
| `Q` | add the marked tracks, the selected track or the open playlist to the queue |
| `Z` | show the queue (Enter plays now, `x` removes, `X` clears) |
| `S` | sort the library by path, title, artist or album |
| `b` | switch the library between songs, artists and albums |
| `P` | play the selected artist or album; in Songs, play the selected song's whole album |
| `z` | sleep timer: 15, 30, 60 and 90 minutes, then off |
| `y` | next equalizer preset |
| `L` | lyrics of the current track |
| `i` / `E` | import / export an `.m3u` playlist (Playlists tab) |
| `?` | key help |
| `:` | command line |
| `I` | show or hide CPU and memory use |
| `f` / `F` | add or remove a favorite / show only favorites |
| `>` / `<` | next / previous track |
| `o` | choose a music folder |
| `a` / `A` | mark a track / mark all (Library); create a playlist or add files to one (Playlists) |
| `d` / `D` | mark a track of an open playlist / mark all |
| `w` | save the marked tracks to a playlist (Library) |
| `v` | next visualizer |
| `c` | show or hide the clock in the header |
| `M` / `U` | cycle the layout (auto, full, mini) / switch the mini player faceplate |
| `/` | find radio stations (Radio tab); filter the library as you type in the Library tab (Esc clears, Enter keeps) |
| `x` | remove the selected station, playlist or playlist track, press twice |
| `F2` | rename the selected file in Library, or the selected or open playlist in Playlists |
| `t` | open the theme picker |
| `r` | reload the configuration |
| Tab, `1` `2` `3` `4` | switch between Library, Playlists, Radio and Spotify |
| `q` | quit |
| Esc | cancel what is in progress (a station that is connecting, a dialog); it never quits |

### Interface language

Run `:language` inside CRAB to choose **English** or **Español** with the arrow keys and Enter. Esc cancels. You can also use `:language es` or `:language en`; Tab completes the codes. The selection applies immediately and is saved in `~/.config/crab/config.toml`:

```toml
language = "es"
```

English is the default and the fallback for missing translations or an unsupported saved language. The interface, help, dialogs and application messages are translated. `--help` and `--formats` also use the saved language. Commands, shortcuts, track metadata, file paths and playlist names keep their original values. Technical diagnostics from the operating system and dependencies may remain in their original language.

### Renaming local files

In Library, select an individual song and press `F2` (or use `:rename New name.mp3`). The dialog starts with the current file name; `Ctrl-u` clears it and `Esc` cancels. Keep the original extension. CRAB renames the file in the same directory without overwriting an existing entry and updates its internal playlists, favorites, queue and saved playback path. Playback continues. The audio tags are unchanged, so a tagged title may still show the same text. External M3U files and companion lyrics files are not renamed or rewritten. In Playlists, `F2` continues to rename the playlist itself.

### Audio formats

CRAB has a native Rust decoder. Native support includes MP3, MP1/MP2, FLAC, OGG/Vorbis, WAV/PCM, AIFF/PCM and AAC-LC (including AAC in M4A/MP4). A container extension alone does not guarantee support for every codec it can contain.

If FFmpeg is installed, CRAB uses it for additional formats and as a fallback when native decoding fails. This adds codecs such as ALAC, Opus, WMA and WavPack, and formats including APE, CAF, Matroska/WebM audio, TTA, AC-3/E-AC-3, DTS, DSD, AMR, AU/SND and Musepack. The exact codecs available depend on the installed FFmpeg build. Audio is decoded as a stream; an entire track is never loaded into memory. FFmpeg is optional, and native playback still works without it. FFprobe supplies duration and metadata for formats that the native tag reader cannot read; playback works without FFprobe, with less metadata.

Run `crab --formats` to see format groups and backend availability. The scanner and installer share `scripts/audio-formats.tsv`. Associations affect only the selected audio MIME types; support for a format does not make CRAB its default application. Video MIME types are never associated automatically.

To test actual native and FFmpeg decoding, install FFmpeg and run:

    cargo test --locked ffmpeg::tests::decodes_and_seeks_real_formats -- --ignored

### Compact windows

CRAB automatically switches to a compact layout below 80 columns or 24 rows. The library gets priority: the spectrum, cover panel, decorative background, clock and theme label are hidden. Short tab labels and a two-line player keep the track, position and volume visible, with a reduced key footer. In extremely short windows only the current track line remains beneath the list. Resize back to at least 80 by 24 to restore the full layout; playback and key bindings are unchanged, including `Z` for the queue.

### Mini player

![Mini player with the LCD faceplate and the amber theme](docs/mini.gif)

For very small windows CRAB has a mini player that shows only what is playing, like the faceplate of a car stereo. The `lcd` faceplate draws a framed display with a scrolling `Artist - Title`, the position, a progress bar you can click, a small visualizer and a status row (volume, shuffle, repeat, equalizer preset and sleep timer). The other faceplates are:

- `classic`: no frame, no visualizer, a separate artist line.
- `slim`: three frameless lines, with the title, the times, the artist, volume and a thin progress bar.
- `stage`: the visualizer takes most of the space, with the title and progress underneath.
- `cassette`: a framed tape deck with two spinning reels (needs 6 rows, otherwise it shows `lcd`).
- `cover`: the album art of the playing track as a thumbnail next to the title, artist and progress (needs 4 rows and 30 columns, otherwise it shows `slim`).
- `digits`: the elapsed time in large digits next to the title, artist and progress bar (needs at least 36 columns and 3 rows, otherwise it falls back to `slim`).

![The seven faceplates](docs/faceplates.png)

The images are rendered by CRAB's own drawing code with synthetic audio data.

All of them drop rows gracefully as the window gets shorter, down to a single title line.

Press `M` to cycle the layout and `U` to switch the faceplate. Both are saved to `config.toml`, and the commands `:layout [auto|full|mini]` and `:faceplate [lcd|classic|slim|stage|digits|cassette|cover]` do the same:

    layout = "auto"      # auto, full or mini
    faceplate = "lcd"    # lcd, classic, slim, stage, digits, cassette or cover

With `auto` the mini player appears when the window is narrower than 64 columns and shorter than 16 rows, or has fewer than 8 rows. `full` never shows it (the compact layout still applies) and `mini` always does. Playback keys keep working. In the mini player, moving the selection, pressing Enter, `/` or the tab keys opens the list over the faceplate; Enter on a track plays it and closes the list, and Esc closes it.

### Browsing artists and albums

In the Library tab, `b` cycles through Songs, Artists and Albums. You can also jump directly with `:view songs`, `:view artists` or `:view albums`.

Enter opens an artist's albums, then an album's tracks. Tracks are ordered by disc and track number. Enter on a track plays from that point through the album; `P` starts the whole album (or the selected artist), and `Q` adds the selected artist, album or track to the up-next queue. Backspace or Esc goes back, returning to Songs from the top level. Esc clears an active filter first.

In Songs, `P` plays the entire album of the selected song, starting at its first track, including tracks hidden by the current filter. Files without an album tag use their folder as the album.

Album views show the track count and total duration, plus a cover preview when the terminal is wide enough. An unknown duration is marked as unknown, or with `+` when only a partial total is available. `/` filters the grouped views too, and `F` limits them to favorites. `f` adds or removes all tracks of the selected group from favorites.

Grouping uses the album artist tag when present, so compilations stay together. Albums with the same title but different album artists stay separate. Files without an album tag are grouped by their folder.

### Playback options

![Synced lyrics next to the library](docs/lyrics.png)

Library, Playlists and Spotify share the same side panel for cover art when the terminal is at least 80 columns wide. In local views it previews the selected track or group; in Spotify it follows the current track. Kitty displays high-resolution images automatically. Other terminals, including tmux and screen sessions, use colored half blocks. Set `CRAB_COVER_MODE=blocks` to force that fallback. The panel disappears in narrow windows so the music list remains usable.

Tags are read with lofty. Cover art comes from the file itself or from `cover`, `folder`, `front`, `album` or `albumart` (`.jpg` or `.png`) in the same folder.

    [library]
    sort = "path"        # path, title, artist or album

    [audio]
    replaygain = true    # apply the ReplayGain track gain tag when present
    gapless = true       # start the next track without a gap
    crossfade = 0.0      # seconds; above 0 it replaces gapless
    eq = "flat"          # flat, bass, treble, vocal, rock, electronic, loudness
    # eq_bands = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0]   # dB at 31 Hz ... 16 kHz, overrides eq

`y` cycles the equalizer presets and saves the choice. A track is crossfaded only when it is longer than three times the fade.

Lyrics are read from a `.lrc` or `.txt` file with the same name as the track, or from the lyrics tag. With a synced file the current line follows the song.

The last state (shuffle, repeat, volume, track, position and favorites) is stored in `~/.local/state/crab/state.toml`.

### Scrobbling

CRAB can send listens to [ListenBrainz](https://listenbrainz.org). Put your user token (from your ListenBrainz profile) in `config.toml`, or in the `CRAB_LISTENBRAINZ_TOKEN` environment variable:

    [scrobble]
    listenbrainz_token = ""

The playing track is announced as "now playing", and it is scrobbled after half of it (or four minutes) has been played. Tracks shorter than 30 seconds are not scrobbled.

### Media keys

On Linux CRAB registers as an MPRIS player, so media keys, desktop widgets and `playerctl` work. The cover is shown there too. This part is not available on macOS or Windows yet.

### Mouse

Click a row to select it and double click to play it. Click a tab to switch, click the progress bar to seek (local files), scroll to move the selection. Set `mouse = false` in `config.toml` to turn it off.

### Key presets

![Visual selection with the resource badge](docs/visual.png)

CRAB has three key presets, chosen with `:keys crab`, `:keys vim` or `:keys custom` (or `preset` in `config.toml`).

| Preset | Keys |
| --- | --- |
| `crab` | The default. Arrows, Page Up/Down, Home and End to move, and the action keys listed above. |
| `vim` | Everything in `crab`, plus `j` `k` `h` `l`, `gg` and `G`, Ctrl-d and Ctrl-u, `V` visual selection and counts. |
| `custom` | A copy of `crab` or `vim` with your own changes. |

`crab` and `vim` are never modified. Any change you make goes to `custom`, so switching back to `crab` or `vim` is always possible, and your custom keys are kept for later.

In the `vim` preset a number typed before an action repeats it: `5j` moves five rows, `9n` skips nine tracks, `7G` goes to row 7. Counts start with a digit that is not a tab key (5 to 9) and can continue with any digit, so `15j` works. `V` starts a visual selection in the Library or in an open playlist: move with `j` and `k` and every track in the range is marked.

### Commands

![The command line](docs/commands.png)

`:` opens a command line at the bottom. Tab completes command names, action names and values (`:eq ro` becomes `:eq rock`); when several options match they are listed in the footer and Tab cycles through them. Up and down recall the previous commands. Rarely used actions are also available as commands:

| Command | Does |
| --- | --- |
| `:sort album` | sort by path, title, artist or album |
| `:rename New name` | rename a Library file or playlist (`:rename` opens the dialog; file names keep their extension) |
| `:language [en\|es]` | choose the interface language; no argument opens the selector |
| `:view albums` | browse songs, artists or albums |
| `:sleep 30` / `:sleep off` | sleep timer in minutes |
| `:eq rock` | equalizer preset |
| `:repeat all` / `:shuffle on` | playback modes |
| `:volume 60` | volume in percent |
| `:seek 1:30`, `:seek +10` | seek to a time or by seconds |
| `:theme name`, `:viz mirror` | switch theme or visualizer |
| `:tab radio`, `:save`, `:import`, `:export` | jump and open dialogs |
| `:shuffle`, `:mute`, `:fade 3` | shuffle, mute, crossfade length in seconds |
| `:goto text` | select the first track that matches |
| `:play text` | play the first track that matches |
| `:find text`, `:find` | filter the library, or clear the filter |
| `:add text` | queue every track that matches |
| `:fav`, `:favs` | toggle a favorite, show only favorites |
| `:keys vim`, `:map`, `:unmap`, `:reset` | key presets and remapping, see below |
| `:stats` | CPU, memory and uptime of CRAB |
| `:play`, `:pause`, `:next`, `:prev`, `:stop`, `:queue`, `:lyrics`, `:clock`, `:reload`, `:folder`, `:help`, `:quit` | the matching actions |

### Controlling a running CRAB

`crab ctl` sends a command to the CRAB that is already open, so shell scripts, status bars and global shortcuts can drive it. It accepts every `:` command listed above, plus `toggle` to pause or resume:

    crab ctl next
    crab ctl volume 60
    crab ctl seek +10
    crab ctl play "midnight run"
    crab ctl toggle

`crab ctl status` prints the current state as JSON (`state`, `title`, `artist`, `album`, `position`, `duration`, `volume`, `muted`, `shuffle` and `repeat`), which is easy to use with `jq`:

    crab ctl status | jq -r '"\(.artist) - \(.title)"'

The exit code is 0 when the command worked and 1 when CRAB is not running or the command failed, with the reason on stderr. The socket is `crab.sock` in `$XDG_RUNTIME_DIR` and is only available to your user. It is not available on Windows.

### Remapping keys

From inside CRAB, `:map sleep Z` binds an action and saves it. `:map sleep` shows its keys, `:unmap sleep` removes them, and `:reset sleep` goes back to the key of the preset it started from. The first change switches to the `custom` preset, based on the preset you were using.

The same thing in `config.toml`:

    [keys]
    preset = "custom"
    base = "vim"           # crab or vim: what custom starts from

    [keys.custom]
    sleep = "Z"
    next = ["n", ">", "ctrl-n"]
    lyrics = []            # no key

A binding replaces the keys of that action and takes a key away from any other action that used it. A key is a single character, or one of `space`, `enter`, `esc`, `tab`, `backtab`, `backspace`, `delete`, `up`, `down`, `left`, `right`, `home`, `end`, `pageup`, `pagedown`, `f1` to `f12`, optionally with the `ctrl-` prefix. The action names are the ones `:map` accepts: quit, cancel, back, search, repeat, queue, queue-view, help, mark, mark-all, sort, library-view, play-group, track-mark, track-mark-all, save, remove, open-list, rename, import, export, sleep, eq, lyrics, visualizer, clock, folder, tab-next, tab-prev, tab-1 to tab-4, up, down, page-up, page-down, half-up, half-down, top, bottom, play, pause, next, prev, seek-forward, seek-back, volume-up, volume-down, mute, theme, reload, shuffle, visual, command, stats, favorite and favorites.

The key help (`?`) and the footer always show the keys you have now.

### Resource usage

`I` shows or hides the CPU and memory used by CRAB next to the badges of the player (for example `cpu 3% · 41 MB`), and `:stats` prints the detail with the uptime. The CPU is a percentage of one core. The visibility set with `I` is saved immediately and restored on the next start.

### Library cache

CRAB keeps the tags and durations it has read in `~/.cache/crab/library.json` and only reads again the files whose size or modification time changed, so large libraries open quickly after the first scan. The cache can be deleted at any time and is rebuilt automatically.

### Folder browser

Press `o` to browse folders without leaving CRAB. Enter opens a folder, Backspace goes up, Space makes the current folder your library, `a` adds it to the library, `/` lets you type a path, `~` jumps to your home folder and `.` shows hidden folders. The chosen folders are remembered for the next start. Folders given on the command line take priority.

### Playlists

The Playlists tab (`2`) holds your playlists. They are not tied to the library folders, so one list can mix tracks from anywhere on disk.

To create a list from files that are not in your library, open the Playlists tab and press `a`, type a name, then browse to the files. In the browser Enter opens a folder or adds the highlighted file, Space marks files or folders (a `+` appears, and marks are kept while you move between folders), `a` adds everything marked, `A` adds every audio file in the current folder, and Esc finishes. A marked folder is searched recursively. Press `a` inside an open playlist to add more later.

To build one from tracks you already see in the Library tab, press `a` on each track to mark it (a `+` appears) or `A` to mark all of them (again to clear), then `w` and type a name. Typing the name of an existing list adds to it, and Up and Down cycle through the lists you have. Without marks, `w` saves the selected track.

Press `F2` on a playlist or inside one to rename it. The dialog starts with its current name; Ctrl-u clears it. Empty names and names already used by another playlist are rejected. Renaming preserves the tracks and current playback.

Inside an open playlist, `d` marks tracks and `D` marks all of them, and `x` twice removes the marked tracks (or the selected one when nothing is marked).

On the list of playlists, Enter plays the selected playlist from its first track, continuing through the list (shuffle applies to what comes next), and `e` opens it to see and edit its tracks. Inside an open playlist, Enter plays from the selected track. Esc or Backspace goes back to the list of playlists, and `x` twice deletes the selected playlist. Missing files are shown in the error color and skipped. Playlists are saved in `~/.config/crab/playlists.toml`.

### Visualizers

Press `v` to cycle through the visualizers. The one you leave selected is saved to `config.toml` and used on the next start.

| Style | Looks like |
| --- | --- |
| `bars` | classic spectrum bars with peak markers |
| `mirror` | the same bars, mirrored above and below a center line |
| `line` | the spectrum as a smooth line |
| `dots` | the spectrum as a stippled area |
| `wave` | the waveform of the audio, like an oscilloscope |
| `waterfall` | a spectrogram: the spectrum scrolling down over time |

`bar_width` and `gap` apply to `bars` and `mirror`, and `peaks` to `bars`.

### Clock

Press `c` to show or hide a clock in the header, next to the theme name. It is shown in the accent color, and it is left out when the window is too narrow to fit it beside the tabs. Whether it is shown is remembered between runs.

    [clock]
    show = false
    hour12 = false
    seconds = true

`hour12 = true` switches to a 12 hour clock with an AM or PM label. With `seconds = false` the clock shows only hours and minutes and the colon blinks every second.

## Radio

Stations live in `~/.config/crab/stations.toml`, which is created on first run:

    [[station]]
    name = "My station"
    url = "https://example.com/stream.mp3"

MP3, AAC and Ogg streams work, and `.pls` and `.m3u` playlist URLs are resolved automatically. HLS streams (`.m3u8` lists of segments) are not supported.

### Finding stations

Press `/` in the Radio tab to search the community directory at [radio-browser.info](https://www.radio-browser.info). The country field starts with the one from your locale (for example `ES` for Spanish stations), and the name field is optional: leave it empty to see the most voted stations of that country. Enter searches, Tab moves between the fields and the results, and Enter on a result saves it to `stations.toml` and starts playing it. Only streams CRAB can play are listed. Press `x` twice on a station to remove it from your list.

## Spotify

After `crab login`, CRAB appears as a Spotify Connect device named "CRAB". Open Spotify on any device and pick it from the devices menu. The audio plays through CRAB and drives the spectrum bars. CRAB has no search of its own: you choose what to play from the Spotify app.

CRAB is an independent project. It is not affiliated with, endorsed by or sponsored by Spotify. The integration is built on [librespot](https://github.com/librespot-org/librespot), an unofficial open source client, whose authors warn that using it to connect to Spotify is probably forbidden by Spotify's terms and that you use it at your own risk. A Spotify Premium account is required. If you are not comfortable with that, build CRAB without the `spotify` feature.

## Configuration

`~/.config/crab/config.toml` is created on first run. Press `r` inside CRAB to reload it.

    theme = "crab"
    show_art = true
    art_strength = 0.35
    art_file = "~/.config/crab/art.txt"

    [visualizer]
    style = "bars"
    bar_width = 2
    gap = 1
    peaks = true

    [themes.mine]
    base = "nord"
    accent = "#ff8800"
    bars = ["#5e81ac", "#88c0d0", "#ebcb8b"]

Built-in themes: `crab`, `synthwave`, `ocean`, `matrix`, `nord`, `dracula`, `gruvbox`, `mono`, `paper`, `rustbox` and four car-stereo display themes, `amber`, `lcd`, `vfd` and `led`, that suit the mini player.

### Theme picker and editor

![Theme picker](docs/themes.png)

Press `t` to open the theme picker. Moving through the list previews each theme live, Enter keeps the one you chose and saves it to `config.toml`, and Esc goes back to the previous one.

Press `n` in the picker to generate a whole theme from a single color. Choose the accent with the arrow keys (left and right change the hue, up and down the lightness, PgUp and PgDn the saturation), switch between a dark and a light variant with `m`, and the interface updates as you go. Enter takes you to the editor to fine tune it. Press `e` in the picker to edit the highlighted theme instead, or `x` to delete one of your own themes (it asks for confirmation). Built-in themes cannot be deleted.

![Generating a theme from one color](docs/generator.png)

In the editor, Enter on a color opens the same color picker, and `#` lets you type a hex value such as `#ff5a4e`. `d` clears the optional `background` and `art` colors, `+` and `-` add or remove colors of the bar gradient (2 to 6), and `s` asks for a name and writes the theme to the `[themes.<name>]` section of `config.toml`, leaving the rest of the file untouched. Esc discards the changes.

![Theme editor](docs/editor.png)

A custom theme can set `base`, `background`, `text`, `dim`, `border`, `accent`, `secondary`, `on_accent`, `error`, `ok`, `art` and `bars`, a list of two or more colors that form the bar gradient. Anything you leave out is inherited from the base theme. Defining a theme with a built-in name overrides it.

A crab is drawn behind the lists and scales with the terminal size. `art_strength` (0.05 to 1.0) sets how bright it is, `show_art = false` hides it, and `art_file` replaces it with any text file, centered behind the lists.

## Files

| Path | Purpose |
| --- | --- |
| `~/.config/crab/config.toml` | themes and display options |
| `~/.config/crab/stations.toml` | radio stations |
| `~/.config/crab/playlists.toml` | playlists |
| `~/.local/state/crab/library_roots.txt` | folders remembered from the folder browser |
| `~/.cache/crab/crab.log` | error log |
| `~/.cache/crab/spotify/` | saved Spotify credentials |

## Support

CRAB is free and open source. If you enjoy it and want to give something back, you can [buy me a coffee on Ko-fi](https://ko-fi.com/juaprebo). Donations are voluntary, unlock nothing and have no relation to the Spotify integration.

## Contributing

See [Architecture and translations](docs/architecture.md) for feature modules, the four layers inside each module, injected services and translation conventions.

Issues and pull requests are welcome. Run `cargo fmt` and `cargo test` before sending a change. Unless you state otherwise, any contribution you submit is licensed under the same terms as the project, as described below.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.
