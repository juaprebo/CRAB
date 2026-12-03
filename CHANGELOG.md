# Changelog

## 0.2.0

### Added

- Mini player for very small windows, with seven faceplates: `lcd`, `classic`, `slim`, `stage`, `digits`, `cassette` and `cover`. It appears automatically below 64 columns by 16 rows (or under 8 rows). `M` cycles the layout (`auto`, `full`, `mini`), `U` switches the faceplate, and `:layout` and `:faceplate` do the same with completion. Both choices are saved.
- Four car-stereo display themes: `amber`, `lcd`, `vfd` and `led`.
- `crab ctl` to control a running player from scripts, and audio files opened from the file manager now play in the running window instead of starting a second player.
- A library cache so the library loads quickly on later starts.
- Extended audio formats through FFmpeg, desktop integration for audio file types and the CRAB icon.
- Artist and album browsing with unified cover art, favorites and command completion.
- Playlist and file renaming, vim key preset with remappable keys, a `:` command line and a CPU and memory readout.
- Synced and plain lyrics, ListenBrainz scrobbling, MPRIS media controls, equalizer, ReplayGain, gapless playback and crossfade.
- A saved playback state, a header clock and English and Spanish interfaces.

### Changed

- The source is organized into feature modules with four layers each, described in `docs/architecture.md`.
- Build and install go through a `Makefile`.

## 0.1.0

Initial release: terminal player for local files, internet radio and Spotify with a live spectrum analyzer, themes and a theme editor.
