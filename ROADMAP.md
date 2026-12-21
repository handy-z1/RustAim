# Roadmap

What's coming to RustAim, roughly in order. Plans change, so nothing here is a promise. Want something that isn't here? [Ask for it](https://github.com/handy-z1/RustAim/issues/new?template=feature.yml), or give a 👍 to an issue that already asks.

## Now

- **A signed exe**, so Windows SmartScreen and antivirus programs stop warning about it.
- **Install with `winget` and Scoop**, and update the same way.

## Next

- **A crosshair gallery** that grows with the codes players share ([see it](crosshairs/README.md)).
- **More game codes** to import, for games that have crosshair codes of their own.

## Later

- **Exclusive fullscreen** through an Xbox Game Bar widget, which Windows allows to show over such games without touching them.
- **The editor in more languages.**
- **Linux and macOS.** The editor already runs on GPUI, which supports both. The overlay window is the part that has to be written again.

## Never

RustAim stays a crosshair you draw on top of your screen. So it will never:

- read or change a game's memory, or inject anything into it,
- look at your screen, or aim, fire or recoil for you,
- need an account, show ads, collect telemetry or lock features behind a price.

See [Anti-cheat](README.md#anti-cheat) for how it stays out of the game, and the [changelog](CHANGELOG.md) for what's already done.
