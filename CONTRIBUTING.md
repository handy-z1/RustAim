# Contributing to RustAim

Thanks for helping. There are many ways to do it, and most need no code.

## Without writing code

- **Share a crosshair.** Add it to the [gallery](crosshairs/README.md) with the [Share a crosshair](https://github.com/handy-z1/RustAim/issues/new?template=crosshair.yml) form.
- **Report a bug** with the [bug form](https://github.com/handy-z1/RustAim/issues/new?template=bug.yml). Your RustAim version, Windows version and the game help most. `rustaim.log`, next to your config file in `%APPDATA%\RustAim`, often says what went wrong.
- **Ask for a feature** with the [feature form](https://github.com/handy-z1/RustAim/issues/new?template=feature.yml). Check the [roadmap](ROADMAP.md) first.
- **Tell a friend** or star the repository. It helps others find RustAim.

## With code

### Set up

RustAim is built on Windows 10 or 11 (x64). Install the latest stable [Rust](https://rustup.rs) and the [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the **Desktop development with C++** workload. Then run:

```sh
git clone https://github.com/handy-z1/RustAim
cd RustAim
cargo run
```

### Before you open a pull request

CI runs these on Windows, and a pull request needs all of them to pass:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo nextest run --workspace --locked --run-ignored all
cargo deny check
```

`--run-ignored all` also runs the tests that open the editor and click the mouse. Don't touch the mouse while they run, or leave out `--run-ignored all` locally.

### How we work

- **One branch.** Everything goes into `main`, so open your pull request against `main`. Releases are tags on it.
- **Small pull requests.** One change each is easiest to review. For a big change, open an issue first so we can agree on the approach.
- **The changelog.** Add a line under `## [Unreleased]` in [CHANGELOG.md](CHANGELOG.md), in **What's new**, **Fixed** or **Known limits**. Write it for players, not programmers.
- **Keep it light.** RustAim uses next to nothing while you play. If your change runs while the crosshair shows, measure it as [docs/PERF.md](docs/PERF.md) describes.
- **Keep it out of the game.** RustAim never injects into a game, reads its memory, sends input or looks at the screen. Pull requests that do are closed. See [Anti-cheat](README.md#anti-cheat).
- **The look.** The editor is black and white. Please keep it that way.
- **Plain words.** Text in the app and the docs is short and plain, for players who aren't programmers.

### Releasing

Maintainers release by moving `[Unreleased]` in CHANGELOG.md to a new version, setting the same version in `Cargo.toml` on `main` and pushing a `v` tag such as `v0.6.0`. The release workflow checks that CI passed on that commit instead of testing again, builds the exe, packs it into `RustAim-setup-x.y.z.exe` with Inno Setup (installer/RustAim.iss), and publishes that with the notes from CHANGELOG.md. The build reuses a cache that each push to `main` saves, so wait for the **Release cache** run on `main` to finish before tagging, and the release takes minutes instead of a quarter hour.

## License

By contributing, you agree that your contributions are licensed under either of [Apache-2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT), at the user's option, like the rest of RustAim. Please follow the [code of conduct](CODE_OF_CONDUCT.md).
