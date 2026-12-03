use std::fs;
use std::path::Path;
use eframe::egui::{Context, FontData, FontDefinitions, FontFamily, FontId};

const EMBEDDED_SOURCE_HAN_REGULAR: &[u8] =
    include_bytes!("../../res/fonts/SourceHanSansCN-Regular.otf");
const EMBEDDED_SOURCE_HAN_MEDIUM: &[u8] =
    include_bytes!("../../res/fonts/SourceHanSansCN-Medium.otf");

/// Dedicated egui font family name for Source Han Sans Medium (WinUI Title / Subtitle / SemiBold hierarchy).
pub const MEDIUM_FAMILY_NAME: &str = "medium";

/// Returns a `FontFamily::Name("medium")` handle backed by Source Han Sans CN Medium.
pub fn medium_family() -> FontFamily {
    FontFamily::Name(MEDIUM_FAMILY_NAME.into())
}

/// Convenience helper for Source Han Sans Medium `FontId`.
pub fn medium_font(size: f32) -> FontId {
    FontId::new(size, medium_family())
}

/// Configures the dual-weight Source Han Sans (思源黑体) font stack in egui.
///
/// Follows ADR-0003 hybrid asset loading:
/// - External `res/fonts/SourceHanSansCN-Regular.otf` & `SourceHanSansCN-Medium.otf` override embedded bytes when present.
/// - Otherwise falls back seamlessly to the compile-time embedded Source Han Sans CN Regular & Medium fonts,
///   guaranteeing identical Chinese + Latin typography on every machine out of the box.
/// - Monospace retains crisp system monospace (`Cascadia Mono` / `Consolas`) for keycaps and timers with Source Han fallback.
pub fn configure_fonts(ctx: &Context, res_dir: &Path) {
    let mut font_defs = FontDefinitions::default();

    let regular_data = load_font_override(res_dir, "SourceHanSansCN-Regular.otf")
        .map(FontData::from_owned)
        .unwrap_or_else(|| FontData::from_static(EMBEDDED_SOURCE_HAN_REGULAR));

    let medium_data = load_font_override(res_dir, "SourceHanSansCN-Medium.otf")
        .map(FontData::from_owned)
        .unwrap_or_else(|| FontData::from_static(EMBEDDED_SOURCE_HAN_MEDIUM));

    font_defs
        .font_data
        .insert("source_han_regular".to_string(), regular_data);
    font_defs
        .font_data
        .insert("source_han_medium".to_string(), medium_data);

    // 1. Primary Proportional family: Source Han Sans CN Regular renders unified CJK + Latin text.
    if let Some(vec) = font_defs.families.get_mut(&FontFamily::Proportional) {
        vec.insert(0, "source_han_regular".to_string());
    }

    // 2. Medium family: Source Han Sans CN Medium for WinUI Page Titles, Card Subtitles, Active Nav & KPIs.
    let mut medium_chain = vec![
        "source_han_medium".to_string(),
        "source_han_regular".to_string(),
    ];
    if let Some(default_prop) = font_defs.families.get(&FontFamily::Proportional) {
        for name in default_prop {
            if name != "source_han_regular" && !medium_chain.contains(name) {
                medium_chain.push(name.clone());
            }
        }
    }
    font_defs.families.insert(medium_family(), medium_chain);

    // 3. Monospace family: crisp system monospace first for keycaps/timers, Source Han Regular fallback for CJK.
    if let Some(mono_bytes) = find_mono_font() {
        font_defs
            .font_data
            .insert("mono_ui".to_string(), FontData::from_owned(mono_bytes));
        if let Some(vec) = font_defs.families.get_mut(&FontFamily::Monospace) {
            vec.insert(0, "mono_ui".to_string());
        }
    }
    if let Some(vec) = font_defs.families.get_mut(&FontFamily::Monospace) {
        let pos = if font_defs.font_data.contains_key("mono_ui") {
            1
        } else {
            0
        };
        vec.insert(pos.min(vec.len()), "source_han_regular".to_string());
    }

    ctx.set_fonts(font_defs);
    log::info!("Configured dual-weight Source Han Sans CN (Regular + Medium) font stack");
}

fn load_font_override(res_dir: &Path, filename: &str) -> Option<Vec<u8>> {
    let path = res_dir.join("fonts").join(filename);
    if path.exists() {
        if let Ok(bytes) = fs::read(&path) {
            log::info!("Loaded external font override: {}", path.display());
            return Some(bytes);
        }
    }
    None
}

fn read_first_existing(candidates: &[&str]) -> Option<Vec<u8>> {
    for path_str in candidates {
        let path = Path::new(path_str);
        if path.exists() {
            if let Ok(bytes) = fs::read(path) {
                log::info!("Loaded system monospace font: {}", path_str);
                return Some(bytes);
            }
        }
    }
    None
}

fn find_mono_font() -> Option<Vec<u8>> {
    read_first_existing(&[
        // Windows
        "C:\\Windows\\Fonts\\CascadiaMono.ttf",
        "C:\\Windows\\Fonts\\consola.ttf",
        // macOS
        "/System/Library/Fonts/Menlo.ttc",
        // Linux
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::Color32;

    #[test]
    fn test_configured_fonts_render_chinese_and_symbols() {
        let ctx = Context::default();
        configure_fonts(&ctx, Path::new("res"));
        let _ = ctx.run(Default::default(), |_| {});

        let text = "双重 N-Back 脑力工坊 开始 暂停 训练 趋势 设置 档案 帮助 专注模式 许可证 版本 1.0.0 位置 颜色 图形 声音 · × + - —";

        for font_id in [FontId::proportional(14.0), medium_font(24.0)] {
            let missing = ctx.fonts(|fonts| {
                let replacement_uv = fonts
                    .layout_no_wrap("\u{FFFF}".to_string(), font_id.clone(), Color32::WHITE)
                    .rows[0]
                    .glyphs[0]
                    .uv_rect;

                let galley = fonts.layout_no_wrap(text.to_string(), font_id, Color32::WHITE);
                let mut list = Vec::new();
                for row in &galley.rows {
                    for glyph in &row.glyphs {
                        if glyph.chr != ' ' && glyph.uv_rect == replacement_uv {
                            list.push(glyph.chr);
                        }
                    }
                }
                list
            });

            assert!(
                missing.is_empty(),
                "Missing glyphs detected (tofu boxes): {:?}",
                missing
            );
        }
    }
}
