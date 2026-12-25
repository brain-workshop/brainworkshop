use std::f32::consts::PI;
use std::time::Instant;
use eframe::egui::{
    self, Align, Align2, Area, Color32, ColorImage, Context, FontId, Frame, Id, Key, Layout,
    Margin, Order, Painter, Pos2, Rect, Response, RichText, Rounding, Sense, Stroke, TextEdit,
    TextureHandle, TextureOptions, Ui, Vec2,
};

use crate::i18n::Language;
use super::font::medium_font;
use super::theme::AppTheme;

const APP_ICON_PNG: &[u8] = include_bytes!("../../brain.png");

/// Crisp Segoe Fluent Icons-inspired vector icons drawn natively with `egui::Painter`
/// (HiDPI-sharp at 100%-200% scaling, zero missing glyph boxes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FluentIcon {
    PanelToggle,
    Training,
    Progress,
    Profile,
    Help,
    Settings,
    Globe,
    Palette,
    Volume,
    Bell,
    Sliders,
    Target,
    Timer,
    Eye,
    Keyboard,
    Mouse,
    Info,
    Shield,
    ChevronDown,
    Sparkles,
}

/// Decodes embedded `brain.png` into an egui texture once for sidebar and About branding.
pub fn load_brain_texture(ctx: &Context) -> Option<TextureHandle> {
    let icon = eframe::icon_data::from_png_bytes(APP_ICON_PNG).ok()?;
    let image = ColorImage::from_rgba_unmultiplied(
        [icon.width as usize, icon.height as usize],
        &icon.rgba,
    );
    Some(ctx.load_texture("brain_app_icon", image, TextureOptions::LINEAR))
}

/// Smooth cubic ease-out (`0.0..=1.0`) over `duration_secs`, requesting repaints strictly while active.
pub fn ease_out_since(ctx: &Context, started_at: Instant, duration_secs: f32) -> f32 {
    let elapsed = started_at.elapsed().as_secs_f32();
    if elapsed >= duration_secs || duration_secs <= 0.0 {
        return 1.0;
    }
    ctx.request_repaint();
    let t = (elapsed / duration_secs).clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Linearly interpolates between two `Color32` values.
pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| -> u8 { (x as f32 + (y as f32 - x as f32) * t).round() as u8 };
    Color32::from_rgba_unmultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}

/// Multiplies a color's alpha channel by `factor` (`0.0..=1.0`).
pub fn scale_alpha(c: Color32, factor: f32) -> Color32 {
    let a = (c.a() as f32 * factor.clamp(0.0, 1.0)).round() as u8;
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

/// Draws a WinUI 3 directional-elevation standard control surface (`4px` radius + subtle top/bottom bevel).
pub fn draw_control_surface(
    painter: &Painter,
    rect: Rect,
    theme: &AppTheme,
    hover_t: f32,
    pressed: bool,
    disabled: bool,
) {
    let r = Rounding::same(AppTheme::RADIUS_CONTROL);
    let fill = if disabled {
        theme.card_secondary
    } else if pressed {
        theme.control_pressed
    } else {
        lerp_color(theme.card_elevated, theme.control_hover, hover_t)
    };
    painter.rect_filled(rect, r, fill);
    painter.rect_stroke(rect, r, Stroke::new(1.0_f32, theme.border));

    // Signature WinUI 3 directional elevation edge (flattens when pressed/disabled)
    if !pressed && !disabled {
        let inset = AppTheme::RADIUS_CONTROL;
        if theme.is_dark {
            // Subtle top specular highlight in Dark mode
            painter.line_segment(
                [
                    Pos2::new(rect.left() + inset, rect.top() + 0.5),
                    Pos2::new(rect.right() - inset, rect.top() + 0.5),
                ],
                Stroke::new(1.0_f32, theme.control_border_top),
            );
        } else {
            // Subtle bottom tactile bevel shadow in Light mode
            painter.line_segment(
                [
                    Pos2::new(rect.left() + inset, rect.bottom() - 0.5),
                    Pos2::new(rect.right() - inset, rect.bottom() - 0.5),
                ],
                Stroke::new(1.0_f32, theme.control_border_bottom),
            );
        }
    }
}

/// Draws a WinUI 3 Primary Accent button surface (`4px` radius + directional accent bevel).
pub fn draw_accent_surface(
    painter: &Painter,
    rect: Rect,
    theme: &AppTheme,
    hover_t: f32,
    pressed: bool,
) {
    let r = Rounding::same(AppTheme::RADIUS_CONTROL);
    let fill = if pressed {
        theme.accent_pressed
    } else {
        lerp_color(theme.accent_primary, theme.accent_hover, hover_t)
    };
    painter.rect_filled(rect, r, fill);

    if !pressed {
        let inset = AppTheme::RADIUS_CONTROL;
        let bevel = if theme.is_dark {
            Color32::from_rgba_unmultiplied(255, 255, 255, 36)
        } else {
            Color32::from_rgba_unmultiplied(0, 0, 0, 56)
        };
        let y = if theme.is_dark {
            rect.top() + 0.5
        } else {
            rect.bottom() - 0.5
        };
        painter.line_segment(
            [Pos2::new(rect.left() + inset, y), Pos2::new(rect.right() - inset, y)],
            Stroke::new(1.0_f32, bevel),
        );
    }
}

/// Draws a crisp Segoe Fluent Icons-style vector icon inside `rect`.
pub fn draw_icon(painter: &Painter, rect: Rect, icon: FluentIcon, color: Color32) {
    let stroke = Stroke::new(1.3_f32, color);
    let thin_stroke = Stroke::new(1.15_f32, color);
    let r = rect.shrink(1.0);
    let c = r.center();
    let w = r.width();
    let h = r.height();

    match icon {
        FluentIcon::PanelToggle => {
            // Authentic WinUI 3 GlobalNavButton (3-line Hamburger)
            let left = r.left() + w * 0.08;
            let right = r.right() - w * 0.08;
            for dy in [-h * 0.28, 0.0, h * 0.28] {
                let y = c.y + dy;
                painter.line_segment([Pos2::new(left, y), Pos2::new(right, y)], stroke);
            }
        }
        FluentIcon::Training => {
            // Crisp 2x2 N-Back grid glyph
            let gap = w * 0.16;
            let cell = (w.min(h) - gap) * 0.44;
            let total = cell * 2.0 + gap;
            let ox = c.x - total * 0.5;
            let oy = c.y - total * 0.5;
            for row in 0..2 {
                for col in 0..2 {
                    let cr = Rect::from_min_size(
                        Pos2::new(
                            ox + col as f32 * (cell + gap),
                            oy + row as f32 * (cell + gap),
                        ),
                        Vec2::splat(cell),
                    );
                    if row == 0 && col == 1 {
                        painter.rect_filled(cr, Rounding::same(1.8), color);
                    } else {
                        painter.rect_stroke(cr, Rounding::same(1.8), thin_stroke);
                    }
                }
            }
        }
        FluentIcon::Progress => {
            let left = r.left() + w * 0.08;
            let right = r.right() - w * 0.08;
            let top = r.top() + h * 0.14;
            let bottom = r.bottom() - h * 0.14;
            painter.line_segment(
                [Pos2::new(left, bottom), Pos2::new(right, bottom)],
                thin_stroke,
            );
            let pts = [
                Pos2::new(left + w * 0.04, bottom - h * 0.18),
                Pos2::new(left + w * 0.30, bottom - h * 0.44),
                Pos2::new(left + w * 0.54, bottom - h * 0.28),
                Pos2::new(right - w * 0.04, top + h * 0.08),
            ];
            for pair in pts.windows(2) {
                painter.line_segment([pair[0], pair[1]], stroke);
            }
            painter.circle_filled(pts[3], 1.7, color);
        }
        FluentIcon::Profile => {
            let head_r = w * 0.21;
            let head_c = Pos2::new(c.x, r.top() + h * 0.30);
            painter.circle_stroke(head_c, head_r, stroke);

            let arc_cy = r.bottom() - h * 0.08;
            let rx = w * 0.37;
            let ry = h * 0.26;
            let segs = 14;
            let mut prev = None;
            for i in 0..=segs {
                let a = PI + (i as f32 / segs as f32) * PI;
                let p = Pos2::new(c.x + a.cos() * rx, arc_cy + a.sin() * ry);
                if let Some(p0) = prev {
                    painter.line_segment([p0, p], stroke);
                }
                prev = Some(p);
            }
        }
        FluentIcon::Help => {
            let rad = w.min(h) * 0.45;
            painter.circle_stroke(c, rad, stroke);
            painter.text(
                Pos2::new(c.x, c.y + 0.2),
                Align2::CENTER_CENTER,
                "?",
                FontId::proportional(rad * 1.4),
                color,
            );
        }
        FluentIcon::Settings => {
            let inner_r = w.min(h) * 0.16;
            let mid_r = w.min(h) * 0.33;
            let outer_r = w.min(h) * 0.46;
            painter.circle_stroke(c, inner_r, thin_stroke);
            painter.circle_stroke(c, mid_r, stroke);
            for i in 0..6 {
                let a = (i as f32) * (PI / 3.0);
                let p0 = Pos2::new(
                    c.x + a.cos() * (mid_r + 0.3),
                    c.y + a.sin() * (mid_r + 0.3),
                );
                let p1 = Pos2::new(c.x + a.cos() * outer_r, c.y + a.sin() * outer_r);
                painter.line_segment([p0, p1], Stroke::new(1.65_f32, color));
            }
        }
        FluentIcon::Globe => {
            let rad = w.min(h) * 0.44;
            painter.circle_stroke(c, rad, stroke);
            painter.line_segment(
                [Pos2::new(c.x - rad, c.y), Pos2::new(c.x + rad, c.y)],
                thin_stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x, c.y - rad), Pos2::new(c.x, c.y + rad)],
                thin_stroke,
            );
            let segs = 12;
            for sign in [-1.0_f32, 1.0_f32] {
                let mut prev = None;
                for i in 0..=segs {
                    let a = -PI * 0.5 + (i as f32 / segs as f32) * PI;
                    let p = Pos2::new(c.x + sign * a.cos() * rad * 0.48, c.y + a.sin() * rad);
                    if let Some(p0) = prev {
                        painter.line_segment([p0, p], thin_stroke);
                    }
                    prev = Some(p);
                }
            }
        }
        FluentIcon::Palette => {
            // Half-filled contrast circle (authentic WinUI 3 Theme / Appearance icon)
            let rad = w.min(h) * 0.43;
            painter.circle_stroke(c, rad, stroke);
            painter.line_segment(
                [Pos2::new(c.x, c.y - rad), Pos2::new(c.x, c.y + rad)],
                thin_stroke,
            );
            let mut pts = Vec::with_capacity(14);
            for i in 0..=12 {
                let a = -PI * 0.5 + (i as f32 / 12.0) * PI;
                pts.push(Pos2::new(c.x + a.cos() * rad, c.y + a.sin() * rad));
            }
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        FluentIcon::Volume => {
            let left = r.left() + w * 0.10;
            let cone = [
                Pos2::new(left, c.y - h * 0.14),
                Pos2::new(left + w * 0.22, c.y - h * 0.14),
                Pos2::new(left + w * 0.44, c.y - h * 0.34),
                Pos2::new(left + w * 0.44, c.y + h * 0.34),
                Pos2::new(left + w * 0.22, c.y + h * 0.14),
                Pos2::new(left, c.y + h * 0.14),
            ];
            for pair in cone.windows(2) {
                painter.line_segment([pair[0], pair[1]], stroke);
            }
            painter.line_segment([cone[5], cone[0]], stroke);
            // Sound wave arcs
            for rad in [w * 0.18, w * 0.33] {
                let segs = 8;
                let mut prev = None;
                for i in 0..=segs {
                    let a = -0.75 + (i as f32 / segs as f32) * 1.5;
                    let p = Pos2::new(left + w * 0.50 + a.cos() * rad, c.y + a.sin() * rad);
                    if let Some(p0) = prev {
                        painter.line_segment([p0, p], thin_stroke);
                    }
                    prev = Some(p);
                }
            }
        }
        FluentIcon::Bell => {
            let top = r.top() + h * 0.14;
            let base_y = r.bottom() - h * 0.24;
            let rx = w * 0.30;
            let segs = 12;
            let mut prev = None;
            for i in 0..=segs {
                let a = PI + (i as f32 / segs as f32) * PI;
                let p = Pos2::new(c.x + a.cos() * rx, top + h * 0.32 + a.sin() * h * 0.28);
                if let Some(p0) = prev {
                    painter.line_segment([p0, p], stroke);
                }
                prev = Some(p);
            }
            painter.line_segment(
                [Pos2::new(c.x - rx, top + h * 0.32), Pos2::new(c.x - w * 0.38, base_y)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x + rx, top + h * 0.32), Pos2::new(c.x + w * 0.38, base_y)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x - w * 0.42, base_y), Pos2::new(c.x + w * 0.42, base_y)],
                stroke,
            );
            painter.circle_filled(Pos2::new(c.x, r.bottom() - h * 0.10), 1.4, color);
        }
        FluentIcon::Sliders => {
            let left = r.left() + w * 0.08;
            let right = r.right() - w * 0.08;
            let rows = [(0.24_f32, 0.32_f32), (0.50, 0.68), (0.76, 0.42)];
            for (yf, kf) in rows {
                let y = r.top() + h * yf;
                let kx = left + (right - left) * kf;
                painter.line_segment([Pos2::new(left, y), Pos2::new(right, y)], thin_stroke);
                painter.circle_filled(Pos2::new(kx, y), 2.0, color);
            }
        }
        FluentIcon::Target => {
            let r1 = w.min(h) * 0.44;
            let r2 = w.min(h) * 0.24;
            painter.circle_stroke(c, r1, stroke);
            painter.circle_stroke(c, r2, thin_stroke);
            painter.circle_filled(c, 1.6, color);
        }
        FluentIcon::Timer => {
            let rad = w.min(h) * 0.42;
            painter.circle_stroke(c, rad, stroke);
            painter.line_segment([c, Pos2::new(c.x, c.y - rad * 0.56)], stroke);
            painter.line_segment([c, Pos2::new(c.x + rad * 0.44, c.y + rad * 0.14)], stroke);
        }
        FluentIcon::Eye => {
            let rx = w * 0.46;
            let ry = h * 0.28;
            let segs = 12;
            for sign in [-1.0_f32, 1.0_f32] {
                let mut prev = None;
                for i in 0..=segs {
                    let t = i as f32 / segs as f32;
                    let x = c.x - rx + t * rx * 2.0;
                    let y = c.y + sign * (t * PI).sin() * ry;
                    let p = Pos2::new(x, y);
                    if let Some(p0) = prev {
                        painter.line_segment([p0, p], stroke);
                    }
                    prev = Some(p);
                }
            }
            painter.circle_stroke(c, w * 0.14, stroke);
        }
        FluentIcon::Keyboard => {
            let box_rect = Rect::from_center_size(c, Vec2::new(w * 0.92, h * 0.62));
            painter.rect_stroke(box_rect, Rounding::same(2.0), stroke);
            let y1 = box_rect.top() + box_rect.height() * 0.36;
            let y2 = box_rect.top() + box_rect.height() * 0.68;
            for fx in [0.24_f32, 0.42, 0.60, 0.78] {
                let x = box_rect.left() + box_rect.width() * fx;
                painter.circle_filled(Pos2::new(x, y1), 0.95, color);
            }
            painter.line_segment(
                [
                    Pos2::new(box_rect.left() + box_rect.width() * 0.28, y2),
                    Pos2::new(box_rect.right() - box_rect.width() * 0.28, y2),
                ],
                thin_stroke,
            );
        }
        FluentIcon::Mouse => {
            let body = Rect::from_center_size(c, Vec2::new(w * 0.56, h * 0.84));
            painter.rect_stroke(body, Rounding::same(body.width() * 0.48), stroke);
            painter.line_segment(
                [
                    Pos2::new(c.x, body.top() + body.height() * 0.18),
                    Pos2::new(c.x, body.top() + body.height() * 0.40),
                ],
                stroke,
            );
        }
        FluentIcon::Info => {
            let rad = w.min(h) * 0.44;
            painter.circle_stroke(c, rad, stroke);
            painter.circle_filled(Pos2::new(c.x, c.y - rad * 0.42), 1.2, color);
            painter.line_segment(
                [
                    Pos2::new(c.x, c.y - rad * 0.10),
                    Pos2::new(c.x, c.y + rad * 0.46),
                ],
                stroke,
            );
        }
        FluentIcon::Shield => {
            let pts = [
                Pos2::new(c.x, r.top() + h * 0.08),
                Pos2::new(r.right() - w * 0.14, r.top() + h * 0.24),
                Pos2::new(r.right() - w * 0.18, r.top() + h * 0.62),
                Pos2::new(c.x, r.bottom() - h * 0.08),
                Pos2::new(r.left() + w * 0.18, r.top() + h * 0.62),
                Pos2::new(r.left() + w * 0.14, r.top() + h * 0.24),
            ];
            for i in 0..pts.len() {
                painter.line_segment([pts[i], pts[(i + 1) % pts.len()]], stroke);
            }
        }
        FluentIcon::ChevronDown => {
            let dx = w * 0.30;
            let dy = h * 0.17;
            painter.line_segment(
                [Pos2::new(c.x - dx, c.y - dy), Pos2::new(c.x, c.y + dy)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x, c.y + dy), Pos2::new(c.x + dx, c.y - dy)],
                stroke,
            );
        }
        FluentIcon::Sparkles => {
            let rad = w.min(h) * 0.42;
            painter.line_segment(
                [Pos2::new(c.x, c.y - rad), Pos2::new(c.x, c.y + rad)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x - rad, c.y), Pos2::new(c.x + rad, c.y)],
                stroke,
            );
            let d = rad * 0.48;
            painter.line_segment(
                [Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)],
                thin_stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x + d, c.y - d), Pos2::new(c.x - d, c.y + d)],
                thin_stroke,
            );
        }
    }
}

/// WinUI 3 `NavigationView` GlobalNavButton (`40x36px`, icon center fixed at `left + 20px` = `24px` in `48px` rail).
pub fn fluent_icon_button(
    ui: &mut Ui,
    theme: &AppTheme,
    icon: FluentIcon,
    tooltip: &str,
    id_salt: impl std::hash::Hash,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(40.0, 36.0), Sense::click());
    let hover_t = ui.ctx().animate_bool_with_time(
        Id::new(id_salt).with("hover"),
        response.hovered() || response.has_focus(),
        0.10,
    );
    let bg = if response.is_pointer_button_down_on() {
        theme.nav_selected
    } else {
        scale_alpha(theme.nav_hover, hover_t)
    };
    if bg.a() > 0 {
        ui.painter()
            .rect_filled(rect, Rounding::same(AppTheme::RADIUS_CONTROL), bg);
    }

    let icon_color = lerp_color(theme.text_secondary, theme.text_primary, hover_t);
    let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(16.0));
    draw_icon(ui.painter(), icon_rect, icon, icon_color);

    response.on_hover_text(tooltip)
}

/// WinUI 3 `NavigationViewItem` supporting smooth transition between Compact (`48px` icon rail)
/// and Expanded (`240px` icon + text) modes without any horizontal icon jump.
#[allow(clippy::too_many_arguments)]
pub fn fluent_nav_item(
    ui: &mut Ui,
    theme: &AppTheme,
    icon: FluentIcon,
    label: &str,
    badge: Option<&str>,
    active: bool,
    label_alpha: f32,
    tooltip: &str,
    id_salt: impl std::hash::Hash,
) -> (Response, Rect) {
    let avail_w = ui.available_width().max(40.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(avail_w, 36.0), Sense::click());

    let hover_t = ui.ctx().animate_bool_with_time(
        Id::new(&id_salt).with("nav_hover"),
        response.hovered(),
        0.10,
    );
    let active_t = ui
        .ctx()
        .animate_bool_with_time(Id::new(&id_salt).with("nav_active"), active, 0.14);

    let bg = if response.is_pointer_button_down_on() {
        theme.nav_selected
    } else if active_t > 0.01 {
        let base = lerp_color(Color32::TRANSPARENT, theme.nav_selected, active_t);
        if hover_t > 0.01 && !active {
            lerp_color(base, theme.nav_hover, hover_t)
        } else {
            base
        }
    } else if hover_t > 0.01 {
        scale_alpha(theme.nav_hover, hover_t)
    } else {
        Color32::TRANSPARENT
    };

    if bg.a() > 0 {
        ui.painter()
            .rect_filled(rect, Rounding::same(AppTheme::RADIUS_CONTROL), bg);
    }

    let icon_color = lerp_color(
        lerp_color(theme.text_secondary, theme.text_primary, hover_t),
        theme.accent_primary,
        active_t,
    );
    // Fixed horizontal center (`left + 20.0`) matches `40px` compact rail button (`4 + 20 = 24px`)
    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.left() + 20.0, rect.center().y),
        Vec2::splat(15.5),
    );
    draw_icon(ui.painter(), icon_rect, icon, icon_color);

    if label_alpha > 0.02 {
        let base_text_color = lerp_color(
            theme.text_secondary,
            theme.text_primary,
            active_t.max(hover_t * 0.85),
        );
        let text_color = scale_alpha(base_text_color, label_alpha);
        let font_id = if active {
            medium_font(AppTheme::TYPE_BODY)
        } else {
            FontId::proportional(AppTheme::TYPE_BODY)
        };
        ui.painter().text(
            Pos2::new(rect.left() + 42.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            font_id,
            text_color,
        );

        // Optional right-aligned subtle capsule badge (e.g. active username)
        if let Some(badge_text) = badge {
            if rect.width() > 154.0 {
                let galley = ui.painter().layout_no_wrap(
                    badge_text.to_string(),
                    FontId::proportional(11.5),
                    theme.text_muted,
                );
                let badge_w = (galley.size().x + 12.0).min(80.0);
                let badge_rect = Rect::from_center_size(
                    Pos2::new(rect.right() - 10.0 - badge_w * 0.5, rect.center().y),
                    Vec2::new(badge_w, 20.0),
                );
                let badge_bg = if active {
                    theme.accent_subtle_bg
                } else {
                    theme.card_elevated
                };
                ui.painter().rect_filled(
                    badge_rect,
                    Rounding::same(10.0),
                    scale_alpha(badge_bg, label_alpha),
                );
                let badge_fg = if active {
                    theme.accent_text
                } else {
                    theme.text_muted
                };
                ui.painter().text(
                    badge_rect.center(),
                    Align2::CENTER_CENTER,
                    badge_text,
                    FontId::proportional(11.5),
                    scale_alpha(badge_fg, label_alpha),
                );
            }
        }
    }

    (response.on_hover_text(tooltip), rect)
}

/// Authentic Windows 11 Settings `ToggleSwitch`:
/// `开启`/`关闭` (`On`/`Off`) label placed cleanly to the left of the `40x20px` switch track
/// so all switches align vertically along the right edge of `SettingsCard`s.
pub fn fluent_toggle_switch(
    ui: &mut Ui,
    theme: &AppTheme,
    lang: Language,
    id_salt: impl std::hash::Hash,
    value: &mut bool,
) -> bool {
    let mut changed = false;
    let id = ui.make_persistent_id(id_salt);

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;

        let state_lbl = match (lang, *value) {
            (Language::Chinese, true) => "开",
            (Language::Chinese, false) => "关",
            (Language::English, true) => "On",
            (Language::English, false) => "Off",
        };
        let (lbl_rect, lbl_resp) = ui.allocate_exact_size(Vec2::new(26.0, 20.0), Sense::click());
        ui.painter().text(
            Pos2::new(lbl_rect.right(), lbl_rect.center().y),
            Align2::RIGHT_CENTER,
            state_lbl,
            FontId::proportional(13.0),
            if *value {
                theme.text_primary
            } else {
                theme.text_secondary
            },
        );

        let track_size = Vec2::new(40.0, 20.0);
        let (rect, response) = ui.allocate_exact_size(track_size, Sense::click());
        if response.clicked() || lbl_resp.clicked() {
            *value = !*value;
            changed = true;
        }

        let on_t = ui.ctx().animate_bool_with_time(id.with("on"), *value, 0.14);
        let hover_t = ui
            .ctx()
            .animate_bool_with_time(id.with("hover"), response.hovered() || lbl_resp.hovered(), 0.10);
        let pressed = response.is_pointer_button_down_on() || lbl_resp.is_pointer_button_down_on();

        let off_fill = if theme.is_dark {
            if pressed {
                Color32::from_rgb(56, 56, 56)
            } else {
                lerp_color(Color32::from_rgb(38, 38, 38), Color32::from_rgb(48, 48, 48), hover_t)
            }
        } else if pressed {
            Color32::from_rgb(232, 232, 232)
        } else {
            lerp_color(Color32::from_rgb(245, 245, 245), Color32::from_rgb(238, 238, 238), hover_t)
        };
        let on_fill = if pressed {
            theme.accent_pressed
        } else {
            lerp_color(theme.accent_primary, theme.accent_hover, hover_t)
        };
        let track_fill = lerp_color(off_fill, on_fill, on_t);

        let off_border = if theme.is_dark {
            Color32::from_rgb(154, 154, 154)
        } else {
            Color32::from_rgb(134, 134, 134)
        };
        let border_col = lerp_color(off_border, on_fill, on_t);

        let rounding = Rounding::same(track_size.y * 0.5);
        ui.painter().rect_filled(rect, rounding, track_fill);
        ui.painter()
            .rect_stroke(rect, rounding, Stroke::new(1.0_f32, border_col));

        let thumb_r = 5.6 + hover_t * 0.9;
        let thumb_w = if pressed { thumb_r * 2.45 } else { thumb_r * 2.0 };
        let thumb_h = thumb_r * 2.0;
        let left_x = rect.left() + 10.0;
        let right_x = rect.right() - 10.0;
        let thumb_x = left_x + (right_x - left_x) * on_t;
        let thumb_color = lerp_color(
            if theme.is_dark {
                Color32::from_rgb(208, 208, 208)
            } else {
                Color32::from_rgb(93, 93, 93)
            },
            theme.accent_on_fill,
            on_t,
        );
        let thumb_rect = Rect::from_center_size(
            Pos2::new(thumb_x, rect.center().y),
            Vec2::new(thumb_w, thumb_h),
        );
        ui.painter()
            .rect_filled(thumb_rect, Rounding::same(thumb_r), thumb_color);
    });

    changed
}

/// Authentic WinUI 3 `SelectorBar` / `Pivot` tab bar:
/// transparent resting tabs, subtle hover highlight, and a smoothly gliding `3px` Accent bar below.
pub fn fluent_pivot_bar<T: Copy + PartialEq>(
    ui: &mut Ui,
    theme: &AppTheme,
    id_salt: impl std::hash::Hash,
    tabs: &[(T, FluentIcon, &str)],
    current: &mut T,
) -> bool {
    let mut changed = false;
    let base_id = ui.make_persistent_id(id_salt);
    let mut active_rect: Option<Rect> = None;

    let bar_resp = ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        for (idx, &(tab_val, icon, label)) in tabs.iter().enumerate() {
            let is_active = *current == tab_val;
            let font_id = if is_active {
                medium_font(AppTheme::TYPE_BODY)
            } else {
                FontId::proportional(AppTheme::TYPE_BODY)
            };
            let text_w = ui
                .painter()
                .layout_no_wrap(label.to_string(), font_id.clone(), theme.text_primary)
                .size()
                .x;
            let btn_w = (text_w + 40.0).max(86.0);
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(btn_w, 36.0), Sense::click());

            let hover_t = ui.ctx().animate_bool_with_time(
                base_id.with(("tab_hover", idx)),
                resp.hovered(),
                0.10,
            );

            if resp.is_pointer_button_down_on() {
                ui.painter().rect_filled(
                    rect,
                    Rounding::same(AppTheme::RADIUS_CONTROL),
                    theme.nav_selected,
                );
            } else if hover_t > 0.01 {
                ui.painter().rect_filled(
                    rect,
                    Rounding::same(AppTheme::RADIUS_CONTROL),
                    scale_alpha(theme.nav_hover, hover_t),
                );
            }

            let fg = if is_active {
                theme.text_primary
            } else {
                lerp_color(theme.text_secondary, theme.text_primary, hover_t)
            };
            let icon_col = if is_active { theme.accent_primary } else { fg };
            let icon_rect = Rect::from_center_size(
                Pos2::new(rect.left() + 17.0, rect.center().y),
                Vec2::splat(14.5),
            );
            draw_icon(ui.painter(), icon_rect, icon, icon_col);
            ui.painter().text(
                Pos2::new(rect.left() + 32.0, rect.center().y),
                Align2::LEFT_CENTER,
                label,
                font_id,
                fg,
            );

            if resp.clicked() && !is_active {
                *current = tab_val;
                changed = true;
            }
            if *current == tab_val {
                active_rect = Some(rect);
            }
        }
    });

    // Hairline baseline divider
    let bar_rect = bar_resp.response.rect;
    let baseline_y = bar_rect.bottom() + 2.0;
    ui.painter().line_segment(
        [
            Pos2::new(bar_rect.left(), baseline_y),
            Pos2::new(bar_rect.left() + ui.available_width(), baseline_y),
        ],
        Stroke::new(1.0_f32, theme.border_subtle),
    );

    // Gliding 3px WinUI 3 SelectorBar accent pill
    if let Some(target) = active_rect {
        let target_x = target.center().x;
        let target_w = (target.width() - 24.0).max(20.0);
        let anim_x = ui
            .ctx()
            .animate_value_with_time(base_id.with("indicator_x"), target_x, 0.16);
        let anim_w = ui
            .ctx()
            .animate_value_with_time(base_id.with("indicator_w"), target_w, 0.16);
        let pill = Rect::from_center_size(
            Pos2::new(anim_x, baseline_y - 0.5),
            Vec2::new(anim_w, 3.0),
        );
        ui.painter()
            .rect_filled(pill, Rounding::same(1.5), theme.accent_primary);
    }

    ui.add_space(6.0);
    changed
}

/// Authentic WinUI 3 Primary Accent Button (`4px` radius, directional bevel, animated hover/press).
pub fn fluent_primary_button(
    ui: &mut Ui,
    theme: &AppTheme,
    text: &str,
    min_size: Vec2,
) -> Response {
    let font_id = medium_font(AppTheme::TYPE_BODY);
    let text_w = ui
        .painter()
        .layout_no_wrap(text.to_string(), font_id.clone(), theme.accent_on_fill)
        .size()
        .x;
    let w = (text_w + 26.0).max(min_size.x);
    let h = min_size.y.max(32.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());

    let hover_t = ui
        .ctx()
        .animate_bool_with_time(response.id.with("pbtn_h"), response.hovered(), 0.10);
    draw_accent_surface(
        ui.painter(),
        rect,
        theme,
        hover_t,
        response.is_pointer_button_down_on(),
    );

    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        font_id,
        theme.accent_on_fill,
    );
    response
}

/// Authentic WinUI 3 Standard Control Button (`4px` radius, directional bevel, animated hover/press).
pub fn fluent_secondary_button(
    ui: &mut Ui,
    theme: &AppTheme,
    text: &str,
    min_size: Vec2,
) -> Response {
    let font_id = FontId::proportional(AppTheme::TYPE_BODY);
    let text_w = ui
        .painter()
        .layout_no_wrap(text.to_string(), font_id.clone(), theme.text_primary)
        .size()
        .x;
    let w = (text_w + 24.0).max(min_size.x);
    let h = min_size.y.max(30.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());

    let hover_t = ui
        .ctx()
        .animate_bool_with_time(response.id.with("sbtn_h"), response.hovered(), 0.10);
    draw_control_surface(
        ui.painter(),
        rect,
        theme,
        hover_t,
        response.is_pointer_button_down_on(),
        !ui.is_enabled(),
    );

    let fg = if ui.is_enabled() {
        theme.text_primary
    } else {
        theme.text_muted
    };
    ui.painter()
        .text(rect.center(), Align2::CENTER_CENTER, text, font_id, fg);
    response
}

/// WinUI 3 Solid Critical / Danger Button (e.g. Confirm Delete in ContentDialog).
pub fn fluent_danger_button(
    ui: &mut Ui,
    theme: &AppTheme,
    text: &str,
    min_size: Vec2,
) -> Response {
    let font_id = medium_font(AppTheme::TYPE_BODY);
    let text_w = ui
        .painter()
        .layout_no_wrap(text.to_string(), font_id.clone(), Color32::WHITE)
        .size()
        .x;
    let w = (text_w + 26.0).max(min_size.x);
    let h = min_size.y.max(32.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());

    let hover_t = ui
        .ctx()
        .animate_bool_with_time(response.id.with("dbtn_h"), response.hovered(), 0.10);
    let base = theme.danger_fill;
    let hover = Color32::from_rgb(
        base.r().saturating_sub(14),
        base.g().saturating_sub(5),
        base.b().saturating_sub(4),
    );
    let pressed = Color32::from_rgb(
        base.r().saturating_sub(30),
        base.g().saturating_sub(10),
        base.b().saturating_sub(8),
    );
    let fill = if response.is_pointer_button_down_on() {
        pressed
    } else {
        lerp_color(base, hover, hover_t)
    };
    ui.painter()
        .rect_filled(rect, Rounding::same(AppTheme::RADIUS_CONTROL), fill);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        font_id,
        Color32::WHITE,
    );
    response
}

/// WinUI 3 Subtle Outline Critical Button (for inline destructive actions like row Delete).
pub fn fluent_danger_outline_button(
    ui: &mut Ui,
    theme: &AppTheme,
    text: &str,
    min_size: Vec2,
) -> Response {
    let font_id = FontId::proportional(AppTheme::TYPE_BODY);
    let text_w = ui
        .painter()
        .layout_no_wrap(text.to_string(), font_id.clone(), theme.accent_danger)
        .size()
        .x;
    let w = (text_w + 22.0).max(min_size.x);
    let h = min_size.y.max(30.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());

    let hover_t = ui
        .ctx()
        .animate_bool_with_time(response.id.with("dobtn_h"), response.hovered(), 0.10);
    let fill = if response.is_pointer_button_down_on() {
        theme.danger_subtle_bg
    } else {
        lerp_color(theme.card_elevated, theme.danger_subtle_bg, hover_t)
    };
    let r = Rounding::same(AppTheme::RADIUS_CONTROL);
    ui.painter().rect_filled(rect, r, fill);
    ui.painter().rect_stroke(
        rect,
        r,
        Stroke::new(
            1.0_f32,
            lerp_color(theme.border, theme.accent_danger, 0.55 + hover_t * 0.45),
        ),
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        font_id,
        theme.accent_danger,
    );
    response
}

/// Authentic WinUI 3 `Segmented` control: unified recessed track with a smoothly gliding elevated pill.
pub fn fluent_segmented_control<T: Copy + PartialEq>(
    ui: &mut Ui,
    theme: &AppTheme,
    id_salt: impl std::hash::Hash,
    items: &[(T, &str)],
    current: &mut T,
    item_min_width: f32,
) -> bool {
    let mut changed = false;
    let base_id = ui.make_persistent_id(id_salt);
    let pad = 3.0_f32;
    let item_h = 26.0_f32;
    let gap = 2.0_f32;

    let widths: Vec<f32> = items
        .iter()
        .map(|(_, label)| {
            let tw = ui
                .painter()
                .layout_no_wrap(label.to_string(), medium_font(13.0), theme.text_primary)
                .size()
                .x;
            (tw + 20.0).max(item_min_width)
        })
        .collect();

    let total_w: f32 =
        widths.iter().sum::<f32>() + gap * (items.len().saturating_sub(1)) as f32 + pad * 2.0;
    let total_h = item_h + pad * 2.0;

    let (track_rect, _) = ui.allocate_exact_size(Vec2::new(total_w, total_h), Sense::hover());

    // Recessed container track
    ui.painter().rect_filled(
        track_rect,
        Rounding::same(AppTheme::RADIUS_CONTROL + 1.0),
        theme.recessed_track,
    );
    ui.painter().rect_stroke(
        track_rect,
        Rounding::same(AppTheme::RADIUS_CONTROL + 1.0),
        Stroke::new(1.0_f32, theme.border_subtle),
    );

    // Precompute item rects
    let mut item_rects = Vec::with_capacity(items.len());
    let mut cursor_x = track_rect.left() + pad;
    let mut active_rect: Option<Rect> = None;
    for (idx, &w) in widths.iter().enumerate() {
        let r = Rect::from_min_size(Pos2::new(cursor_x, track_rect.top() + pad), Vec2::new(w, item_h));
        if items[idx].0 == *current {
            active_rect = Some(r);
        }
        item_rects.push(r);
        cursor_x += w + gap;
    }

    // Gliding elevated thumb pill behind active option
    if let Some(target) = active_rect {
        let anim_x = ui
            .ctx()
            .animate_value_with_time(base_id.with("seg_x"), target.center().x, 0.16);
        let anim_w = ui
            .ctx()
            .animate_value_with_time(base_id.with("seg_w"), target.width(), 0.16);
        let pill = Rect::from_center_size(
            Pos2::new(anim_x, target.center().y),
            Vec2::new(anim_w, item_h),
        );
        let pr = Rounding::same(AppTheme::RADIUS_CONTROL);
        ui.painter().rect_filled(pill, pr, theme.card_bg);
        ui.painter()
            .rect_stroke(pill, pr, Stroke::new(1.0_f32, theme.border));
        // Subtle 2px WinUI 3 bottom accent indicator inside selected segment
        let bar_w = (anim_w * 0.34).clamp(14.0, 26.0);
        let bar = Rect::from_center_size(
            Pos2::new(anim_x, pill.bottom() - 2.0),
            Vec2::new(bar_w, 2.0),
        );
        ui.painter()
            .rect_filled(bar, Rounding::same(1.0), theme.accent_primary);
    }

    // Interactive segment labels
    for (idx, (&(val, label), &r)) in items.iter().zip(item_rects.iter()).enumerate() {
        let resp = ui.interact(r, base_id.with(("seg_item", idx)), Sense::click());
        let is_active = val == *current;
        let hover_t = ui.ctx().animate_bool_with_time(
            base_id.with(("seg_hover", idx)),
            resp.hovered() && !is_active,
            0.10,
        );
        if hover_t > 0.01 && !is_active {
            ui.painter().rect_filled(
                r,
                Rounding::same(AppTheme::RADIUS_CONTROL),
                scale_alpha(theme.nav_hover, hover_t),
            );
        }

        let font_id = if is_active {
            medium_font(13.0)
        } else {
            FontId::proportional(13.0)
        };
        let fg = if is_active {
            theme.text_primary
        } else {
            lerp_color(theme.text_secondary, theme.text_primary, hover_t)
        };
        ui.painter()
            .text(r.center(), Align2::CENTER_CENTER, label, font_id, fg);

        if resp.clicked() && !is_active {
            *current = val;
            changed = true;
        }
    }

    changed
}

/// Authentic WinUI 3 `Slider` for `f32` values:
/// `4px` rounded track with Accent fill + concentric circular WinUI 3 thumb (inner dot grows on hover, shrinks on drag)
/// + crisp right-aligned tabular readout.
#[allow(clippy::too_many_arguments)]
pub fn fluent_slider_f32(
    ui: &mut Ui,
    theme: &AppTheme,
    id_salt: impl std::hash::Hash,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    step: f32,
    format_val: impl Fn(f32) -> String,
) -> bool {
    let min = *range.start();
    let max = *range.end();
    let span = (max - min).max(f32::EPSILON);
    let mut changed = false;
    let id = ui.make_persistent_id(id_salt);

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;

        let readout_w = 54.0_f32;
        let track_w = 176.0_f32;
        let widget_h = 26.0_f32;

        let (track_rect, resp) =
            ui.allocate_exact_size(Vec2::new(track_w, widget_h), Sense::click_and_drag());

        let thumb_pad = 9.0_f32;
        let rail_left = track_rect.left() + thumb_pad;
        let rail_right = track_rect.right() - thumb_pad;
        let rail_w = (rail_right - rail_left).max(1.0);

        if (resp.clicked() || resp.dragged()) && ui.is_enabled() {
            if let Some(pointer_pos) = resp.interact_pointer_pos() {
                let frac = ((pointer_pos.x - rail_left) / rail_w).clamp(0.0, 1.0);
                let raw = min + frac * span;
                let snapped = if step > 0.0 {
                    let steps = ((raw - min) / step).round();
                    (min + steps * step).clamp(min, max)
                } else {
                    raw.clamp(min, max)
                };
                if (snapped - *value).abs() > 1e-5 {
                    *value = snapped;
                    changed = true;
                }
            }
        }

        let frac = ((*value - min) / span).clamp(0.0, 1.0);
        let thumb_x = rail_left + rail_w * frac;
        let cy = track_rect.center().y;

        let hover_t = ui.ctx().animate_bool_with_time(
            id.with("sl_hover"),
            resp.hovered() || resp.dragged(),
            0.12,
        );
        let drag_t = ui.ctx().animate_bool_with_time(
            id.with("sl_drag"),
            resp.dragged() || resp.is_pointer_button_down_on(),
            0.10,
        );

        // Inactive track (4px pill)
        let inactive_col = if theme.is_dark {
            Color32::from_rgb(106, 106, 106)
        } else {
            Color32::from_rgb(168, 168, 168)
        };
        let rail_rect = Rect::from_min_max(
            Pos2::new(rail_left, cy - 2.0),
            Pos2::new(rail_right, cy + 2.0),
        );
        ui.painter()
            .rect_filled(rail_rect, Rounding::same(2.0), inactive_col);

        // Active accent fill left of thumb
        if thumb_x > rail_left {
            let active_rect = Rect::from_min_max(
                Pos2::new(rail_left, cy - 2.0),
                Pos2::new(thumb_x, cy + 2.0),
            );
            ui.painter()
                .rect_filled(active_rect, Rounding::same(2.0), theme.accent_primary);
        }

        // WinUI 3 Concentric Circular Thumb
        let thumb_center = Pos2::new(thumb_x, cy);
        let outer_r = 9.0_f32;
        let outer_fill = if theme.is_dark {
            Color32::from_rgb(69, 69, 69)
        } else {
            Color32::WHITE
        };
        let outer_stroke = if theme.is_dark {
            Color32::from_rgb(92, 92, 92)
        } else {
            Color32::from_rgb(204, 204, 204)
        };
        ui.painter().circle_filled(thumb_center, outer_r, outer_fill);
        ui.painter()
            .circle_stroke(thumb_center, outer_r, Stroke::new(1.0_f32, outer_stroke));

        // Inner accent dot (WinUI 3 signature physics: 4.6 -> 5.8 hover -> 3.8 drag)
        let inner_r = 4.6 + hover_t * 1.2 - drag_t * 2.0;
        let inner_col = if drag_t > 0.5 {
            theme.accent_pressed
        } else {
            lerp_color(theme.accent_primary, theme.accent_hover, hover_t)
        };
        ui.painter().circle_filled(thumb_center, inner_r, inner_col);

        // Crisp aligned value readout
        let display_text = format_val(*value);
        let (lbl_rect, _) =
            ui.allocate_exact_size(Vec2::new(readout_w, widget_h), Sense::hover());
        ui.painter().text(
            Pos2::new(lbl_rect.right(), lbl_rect.center().y),
            Align2::RIGHT_CENTER,
            display_text,
            FontId::monospace(12.5),
            theme.text_primary,
        );
    });

    changed
}

/// Authentic WinUI 3 `Slider` for `usize` integer values.
pub fn fluent_slider_usize(
    ui: &mut Ui,
    theme: &AppTheme,
    id_salt: impl std::hash::Hash,
    value: &mut usize,
    range: std::ops::RangeInclusive<usize>,
    suffix: &str,
) -> bool {
    let mut fval = *value as f32;
    let changed = fluent_slider_f32(
        ui,
        theme,
        id_salt,
        &mut fval,
        (*range.start() as f32)..=(*range.end() as f32),
        1.0,
        |v| {
            let n = v.round() as usize;
            if suffix.is_empty() {
                format!("{}", n)
            } else {
                format!("{}{}", n, suffix)
            }
        },
    );
    if changed {
        *value = (fval.round() as usize).clamp(*range.start(), *range.end());
    }
    changed
}

/// Authentic WinUI 3 `ComboBox`:
/// `32px` elevation-bordered trigger with crisp vector `ChevronDown` +
/// `8px`-rounded Flyout popup where the selected item uses WinUI 3's signature `3x16px` left accent pill.
#[allow(clippy::too_many_arguments)]
pub fn fluent_combo_box<'a, T: Copy + PartialEq>(
    ui: &mut Ui,
    theme: &AppTheme,
    id_salt: impl std::hash::Hash,
    button_width: f32,
    popup_min_width: f32,
    selected_label: &str,
    current: &mut T,
    options: impl IntoIterator<Item = (T, &'a str)>,
) -> bool {
    let mut changed = false;
    let items: Vec<(T, &'a str)> = options.into_iter().collect();
    let base_id = ui.make_persistent_id(id_salt);
    let popup_id = base_id.with("fluent_combo_popup");

    let trigger_h = 30.0_f32;
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(button_width, trigger_h), Sense::click());

    let is_open = ui.memory(|m| m.is_popup_open(popup_id));
    if resp.clicked() {
        ui.memory_mut(|m| m.toggle_popup(popup_id));
    }

    let hover_t = ui.ctx().animate_bool_with_time(
        base_id.with("cb_hover"),
        resp.hovered() || is_open,
        0.10,
    );
    draw_control_surface(
        ui.painter(),
        rect,
        theme,
        hover_t,
        resp.is_pointer_button_down_on(),
        false,
    );

    // Selected text (clipped cleanly before chevron)
    let text_clip = Rect::from_min_max(
        Pos2::new(rect.left() + 10.0, rect.top()),
        Pos2::new(rect.right() - 28.0, rect.bottom()),
    );
    ui.painter().with_clip_rect(text_clip).text(
        Pos2::new(rect.left() + 10.0, rect.center().y),
        Align2::LEFT_CENTER,
        selected_label,
        FontId::proportional(AppTheme::TYPE_BODY),
        theme.text_primary,
    );

    // Crisp Segoe-style ChevronDown on the right
    let chev_rect = Rect::from_center_size(
        Pos2::new(rect.right() - 15.0, rect.center().y),
        Vec2::splat(13.0),
    );
    draw_icon(ui.painter(), chev_rect, FluentIcon::ChevronDown, theme.text_secondary);

    if is_open {
        let mut close_popup = false;
        if ui.input(|i| i.key_pressed(Key::Escape)) {
            close_popup = true;
        }

        // Compute popup size & smart vertical flip if near bottom edge
        let row_h = 32.0_f32;
        let row_gap = 2.0_f32;
        let pop_pad = 5.0_f32;
        let pop_w = popup_min_width.max(button_width);
        let content_h = items.len() as f32 * row_h + items.len().saturating_sub(1) as f32 * row_gap;
        let max_pop_h = 310.0_f32;
        let pop_h = (content_h + pop_pad * 2.0).min(max_pop_h);
        let screen_rect = ui.ctx().screen_rect();
        let below_y = rect.bottom() + 4.0;
        let popup_y = if below_y + pop_h <= screen_rect.bottom() - 8.0 {
            below_y
        } else {
            (rect.top() - 4.0 - pop_h).max(screen_rect.top() + 8.0)
        };
        let popup_x = rect.left().min(screen_rect.right() - pop_w - 8.0).max(8.0);

        let area_resp = Area::new(popup_id)
            .order(Order::Foreground)
            .fixed_pos(Pos2::new(popup_x, popup_y))
            .show(ui.ctx(), |ui| {
                Frame::none()
                    .fill(theme.card_bg)
                    .stroke(Stroke::new(1.0_f32, theme.border))
                    .rounding(Rounding::same(AppTheme::RADIUS_CARD))
                    .shadow(egui::epaint::Shadow {
                        offset: Vec2::new(0.0, 8.0),
                        blur: 20.0,
                        spread: 0.0,
                        color: theme.shadow_color,
                    })
                    .inner_margin(Margin::same(pop_pad))
                    .show(ui, |ui| {
                        ui.set_width(pop_w - pop_pad * 2.0);
                        egui::ScrollArea::vertical()
                            .max_height(max_pop_h - pop_pad * 2.0)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.y = row_gap;
                                for (idx, (val, label)) in items.iter().enumerate() {
                                    let is_selected = *current == *val;
                                    let (item_rect, item_resp) = ui.allocate_exact_size(
                                        Vec2::new(ui.available_width(), row_h),
                                        Sense::click(),
                                    );
                                    let ih = ui.ctx().animate_bool_with_time(
                                        popup_id.with(("opt_h", idx)),
                                        item_resp.hovered(),
                                        0.08,
                                    );
                                    let bg = if is_selected {
                                        if ih > 0.01 {
                                            lerp_color(theme.nav_selected, theme.nav_hover, ih * 0.5)
                                        } else {
                                            theme.nav_selected
                                        }
                                    } else if ih > 0.01 {
                                        scale_alpha(theme.nav_hover, ih)
                                    } else {
                                        Color32::TRANSPARENT
                                    };
                                    if bg.a() > 0 {
                                        ui.painter().rect_filled(
                                            item_rect,
                                            Rounding::same(AppTheme::RADIUS_CONTROL),
                                            bg,
                                        );
                                    }
                                    // Authentic WinUI 3 left 3x16px accent pill on selected ComboBox item
                                    if is_selected {
                                        let pill = Rect::from_center_size(
                                            Pos2::new(item_rect.left() + 3.0, item_rect.center().y),
                                            Vec2::new(3.0, 16.0),
                                        );
                                        ui.painter().rect_filled(
                                            pill,
                                            Rounding::same(1.5),
                                            theme.accent_primary,
                                        );
                                    }
                                    let font = if is_selected {
                                        medium_font(AppTheme::TYPE_BODY)
                                    } else {
                                        FontId::proportional(AppTheme::TYPE_BODY)
                                    };
                                    ui.painter().text(
                                        Pos2::new(item_rect.left() + 12.0, item_rect.center().y),
                                        Align2::LEFT_CENTER,
                                        *label,
                                        font,
                                        theme.text_primary,
                                    );

                                    if item_resp.clicked() {
                                        if !is_selected {
                                            *current = *val;
                                            changed = true;
                                        }
                                        close_popup = true;
                                    }
                                }
                            });
                    });
            });

        // Close popup if clicked outside trigger and popup area
        if !close_popup
            && ui.input(|i| i.pointer.any_pressed())
            && !resp.hovered()
            && !area_resp.response.rect.contains(
                ui.input(|i| i.pointer.interact_pos())
                    .unwrap_or(Pos2::new(-1000.0, -1000.0)),
            )
        {
            close_popup = true;
        }

        if close_popup {
            ui.memory_mut(|m| m.close_popup());
        }
    }

    changed
}

/// Authentic WinUI 3 `TextBox` with `4px` radius and signature bottom border (`2px` Accent when focused).
pub fn fluent_text_box(
    ui: &mut Ui,
    theme: &AppTheme,
    text: &mut String,
    placeholder: &str,
    width: f32,
) -> Response {
    let mut inner_resp: Option<Response> = None;
    let frame_resp = Frame::none()
        .fill(theme.card_elevated)
        .stroke(Stroke::new(1.0_f32, theme.border))
        .rounding(Rounding::same(AppTheme::RADIUS_CONTROL))
        .inner_margin(Margin::symmetric(10.0_f32, 6.0_f32))
        .show(ui, |ui| {
            let r = ui.add(
                TextEdit::singleline(text)
                    .frame(false)
                    .hint_text(
                        RichText::new(placeholder)
                            .size(AppTheme::TYPE_BODY)
                            .color(theme.text_muted),
                    )
                    .desired_width((width - 20.0).max(80.0)),
            );
            inner_resp = Some(r);
        });

    let resp = inner_resp.unwrap();
    let rect = frame_resp.response.rect;
    let inset = AppTheme::RADIUS_CONTROL;
    if resp.has_focus() {
        // Signature WinUI 3 focused 2px bottom Accent bar
        let bar = Rect::from_min_max(
            Pos2::new(rect.left() + 1.0, rect.bottom() - 2.0),
            Pos2::new(rect.right() - 1.0, rect.bottom()),
        );
        ui.painter()
            .rect_filled(bar, Rounding::same(1.0), theme.accent_primary);
    } else {
        // Signature WinUI 3 resting 1px stronger bottom underline
        ui.painter().line_segment(
            [
                Pos2::new(rect.left() + inset, rect.bottom() - 0.5),
                Pos2::new(rect.right() - inset, rect.bottom() - 0.5),
            ],
            Stroke::new(1.0_f32, theme.input_bottom_border),
        );
    }

    resp
}

/// WinUI 3 Settings Group Header rendered OUTSIDE above stacked `SettingsCard`s (`14px` Semibold).
pub fn fluent_settings_group_header(ui: &mut Ui, theme: &AppTheme, title: &str) {
    ui.add_space(12.0_f32);
    ui.label(theme.section_header_text(title));
    ui.add_space(6.0_f32);
}

/// Authentic Windows 11 Settings `SettingsCard`:
/// Individual `6px`-rounded card (`card_bg`, `1px` delicate border, `3px` vertical stack gap),
/// optional `18px` Fluent icon on the left, `14px Regular` primary title + `12px Regular` secondary description,
/// and right-aligned control.
#[allow(clippy::too_many_arguments)]
pub fn fluent_settings_card(
    ui: &mut Ui,
    theme: &AppTheme,
    page_w: f32,
    icon: Option<FluentIcon>,
    title: &str,
    desc: &str,
    right_widget: impl FnOnce(&mut Ui),
) {
    theme.settings_card_frame(ui, page_w, |ui| {
        let inner_w = ui.available_width();
        let text_max_w = (inner_w - 296.0).max(190.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0_f32;
            if let Some(ic) = icon {
                let (slot, _) = ui.allocate_exact_size(Vec2::new(18.0, 36.0), Sense::hover());
                let ir = Rect::from_center_size(slot.center(), Vec2::splat(18.0));
                draw_icon(ui.painter(), ir, ic, theme.text_secondary);
            }
            ui.vertical(|ui| {
                ui.set_max_width(text_max_w);
                ui.spacing_mut().item_spacing.y = 2.0_f32;
                ui.add(egui::Label::new(theme.body_primary_text(title)).wrap());
                ui.add(egui::Label::new(theme.caption_text(desc)).wrap());
            });
            ui.with_layout(Layout::right_to_left(Align::Center), right_widget);
        });
    });
    ui.add_space(3.0_f32);
}

/// WinUI 3 `InfoBar` inline feedback banner (Success / Error / Info).
pub fn fluent_info_bar(ui: &mut Ui, theme: &AppTheme, is_error: bool, message: &str) {
    let (bg, accent) = if is_error {
        (theme.danger_subtle_bg, theme.accent_danger)
    } else {
        (theme.success_subtle_bg, theme.accent_success)
    };
    Frame::none()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, scale_alpha(accent, 0.45)))
        .rounding(Rounding::same(AppTheme::RADIUS_SETTINGS_CARD))
        .inner_margin(Margin::symmetric(14.0_f32, 9.0_f32))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                let (dot_r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                draw_icon(ui.painter(), dot_r, FluentIcon::Info, accent);
                ui.label(RichText::new(message).size(13.0_f32).color(theme.text_primary));
            });
        });
}

/// WinUI 3 tactile Keycap badge (`4px` radius, subtle bottom bevel, `12px` crisp monospace).
pub fn fluent_keycap(ui: &mut Ui, theme: &AppTheme, text: &str) {
    let font_id = FontId::monospace(12.0_f32);
    let tw = ui
        .painter()
        .layout_no_wrap(text.to_string(), font_id.clone(), theme.text_primary)
        .size()
        .x;
    let (rect, _) = ui.allocate_exact_size(Vec2::new((tw + 16.0).max(26.0), 24.0), Sense::hover());
    let r = Rounding::same(AppTheme::RADIUS_CONTROL);
    ui.painter().rect_filled(rect, r, theme.keycap_bg);
    ui.painter()
        .rect_stroke(rect, r, Stroke::new(1.0_f32, theme.keycap_border));
    ui.painter().line_segment(
        [
            Pos2::new(rect.left() + 3.0, rect.bottom() - 0.5),
            Pos2::new(rect.right() - 3.0, rect.bottom() - 0.5),
        ],
        Stroke::new(1.0_f32, theme.control_border_bottom),
    );
    ui.painter()
        .text(rect.center(), Align2::CENTER_CENTER, text, font_id, theme.text_primary);
}
