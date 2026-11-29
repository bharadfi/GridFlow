//! The title bar of a floating dialog, as on an Office dialog: the app's coloured bar, a small
//! white title, and a close box at the right end that fills red under the pointer. Pair
//! [`window`] (before `Window::show`) with [`show`] (after); the window must not use egui's own
//! close button (`Window::open`).

use egui::{CornerRadius, Margin, Rect, Response, Sense, Stroke, TextStyle, Ui, UiBuilder, pos2, vec2};

use crate::theme::Tokens;

/// The close box's width as a multiple of the title bar's height.
const WIDTH: f32 = 1.6;
/// The title's size.
pub(crate) const TITLE_SIZE: f32 = 12.5;
/// Half the ✕'s width and height.
const GLYPH: f32 = 5.0;
const HOVER: egui::Color32 = egui::Color32::from_rgb(0xC4, 0x2B, 0x1C);
const PRESSED: egui::Color32 = egui::Color32::from_rgb(0xA6, 0x23, 0x16);

#[derive(Clone, Copy)]
struct Geometry {
    title_h: f32,
    width: f32,
}

fn geometry(ctx: &egui::Context) -> Geometry {
    let style = ctx.global_style();
    let family = TextStyle::Heading.resolve(&style).family;
    let row = ctx.fonts_mut(|f| f.row_height(&egui::FontId::new(TITLE_SIZE, family)));
    let m = style.spacing.window_margin;
    let title_h = row + f32::from(m.top) + f32::from(m.bottom);
    Geometry { title_h, width: (WIDTH * title_h).round().clamp(0.0, 127.0) }
}

/// A window title as Office draws it: small and white.
pub(crate) fn title(text: impl Into<String>) -> egui::RichText {
    egui::RichText::new(text).size(TITLE_SIZE).color(egui::Color32::WHITE)
}

/// Colours the title bar and reserves the close box's room at its right end.
pub(crate) fn window<'a>(ctx: &egui::Context, w: egui::Window<'a>) -> egui::Window<'a> {
    let style = ctx.global_style();
    let m = style.spacing.window_margin;
    let right = geometry(ctx).width as i8;
    let bar = Tokens::bar_color(ctx);
    w.title_frame(egui::Frame::window(&style).fill(bar).inner_margin(Margin { right, ..m }))
}

/// Draws the close box over `window` (the response `Window::show` returned) and handles the
/// pointer. True when the window should close.
pub(crate) fn show(ctx: &egui::Context, window: &Response) -> bool {
    let style = ctx.global_style();
    let stroke = style.visuals.window_stroke.width;
    let g = geometry(ctx);
    let top = window.rect.top() + stroke;
    let right = window.rect.right() - stroke;
    let rect = Rect::from_min_max(pos2(right - g.width, top), pos2(right, top + g.title_h));
    let id = window.layer_id.id.with("close_box");
    let ui = Ui::new(ctx.clone(), id, UiBuilder::new().layer_id(window.layer_id).max_rect(rect));
    let r = ui.interact(rect, id.with("hit"), Sense::CLICK | Sense::DRAG);
    let label = "Close";
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let r = r.on_hover_text(label);
    let down = r.is_pointer_button_down_on() && r.contains_pointer();
    let hot = down || r.hovered();
    let painter = ctx.layer_painter(window.layer_id);
    if hot {
        let ne = style.visuals.window_corner_radius.ne.saturating_sub(stroke.round() as u8);
        painter.rect_filled(rect, CornerRadius { ne, ..CornerRadius::ZERO }, if down { PRESSED } else { HOVER });
    }
    let c = pos2(painter.round_to_pixel_center(rect.center().x), painter.round_to_pixel_center(rect.center().y));
    let s = Stroke::new(1.0, egui::Color32::WHITE);
    painter.line_segment([c + vec2(-GLYPH, -GLYPH), c + vec2(GLYPH, GLYPH)], s);
    painter.line_segment([c + vec2(-GLYPH, GLYPH), c + vec2(GLYPH, -GLYPH)], s);
    r.clicked() || window.should_close()
}
