# M462 Equalizer — plugin manual

The Ward-Beck M462 Equalizer (1974|7) is a three-band console equaliser module on the RTO-144 edge connector:
a unity-gain preamp, four summing amplifiers and 4-126 filter networks, with an INSERT switch that bypasses the
equaliser. This plugin is that module as a VST3 / CLAP plugin (and a standalone program) with its front panel, three
sweepable bands of ±15 dB. The panel layout and ranges are inferred from a concept rendering, not from an M462
drawing.

## Install

Free. No key, no activation.

| Format | Linux | Windows | macOS |
|---|---|---|---|
| VST3 | `~/.vst3` | `C:\Program Files\Common Files\VST3` | `/Library/Audio/Plug-Ins/VST3` or `~/Library/Audio/Plug-Ins/VST3` |
| CLAP | `~/.clap` | `C:\Program Files\Common Files\CLAP` | `/Library/Audio/Plug-Ins/CLAP` or `~/Library/Audio/Plug-Ins/CLAP` |

Copy `wbs-m462.vst3` and/or `wbs-m462.clap` from the [releases](https://github.com/WardBeckSystems/MODULES.FILTERS.M462-Equalizer-Module/releases/latest) into the folder, then rescan in the host.

Standalone: `wbs-m462-standalone` opens the panel without a DAW. With no backend given it tries JACK first.
`--backend dummy` runs with no audio device at all; `--help` lists the backends, sample rate, period size and devices.

Build from source:

```bash
cargo xtask bundle wbs-m462 --release        # target/bundled/wbs-m462.vst3 and wbs-m462.clap
cargo run --release --features standalone --bin wbs-m462-standalone
```

## The panel

![M462 panel, numbered](manual/panel.png)

The panel stands upright as in the console: WBS badge and model at the top, HF, MF, LF downward, EQ at the foot.
The WBS logo bottom right opens ward-beck.ca.

## Controls

| # | Control | Range | Default | What it does |
|---|---|---|---|---|
| 1 | HF FREQ | 1.6 … 24 kHz | 8.0 kHz | Turnover (shelf) or centre (bell) of the HF band. |
| 2 | HF BELL | in / out | out | Out = high shelf (slope 1). In = bell, Q 0.9: lift or dip a region and leave the very top alone. |
| 3 | HF | −15 … +15 dB | 0.0 dB | HF boost / cut. At 0 dB the band is switched out of the path. Air and presence, or de-harshing. |
| 4 | MF FREQ | 400 Hz … 5.4 kHz | 1.2 kHz | Centre of the mid bell. |
| 5 | Q H / L | in / out | out | Mid bandwidth. Out = L, wide (Q 0.7). In = H, narrow (Q 2.5): for notching a ring or picking out one element. |
| 6 | MF | −15 … +15 dB | 0.0 dB | Mid boost / cut. |
| 7 | LF FREQ | 25 … 400 Hz | 100 Hz | Turnover (shelf) or centre (bell) of the LF band. |
| 8 | LF BELL | in / out | out | Out = low shelf (slope 1). In = bell, Q 0.9: add body around a note without lifting the rumble below it. |
| 9 | LF | −15 … +15 dB | 0.0 dB | LF boost / cut. |
| 10 | EQ | in / out | in | Out = straight through, sample for sample. In = the three bands. |
| 11 | EQ lamp (red) | on / off | on | Lit while EQ is in. |

## Pressed in

![M462 panel, buttons pressed in](manual/panel-pressed.png)

Both BELL keys and the Q key are in: HF and LF become bells, the mid goes narrow (H). The caps sit lower and
greyer. EQ was already in and stays lit.

## Signal flow

```mermaid
flowchart LR
  IN[input] --> EQ{EQ in?}
  EQ -- out --> OUT[output]
  EQ -- in --> LF[LF shelf / bell<br/>25 … 400 Hz] --> MF[MF bell<br/>400 Hz … 5.4 kHz, Q 0.7 / 2.5] --> HF[HF shelf / bell<br/>1.6 … 24 kHz] --> OUT
```

Each band is a biquad per channel. A band at 0 dB is skipped.

## Operating tips

- Knobs: drag up / down to turn, Shift while dragging for fine, scroll for 1 % steps, double-click for the default.
- Push-buttons latch: a click toggles. Pressed in = on; the cap sits lower and darker.
- The engraved frequency figures are a guide only: the knob's taper does not match them, and the pointer standing on
  a figure means a lower frequency than printed. Read the exact value in the host's parameter view.
- Find a problem with the narrow Q: MF up +10 dB, sweep until it jumps out, then cut.
- Use the shelves for broad tone, the BELL keys when the extreme top or bottom should stay where it is.
- Compare with EQ: out is a true bypass, and the module adds no gain of its own.

## In the Ward-Beck Audio Tap

The same DSP (`wbs-m462` with `default-features = false`) runs as an insert in Ward-Beck-Plugin-Core's `inserts`
crate, id `M462`. The Tap's `/api/inserts` and the XTM's FILTERS rack (paired with an M464) set it by name:
`eq_in`, `lf_bell`, `lf_hz`, `lf_gain_db`, `mf_q_high`, `mf_hz`, `mf_gain_db`, `hf_bell`, `hf_hz`, `hf_gain_db`, each
checked against the panel's range. Switching the insert off bypasses it. It has no meters.

## Check-in with the Audio Tap

While an instance is loaded in a DAW (Digital Audio Workstation), it tells a Ward-Beck Audio Tap on the same computer
that it is there: every 30 seconds it sends its model, name, format (VST3, CLAP or standalone), version and the name of
the host program to `http://127.0.0.1:8467/api/daw`. The XTM's M5212 DOWNLOADS module then lists it. Nothing leaves the
computer, no audio is sent, and with no Tap running nothing happens.

## Specifications

| | |
|---|---|
| Latency | 0 samples |
| Sample rates | any the host runs; filters recomputed on a rate change |
| Channels | stereo in / out, or mono in / out (the DSP itself takes up to 16) |
| Parameters | 10 (3 gain, 3 frequency, 4 switches) |
| Smoothing | none: coefficients change at the start of the next block |
| Formats | VST3, CLAP, standalone |
| Version | 26.12.30 |

## Troubleshooting

- **No change in sound.** Check EQ is in (red lamp lit), and that a gain knob is off 0 dB: a band at 0 dB does nothing, whatever its frequency or shape.
- **The host does not list it.** Check the bundle is in the VST3 / CLAP folder above, not a subfolder of a subfolder, then rescan.
- **Standalone will not start on Linux.** Without a JACK server, run `wbs-m462-standalone --backend dummy` (no audio) or pick another backend from `--help`.
- **Clicks while sweeping.** Parameters are not smoothed; sweep with the material stopped, or automate slowly.
- **More than two channels.** The plugin offers stereo and mono only; on a surround bus use one instance per pair, or the Tap insert.

Anthony Peter Kuzub — Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). Licensed under the Apache License 2.0; maintainer: i@like.audio
