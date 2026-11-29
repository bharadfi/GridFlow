# Changelog

## 0.20.1

### Changed
- One title bar: the window's title bar and the app's own title row are merged into a single row, green like Excel, with the document name shown once in the middle and the minimize, maximize and close buttons at the right. Set `GRIDCRAFT_SYSTEM_TITLEBAR=1` to bring back the system title bar.

## 0.20.0

First release of **GridFlow** by FBH, built on GridCraft 0.20.0.

### Added
- New name and logo; developer shown as FBH.
- Windows x64 installer (MSI) and Linux x64 packages (`.deb`, AppImage, `.tar.gz`).
- Update check pointed at this project's own releases.
- The command-line tool `gridcraft-cli` in the installers.

### Removed
- The Discord and ArtCraft community links, the contributors list, and the original's installer layout for macOS, FreeBSD, Flatpak and the web build.

### Notes
- Translations come from GridCraft's catalogs; sentences that now say "GridFlow" appear in English in other languages.
- The Windows installer is signed with the author's own certificate, so Windows shows "Unknown publisher".
- Linux packages were installed and started under WSL only, not on a full desktop.
