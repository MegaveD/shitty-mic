# shitty-mic

**English** | [Русский](README.ru.md)

A Windows app that makes your voice sound like it comes from a terrible microphone:
loud and distorted, with background whine, echo, a quiet voice buried in noise, rustling over your speech,
dropouts and dull Geiger counter clicks.

You only hear the effects where the virtual microphone is selected. For example, your game gets the ruined sound,
while Discord, set to your real microphone, still gets your clean voice.

![App window](docs/screenshot.en.jpg)

## How it works

```
real microphone -> shitty-mic.exe (effects) -> CABLE Input -> CABLE Output -> game
real microphone ------------------------------------------------------------> Discord
```

The virtual microphone comes from a free driver, [VB-Audio Virtual Cable](https://vb-audio.com/Cable/).

## Setup

1. Install VB-Audio Virtual Cable: run `VBCABLE_Setup_x64.exe` as administrator,
   click **Install Driver** and restart the PC.
2. Download `shitty-mic.exe` from Releases (or build it yourself, see below) and run it.
3. In the app, set **INPUT** to your real microphone and **OUTPUT** to `CABLE Input`, then press **START**.
4. In the game, select `CABLE Output` as the microphone. If the game has no microphone setting, make
   `CABLE Output` the default microphone in Windows.
5. In Discord, select your real microphone explicitly instead of "Default".

Turn off noise suppression in the game, otherwise it will remove the whine, noise and echo.

## Controls

| Control | What it does |
|---|---|
| List in the top right corner | language: English or Russian |
| START / STOP | turns audio processing on and off |
| BYPASS | sends your clean voice to the game |
| MONITOR | plays the result in your headphones |
| VOLUME | overall output volume. The output is always another 3 dB quieter, even in bypass |
| PRESETS | ready-made sets: very loud, background whine, echo, quiet voice with loud noise, cheap headset, bad connection, everything (a little of each effect) |
| EFFECT CHAIN | click a block to show its knobs, click its lamp to turn it on or off |
| Knobs | drag up or down, double-click to reset |

On first launch the app uses Russian on Russian Windows and English everywhere else.
Settings are saved to `настройки.txt` ("settings") next to the app.

## Effects

| Block | Knobs |
|---|---|
| FILTER | low and high cut, for a cheap headset or telephone sound |
| VOICE | voice volume, noise pump (raises the background to speech level during pauses) |
| NOISE | hiss, 50 Hz hum |
| WHINE | volume and frequency of the whine |
| GEIGER | volume and average clicks per second (dull clicks at random intervals) |
| DRIVE | gain, distortion |
| BITS | bit depth, for a rough digital sound |
| ECHO | level, delay, number of repeats |
| LINK | rustle (only while you speak, gone in pauses), dropouts |

## Building from source

Written in Rust: audio through [cpal](https://crates.io/crates/cpal), window through [egui](https://crates.io/crates/eframe).

```
cd rust
cargo build --release
```

The result is `rust/target/release/shitty-mic.exe`. To check effect levels: `cargo test --release -- --nocapture`.

- `rust/src/main.rs` - window, device selection, audio streams, settings
- `rust/src/ui.rs` - look: lamps, buttons, meters, knobs
- `rust/src/effects.rs` - effects and presets
