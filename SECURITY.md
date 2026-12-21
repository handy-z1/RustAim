# Security

## Reporting a problem

Please don't report security problems in a public issue. Use [Report a vulnerability](https://github.com/handy-z1/RustAim/security/advisories/new) on GitHub instead, which only the maintainers can see.

Say what the problem is, how to make it happen, and which RustAim version you used. You'll get an answer within a week. Once it's fixed, the release notes name you, unless you'd rather they didn't.

## Supported versions

Only the [latest release](https://github.com/handy-z1/RustAim/releases/latest) gets fixes.

## What counts

For example:

- a crosshair code, picture or config file that makes RustAim run code, read files it shouldn't, or crash,
- a way for another program to make RustAim do something harmful,
- a release file that doesn't match what the release workflow built.

An antivirus warning about the exe is usually a false alarm about an unsigned program. Please [open an issue](https://github.com/handy-z1/RustAim/issues/new/choose) for that instead, with the antivirus's name.

## Checking a download

Each release lists the SHA-256 hash of its installer, `RustAim-setup-x.y.z.exe`, under **Download** in its notes. Compare it with:

```powershell
Get-FileHash .\RustAim-setup-*.exe
```

Releases from v0.6 on also record that GitHub built them from this repository:

```sh
gh attestation verify RustAim-setup-x.y.z.exe --repo handy-z1/RustAim
```
