use std::collections::BTreeMap;
use eframe::egui::epaint::Shadow;
use eframe::egui::style::ScrollStyle;
use eframe::egui::{
    Color32, FontFamily, FontId, Frame, Margin, RichText, Rounding, Stroke, Style, TextStyle, Ui,
    Vec2, Visuals,
};

use super::font::{medium_family, medium_font};

/// Authentic Windows 11 Fluent Design 2 / WinUI 3 semantic color, surface, and elevation system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppTheme {
    pub is_dark: bool,
    /// Outer NavigationView shell / Mica base (`#202020` dark / `#F3F3F3` light).
    pub shell_bg: Color32,
    /// Elevated main content layer (`#272727` dark / `#F9F9F9` light).
    pub background: Color32,
    /// Subtle hairline border framing the rounded WinUI 3 content layer.
    pub layer_border: Color32,
    /// Primary card surface (`CardBackgroundFillColorDefault`: `#2E2E2E` dark / `#FFFFFF` light).
    pub card_bg: Color32,
    /// Secondary recessed card surface (`CardBackgroundFillColorSecondary`).
    pub card_secondary: Color32,
    /// Standard control resting fill (`ControlFillColorDefault`).
    pub card_elevated: Color32,
    /// Control hover fill (`ControlFillColorSecondary`).
    pub control_hover: Color32,
    /// Control pressed fill (`ControlFillColorTertiary`).
    pub control_pressed: Color32,
    /// Top elevation highlight edge on WinUI 3 controls (subtle sheen on dark, neutral on light).
    pub control_border_top: Color32,
    /// Bottom elevation edge on WinUI 3 controls (subtle bevel shadow on light, crisp edge on dark).
    pub control_border_bottom: Color32,
    /// Recessed track fill for Segmented controls, Slider inactive track, and ProgressBar track.
    pub recessed_track: Color32,
    /// Subtle NavigationView / List item hover fill (`SubtleFillColorSecondary`).
    pub nav_hover: Color32,
    /// Subtle NavigationView / List item selected fill (`SubtleFillColorTertiary`).
    pub nav_selected: Color32,
    /// Standard `1px` card & control stroke (`CardStrokeColorDefault`).
    pub border: Color32,
    /// Subtle internal divider stroke (`DividerStrokeColorDefault`).
    pub border_subtle: Color32,
    /// TextBox resting bottom border accent-ready underline (`ControlStrongStrokeColorDefault`).
    pub input_bottom_border: Color32,
    /// 3x3 training grid outer recessed stage fill.
    pub grid_bg: Color32,
    /// Resting grid tile fill.
    pub cell_bg: Color32,
    /// Default active stimulus & highlight tint.
    pub square_active: Color32,
    /// Primary text color (`TextFillColorPrimary`).
    pub text_primary: Color32,
    /// Secondary body text color (`TextFillColorSecondary`).
    pub text_secondary: Color32,
    /// Muted caption / tertiary helper text color (`TextFillColorTertiary`).
    pub text_muted: Color32,
    /// Primary Win11 Fluent accent fill (`AccentFillColorDefault`: `#60CDFF` dark / `#005FB8` light).
    pub accent_primary: Color32,
    /// Primary accent hover fill (`AccentFillColorSecondary`).
    pub accent_hover: Color32,
    /// Primary accent pressed fill (`AccentFillColorTertiary`).
    pub accent_pressed: Color32,
    /// High-legibility accent text color (`AccentTextFillColorPrimary`: `#99EBFF` dark / `#005FB8` light).
    pub accent_text: Color32,
    /// High-contrast text color rendered ON TOP of `accent_primary` fill (`TextOnAccentFillColorPrimary`).
    pub accent_on_fill: Color32,
    /// Subtle translucent tint of accent for badges and highlighted rows.
    pub accent_subtle_bg: Color32,
    pub accent_success: Color32,
    pub accent_warning: Color32,
    pub accent_danger: Color32,
    /// Solid critical/destructive button fill (`SystemFillColorCritical`).
    pub danger_fill: Color32,
    pub accent_info: Color32,
    /// Semantic subtle InfoBar / pill backgrounds.
    pub success_subtle_bg: Color32,
    pub warning_subtle_bg: Color32,
    pub danger_subtle_bg: Color32,
    pub keycap_bg: Color32,
    pub keycap_border: Color32,
    pub overlay_scrim: Color32,
    pub shadow_color: Color32,
}

impl AppTheme {
    /// Authentic WinUI 3 Fluent 2 Type Ramp (Segoe UI + Microsoft YaHei UI).
    pub const TYPE_TITLE: f32 = 28.0;
    pub const TYPE_SUBTITLE: f32 = 20.0;
    pub const TYPE_SECTION: f32 = 14.0;
    pub const TYPE_BODY: f32 = 14.0;
    pub const TYPE_CAPTION: f32 = 12.0;
    pub const TYPE_KPI: f32 = 26.0;

    /// Official WinUI 3 Corner Radii (`ControlCornerRadius = 4`, `OverlayCornerRadius = 8`).
    pub const RADIUS_CONTROL: f32 = 4.0;
    pub const RADIUS_SETTINGS_CARD: f32 = 6.0;
    pub const RADIUS_CARD: f32 = 8.0;

    pub fn for_dark_mode(is_dark: bool) -> Self {
        if is_dark {
            Self::dark()
        } else {
            Self::light()
        }
    }

    /// Windows 11 WinUI 3 Dark Fluent 2 palette.
    pub fn dark() -> Self {
        Self {
            is_dark: true,
            shell_bg: Color32::from_rgb(32, 32, 32),          // #202020 Mica Base
            background: Color32::from_rgb(39, 39, 39),        // #272727 LayerFillColorDefault
            layer_border: Color32::from_rgb(51, 51, 51),      // #333333 Layer edge
            card_bg: Color32::from_rgb(47, 47, 47),           // #2F2F2F CardBackgroundFillColorDefault
            card_secondary: Color32::from_rgb(41, 41, 41),    // #292929 CardBackgroundFillColorSecondary
            card_elevated: Color32::from_rgb(55, 55, 55),     // #373737 ControlFillColorDefault
            control_hover: Color32::from_rgb(63, 63, 63),     // #3F3F3F ControlFillColorSecondary
            control_pressed: Color32::from_rgb(49, 49, 49),   // #313131 ControlFillColorTertiary
            control_border_top: Color32::from_rgb(74, 74, 74),    // Subtle top specular highlight
            control_border_bottom: Color32::from_rgb(56, 56, 56), // Crisp bottom edge
            recessed_track: Color32::from_rgb(34, 34, 34),    // #222222 Recessed track
            nav_hover: Color32::from_rgba_unmultiplied(255, 255, 255, 15),
            nav_selected: Color32::from_rgba_unmultiplied(255, 255, 255, 22),
            border: Color32::from_rgb(58, 58, 58),            // #3A3A3A CardStrokeColorDefault
            border_subtle: Color32::from_rgb(52, 52, 52),     // #343434 DividerStrokeColorDefault
            input_bottom_border: Color32::from_rgb(154, 154, 154),
            grid_bg: Color32::from_rgb(29, 29, 29),           // #1D1D1D Grid Stage
            cell_bg: Color32::from_rgb(43, 43, 43),           // #2B2B2B Resting Cell
            square_active: Color32::from_rgb(96, 205, 255),   // #60CDFF Win11 Dark Accent
            text_primary: Color32::from_rgb(255, 255, 255),   // #FFFFFF TextFillColorPrimary
            text_secondary: Color32::from_rgb(206, 206, 206), // #CECECE TextFillColorSecondary
            text_muted: Color32::from_rgb(154, 154, 154),     // #9A9A9A TextFillColorTertiary
            accent_primary: Color32::from_rgb(96, 205, 255),  // #60CDFF AccentFillColorDefault
            accent_hover: Color32::from_rgb(87, 190, 237),    // AccentFillColorSecondary
            accent_pressed: Color32::from_rgb(77, 170, 214),  // AccentFillColorTertiary
            accent_text: Color32::from_rgb(153, 235, 255),    // #99EBFF AccentTextFillColorPrimary
            accent_on_fill: Color32::from_rgb(0, 0, 0),       // #000000 TextOnAccentFillColorPrimary
            accent_subtle_bg: Color32::from_rgb(33, 51, 64),
            accent_success: Color32::from_rgb(108, 203, 95),  // #6CCB5F
            accent_warning: Color32::from_rgb(245, 185, 66),  // Warm readable amber
            accent_danger: Color32::from_rgb(255, 153, 164),  // #FF99A4 SystemFillColorCritical
            danger_fill: Color32::from_rgb(196, 43, 28),      // #C42B1C Solid critical fill
            accent_info: Color32::from_rgb(96, 205, 255),
            success_subtle_bg: Color32::from_rgb(36, 54, 37),
            warning_subtle_bg: Color32::from_rgb(61, 51, 30),
            danger_subtle_bg: Color32::from_rgb(64, 38, 41),
            keycap_bg: Color32::from_rgb(56, 56, 56),
            keycap_border: Color32::from_rgb(76, 76, 76),
            overlay_scrim: Color32::from_rgba_unmultiplied(0, 0, 0, 148),
            shadow_color: Color32::from_rgba_unmultiplied(0, 0, 0, 96),
        }
    }

    /// Windows 11 WinUI 3 Light Fluent 2 palette.
    pub fn light() -> Self {
        Self {
            is_dark: false,
            shell_bg: Color32::from_rgb(243, 243, 243),       // #F3F3F3 Mica Base
            background: Color32::from_rgb(249, 249, 249),     // #F9F9F9 LayerFillColorDefault
            layer_border: Color32::from_rgb(230, 230, 230),   // #E6E6E6 Layer edge
            card_bg: Color32::from_rgb(255, 255, 255),        // #FFFFFF CardBackgroundFillColorDefault
            card_secondary: Color32::from_rgb(246, 246, 246), // #F6F6F6 CardBackgroundFillColorSecondary
            card_elevated: Color32::from_rgb(253, 253, 253),  // #FDFDFD ControlFillColorDefault
            control_hover: Color32::from_rgb(246, 246, 246),  // #F6F6F6 ControlFillColorSecondary
            control_pressed: Color32::from_rgb(239, 239, 239),// #EFEFEF ControlFillColorTertiary
            control_border_top: Color32::from_rgb(229, 229, 229),
            control_border_bottom: Color32::from_rgb(204, 204, 204), // Signature WinUI 3 Light bottom bevel
            recessed_track: Color32::from_rgb(237, 237, 237), // #EDEDED Recessed track
            nav_hover: Color32::from_rgba_unmultiplied(0, 0, 0, 10),
            nav_selected: Color32::from_rgba_unmultiplied(0, 0, 0, 15),
            border: Color32::from_rgb(229, 229, 229),         // #E5E5E5 CardStrokeColorDefault
            border_subtle: Color32::from_rgb(236, 236, 236),  // #ECECEC DividerStrokeColorDefault
            input_bottom_border: Color32::from_rgb(134, 134, 134),
            grid_bg: Color32::from_rgb(240, 240, 240),        // #F0F0F0 Grid Stage
            cell_bg: Color32::from_rgb(255, 255, 255),        // #FFFFFF Resting Cell
            square_active: Color32::from_rgb(0, 103, 192),    // #0067C0
            text_primary: Color32::from_rgb(26, 26, 26),      // #1A1A1A TextFillColorPrimary
            text_secondary: Color32::from_rgb(93, 93, 93),    // #5D5D5D TextFillColorSecondary
            text_muted: Color32::from_rgb(118, 118, 118),     // #767676 TextFillColorTertiary
            accent_primary: Color32::from_rgb(0, 95, 184),    // #005FB8 AccentFillColorDefault
            accent_hover: Color32::from_rgb(25, 110, 191),    // AccentFillColorSecondary
            accent_pressed: Color32::from_rgb(50, 126, 197),  // AccentFillColorTertiary
            accent_text: Color32::from_rgb(0, 62, 146),       // #003E92 AccentTextFillColorPrimary
            accent_on_fill: Color32::WHITE,
            accent_subtle_bg: Color32::from_rgb(230, 242, 251),
            accent_success: Color32::from_rgb(15, 123, 15),   // #0F7B0F
            accent_warning: Color32::from_rgb(157, 93, 0),    // #9D5D00
            accent_danger: Color32::from_rgb(196, 43, 28),    // #C42B1C
            danger_fill: Color32::from_rgb(196, 43, 28),
            accent_info: Color32::from_rgb(0, 95, 184),
            success_subtle_bg: Color32::from_rgb(223, 246, 221),
            warning_subtle_bg: Color32::from_rgb(255, 244, 206),
            danger_subtle_bg: Color32::from_rgb(253, 231, 233),
            keycap_bg: Color32::from_rgb(246, 246, 246),
            keycap_border: Color32::from_rgb(209, 209, 209),
            overlay_scrim: Color32::from_rgba_unmultiplied(0, 0, 0, 76),
            shadow_color: Color32::from_rgba_unmultiplied(0, 0, 0, 34),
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
        visuals.extreme_bg_color = self.recessed_track;
        visuals.faint_bg_color = self.card_secondary;
        visuals.window_stroke = Stroke::new(1.0_f32, self.border);
        visuals.window_rounding = Rounding::same(Self::RADIUS_CARD);
        visuals.menu_rounding = Rounding::same(Self::RADIUS_CARD);

        visuals.popup_shadow = Shadow {
            offset: Vec2::new(0.0, 6.0),
            blur: 16.0,
            spread: 0.0,
            color: self.shadow_color,
        };
        visuals.window_shadow = Shadow {
            offset: Vec2::new(0.0, 12.0),
            blur: 28.0,
            spread: 0.0,
            color: self.shadow_color,
        };

        let control_round = Rounding::same(Self::RADIUS_CONTROL);
        visuals.widgets.noninteractive.rounding = control_round;
        visuals.widgets.inactive.rounding = control_round;
        visuals.widgets.hovered.rounding = control_round;
        visuals.widgets.active.rounding = control_round;
        visuals.widgets.open.rounding = control_round;

        visuals.widgets.noninteractive.bg_fill = self.card_bg;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, self.border_subtle);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, self.text_secondary);

        visuals.widgets.inactive.bg_fill = self.card_elevated;
        visuals.widgets.inactive.weak_bg_fill = self.card_elevated;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, self.border);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, self.text_primary);

        visuals.widgets.hovered.bg_fill = self.control_hover;
        visuals.widgets.hovered.weak_bg_fill = self.control_hover;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, self.border);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, self.text_primary);
        visuals.widgets.hovered.expansion = 0.0_f32;

        visuals.widgets.active.bg_fill = self.control_pressed;
        visuals.widgets.active.weak_bg_fill = self.control_pressed;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, self.border);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, self.text_primary);
        visuals.widgets.active.expansion = 0.0_f32;

        visuals.widgets.open.bg_fill = self.control_hover;
        visuals.widgets.open.weak_bg_fill = self.control_hover;
        visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, self.border);
        visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, self.text_primary);

        visuals.selection.bg_fill = self.accent_subtle_bg;
        visuals.selection.stroke = Stroke::new(1.0_f32, self.accent_primary);
    }

    pub fn apply_to_style(&self, style: &mut Style) {
        self.apply_to_visuals(&mut style.visuals);

        style.spacing.item_spacing = Vec2::new(8.0_f32, 8.0_f32);
        style.spacing.button_padding = Vec2::new(12.0_f32, 6.0_f32);
        style.spacing.interact_size = Vec2::new(40.0_f32, 28.0_f32);
        style.spacing.slider_width = 180.0_f32;
        style.spacing.combo_width = 160.0_f32;
        style.spacing.combo_height = 300.0_f32;
        style.spacing.scroll = ScrollStyle::floating();
        style.animation_time = 0.16_f32;

        // WinUI 3 Fluent 2 Type Ramp: Title 28 / Subtitle 20 / Body 14 / Caption 12
        let mut text_styles = BTreeMap::new();
        text_styles.insert(
            TextStyle::Heading,
            FontId::new(Self::TYPE_TITLE, medium_family()),
        );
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

    /// WinUI 3 `Title` (`28px` Semibold).
    pub fn title_text(&self, text: impl Into<String>) -> RichText {
        RichText::new(text)
            .font(medium_font(Self::TYPE_TITLE))
            .color(self.text_primary)
    }

    /// WinUI 3 `Subtitle` (`20px` Semibold — Dialog titles, prominent section titles).
    pub fn subtitle_text(&self, text: impl Into<String>) -> RichText {
        RichText::new(text)
            .font(medium_font(Self::TYPE_SUBTITLE))
            .color(self.text_primary)
    }

    /// WinUI 3 Settings Group Header / `BodyStrong` (`14px` Semibold).
    pub fn section_header_text(&self, text: impl Into<String>) -> RichText {
        RichText::new(text)
            .font(medium_font(Self::TYPE_SECTION))
            .color(self.text_primary)
    }

    /// WinUI 3 `BodyStrong` (`14px` Semibold).
    pub fn body_strong_text(&self, text: impl Into<String>) -> RichText {
        RichText::new(text)
            .font(medium_font(Self::TYPE_BODY))
            .color(self.text_primary)
    }

    /// WinUI 3 `Body` in primary ink (`14px` Regular — SettingsCard titles, primary list labels).
    pub fn body_primary_text(&self, text: impl Into<String>) -> RichText {
        RichText::new(text)
            .size(Self::TYPE_BODY)
            .color(self.text_primary)
    }

    /// WinUI 3 `Body` in secondary ink (`14px` Regular — descriptive paragraphs).
    pub fn body_text(&self, text: impl Into<String>) -> RichText {
        RichText::new(text)
            .size(Self::TYPE_BODY)
            .color(self.text_secondary)
    }

    /// WinUI 3 `Caption` (`12px` Regular — SettingsCard descriptions, helper labels).
    pub fn caption_text(&self, text: impl Into<String>) -> RichText {
        RichText::new(text)
            .size(Self::TYPE_CAPTION)
            .color(self.text_secondary)
    }

    /// WinUI 3 Muted `Caption` (`12px` Regular in tertiary ink — version tags, metadata).
    pub fn muted_caption_text(&self, text: impl Into<String>) -> RichText {
        RichText::new(text)
            .size(Self::TYPE_CAPTION)
            .color(self.text_muted)
    }

    /// Unified WinUI 3 Card container (`8px` radius, `1px` delicate `CardStrokeColorDefault`).
    pub fn section_card<R>(
        &self,
        ui: &mut Ui,
        page_w: f32,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> R {
        let pad_x = 18.0_f32;
        let pad_y = 16.0_f32;
        Frame::none()
            .fill(self.card_bg)
            .stroke(Stroke::new(1.0_f32, self.border))
            .rounding(Rounding::same(Self::RADIUS_CARD))
            .inner_margin(Margin::symmetric(pad_x, pad_y))
            .show(ui, |ui| {
                ui.set_width((page_w - pad_x * 2.0).max(200.0));
                add_contents(ui)
            })
            .inner
    }

    /// Individual WinUI 3 `SettingsCard` surface (`6px` radius, `16px x 14px` padding, subtle border).
    pub fn settings_card_frame<R>(
        &self,
        ui: &mut Ui,
        page_w: f32,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> R {
        let pad_x = 16.0_f32;
        let pad_y = 13.0_f32;
        Frame::none()
            .fill(self.card_bg)
            .stroke(Stroke::new(1.0_f32, self.border))
            .rounding(Rounding::same(Self::RADIUS_SETTINGS_CARD))
            .inner_margin(Margin::symmetric(pad_x, pad_y))
            .show(ui, |ui| {
                ui.set_width((page_w - pad_x * 2.0).max(200.0));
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

        assert_eq!(style.text_styles.get(&TextStyle::Heading).unwrap().size, 28.0);
        assert_eq!(style.text_styles.get(&TextStyle::Body).unwrap().size, 14.0);
        assert_eq!(style.text_styles.get(&TextStyle::Button).unwrap().size, 14.0);
        assert_eq!(style.text_styles.get(&TextStyle::Small).unwrap().size, 12.0);
        assert_eq!(style.visuals.widgets.hovered.fg_stroke.width, 1.0);
        assert_eq!(
            style.visuals.widgets.inactive.rounding,
            Rounding::same(AppTheme::RADIUS_CONTROL)
        );
    }
}
