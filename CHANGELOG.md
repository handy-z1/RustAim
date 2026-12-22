# Changelog

Every RustAim release, newest first. Each one has the same three parts: **What's new**, **Fixed** and **Known limits**.

The release workflow copies the part for a version into its GitHub release, so a version can't be released without notes here.

## [Unreleased]

### What's new

- **Fix old CS2 codes.** Since September 2026, CS2 refuses codes that start with `CSGO-`. Copy yours, press **Fix my old code** on the New preset page, and a code that CS2 takes is on your clipboard. Importing an old code offers it, too.
- **Can't see the crosshair?** Settings now starts with what may hide it, such as a game in exclusive fullscreen, a hotkey that turned it off, or a program that isn't on your list of games, with a button that fixes it. The editor also tells you when a game looked like it was in exclusive fullscreen. RustAim asks Windows for that and never looks at the game.
- **Crosshair for OBS.** OBS captures your game without RustAim, so viewers don't see your crosshair. Turn on Streaming in Settings, and RustAim keeps a transparent picture of it up to date for an Image source. It is as big as your monitor, with the crosshair in place.
- **A position for each game.** Some games, such as those seen from over the shoulder, don't aim at the middle of the screen. Press **Position** next to a game in Settings and move its crosshair while you look at it.
- **Animated crosshairs.** Draw a crosshair frame by frame: the Drawing layer has an Animation part where you add frames, put them in order and set their speed, with the frame before showing through. Or choose a GIF, an animated WebP or an animated PNG, and it plays on your screen. **Convert to drawing** turns it into frames you can change, up to 32.

### Known limits

- The picture for OBS shows a moving crosshair standing still.
- RustAim never hooks into a game, so it can't show over true exclusive fullscreen. Use borderless or windowed fullscreen.
- The installer isn't code-signed yet, so Windows SmartScreen may warn you the first time.
- Windows 10 and 11 only.

## [0.6.1] - 2026-12-21

A usability pass over the editor.

### What's new

- **Share** in the top bar takes you to the ways to share a crosshair: as a RustAim code, for Valorant or CS2, or as a PNG.
- **Reset** is a word now, away from Undo and Redo, whose arrows its symbol looked like.
- "Turn layers to pixels" is now **Convert to drawing**, and says that Undo brings the layers back.
- The numbers next to presets explain themselves: Ctrl and that number picks the preset in the editor.

### Fixed

- Scrolling down the editor's right side no longer changes the numbers it passes, such as the crosshair's position. The wheel changes a number after you click it, or anywhere with Ctrl held.
- Delete alone no longer deletes the preset. Use Ctrl+Delete or the Delete button at the top.
- The editor opens on a part that the preset shows, not on hidden lines.
- Starting RustAim from the Start menu opens the editor. Start with Windows still starts it in the tray.
- Hidden layers no longer show a color, so it's clear which parts are on. The outline's color is a dot, not something that looks like an empty checkbox.
- Choosing a layer scrolls its settings into view.
- The pen starts in the drawing's own main color instead of green.
- Hotkeys with the Windows key show as Win, not Super. The position button says Center.

### Known limits

- The installer isn't code-signed yet, so Windows SmartScreen may warn you the first time.
- RustAim never hooks into a game, so it can't show over true exclusive fullscreen. Use borderless or windowed fullscreen.
- Windows 10 and 11 only.

## [0.6.0] - 2026-12-21

### What's new

- **A crosshair for each game.** Pick a preset for a game, and RustAim switches to it when that game comes to the front. It can also hide the crosshair everywhere else.
- **While you aim**, hide the crosshair, show it only then, or switch to another preset. Works with the right, middle or side mouse buttons, held or pressed once. This replaces `hide_while_aiming`, which older config files can still have.
- **Share crosshairs.** Copy any crosshair as a short RustAim code that others can paste, or save it as a transparent PNG.
- **Moving crosshairs.** Spin, pulse, fade or run through all colors, and spread while you fire. The overlay only draws again while something moves.
- **Tilt picture crosshairs** by any angle.
- **A hotkey for each preset**, set on the Settings page, as well as next and previous.
- **Gone in menus.** The crosshair can hide while the game shows the mouse pointer, such as in its menus, map or inventory (off by default).
- **Take a crosshair into your game.** Copy it as a Valorant or CS2 code. RustAim says what the game can't show, such as a circle.
- **Scale a crosshair 1x to 4x**, pixel for pixel, for 1440p and 4K monitors.
- **51 ready-made crosshairs**, now with RustAim's logo, Rust's gear and a crab.
- Up to 100 presets.
- **An installer.** `RustAim-setup-0.6.0.exe` installs RustAim for you alone, without administrator rights, with a Start menu entry and an uninstaller in Windows Settings. Updating closes RustAim first, and uninstalling turns off Start with Windows. Your presets stay.
- READMEs in Japanese, Simplified Chinese and Thai.
- The [crosshair gallery](crosshairs/README.md), with codes to paste into the editor.
- The exe has an icon and version information.

### Fixed

- Valorant codes were drawn too big on monitors above 1080p. They now use screen pixels, as Valorant does.
- RustAim comes back by itself after sleep, when monitors come and go, and when a game puts itself on top.
- Saving is safe: a crash while writing can't leave a broken config file behind.
- A config file with mistakes keeps a copy such as `config.toml.bak` before RustAim writes over it.
- RustAim ends properly when Windows or another program asks it to.
- Less memory while you play: the editor's parts load only when the editor opens.
- Changes made to the config file in another program while RustAim was about to save are kept in `config.toml.bak` instead of being lost.
- A config file that can't be read for a moment at startup, such as while an antivirus checks it, is read again instead of being replaced by the default presets.
- Edits are saved when you sign out or shut down Windows.
- RustAim no longer stays on screen when it is asked to close and Windows loses the message.
- **Open config** always starts Windows' own Notepad.
- **Start with Windows** keeps working after you move `RustAim.exe` to another folder.
- Pasting `P`, `0;0` or a word into a preset name no longer creates a "Valorant" preset.
- Moving picture crosshairs are much lighter: the picture is resized and turned once, not on every frame. Turned lines, shapes and outlines draw faster, too.

### Known limits

- The installer isn't code-signed yet, so Windows SmartScreen may warn you the first time.
- RustAim never hooks into a game, so it can't show over true exclusive fullscreen. Use borderless or windowed fullscreen.
- Windows 10 and 11 only.

## 0.5.0 - 2026-12-20

### What's new

- A layer-based editor in black and white: a pixel canvas with rulers, grid and zoom, and handles to pull on the crosshair itself.
- Draw on the canvas: pencil, eraser, line, box, ellipse, fill, color picker and mirroring.
- Use a picture from a file, a drop or the clipboard, with background removal and recoloring, or turn any crosshair into pixels.
- 1 to 12 arms at any angle, outer lines, nine shapes, and layers with a color of their own.
- 48 ready-made crosshairs in groups, and up to 30 presets.

### Fixed

- New settings could end up in the wrong preset when saving into some existing config files.

### Known limits

- The exe isn't code-signed yet, so Windows SmartScreen may warn you the first time.
- RustAim never hooks into a game, so it can't show over true exclusive fullscreen. Use borderless or windowed fullscreen.

## 0.4.0 - 2026-12-20

### What's new

- Undo and redo, a color field, preview backgrounds, pictures for presets, and presets you can drag into any order.
- A Settings page for hotkeys, monitor and starting with Windows.
- Starting RustAim again, or clicking the tray icon, opens the editor.

### Known limits

- The exe isn't code-signed yet, so Windows SmartScreen may warn you the first time.

## 0.3.0 - 2026-12-20

The first release.

### What's new

- A crosshair overlay in a native, transparent, click-through window.
- An editor that shows every change on the real crosshair right away.
- Import a Valorant or CS2 crosshair code.
- Choose the monitor, start with Windows, and hide the crosshair while aiming.
- Global hotkeys and a tray icon.

### Known limits

- The exe isn't code-signed yet, so Windows SmartScreen may warn you the first time.

[Unreleased]: https://github.com/handy-z1/RustAim/compare/v0.6.1...main
[0.6.1]: https://github.com/handy-z1/RustAim/compare/v0.6.0...v0.6.1
[0.6.0]: https://github.com/handy-z1/RustAim/releases/tag/v0.6.0
