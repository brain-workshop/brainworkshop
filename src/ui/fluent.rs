use std::f32::consts::PI;
use std::time::Instant;
use eframe::egui::{
    Align, Align2, Button, Color32, ColorImage, ComboBox, Context, FontId, Id, Layout, Painter,
    Pos2, Rect, Response, RichText, Rounding, Sense, Stroke, TextureHandle, TextureOptions,
    TextWrapMode, Ui, Vec2,
};

use crate::i18n::Language;
use super::font::medium_font;
use super::theme::AppTheme;

const APP_ICON_PNG: &[u8] = include_bytes!("../../brain.png");

/// Crisp vector icons drawn natively with `egui::Painter` (HiDPI-sharp, zero missing glyph boxes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FluentIcon {
    PanelToggle,
    Training,
    Progress,
    Profile,
    Help,
    Settings,
    Globe,
    Sliders,
    Keyboard,
    Info,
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

/// Draws a crisp WinUI Fluent geometric icon inside `rect`.
pub fn draw_icon(painter: &Painter, rect: Rect, icon: FluentIcon, color: Color32) {
    let stroke = Stroke::new(1.45_f32, color);
    let thin_stroke = Stroke::new(1.25_f32, color);
    let r = rect.shrink(1.0);
    let c = r.center();
    let w = r.width();
    let h = r.height();

    match icon {
        FluentIcon::PanelToggle => {
            // Antigravity / WinUI sidebar toggle icon (rounded frame + left pane bar)
            let box_rect = Rect::from_center_size(c, Vec2::new(w * 0.92, h * 0.80));
            painter.rect_stroke(box_rect, Rounding::same(3.0), stroke);
            let split_x = box_rect.left() + box_rect.width() * 0.34;
            painter.line_segment(
                [Pos2::new(split_x, box_rect.top()), Pos2::new(split_x, box_rect.bottom())],
                stroke,
            );
            // Subtle inner sidebar indicator lines
            let inner_l = box_rect.left() + 2.3;
            let inner_r = split_x - 2.0;
            if inner_r > inner_l {
                for frac in [0.35_f32, 0.62_f32] {
                    let y = box_rect.top() + box_rect.height() * frac;
                    painter.line_segment([Pos2::new(inner_l, y), Pos2::new(inner_r, y)], thin_stroke);
                }
            }
        }
        FluentIcon::Training => {
            // 2x2 geometric N-Back grid glyph
            let gap = w * 0.14;
            let cell = (w.min(h) - gap) * 0.44;
            let total = cell * 2.0 + gap;
            let ox = c.x - total * 0.5;
            let oy = c.y - total * 0.5;
            for row in 0..2 {
                for col in 0..2 {
                    let cr = Rect::from_min_size(
                        Pos2::new(ox + col as f32 * (cell + gap), oy + row as f32 * (cell + gap)),
                        Vec2::splat(cell),
                    );
                    if row == 0 && col == 1 {
                        painter.rect_filled(cr, Rounding::same(2.0), color);
                    } else {
                        painter.rect_stroke(cr, Rounding::same(2.0), thin_stroke);
                    }
                }
            }
        }
        FluentIcon::Progress => {
            // Rising trend polyline + baseline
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
            painter.circle_filled(pts[3], 1.8, color);
        }
        FluentIcon::Profile => {
            // Minimal user silhouette (head circle + shoulder arc)
            let head_r = w * 0.22;
            let head_c = Pos2::new(c.x, r.top() + h * 0.31);
            painter.circle_stroke(head_c, head_r, stroke);

            let arc_cy = r.bottom() - h * 0.10;
            let rx = w * 0.38;
            let ry = h * 0.26;
            let segs = 12;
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
            // Circle with question mark
            let rad = w.min(h) * 0.45;
            painter.circle_stroke(c, rad, stroke);
            painter.text(
                Pos2::new(c.x, c.y + 0.3),
                Align2::CENTER_CENTER,
                "?",
                FontId::proportional(rad * 1.45),
                color,
            );
        }
        FluentIcon::Settings => {
            // Clean 6-tooth Fluent gear
            let inner_r = w.min(h) * 0.17;
            let mid_r = w.min(h) * 0.33;
            let outer_r = w.min(h) * 0.45;
            painter.circle_stroke(c, inner_r, thin_stroke);
            painter.circle_stroke(c, mid_r, stroke);
            for i in 0..6 {
                let a = (i as f32) * (PI / 3.0);
                let p0 = Pos2::new(c.x + a.cos() * (mid_r + 0.4), c.y + a.sin() * (mid_r + 0.4));
                let p1 = Pos2::new(c.x + a.cos() * outer_r, c.y + a.sin() * outer_r);
                painter.line_segment([p0, p1], Stroke::new(1.8_f32, color));
            }
        }
        FluentIcon::Globe => {
            // Globe for Language / Translation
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
            // Meridian curve approximation
            let segs = 12;
            for sign in [-1.0_f32, 1.0_f32] {
                let mut prev = None;
                for i in 0..=segs {
                    let a = -PI * 0.5 + (i as f32 / segs as f32) * PI;
                    let p = Pos2::new(c.x + sign * a.cos() * rad * 0.50, c.y + a.sin() * rad);
                    if let Some(p0) = prev {
                        painter.line_segment([p0, p], thin_stroke);
                    }
                    prev = Some(p);
                }
            }
        }
        FluentIcon::Sliders => {
            // Three horizontal slider rows with knobs
            let left = r.left() + w * 0.08;
            let right = r.right() - w * 0.08;
            let rows = [(0.24_f32, 0.32_f32), (0.50, 0.68), (0.76, 0.42)];
            for (yf, kf) in rows {
                let y = r.top() + h * yf;
                let kx = left + (right - left) * kf;
                painter.line_segment([Pos2::new(left, y), Pos2::new(right, y)], thin_stroke);
                painter.circle_filled(Pos2::new(kx, y), 2.1, color);
            }
        }
        FluentIcon::Keyboard => {
            let box_rect = Rect::from_center_size(c, Vec2::new(w * 0.92, h * 0.64));
            painter.rect_stroke(box_rect, Rounding::same(2.5), stroke);
            let y1 = box_rect.top() + box_rect.height() * 0.36;
            let y2 = box_rect.top() + box_rect.height() * 0.68;
            for fx in [0.24_f32, 0.42, 0.60, 0.78] {
                let x = box_rect.left() + box_rect.width() * fx;
                painter.circle_filled(Pos2::new(x, y1), 1.0, color);
            }
            painter.line_segment(
                [
                    Pos2::new(box_rect.left() + box_rect.width() * 0.28, y2),
                    Pos2::new(box_rect.right() - box_rect.width() * 0.28, y2),
                ],
                thin_stroke,
            );
        }
        FluentIcon::Info => {
            let rad = w.min(h) * 0.45;
            painter.circle_stroke(c, rad, stroke);
            painter.circle_filled(Pos2::new(c.x, c.y - rad * 0.42), 1.25, color);
            painter.line_segment(
                [
                    Pos2::new(c.x, c.y - rad * 0.12),
                    Pos2::new(c.x, c.y + rad * 0.46),
                ],
                stroke,
            );
        }
    }
}

/// Fluent `32x32` subtle icon button with smooth hover tint animation.
pub fn fluent_icon_button(
    ui: &mut Ui,
    theme: &AppTheme,
    icon: FluentIcon,
    tooltip: &str,
    id_salt: impl std::hash::Hash,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::click());
    let hover_t = ui.ctx().animate_bool_with_time(
        Id::new(id_salt).with("hover"),
        response.hovered() || response.has_focus(),
        0.12,
    );
    let bg = if response.is_pointer_button_down_on() {
        theme.nav_selected
    } else {
        scale_alpha(theme.nav_hover, hover_t)
    };
    if bg.a() > 0 {
        ui.painter().rect_filled(rect, Rounding::same(6.0), bg);
    }

    let icon_color = lerp_color(theme.text_secondary, theme.text_primary, hover_t);
    let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(16.0));
    draw_icon(ui.painter(), icon_rect, icon, icon_color);

    response.on_hover_text(tooltip)
}

/// Fluent NavigationView list item supporting smooth transition between Compact (`56px` icon rail)
/// and Expanded (`224px` icon + text) modes without any horizontal icon jump.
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
    let avail_w = ui.available_width().max(36.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(avail_w, 38.0), Sense::click());

    let hover_t = ui.ctx().animate_bool_with_time(
        Id::new(&id_salt).with("nav_hover"),
        response.hovered(),
        0.12,
    );
    let active_t = ui
        .ctx()
        .animate_bool_with_time(Id::new(&id_salt).with("nav_active"), active, 0.16);

    let bg = if active_t > 0.01 {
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
        ui.painter().rect_filled(rect, Rounding::same(6.0), bg);
    }

    let icon_color = lerp_color(
        lerp_color(theme.text_secondary, theme.text_primary, hover_t),
        theme.accent_primary,
        active_t,
    );
    // Fixed horizontal center (`left + 20.0`) matches `40px` compact button center (`8 + 20 = 28px`)
    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.left() + 20.0, rect.center().y),
        Vec2::splat(16.0),
    );
    draw_icon(ui.painter(), icon_rect, icon, icon_color);

    if label_alpha > 0.02 {
        let base_text_color =
            lerp_color(theme.text_secondary, theme.text_primary, active_t.max(hover_t * 0.8));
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

        // Optional right-aligned profile badge capsule
        if let Some(badge_text) = badge {
            if rect.width() > 148.0 {
                let galley = ui.painter().layout_no_wrap(
                    badge_text.to_string(),
                    FontId::proportional(11.5),
                    theme.text_muted,
                );
                let badge_w = (galley.size().x + 12.0).min(78.0);
                let badge_rect = Rect::from_center_size(
                    Pos2::new(rect.right() - 10.0 - badge_w * 0.5, rect.center().y),
                    Vec2::new(badge_w, 20.0),
                );
                let badge_bg = if active {
                    theme.accent_subtle_bg
                } else {
                    theme.card_elevated
                };
                ui.painter()
                    .rect_filled(badge_rect, Rounding::same(10.0), scale_alpha(badge_bg, label_alpha));
                let badge_fg = if active {
                    theme.accent_primary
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

/// WinUI 3 animated `ToggleSwitch` (sliding thumb with hover expansion and color easing).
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
        ui.spacing_mut().item_spacing.x = 8.0;

        let track_size = Vec2::new(40.0, 20.0);
        let (rect, response) = ui.allocate_exact_size(track_size, Sense::click());
        if response.clicked() {
            *value = !*value;
            changed = true;
        }

        let on_t = ui.ctx().animate_bool_with_time(id.with("on"), *value, 0.16);
        let hover_t = ui
            .ctx()
            .animate_bool_with_time(id.with("hover"), response.hovered(), 0.12);

        let off_fill = if theme.is_dark {
            Color32::from_rgb(38, 38, 38)
        } else {
            Color32::from_rgb(245, 245, 245)
        };
        let track_fill = lerp_color(off_fill, theme.accent_primary, on_t);
        let off_border = if theme.is_dark {
            Color32::from_rgb(154, 154, 154)
        } else {
            Color32::from_rgb(132, 132, 132)
        };
        let border_col = lerp_color(off_border, theme.accent_primary, on_t);

        let rounding = Rounding::same(track_size.y * 0.5);
        ui.painter().rect_filled(rect, rounding, track_fill);
        ui.painter()
            .rect_stroke(rect, rounding, Stroke::new(1.0_f32, border_col));

        let thumb_r = 5.8 + hover_t * 0.9;
        let left_x = rect.left() + 10.0;
        let right_x = rect.right() - 10.0;
        let thumb_x = left_x + (right_x - left_x) * on_t;
        let thumb_color = lerp_color(
            if theme.is_dark {
                Color32::from_rgb(208, 208, 208)
            } else {
                Color32::from_rgb(92, 92, 92)
            },
            theme.accent_on_fill,
            on_t,
        );
        ui.painter()
            .circle_filled(Pos2::new(thumb_x, rect.center().y), thumb_r, thumb_color);

        let state_lbl = match (lang, *value) {
            (Language::Chinese, true) => "开启",
            (Language::Chinese, false) => "关闭",
            (Language::English, true) => "On",
            (Language::English, false) => "Off",
        };
        ui.label(
            RichText::new(state_lbl)
                .size(13.0)
                .color(if *value {
                    theme.text_primary
                } else {
                    theme.text_muted
                }),
        );
    });

    changed
}

/// WinUI 3 Pivot Tab Bar with a smoothly gliding bottom accent bar.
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
        ui.spacing_mut().item_spacing.x = 4.0;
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
            let btn_w = (text_w + 42.0).max(88.0);
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(btn_w, 36.0), Sense::click());

            let hover_t = ui.ctx().animate_bool_with_time(
                base_id.with(("tab_hover", idx)),
                resp.hovered(),
                0.12,
            );

            if hover_t > 0.01 && !is_active {
                ui.painter()
                    .rect_filled(rect, Rounding::same(6.0), scale_alpha(theme.nav_hover, hover_t));
            } else if is_active {
                ui.painter()
                    .rect_filled(rect, Rounding::same(6.0), theme.nav_selected);
            }

            let fg = if is_active {
                theme.text_primary
            } else {
                lerp_color(theme.text_secondary, theme.text_primary, hover_t)
            };
            let icon_col = if is_active { theme.accent_primary } else { fg };
            let icon_rect = Rect::from_center_size(
                Pos2::new(rect.left() + 18.0, rect.center().y),
                Vec2::splat(14.5),
            );
            draw_icon(ui.painter(), icon_rect, icon, icon_col);
            ui.painter().text(
                Pos2::new(rect.left() + 33.0, rect.center().y),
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

    // Subtle full-width baseline divider
    let bar_rect = bar_resp.response.rect;
    let baseline_y = bar_rect.bottom() + 2.0;
    ui.painter().line_segment(
        [
            Pos2::new(bar_rect.left(), baseline_y),
            Pos2::new(bar_rect.left() + ui.available_width(), baseline_y),
        ],
        Stroke::new(1.0_f32, theme.border_subtle),
    );

    // Smoothly gliding 3px WinUI Fluent accent bar under the active tab
    if let Some(target) = active_rect {
        let target_x = target.center().x;
        let target_w = (target.width() - 22.0).max(24.0);
        let anim_x = ui
            .ctx()
            .animate_value_with_time(base_id.with("indicator_x"), target_x, 0.18);
        let anim_w = ui
            .ctx()
            .animate_value_with_time(base_id.with("indicator_w"), target_w, 0.18);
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

/// WinUI 3 Primary Accent Button (auto-contrasted text for both Dark `#60CDFF` and Light `#005FB8`).
pub fn fluent_primary_button(
    ui: &mut Ui,
    theme: &AppTheme,
    text: &str,
    min_size: Vec2,
) -> Response {
    let btn = Button::new(
        RichText::new(text)
            .font(medium_font(AppTheme::TYPE_BODY))
            .color(theme.accent_on_fill),
    )
    .fill(theme.accent_primary)
    .stroke(Stroke::new(1.0_f32, theme.accent_primary))
    .rounding(Rounding::same(6.0))
    .min_size(min_size);
    ui.add(btn)
}

/// WinUI 3 Secondary / Standard Control Button.
pub fn fluent_secondary_button(
    ui: &mut Ui,
    theme: &AppTheme,
    text: &str,
    min_size: Vec2,
) -> Response {
    let btn = Button::new(
        RichText::new(text)
            .size(AppTheme::TYPE_BODY)
            .color(theme.text_primary),
    )
    .fill(theme.card_elevated)
    .stroke(Stroke::new(1.0_f32, theme.border))
    .rounding(Rounding::same(6.0))
    .min_size(min_size);
    ui.add(btn)
}

/// WinUI 3 Segmented choice button.
pub fn fluent_segment_button(
    ui: &mut Ui,
    theme: &AppTheme,
    text: &str,
    active: bool,
    width: f32,
) -> bool {
    let (fg, bg, border) = if active {
        (theme.accent_on_fill, theme.accent_primary, theme.accent_primary)
    } else {
        (theme.text_secondary, theme.card_elevated, theme.border)
    };
    let rt = if active {
        RichText::new(text).font(medium_font(13.0)).color(fg)
    } else {
        RichText::new(text).size(13.0).color(fg)
    };
    let btn = Button::new(rt)
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, border))
        .rounding(Rounding::same(6.0))
        .min_size(Vec2::new(width, 30.0));
    ui.add(btn).clicked()
}

/// WinUI 3 ComboBox with balanced trigger height, clean popup width, `28px` option rows,
/// and `14.5px` Source Han Sans typography without awkward wrapping.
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

    ui.scope(|ui| {
        ui.spacing_mut().interact_size.y = 26.0_f32;
        ui.spacing_mut().button_padding = Vec2::new(10.0_f32, 4.0_f32);

        ComboBox::from_id_salt(id_salt)
            .width(button_width)
            .height(300.0_f32)
            .selected_text(
                RichText::new(selected_label)
                    .size(14.0_f32)
                    .color(theme.text_primary),
            )
            .show_ui(ui, |ui| {
                ui.style_mut().wrap_mode = Some(TextWrapMode::Extend);
                ui.set_min_width(popup_min_width);
                ui.spacing_mut().item_spacing = Vec2::new(6.0_f32, 2.0_f32);
                ui.spacing_mut().button_padding = Vec2::new(10.0_f32, 5.0_f32);
                ui.spacing_mut().interact_size.y = 28.0_f32;

                ui.with_layout(Layout::top_down_justified(Align::LEFT), |ui| {
                    for (val, label) in items {
                        let is_selected = *current == val;
                        let text = if is_selected {
                            RichText::new(label)
                                .font(medium_font(14.5_f32))
                                .color(theme.accent_on_fill)
                        } else {
                            RichText::new(label)
                                .size(14.5_f32)
                                .color(theme.text_primary)
                        };
                        if ui.selectable_value(current, val, text).changed() {
                            changed = true;
                        }
                    }
                });
            });
    });

    changed
}
