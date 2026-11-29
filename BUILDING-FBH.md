# Building GridFlow (FBH build)

This repository is the whole source of GridFlow, based on GridCraft 0.20.0. Clone it and you can build,
test and package it again. Nothing else from the original working machine is needed except the
signing certificate, which is deliberately **not** stored here.

## Inputs outside this repository

| Input | Where it comes from | Used for |
|---|---|---|
| craft-fonts | https://github.com/storytold/craft-fonts at `b076417b5880bd4154bd22f00695b1d28c6bea83` | fonts embedded in release builds (`CRAFT_FONTS_DIR`) |
| craft-i18n | https://github.com/storytold/craft-i18n at the commit in `craft-i18n.rev` | translations (`CRAFT_I18N_DIR`) |
| Code-signing certificate | your own `.pfx` | signing the Windows exes and MSI (not in git) |

## Windows (x64) installer

One-time tools: Rust 1.95 or newer, the WiX v5 .NET tool and its
UI and Util extensions:

```powershell
dotnet tool install --global wix --version 5.0.2
wix extension add -g WixToolset.UI.wixext/5.0.2
wix extension add -g WixToolset.Util.wixext/5.0.2
```

Then, from the repository root:

```powershell
$env:CRAFT_FONTS_DIR = 'C:\path\to\craft-fonts'; $env:CRAFT_FONTS_REQUIRED = '1'
$env:CRAFT_I18N_DIR  = 'C:\path\to\craft-i18n';  $env:CRAFT_I18N_REQUIRED  = '1'
$env:DIST = 'C:\path\to\output'
# optional signing (sign.ps1 skips signing when these are absent):
$env:WINDOWS_CERTIFICATE = [Convert]::ToBase64String([IO.File]::ReadAllBytes('code-signing.pfx'))
$env:WINDOWS_CERTIFICATE_PASSWORD = '...'
$env:WINDOWS_SELF_SIGNED = '<thumbprint of a self-signed certificate>'   # only for self-signed certificates
powershell -NoProfile -File packaging\windows\package.ps1 -Arch x64
```

It builds the app, `gridcraft-cli`, and the Explorer thumbnail handler (`crates/shell-thumb`, its own tiny
workspace so it never changes the app's `Cargo.lock`), signs them, builds the MSI, checks it against
`packaging/windows/install-policy.json`, and writes the portable zip. If signing fails with "module
could not be loaded", run it from a console started with the default Windows PowerShell module path.

## Linux (x86_64)

Build on Ubuntu (WSL works) with Rust, `nfpm`, and the same two inputs:

```sh
export CRAFT_FONTS_DIR=~/craft-fonts CRAFT_I18N_DIR=~/craft-i18n CRAFT_FONTS_REQUIRED=1 CRAFT_I18N_REQUIRED=1
export CARGO_TARGET_DIR=~/target DIST=~/dist
bash packaging/linux/package.sh --formats "appimage deb tar"
```

`appimagetool` is downloaded into the target directory. Build WSL packages from a clone on the Linux file
system, not from `/mnt/c` or `/mnt/f`, and strip CRLF line endings first if the tree came from Windows.

## Releasing

Version lives in `[workspace.package]` in `Cargo.toml`; bump it, add a `CHANGELOG.md` entry, build both
platforms, then:

```sh
gh release create vX.Y.Z --title "GridFlow X.Y.Z" --notes-file notes.md <the six files>
```

with the SHA-256 of every file in the notes.

## Checks

```sh
cargo check -p gridcraft-ui-egui
cargo test -p gridcraft-ui-egui
```

All unit tests passed on the build machine.
