# GridFlow: what differs from GridCraft

GridFlow is built from the GridCraft source and keeps its MIT OR Apache-2.0 licences and copyright notices (see `NOTICE`).
Crate and package names stay `gridcraft-*`; only what a person or the operating system sees changed.

## Changed
- Name GridFlow, developer FBH, new logo (`assets/brand/`, rendered by `assets/brand/make-icons.py`).
- Program `gridflow` / `gridflow.exe`; app id `app.gridflow.GridFlow`; installer identity, publisher FBH.
- The update check (`UPDATE_APP` in `crates/ui-egui/src/lib.rs`) looks at `bharadfi/GridFlow`; release assets are named
  `gridflow-<version>-<platform>-<arch>.<ext>`.
- Windows x64 MSI and Linux x64 `.deb`, AppImage and tarball, built with `packaging/windows/package.ps1` and
  `packaging/linux/package.sh`.

## Removed
- Discord and ArtCraft links and cards; the contributors list; macOS, FreeBSD, Flatpak, nightly and web packaging;
  upstream's continuous-integration workflows (they call the original organisation's shared actions).

## Translations
Interface translations live in the separate craft-i18n repository. Strings renamed to GridFlow are not in those
catalogs, so they appear in English in other languages.

## Build
- Windows: `packaging/windows/package.ps1 -Arch x64` (WiX v5; needs `CRAFT_FONTS_DIR`, `CRAFT_I18N_DIR`).
- Linux: `packaging/linux/package.sh --formats "deb appimage tar"` (needs `nfpm` for the `.deb`).
