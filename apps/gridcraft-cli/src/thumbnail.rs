//! `gridcraft-cli thumbnail <file> <out.png> [--size N]`: a small picture of a workbook's first
//! sheet, for file managers (Windows Explorer through the installed thumbnail handler, and Linux
//! through the `.thumbnailer` entry).
//!
//! It draws the top left corner of the active sheet as cells with grid lines, the way the sheet
//! looks when it opens, in plain software: no window, no GPU. Text uses the first of the system's
//! usual UI fonts it can read; without one the cells are drawn without text.

use serde_json::{Value, json};
use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::{FontRef, MetadataProvider};
use tiny_skia::{Color, FillRule, FilterQuality, Paint, PathBuilder, Pixmap, PixmapPaint, Rect, Transform};

use crate::{Args, exec, open};

const COLUMNS: usize = 8;
const ROWS: usize = 19;
const CELL_W: f32 = 76.0;
const CELL_H: f32 = 22.0;
const HEADER_W: f32 = 28.0;
const HEADER_H: f32 = 22.0;
const PAD: f32 = 4.0;
const FONT_PX: f32 = 13.0;

fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgba8(r, g, b, 255)
}

fn fill(pixmap: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, colour: Color) {
    let mut paint = Paint::default();
    paint.set_color(colour);
    if let Some(rect) = Rect::from_xywh(x, y, w, h) {
        pixmap.fill_rect(rect, &paint, Transform::identity(), None);
    }
}

/// Collects a glyph's outline into a path at `(x, baseline)`; font units arrive y up.
struct Pen {
    path: PathBuilder,
    x: f32,
    baseline: f32,
}

impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.path.move_to(self.x + x, self.baseline - y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.path.line_to(self.x + x, self.baseline - y);
    }
    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        self.path.quad_to(self.x + cx0, self.baseline - cy0, self.x + x, self.baseline - y);
    }
    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        self.path.cubic_to(self.x + cx0, self.baseline - cy0, self.x + cx1, self.baseline - cy1, self.x + x, self.baseline - y);
    }
    fn close(&mut self) {
        self.path.close();
    }
}

struct Text<'a> {
    font: FontRef<'a>,
}

impl Text<'_> {
    fn advance(&self, c: char) -> f32 {
        let gid = self.font.charmap().map(c).unwrap_or_default();
        self.font.glyph_metrics(Size::new(FONT_PX), LocationRef::default()).advance_width(gid).unwrap_or(FONT_PX / 2.0)
    }

    /// Draws `text` in the cell `(left, top, width)`, from its left edge or ending at its right,
    /// stopping where the cell does.
    fn draw(&self, pixmap: &mut Pixmap, text: &str, (left, top, width): (f32, f32, f32), right: bool, colour: Color) {
        let metrics = self.font.metrics(Size::new(FONT_PX), LocationRef::default());
        let baseline = top + (CELL_H + metrics.ascent + metrics.descent) / 2.0;
        let measured: f32 = text.chars().map(|c| self.advance(c)).sum();
        let mut x = if right { left + PAD + (width - 2.0 * PAD - measured).max(0.0) } else { left + PAD };
        let mut paint = Paint::default();
        paint.set_color(colour);
        paint.anti_alias = true;
        let outlines = self.font.outline_glyphs();
        for c in text.chars().filter(|c| !c.is_control()) {
            if x + self.advance(c) > left + width {
                break;
            }
            let gid = self.font.charmap().map(c).unwrap_or_default();
            if let Some(glyph) = outlines.get(gid) {
                let mut pen = Pen { path: PathBuilder::new(), x, baseline };
                if glyph.draw(DrawSettings::unhinted(Size::new(FONT_PX), LocationRef::default()), &mut pen).is_ok()
                    && let Some(path) = pen.path.finish()
                {
                    pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
                }
            }
            x += self.advance(c);
        }
    }
}

/// The bytes of the first usual UI font the system has, if any.
fn system_font() -> Option<Vec<u8>> {
    const CANDIDATES: &[&str] = &[
        "C:\\Windows\\Fonts\\segoeui.ttf",
        "C:\\Windows\\Fonts\\arial.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/usr/share/fonts/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/liberation/LiberationSans-Regular.ttf",
        "/System/Library/Fonts/Supplemental/Arial.ttf",
    ];
    CANDIDATES.iter().find_map(|p| std::fs::read(p).ok().filter(|b| FontRef::new(b).is_ok()))
}

fn column_name(mut n: usize) -> String {
    let mut name = String::new();
    loop {
        name.insert(0, char::from(b'A' + (n % 26) as u8));
        if n < 26 {
            return name;
        }
        n = n / 26 - 1;
    }
}

pub fn main(args: &[String]) -> Result<(), String> {
    let a = Args::parse(args, &["size", "sheet"], &[])?;
    let input = a.pos(0, "<file>")?;
    let output = a.pos(1, "<out.png>")?;
    a.no_extra(2)?;
    let size: f32 = match a.opt("size") {
        Some(s) => s.parse().map_err(|_| format!("--size: `{s}` is not a number"))?,
        None => 512.0,
    };
    let mut session = open(input)?;
    let mut params = json!({"range": format!("A1:{}{ROWS}", column_name(COLUMNS - 1)), "formatted": true});
    if let Some(sheet) = a.opt("sheet") {
        params["sheet"] = json!(sheet);
    }
    let shown = exec(&mut session, "sheet.read", params.clone())?;
    params["formatted"] = json!(false);
    let raw = exec(&mut session, "sheet.read", params).unwrap_or(Value::Null);

    let (width, height) = (HEADER_W + COLUMNS as f32 * CELL_W + 1.0, HEADER_H + ROWS as f32 * CELL_H + 1.0);
    let mut sheet = Pixmap::new(width as u32, height as u32).ok_or("no room for the picture")?;
    sheet.fill(Color::WHITE);
    let (grid, header, accent) = (rgb(0xD4, 0xD4, 0xD4), rgb(0xF0, 0xF0, 0xF0), rgb(0x21, 0x73, 0x46));
    fill(&mut sheet, 0.0, 0.0, width, HEADER_H, header);
    fill(&mut sheet, 0.0, 0.0, HEADER_W, height, header);
    for c in 0..=COLUMNS {
        fill(&mut sheet, HEADER_W + c as f32 * CELL_W, 0.0, 1.0, height, grid);
    }
    for r in 0..=ROWS {
        fill(&mut sheet, 0.0, HEADER_H + r as f32 * CELL_H, width, 1.0, grid);
    }
    fill(&mut sheet, 0.0, HEADER_H - 2.0, width, 2.0, accent);

    if let Some(bytes) = system_font()
        && let Ok(font) = FontRef::new(&bytes)
    {
        let text = Text { font };
        let (ink, quiet) = (rgb(0x20, 0x20, 0x20), rgb(0x60, 0x60, 0x60));
        for c in 0..COLUMNS {
            text.draw(&mut sheet, &column_name(c), (HEADER_W + c as f32 * CELL_W, 0.0, CELL_W), false, quiet);
        }
        for r in 0..ROWS {
            let top = HEADER_H + r as f32 * CELL_H;
            text.draw(&mut sheet, &(r + 1).to_string(), (0.0, top, HEADER_W), true, quiet);
            for c in 0..COLUMNS {
                let value = &shown["values"][r][c];
                let cell = value.as_str().map(str::to_string).unwrap_or_else(|| if value.is_null() { String::new() } else { value.to_string() });
                if !cell.is_empty() {
                    let numeric = raw["values"][r][c].is_number();
                    text.draw(&mut sheet, &cell.replace(['\n', '\t'], " "), (HEADER_W + c as f32 * CELL_W + 1.0, top + 1.0, CELL_W - 1.0), numeric, ink);
                }
            }
        }
    }

    // Shrink to fit `size` on the longer side, never enlarge.
    let scale = (size / width.max(height)).min(1.0);
    let (tw, th) = (((width * scale).round() as u32).max(1), ((height * scale).round() as u32).max(1));
    let mut out = Pixmap::new(tw, th).ok_or("no room for the picture")?;
    out.fill(Color::WHITE);
    let paint = PixmapPaint { quality: FilterQuality::Bilinear, ..PixmapPaint::default() };
    out.draw_pixmap(0, 0, sheet.as_ref(), &paint, Transform::from_scale(tw as f32 / width.floor(), th as f32 / height.floor()), None);
    out.save_png(output).map_err(|e| format!("{output}: {e}"))
}
