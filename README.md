<div align="center">

<img src="assets/brand/gridflow-logo.png" alt="GridFlow" width="150">

# GridFlow

### A fast, private spreadsheet for Windows and Linux.

Budgets, models, charts and pivot tables. Everything runs on your own computer: no account, no telemetry, no cloud.

<br>

[![Download for Windows](https://img.shields.io/badge/Download-Windows%20x64-1f9d55?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/bharadfi/GridFlow/releases/latest)
[![Download for Linux](https://img.shields.io/badge/Download-Linux%20x64-1f2937?style=for-the-badge&logo=linux&logoColor=white)](https://github.com/bharadfi/GridFlow/releases/latest)

![Version](https://img.shields.io/badge/version-0.19.1-1f9d55?style=flat-square)
![Written in Rust](https://img.shields.io/badge/written%20in-Rust-b7410e?style=flat-square&logo=rust&logoColor=white)
![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-2e7d32?style=flat-square)
![Privacy](https://img.shields.io/badge/no%20account-no%20telemetry-1f2937?style=flat-square)

<br>

<img src="docs/images/gridflow-hero.png" alt="GridFlow showing a sales dashboard" width="92%">

</div>

<br>

## Why GridFlow

<table>
<tr>
<td width="33%" valign="top">

### ⚡ Fast
A native Rust application with a fast calculation engine; big sheets stay smooth.

</td>
<td width="33%" valign="top">

### 🔒 Private
Your workbooks never leave your PC. No account, no tracking, no cloud processing.

</td>
<td width="33%" valign="top">

### 📊 Complete
Formulas and dynamic arrays, charts, pivot tables, conditional formats, tables, sparklines and print layout.

</td>
</tr>
<tr>
<td valign="top">

### 🗂️ Many formats
Opens and saves Excel workbooks and templates, CSV and TSV; opens older Excel files, binary workbooks, OpenDocument and SYLK.

</td>
<td valign="top">

### 👤 Contacts
Open a `.vcf` file as a contacts sheet and save any sheet back as vCards.

</td>
<td valign="top">

### 🤖 Scriptable
A command-line tool reads, recalculates and converts workbooks with no window, for scripts and AI assistants.

</td>
</tr>
</table>

<br>

## A look inside

<table>
<tr>
<td width="50%"><img src="docs/images/gridflow-dark.png" alt="Dark mode"><br><sub><b>Dark mode</b></sub></td>
<td width="50%"><img src="docs/images/gridflow-budget.png" alt="A household budget"><br><sub><b>A household budget</b></sub></td>
</tr>
</table>

<br>

## File types

| Kind | Extensions | What GridFlow does |
|---|---|---|
| Excel workbook | `.xlsx` | open and save |
| Excel macro-enabled workbook | `.xlsm` | open and save (macros are kept, never run) |
| Excel template / macro-enabled template | `.xltx`, `.xltm` | open and save |
| Excel 97-2003 workbook / template | `.xls`, `.xlt` | open (values, formulas and number formats; save as `.xlsx`) |
| Excel binary workbook | `.xlsb` | open (saved values) |
| OpenDocument spreadsheet | `.ods` | open (saved values) |
| Text data | `.csv`, `.tsv`, `.txt` | open and save |
| SYLK | `.slk` | open |
| vCard contacts | `.vcf` | open and save (one contact per row) |
| Web page, JSON | `.html`, `.json` | save |
| PDF | `.pdf` | export |

<br>

## Download

Get the newest installers from the **[Releases page](https://github.com/bharadfi/GridFlow/releases/latest)**.

<details>
<summary><b>🪟 Windows (x64)</b></summary>

1. Download `gridflow-<version>-windows-x64.msi`.
2. Run it and choose where to install (for you only, or for everyone on the PC).
3. Windows may say **Unknown publisher**. The installer is signed with the author's own certificate, not one from a public authority. Check the SHA-256 in the release notes against the file, then choose *More info*, *Run anyway*.

</details>

<details>
<summary><b>🐧 Linux (x64): Ubuntu, Zorin OS, Debian, Mint and relatives</b></summary>

**`.deb` package** (recommended for Zorin OS and Ubuntu):

```bash
sudo apt install ./gridflow-<version>-linux-x86_64.deb
```

**AppImage** (any distribution, no install):

```bash
chmod +x gridflow-<version>-linux-x86_64.AppImage
./gridflow-<version>-linux-x86_64.AppImage
```

</details>

<details>
<summary><b>⌨️ Command line</b></summary>

The installers include `gridcraft-cli`:

```bash
gridcraft-cli --help
```

</details>

<br>

## Staying up to date

*Help ▸ Check for updates* looks at this project's own [releases](https://github.com/bharadfi/GridFlow/releases) and offers a newer version. GridFlow asks GitHub for the newest release when it starts and sends no personal data.

<br>

## Build it yourself

```bash
git clone https://github.com/bharadfi/GridFlow.git
cd GridFlow
cargo build --release -p gridcraft -p gridcraft-cli
```

More in [docs/gridflow.md](docs/gridflow.md).

<br>

## About

GridFlow is made by **FBH**. It is built on the open-source [GridCraft](https://github.com/storytold/gridcraft) project, whose licences and copyright notices are kept in [NOTICE](NOTICE), [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE). Third-party fonts, icons and libraries and their licences are listed in [ATTRIBUTION.md](ATTRIBUTION.md).

GridFlow is released under **MIT OR Apache-2.0**.

<div align="center">
<br>
<sub>Made by FBH · Fast · Private · Open source</sub>
</div>
