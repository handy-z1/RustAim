<div align="center">

<p><b>English</b> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.ja.md">日本語</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.th.md">ไทย</a></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/logo-on-dark.svg">
  <img src="docs/assets/logo-on-light.svg" alt="RustAim" width="340">
</picture>

<h3>The crosshair overlay you draw yourself.</h3>

<p>Pixel by pixel, from layers or from any picture. Native Rust, about 16 MB of memory while you play,<br>and no account, ads or paywall.</p>

<p>
  <a href="https://github.com/handy-z1/RustAim/releases/latest"><img src="https://img.shields.io/badge/download-latest-FF5A1F?style=for-the-badge" alt="Download the latest release"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-000000?style=for-the-badge" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/price-free%20forever-000000?style=for-the-badge" alt="Free, no paid tier">
</p>
<p>
  <img src="https://img.shields.io/badge/made%20with-Rust-000000?style=flat-square&logo=rust&logoColor=white" alt="Made with Rust">
  <img src="https://img.shields.io/badge/UI-GPUI-000000?style=flat-square" alt="Built with GPUI">
  <img src="https://img.shields.io/badge/no-Electron%20%C2%B7%20telemetry%20%C2%B7%20account-000000?style=flat-square" alt="No Electron, no telemetry, no account">
  <a href="LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-000000?style=flat-square" alt="License: MIT or Apache-2.0"></a>
</p>
<p>
  <a href="https://github.com/handy-z1/RustAim/releases/latest"><img src="https://img.shields.io/github/v/release/handy-z1/RustAim?style=flat-square&color=000000&label=version" alt="Latest version"></a>
  <a href="https://github.com/handy-z1/RustAim/releases"><img src="https://img.shields.io/github/downloads/handy-z1/RustAim/total?style=flat-square&color=000000" alt="Downloads"></a>
  <a href="https://github.com/handy-z1/RustAim/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/handy-z1/RustAim/ci.yml?branch=main&style=flat-square&label=build" alt="Build status"></a>
  <a href="https://github.com/handy-z1/RustAim/stargazers"><img src="https://img.shields.io/github/stars/handy-z1/RustAim?style=flat-square&color=000000" alt="Stars"></a>
</p>

<p>
  <a href="https://github.com/handy-z1/RustAim/releases/latest"><b>Download</b></a> ·
  <a href="#why-rustaim">Why RustAim</a> ·
  <a href="#features">Features</a> ·
  <a href="#anti-cheat">Anti-cheat</a> ·
  <a href="#questions">Questions</a> ·
  <a href="#keyboard-shortcuts">Shortcuts</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

<img src="docs/screenshots/editor.png" alt="The RustAim editor: presets with pictures on the left, the RustAim logo drawn in pixels on a zoomed grid in the middle, and pen size, color and the crosshair at actual size on six backgrounds on the right" width="100%">

<sub>Drawing a crosshair pixel by pixel. The right column shows it at its actual size on six backgrounds.</sub>

</div>

<details>
<summary><b>Table of contents</b></summary>

- [Why RustAim](#why-rustaim)
- [Get RustAim](#get-rustaim)
- [Features](#features)
- [Anti-cheat](#anti-cheat)
- [Questions](#questions)
- [Keyboard shortcuts](#keyboard-shortcuts)
- [Config file](#config-file)
- [Performance](#performance)
- [Build it yourself](#build-it-yourself)
- [Join in](#join-in)
- [License](#license)

</details>

## Why RustAim

<p align="center"><b>16 MB</b> of memory while you play · <b>0.001%</b> of one CPU core · <b>one 13 MB exe</b> · <b>51</b> ready-made crosshairs</p>

<table>
<tr>
<td width="33%" valign="top"><b>Free for good</b><br>Every feature is free. No "Pro" tier, no trial, no locked presets and no ads.</td>
<td width="33%" valign="top"><b>Stays on your PC</b><br>No servers, no cloud sync, no account and no telemetry. Nothing about you leaves your machine.</td>
<td width="33%" valign="top"><b>Light</b><br>It redraws only when something changes, so it uses next to nothing while you play (<a href="docs/PERF.md">measurements</a>).</td>
</tr>
<tr>
<td width="33%" valign="top"><b>Stays out of the game</b><br>A separate window on top of the game. It never touches the game itself (<a href="#anti-cheat">what it never does</a>).</td>
<td width="33%" valign="top"><b>Draw anything</b><br>A pixel editor, layers of lines, circles and shapes, or any picture. Paste a Valorant or CS2 code to start from your in-game crosshair.</td>
<td width="33%" valign="top"><b>Open and yours</b><br>MIT or Apache-2.0. Your settings are one plain <code>config.toml</code> to back up, share or edit by hand.</td>
</tr>
</table>

## Get RustAim

1. Download `RustAim-setup-x.y.z.exe` from the [latest release](https://github.com/handy-z1/RustAim/releases/latest).
2. Run it. It installs RustAim for you alone, without administrator rights, and adds it to the Start menu. There's no runtime to add.
3. The editor opens on the first run. After that, click the tray icon or start RustAim again.

> [!NOTE]
> The installer isn't code-signed yet, so Windows SmartScreen may warn you the first time. Click **More info**, then **Run anyway**. Each release lists the installer's SHA-256 hash for checking the download.

> [!IMPORTANT]
> RustAim never hooks into a game, so it can't show over games running in true *exclusive* fullscreen. Use **borderless** or **windowed fullscreen**.

## Features

**Make a crosshair**
- **Draw it pixel by pixel:** pencil, eraser, line, rectangle, ellipse, fill, color picker and mirroring.
- **Use a picture:** choose a PNG, JPG, GIF, WebP or BMP file, drop it on the editor or paste it. RustAim can tilt it, remove its background, color it or turn it into pixels that you can draw on.
- **Build it from layers:** 1 to 12 lines at any angle, outer lines, dot, circle, outline and nine shapes, from triangle and chevron to star and heart. Most layers can have a color of their own.
- **Make it move:** spin, pulse, fade or run through all colors at any speed, and spread while you fire.
- **Bring your game crosshair:** press Ctrl+V anywhere in the editor to import a Valorant or CS2 crosshair code.
- **Share it:** copy any crosshair as a short RustAim code that others can paste, or save it as a transparent PNG.
- **Take it into your game:** copy it as a Valorant or CS2 crosshair code. RustAim says what the game can't show, such as a circle.
- **Start from 51 ready-made crosshairs**, including RustAim's logo, Rust's gear and a crab.

**An editor that works like a graphics program**
- A pixel canvas with rulers, grid, zoom and pan, a list of layers, and the selected layer's properties.
- Pull the handles on the canvas, or use the sliders and numbers. Every change shows on the real crosshair right away.
- The crosshair at its actual size on six backgrounds, from black to grass and sky.
- Undo and redo for everything you do to a preset, and pixel-perfect centering with 1px nudging.
- Scale any crosshair 2x, 3x or 4x, pixel for pixel, so that it keeps its look on a 1440p or 4K monitor.

**While you play**
- **A crosshair for each game:** pick a preset for a game, and RustAim switches when that game comes to the front. It can also stay hidden everywhere else.
- **While you aim**, hide the crosshair, show it only then, or switch to another preset. Works with the right, middle or side mouse buttons, held or pressed once (off by default).
- **Gone in menus:** the crosshair can hide while the game shows the mouse pointer, such as in its menus, map or inventory (off by default).
- Up to 100 presets with pictures, which you can drag into any order, switched from the tray icon or with global hotkeys: next, previous, or one hotkey for each preset.
- Works on any monitor: the primary one, a fixed one, or the one with the active window.
- Comes back by itself: after sleep, when monitors come and go, and when a game puts itself on top again.
- Can start with Windows (off by default).

## Anti-cheat

RustAim is a separate program that draws a transparent, click-through window on top of your screen. It never touches the game itself.

| RustAim never | |
|---|---|
| Injects code into a game | No DLLs, no hooks into DirectX or Vulkan |
| Reads or writes game memory | It never opens the game's process |
| Sends input | No simulated keys or clicks |
| Looks at your screen | No screen capture of any kind |
| Uses a kernel driver | It runs as a normal app |

What it does use, all of it ordinary Windows features that any desktop app can use:

- **Hotkeys** through Windows' own `RegisterHotKey`, not a keyboard hook.
- **The game in front** from window events (`SetWinEventHook`, out of context, so nothing is loaded into other programs), and its name from Windows' list of running programs, as Task Manager does.
- **Mouse buttons** from Windows' Raw Input, which can only listen. RustAim only asks for them when an option needs them, such as what happens while you aim, or spreading while you fire.
- **Whether the mouse pointer shows**, for hiding the crosshair in game menus, from the same window events that screen readers use. Only when that option is on.

> [!WARNING]
> No overlay app can promise that every game allows it. Anti-cheat looks for programs that change or read a game, and RustAim does neither, but each game, league and tournament makes its own rules about crosshair overlays. Check them before you use RustAim in ranked, league or tournament play.

## Questions

<details>
<summary><b>Windows SmartScreen or my antivirus warns about RustAim. Is it safe?</b></summary>

RustAim isn't code-signed yet, and new programs that few people have downloaded get warned about. In SmartScreen, click **More info**, then **Run anyway**.

To check that your copy is the one GitHub built, compare the installer's hash with the SHA-256 under **Download** in the release notes:

```powershell
Get-FileHash .\RustAim-setup-*.exe
```

Releases from v0.6 on also record that GitHub built them from this repository, which `gh attestation verify RustAim-setup-x.y.z.exe --repo handy-z1/RustAim` checks. If an antivirus still flags it, please [open an issue](https://github.com/handy-z1/RustAim/issues/new/choose) with its name, so we can report the false alarm. You can also [build RustAim yourself](#build-it-yourself).

</details>

<details>
<summary><b>The crosshair doesn't show in my game.</b></summary>

- Set the game to **borderless** or **windowed fullscreen**. RustAim never hooks into a game, so it can't show over true exclusive fullscreen.
- Press **Ctrl+Alt+F9**. It shows and hides the crosshair, so you may have hidden it.
- If **Only in these games** is on, the game must be in the Games list in Settings.
- Check the monitor on the Settings page, if you have more than one.

</details>

<details>
<summary><b>The crosshair doesn't react when I aim or fire in a game.</b></summary>

If a game runs as administrator, Windows doesn't pass its mouse buttons to programs that don't. RustAim would need to run as administrator, too. Only do that if you need it: a program with administrator rights can do more harm if anything goes wrong.

</details>

<details>
<summary><b>Will it slow down my game?</b></summary>

No more than any small app. While you play it uses 0.001% of one CPU core or less, because it only draws again when something changes. See [Performance](#performance).

</details>

<details>
<summary><b>How do I share a crosshair, or use someone else's?</b></summary>

Select it and press **Ctrl+C** in the editor. That copies a short `RustAim:` code. Whoever gets it presses **Ctrl+V** in their editor. Valorant and CS2 codes paste the same way. The [crosshair gallery](crosshairs/README.md) has codes from other players.

</details>

<details>
<summary><b>How do I uninstall it?</b></summary>

1. Open **Settings > Apps > Installed apps** in Windows, find RustAim and choose **Uninstall**. It closes RustAim and turns off **Start with Windows** for you.
2. Your presets stay, in case you come back. To remove them too, delete the `%APPDATA%\RustAim` folder.

</details>

## Keyboard shortcuts

In the editor, click a layer on the canvas or in the list, then pull its white handles or change its properties. You can also drag a number, or click it and type or scroll. Ctrl and the wheel change any number. Hold Shift for bigger steps, or Alt while dragging for smaller ones. Double-click puts the default back.

<details>
<summary><b>All shortcuts</b></summary>

| In the editor | |
|---|---|
| Wheel, + and - | Zoom |
| Drag an empty place, or the middle button | Move the canvas |
| F, G | Fit the crosshair, show or hide the grid |
| Ctrl+Z, Ctrl+Y | Undo, redo |
| Ctrl+1 to Ctrl+9 | Pick a preset |
| Ctrl+D, Ctrl+Del | Duplicate or delete the preset |
| Ctrl+C | Copy the crosshair as a RustAim code |
| Ctrl+V | Import a RustAim, Valorant or CS2 code, or use a copied picture |
| V, P, E | Select, pencil, eraser |
| L, R, O | Line, rectangle, ellipse. Shift keeps them even. |
| B, I | Fill an area, pick a color |
| Right mouse button | Erase while a drawing tool is chosen |
| Esc | Back to selecting |

| Default hotkey | |
|---|---|
| Ctrl+Alt+F9 | Show or hide the crosshair |
| Ctrl+Alt+Right, Ctrl+Alt+Left | Next, previous preset |

</details>

## Config file

<details>
<summary><b>Every setting in <code>config.toml</code></b></summary>

The editor writes `%APPDATA%\RustAim\config.toml`. You can also edit it by hand: saving it updates the crosshair right away, and RustAim keeps your comments. Use another file with `rustaim --config <path>`, also next to the RustAim that is already running. Anything you leave out uses its default.

A mistake in the file never costs you your presets. RustAim tells you what is wrong, goes on with what it can read, and keeps a copy such as `config.toml.bak` before it writes over a file with mistakes. Problems are also written to `rustaim.log`, next to the config file. It stays on your computer.

| Setting | Default | |
|---|---|---|
| `active` | `0` | The preset in use, counted from 0 |
| `monitor` | `"primary"` | `"primary"`, `"follow-foreground"` or a number, counted from 1 from left to right |
| `only_in_games` | `false` | Hide the crosshair outside of the listed `games` |
| `hide_with_pointer` | `false` | Hide the crosshair while the mouse pointer shows, such as in a game's menus |
| `aiming.action` | `"nothing"` | While you aim: `"hide"`, `"show"` (only then) or `"switch"` to `aiming.preset` |
| `aiming.button`, `.toggle` | `"right"`, `false` | Also `"middle"`, `"back"` and `"forward"`. `toggle` means pressing once instead of holding |
| `aiming.preset` | `"active"` | `"active"` or a number, counted from 0 |
| `hotkeys.toggle`, `.next_preset`, `.prev_preset` | see above | Such as `"Ctrl+Alt+F9"`, or `""` for none |

Each `[[games]]` entry is one game.

| Setting | Default | |
|---|---|---|
| `exe` | none | The file name, such as `"cs2.exe"` |
| `name` | none | What the editor calls it |
| `preset` | `"active"` | `"active"` or a number, counted from 0 |
| `aiming` | `true` | Whether `aiming` counts in this game |

Each `[[presets]]` entry is one crosshair. Sizes are physical pixels and colors are `"#RRGGBB"` or `"#RRGGBBAA"`.

| Setting | Default | |
|---|---|---|
| `name` | `"Classic"` | |
| `hotkey` | `""` | A hotkey that switches to this preset, such as `"Ctrl+Alt+1"` |
| `color`, `opacity` | `"#00FF00"`, `1.0` | Opacity goes from 0.0 to 1.0 |
| `scale` | `1` | Shows every pixel 1 to 4 times as wide and high |
| `offset_x`, `offset_y` | `0` | Distance from the centre of the monitor |
| `lines.length`, `.thickness`, `.gap` | `8`, `2`, `4` | |
| `lines.top`, `.bottom`, `.left`, `.right` | `true` | Turn single arms off |
| `lines.count`, `.rotation` | `4`, `0` | Up to 12 evenly spread arms, turned by degrees |
| `outer.enabled`, `.length`, `.thickness`, `.gap` | `false`, `4`, `2`, `18` | A second set of lines further out |
| `dot.enabled`, `.size` | `false`, `2` | |
| `outline.enabled`, `.thickness`, `.color` | `true`, `1`, `"#000000"` | |
| `circle.enabled`, `.radius`, `.thickness` | `false`, `12`, `2` | |
| `shape.enabled`, `.figure` | `false`, `"triangle"` | Also `square`, `diamond`, `hexagon`, `star`, `heart`, `chevron`, `corners` and `arcs` |
| `shape.size`, `.thickness`, `.filled`, `.rotation` | `12`, `2`, `false`, `0` | |
| `outer.color`, `dot.color`, `circle.color`, `shape.color` | `"same"` | `"same"` as the crosshair, or a color |
| `image.enabled`, `.file`, `.size` | `false`, none, `48` | A file in the `images` folder next to the config file, and its longer side |
| `image.rotation` | `0` | Turns the picture by degrees |
| `image.recolor`, `.remove_background` | `false` | |
| `motion.kind` | `"none"` | `"spin"` and `"pulse"` move the lines, `"fade"` and `"rainbow"` change the color |
| `motion.speed`, `.reach` | `30`, `6` | Rounds a minute, and how far a pulse goes |
| `spread.enabled`, `.reach` | `false`, `8` | Moves the lines apart while the left mouse button is held |
| `drawing` | empty | `rows` of letters, one for each pixel. Each letter stands for one of its `colors`. `left` and `top` say where it starts. |

</details>

## Performance

Measured on Windows 11 at 1920x1080 with the crosshair showing. Details are in [docs/PERF.md](docs/PERF.md).

| | While you play | Editor open |
|---|---|---|
| CPU, share of one core | 0.001% or less | 1.7% |
| Memory (working set) | 15.7 MB | 57 MB |
| Threads | 7 | 37 |

RustAim is one exe of 12.8 MB. Its crosshair shows about 30 ms after it starts, or 0.2 seconds the first time.

## Build it yourself

On Windows 10 or 11 (x64), install the latest stable [Rust](https://rustup.rs) with the Visual Studio C++ Build Tools, then run:

```sh
git clone https://github.com/handy-z1/RustAim
cd RustAim
cargo build --release
```

The app is `target\release\rustaim.exe`.

## Join in

- **Share your crosshair** in the [gallery](crosshairs/README.md).
- **Found a bug or want something?** [Open an issue](https://github.com/handy-z1/RustAim/issues/new/choose). The [roadmap](ROADMAP.md) shows what's planned.
- **Want to help build it?** Start with [CONTRIBUTING.md](CONTRIBUTING.md).
- **Found a security problem?** Please follow [SECURITY.md](SECURITY.md) instead of opening an issue.

What changed in each version is in the [changelog](CHANGELOG.md).

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option. The `crates/gamecodes` crate is MIT only, because it includes code from [csgo-sharecode](https://github.com/akiver/csgo-sharecode) ([NOTICE](crates/gamecodes/NOTICE)). The installer puts `THIRD-PARTY-NOTICES.txt` next to `RustAim.exe`, with the licenses of everything built into the exe.

The "Rust" ready-made crosshair is a pixel version of the Rust logo by the Rust Foundation, used under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) as described in the [Rust trademark policy](https://rustfoundation.org/policy/rust-trademark-policy/). RustAim is not affiliated with or endorsed by the Rust Project or the Rust Foundation.
