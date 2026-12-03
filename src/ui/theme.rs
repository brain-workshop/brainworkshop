use std::collections::BTreeMap;
use eframe::egui::{
    Color32, FontFamily, FontId, Frame, Margin, RichText, Rounding, Stroke, Style, TextStyle, Ui,
    Vec2, Visuals,
};

use super::font::{medium_family, medium_font};

/// Windows 11 Fluent Design 2 / WinUI 3 semantic color & surface system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppTheme {
    pub is_dark: bool,
    /// Outer navigation shell / Mica base layer (`#202020` dark / `#F3F3F3` light).
    pub shell_bg: Color32,
    /// Elevated main content layer (`#272727` dark / `#F9F9F9` light).
    pub background: Color32,
    /// Card surface (`#2D2D2D` dark / `#FFFFFF` light).
    pub card_bg: Color32,
    /// Control resting surface (`#353535` dark / `#FBFBFB` light).
    pub card_elevated: Color32,
    /// Control hover surface.
    pub control_hover: Color32,
    /// Subtle navigation item hover fill.
    pub nav_hover: Color32,
    /// Subtle navigation item active/selected fill.
    pub nav_selected: Color32,
    /// Standard 1px card & control stroke.
    pub border: Color32,
    /// Subtle internal divider stroke.
    pub border_subtle: Color32,
    /// 3x3 training grid outer stage fill.
    pub grid_bg: Color32,
    /// Resting grid tile fill.
    pub cell_bg: Color32,
    /// Default active stimulus & highlight tint.
    pub square_active: Color32,
    /// Primary text color.
    pub text_primary: Color32,
    /// Secondary body text color.
    pub text_secondary: Color32,
    /// Muted caption / helper text color.
    pub text_muted: Color32,
    /// Primary Win11 Fluent accent fill (`#60CDFF` dark / `#005FB8` light).
    pub accent_primary: Color32,
    /// High-contrast text color rendered ON TOP of `accent_primary` fill.
    pub accent_on_fill: Color32,
    /// Subtle translucent tint of accent for badges and highlighted rows.
    pub accent_subtle_bg: Color32,
    pub accent_success: Color32,
    pub accent_warning: Color32,
    pub accent_danger: Color32,
    pub accent_info: Color32,
    pub keycap_bg: Color32,
    pub keycap_border: Color32,
    pub overlay_scrim: Color32,
}

impl AppTheme {
    /// WinUI 3 standard type ramp sizes (with Source Han Sans Regular & Medium).
    pub const TYPE_TITLE: f32 = 24.0;
    pub const TYPE_SUBTITLE: f32 = 16.0;
    pub const TYPE_BODY: f32 = 14.0;
    pub const TYPE_CAPTION: f32 = 12.0;

    pub fn for_dark_mode(is_dark: bool) -> Self {
        if is_dark {
            Self::dark()
        } else {
            Self::light()
        }
    }

    /// Windows 11 WinUI 3 Dark Fluent palette.
    pub fn dark() -> Self {
        Self {
            is_dark: true,
            shell_bg: Color32::from_rgb(32, 32, 32),        // #202020 Mica Base
            background: Color32::from_rgb(39, 39, 39),      // #272727 Content Layer
            card_bg: Color32::from_rgb(45, 45, 45),         // #2D2D2D Card Surface
            card_elevated: Color32::from_rgb(54, 54, 54),   // #363636 Control Fill
            control_hover: Color32::from_rgb(63, 63, 63),   // #3F3F3F Control Hover
            nav_hover: Color32::from_rgba_unmultiplied(255, 255, 255, 14),
            nav_selected: Color32::from_rgba_unmultiplied(255, 255, 255, 22),
            border: Color32::from_rgb(62, 62, 62),          // #3E3E3E Card Stroke
            border_subtle: Color32::from_rgb(53, 53, 53),   // #353535 Divider
            grid_bg: Color32::from_rgb(30, 30, 30),         // #1E1E1E Grid Stage
            cell_bg: Color32::from_rgb(42, 42, 42),         // #2A2A2A Resting Cell
            square_active: Color32::from_rgb(96, 205, 255), // #60CDFF Win11 Dark Accent
            text_primary: Color32::from_rgb(245, 245, 245),
            text_secondary: Color32::from_rgb(206, 206, 206),
            text_muted: Color32::from_rgb(154, 154, 154),
            accent_primary: Color32::from_rgb(96, 205, 255), // #60CDFF
            accent_on_fill: Color32::from_rgb(12, 20, 28),   // Dark ink on #60CDFF
            accent_subtle_bg: Color32::from_rgb(34, 52, 64),
            accent_success: Color32::from_rgb(108, 203, 95), // #6CCB5F
            accent_warning: Color32::from_rgb(245, 176, 65), // Warm amber readable on dark
            accent_danger: Color32::from_rgb(255, 118, 128), // Fluent Dark Critical
            accent_info: Color32::from_rgb(96, 205, 255),
            keycap_bg: Color32::from_rgb(54, 54, 54),
            keycap_border: Color32::from_rgb(76, 76, 76),
            overlay_scrim: Color32::from_rgba_unmultiplied(20, 20, 20, 214),
        }
    }

    /// Windows 11 WinUI 3 Light Fluent palette.
    pub fn light() -> Self {
        Self {
            is_dark: false,
            shell_bg: Color32::from_rgb(243, 243, 243),      // #F3F3F3 Mica Base
            background: Color32::from_rgb(249, 249, 249),    // #F9F9F9 Content Layer
            card_bg: Color32::from_rgb(255, 255, 255),       // #FFFFFF Card Surface
            card_elevated: Color32::from_rgb(251, 251, 251), // #FBFBFB Control Fill
            control_hover: Color32::from_rgb(242, 242, 242), // #F2F2F2 Control Hover
            nav_hover: Color32::from_rgba_unmultiplied(0, 0, 0, 10),
            nav_selected: Color32::from_rgba_unmultiplied(0, 0, 0, 15),
            border: Color32::from_rgb(227, 227, 227),        // #E3E3E3 Card Stroke
            border_subtle: Color32::from_rgb(235, 235, 235), // #EBEBEB Divider
            grid_bg: Color32::from_rgb(238, 238, 238),       // #EEEEEE Grid Stage
            cell_bg: Color32::from_rgb(255, 255, 255),       // #FFFFFF Resting Cell
            square_active: Color32::from_rgb(0, 103, 192),   // #0067C0
            text_primary: Color32::from_rgb(26, 26, 26),
            text_secondary: Color32::from_rgb(92, 92, 92),
            text_muted: Color32::from_rgb(122, 122, 122),
            accent_primary: Color32::from_rgb(0, 95, 184),   // #005FB8 Win11 Light Accent
            accent_on_fill: Color32::WHITE,
            accent_subtle_bg: Color32::from_rgb(229, 241, 251),
            accent_success: Color32::from_rgb(15, 123, 15),  // #0F7B0F
            accent_warning: Color32::from_rgb(157, 93, 0),   // #9D5D00
            accent_danger: Color32::from_rgb(196, 43, 28),   // #C42B1C
            accent_info: Color32::from_rgb(0, 95, 184),
            keycap_bg: Color32::from_rgb(245, 245, 245),
            keycap_border: Color32::from_rgb(212, 212, 212),
            overlay_scrim: Color32::from_rgba_unmultiplied(243, 243, 243, 224),
        }
    }

    /// Eight distinct, high-contrast colors for Color / Triple / Quad N-Back stimuli.
    pub fn stimulus_color(&self, idx: u8) -> Color32 {
        let palette = if self.is_dark {
            [
                Color32::from_rgb(96, 205, 255),  // 0: Fluent Sky Blue
                Color32::from_rgb(248, 113, 113), // 1: Coral Red
                Color32::from_rgb(52, 211, 153),  // 2: Emerald Green
                Color32::from_rgb(250, 204, 21),  // 3: Amber Yellow
                Color32::from_rgb(192, 132, 252), // 4: Vivid Purple
                Color32::from_rgb(251, 146, 60),  // 5: Tangerine Orange
                Color32::from_rgb(244, 114, 182), // 6: Rose Pink
                Color32::from_rgb(235, 240, 245), // 7: Crisp Silver-White
            ]
        } else {
            [
                Color32::from_rgb(0, 103, 192),   // 0: Fluent Blue
                Color32::from_rgb(215, 38, 38),   // 1: Red
                Color32::from_rgb(16, 137, 62),   // 2: Green
                Color32::from_rgb(202, 138, 4),   // 3: Gold
                Color32::from_rgb(136, 23, 152),  // 4: Purple
                Color32::from_rgb(216, 59, 1),    // 5: Orange
                Color32::from_rgb(209, 34, 114),  // 6: Magenta
                Color32::from_rgb(56, 66, 78),    // 7: Charcoal Slate
            ]
        };
        palette[(idx as usize) % palette.len()]
    }

    pub fn apply_to_visuals(&self, visuals: &mut Visuals) {
        if self.is_dark {
            *visuals = Visuals::dark();
        } else {
            *visuals = Visuals::light();
        }

        visuals.panel_fill = self.shell_bg;
        visuals.window_fill = self.card_bg;
        visuals.extreme_bg_color = self.grid_bg;
        visuals.window_stroke = Stroke::new(1.0_f32, self.border);
        visuals.window_rounding = Rounding::same(8.0_f32);
        visuals.menu_rounding = Rounding::same(8.0_f32);

        let control_round = Rounding::same(6.0_f32);
        visuals.widgets.noninteractive.rounding = control_round;
        visuals.widgets.inactive.rounding = control_round;
        visuals.widgets.hovered.rounding = control_round;
        visuals.widgets.active.rounding = control_round;
        visuals.widgets.open.rounding = control_round;

        visuals.widgets.noninteractive.bg_fill = self.card_bg;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, self.border_subtle);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, self.text_secondary);

        visuals.widgets.inactive.bg_fill = self.card_elevated;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, self.border);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, self.text_primary);

        visuals.widgets.hovered.bg_fill = self.control_hover;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, self.border);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, self.text_primary);
        visuals.widgets.hovered.expansion = 0.0_f32;

        visuals.widgets.active.bg_fill = self.accent_primary;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, self.accent_primary);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, self.accent_on_fill);
        visuals.widgets.active.expansion = 0.0_f32;

        visuals.widgets.open.bg_fill = self.control_hover;
        visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, self.accent_primary);
        visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, self.text_primary);

        visuals.selection.bg_fill = self.accent_primary;
        visuals.selection.stroke = Stroke::new(1.0_f32, self.accent_primary);
    }

    pub fn apply_to_style(&self, style: &mut Style) {
        self.apply_to_visuals(&mut style.visuals);

        style.spacing.item_spacing = Vec2::new(8.0_f32, 8.0_f32);
        style.spacing.button_padding = Vec2::new(12.0_f32, 6.0_f32);
        style.spacing.interact_size = Vec2::new(40.0_f32, 24.0_f32);
        style.spacing.slider_width = 210.0_f32;
        style.spacing.combo_width = 150.0_f32;
        style.spacing.combo_height = 300.0_f32;
        style.animation_time = 0.16_f32;

        // WinUI 3 standard type ramp: Title 24 / Subtitle 16 / Body 14 / Caption 12
        let mut text_styles = BTreeMap::new();
        text_styles.insert(TextStyle::Heading, FontId::new(Self::TYPE_TITLE, medium_family()));
        text_styles.insert(
            TextStyle::Body,
            FontId::new(Self::TYPE_BODY, FontFamily::Proportional),
        );
        text_styles.insert(
            TextStyle::Button,
            FontId::new(Self::TYPE_BODY, FontFamily::Proportional),
        );
        text_styles.insert(
            TextStyle::Small,
            FontId::new(Self::TYPE_CAPTION, FontFamily::Proportional),
        );
        text_styles.insert(
            TextStyle::Monospace,
            FontId::new(13.0_f32, FontFamily::Monospace),
        );
        style.text_styles = text_styles;
    }

    /// WinUI 3 `Title` (`24px` Source Han Sans Medium).
    pub fn title_text(&self, text: impl Into<String>) -> RichText {
        RichText::new(text)
            .font(medium_font(Self::TYPE_TITLE))
            .color(self.text_primary)
    }

    /// WinUI 3 `Subtitle` (`16px` Source Han Sans Medium).
    pub fn subtitle_text(&self, text: impl Into<String>) -> RichText {
        RichText::new(text)
            .font(medium_font(Self::TYPE_SUBTITLE))
            .color(self.text_primary)
    }

    /// WinUI 3 `BodyStrong` (`14px` Source Han Sans Medium).
    pub fn body_strong_text(&self, text: impl Into<String>) -> RichText {
        RichText::new(text)
            .font(medium_font(Self::TYPE_BODY))
            .color(self.text_primary)
    }

    /// WinUI 3 `Body` (`14px` Source Han Sans Regular).
    pub fn body_text(&self, text: impl Into<String>) -> RichText {
        RichText::new(text)
            .size(Self::TYPE_BODY)
            .color(self.text_secondary)
    }

    /// WinUI 3 `Caption` (`12px` Source Han Sans Regular).
    pub fn caption_text(&self, text: impl Into<String>) -> RichText {
        RichText::new(text)
            .size(Self::TYPE_CAPTION)
            .color(self.text_muted)
    }

    /// Unified WinUI 3 Settings / Section card container (`8px` radius, `1px` surface stroke).
    pub fn section_card<R>(
        &self,
        ui: &mut Ui,
        page_w: f32,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> R {
        let pad = 18.0_f32;
        Frame::none()
            .fill(self.card_bg)
            .stroke(Stroke::new(1.0_f32, self.border))
            .rounding(Rounding::same(8.0_f32))
            .inner_margin(Margin::same(pad))
            .show(ui, |ui| {
                ui.set_width((page_w - pad * 2.0).max(200.0));
                add_contents(ui)
            })
            .inner
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_theme_scales_and_typography() {
        let dark = AppTheme::dark();
        assert!(dark.is_dark);

        let mut style = Style::default();
        dark.apply_to_style(&mut style);

        assert_eq!(style.text_styles.get(&TextStyle::Heading).unwrap().size, 24.0);
        assert_eq!(style.text_styles.get(&TextStyle::Body).unwrap().size, 14.0);
        assert_eq!(style.text_styles.get(&TextStyle::Button).unwrap().size, 14.0);
        assert_eq!(style.text_styles.get(&TextStyle::Small).unwrap().size, 12.0);
        assert_eq!(style.visuals.widgets.hovered.fg_stroke.width, 1.0);
    }
}
