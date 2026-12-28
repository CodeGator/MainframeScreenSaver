# MainframeScreenSaver

A screen saver for Windows, written in Rust: sit at the console of a UNIVAC CP-642B / AN/USQ-20,
a Navy computer of the 1960s, and watch it work. It is drawn as it runs, so the lights never fall
into the same pattern twice.

<p align="center">
  <a href="https://github.com/CodeGator/MainframeScreenSaver/actions/workflows/check.yml?query=branch%3Amain"><img alt="Check status" src="https://img.shields.io/github/actions/workflow/status/CodeGator/MainframeScreenSaver/check.yml?branch=main&style=flat-square&label=check&labelColor=16222c&logo=github&logoColor=white"></a>
  <a href="https://github.com/CodeGator/MainframeScreenSaver/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/CodeGator/MainframeScreenSaver?style=flat-square&label=release&labelColor=16222c&color=fad21e"></a>
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-fad21e?style=flat-square&labelColor=16222c"></a>
  <br>
  <img alt="Runs on Windows x64" src="https://img.shields.io/badge/runs%20on-Windows%20x64-fad21e?style=flat-square&labelColor=16222c">
  <img alt="Written in Rust" src="https://img.shields.io/badge/written%20in-Rust-fad21e?style=flat-square&labelColor=16222c&logo=rust&logoColor=white">
</p>

<p align="center">
  <a href="https://github.com/CodeGator/MainframeScreenSaver/releases/latest"><img alt="Download MainframeScreenSaver for Windows" height="40" src="https://img.shields.io/badge/Download%20for%20Windows-16222c?style=for-the-badge"></a>
</p>

![The console at work](docs/images/mainframe.png)

![Red lamps on the night watch](docs/images/night-watch.png)

![Amber lamps in a bright room](docs/images/bright-room.png)

## What you see

The computer goes from job to job, and falls quiet for a moment between one and the next:

| Job | Lamps |
| --- | --- |
| Computing | Everything changing at random |
| Long arithmetic | Bits marching across the registers |
| Reading through memory | One row after another, with the address counting up |
| Waiting on equipment | The input and output channels, busier than the rest |

Some stretches are slow enough to follow, and most are a fast shimmer. On the left are the input
and output channels, beside the selector knobs and above them the registers, and below them the
words moving in and out of memory. To the right are the power and operating controls, with a meter
of hours on.

The lamps are a likeness from a sailor's memory of the machine, not an emulation of it. The layout
follows photographs of the console. The drawers under
the panel are there to fill the screen.

## Install

Download the `.msi` from the
[latest release](https://github.com/CodeGator/MainframeScreenSaver/releases/latest) and run it,
then choose **MainframeScreenSaver** in Windows' screen saver settings. The
installer is not code-signed, so Windows may warn before running it.

## Build

```powershell
cargo build --release
Copy-Item target\release\MainframeScreenSaver.exe target\release\MainframeScreenSaver.scr
```

Copy `MainframeScreenSaver.scr` somewhere permanent, then right click it and choose
**Install**. Windows runs the file from where it is.

To build the installer (`.msi`), run `tools\build-installer.ps1`. It needs the WiX Toolset v5.

## Switches

| Switch | Does |
| --- | --- |
| `/s` | Run full screen: the panel on the main monitor, and the others black |
| `/p <handle>` | Draw in the preview box |
| `/c` or none | Show the settings |

## Where things are

| Path | Holds |
| --- | --- |
| `src/machine.rs` | The jobs, and how the lamps blink |
| `src/panel.rs` | Where everything is on the panel, in the pixels of a photograph of it |
| `src/scene.rs`, `src/panel.wgsl` | Drawing |
| `src/gpu.rs` | The graphics device |
| `src/saver.rs` | Windows, timer and input |
| `src/solo.rs` | Keeps CodeGator screen savers from running on top of one another |
| `src/host.rs` | Whether the computer is on its battery |
| `src/settings.rs` | The Settings dialog |
| `src/options.rs` | Settings stored in the registry |
| `src/about.rs` | The About window |
| `src/picture.rs` | Saves the pictures above, larger: `cargo test --release -- --ignored` |
| `assets/` | The About icon |

## Settings

| Setting | Does |
| --- | --- |
| Quality | Low, Medium or High. Choose a lower one if it stutters or the computer runs hot |
| Lamps | Neon orange, amber, red or white |
| Room Light | Night watch, dim or bright |
| Speed | From 1, slow, to 5, fast |
| Go Dark After | 15 minutes, 30 minutes, 1 hour, or never, to protect the display |
| Dim and slow down on battery | Dimmer, and half as much work, while unplugged |

<img alt="The Settings window" src="docs/images/settings.png" width="304">

## Battery

With **Dim and slow down on battery**, the screen saver is dimmer, coarser and draws half as often
while the computer is unplugged.

## License

MIT; see [LICENSE](LICENSE).

UNIVAC is a trademark of its owner. The name appears because it is on the machine this portrays;
the project is not affiliated with or endorsed by its makers or their successors.

Copyright (c) 2026 CodeGator
