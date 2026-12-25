use std::fs;
use std::path::Path;
use eframe::egui::{Context, FontData, FontDefinitions, FontFamily, FontId, FontTweak};

const EMBEDDED_SOURCE_HAN_REGULAR: &[u8] =
    include_bytes!("../../res/fonts/SourceHanSansCN-Regular.otf");
const EMBEDDED_SOURCE_HAN_MEDIUM: &[u8] =
    include_bytes!("../../res/fonts/SourceHanSansCN-Medium.otf");

/// Dedicated egui font family name for WinUI 3 Semibold hierarchy
/// (`Segoe UI Semibold` + `Microsoft YaHei UI Bold`, with Source Han Sans Medium fallback).
pub const MEDIUM_FAMILY_NAME: &str = "medium";

/// Returns a `FontFamily::Name("medium")` handle backed by the WinUI 3 Semibold font stack.
pub fn medium_family() -> FontFamily {
    FontFamily::Name(MEDIUM_FAMILY_NAME.into())
}

/// Convenience helper for WinUI 3 Semibold `FontId`.
pub fn medium_font(size: f32) -> FontId {
    FontId::new(size, medium_family())
}

/// Alias emphasizing WinUI 3 Semibold semantics (`Title`, `Subtitle`, `BodyStrong`, KPI values).
pub fn semibold_font(size: f32) -> FontId {
    medium_font(size)
}

struct FontCandidate {
    path: &'static str,
    index: u32,
    tweak: FontTweak,
}

/// Configures an authentic Windows 11 / WinUI 3 typography stack in egui.
///
/// Priority order on Windows:
/// 1. **Proportional Regular**: `Segoe UI` (`segoeui.ttf`) for crisp Latin/digits +
///    `Microsoft YaHei UI` (`msyh.ttc` face index 1, scaled & baseline-aligned) for Chinese +
///    `Segoe UI Symbol` (`seguisym.ttf`) for UI glyphs + embedded `SourceHanSansCN-Regular` fallback.
/// 2. **Semibold (`medium` family)**: `Segoe UI Semibold` (`seguisb.ttf`) +
///    `Microsoft YaHei UI Bold` (`msyhbd.ttc` face index 1, aligned) + `Segoe UI Symbol` +
///    embedded `SourceHanSansCN-Medium` fallback.
/// 3. **Monospace**: `Cascadia Mono` / `Consolas` (Windows), `Menlo` (macOS), or `DejaVu Sans Mono` (Linux),
///    falling back seamlessly to the proportional UI stack so mixed CJK/Latin never shows tofu boxes.
///
/// Optional explicit overrides `res/fonts/ui-regular.ttf` and `res/fonts/ui-semibold.ttf` take top precedence
/// if a user deliberately places them there.
pub fn configure_fonts(ctx: &Context, res_dir: &Path) {
    let mut font_defs = FontDefinitions::default();

    // Embedded cross-platform CJK fallback (guaranteed zero missing glyphs on any OS).
    let fallback_regular_tweak = FontTweak {
        scale: 0.96,
        y_offset_factor: -0.02,
        ..Default::default()
    };
    let mut sh_regular = FontData::from_static(EMBEDDED_SOURCE_HAN_REGULAR);
    sh_regular.tweak = fallback_regular_tweak;
    let mut sh_medium = FontData::from_static(EMBEDDED_SOURCE_HAN_MEDIUM);
    sh_medium.tweak = fallback_regular_tweak;

    font_defs
        .font_data
        .insert("source_han_regular".to_string(), sh_regular);
    font_defs
        .font_data
        .insert("source_han_medium".to_string(), sh_medium);

    // Build Regular Proportional chain
    let mut regular_chain: Vec<String> = Vec::new();
    let mut semibold_chain: Vec<String> = Vec::new();

    if let Some(bytes) = load_explicit_override(res_dir, "ui-regular.ttf") {
        font_defs
            .font_data
            .insert("user_ui_regular".to_string(), FontData::from_owned(bytes));
        regular_chain.push("user_ui_regular".to_string());
    }
    if let Some(bytes) = load_explicit_override(res_dir, "ui-semibold.ttf") {
        font_defs
            .font_data
            .insert("user_ui_semibold".to_string(), FontData::from_owned(bytes));
        semibold_chain.push("user_ui_semibold".to_string());
    }

    // Native OS Latin UI Regular (Segoe UI on Windows, SF/Helvetica on macOS, Noto/DejaVu on Linux)
    if let Some((data, src)) = load_first_candidate(&[
        FontCandidate {
            path: "C:\\Windows\\Fonts\\segoeui.ttf",
            index: 0,
            tweak: FontTweak::default(),
        },
        FontCandidate {
            path: "/System/Library/Fonts/SFNS.ttf",
            index: 0,
            tweak: FontTweak::default(),
        },
        FontCandidate {
            path: "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
            index: 0,
            tweak: FontTweak::default(),
        },
    ]) {
        log::info!("Loaded native UI Regular font: {}", src);
        font_defs.font_data.insert("native_ui_regular".to_string(), data);
        regular_chain.push("native_ui_regular".to_string());
    }

    // Native OS Latin UI Semibold (Segoe UI Semibold on Windows — exact WinUI 3 heading weight)
    if let Some((data, src)) = load_first_candidate(&[
        FontCandidate {
            path: "C:\\Windows\\Fonts\\seguisb.ttf",
            index: 0,
            tweak: FontTweak::default(),
        },
        FontCandidate {
            path: "/System/Library/Fonts/SFNS.ttf",
            index: 0,
            tweak: FontTweak::default(),
        },
        FontCandidate {
            path: "/usr/share/fonts/truetype/noto/NotoSans-SemiBold.ttf",
            index: 0,
            tweak: FontTweak::default(),
        },
    ]) {
        log::info!("Loaded native UI Semibold font: {}", src);
        font_defs.font_data.insert("native_ui_semibold".to_string(), data);
        semibold_chain.push("native_ui_semibold".to_string());
    }

    // Native OS CJK UI Regular (Microsoft YaHei UI — face index 1 in msyh.ttc — tuned to match Segoe UI)
    let cjk_ui_tweak = FontTweak {
        scale: 0.96,
        y_offset_factor: 0.0,
        ..Default::default()
    };
    if let Some((data, src)) = load_first_candidate(&[
        FontCandidate {
            path: "C:\\Windows\\Fonts\\msyh.ttc",
            index: 1, // Microsoft YaHei UI Regular
            tweak: cjk_ui_tweak,
        },
        FontCandidate {
            path: "C:\\Windows\\Fonts\\msyh.ttc",
            index: 0, // Microsoft YaHei Regular
            tweak: cjk_ui_tweak,
        },
        FontCandidate {
            path: "/System/Library/Fonts/PingFang.ttc",
            index: 0,
            tweak: cjk_ui_tweak,
        },
    ]) {
        log::info!("Loaded native CJK UI Regular font: {}", src);
        font_defs.font_data.insert("native_cjk_regular".to_string(), data);
        regular_chain.push("native_cjk_regular".to_string());
    }

    // Native OS CJK UI Bold/Semibold (Microsoft YaHei UI Bold — face index 1 in msyhbd.ttc)
    if let Some((data, src)) = load_first_candidate(&[
        FontCandidate {
            path: "C:\\Windows\\Fonts\\msyhbd.ttc",
            index: 1, // Microsoft YaHei UI Bold
            tweak: cjk_ui_tweak,
        },
        FontCandidate {
            path: "C:\\Windows\\Fonts\\msyhbd.ttc",
            index: 0,
            tweak: cjk_ui_tweak,
        },
        FontCandidate {
            path: "/System/Library/Fonts/PingFang.ttc",
            index: 2,
            tweak: cjk_ui_tweak,
        },
    ]) {
        log::info!("Loaded native CJK UI Bold font: {}", src);
        font_defs.font_data.insert("native_cjk_semibold".to_string(), data);
        semibold_chain.push("native_cjk_semibold".to_string());
    }

    // Native symbol font (Segoe UI Symbol for crisp arrows, bullets, geometric marks like ⇄ ● × —)
    if let Some((data, src)) = load_first_candidate(&[FontCandidate {
        path: "C:\\Windows\\Fonts\\seguisym.ttf",
        index: 0,
        tweak: FontTweak::default(),
    }]) {
        log::info!("Loaded native symbol font: {}", src);
        font_defs.font_data.insert("native_ui_symbol".to_string(), data);
        regular_chain.push("native_ui_symbol".to_string());
        semibold_chain.push("native_ui_symbol".to_string());
    }

    // Complete fallback chains with embedded Source Han Sans CN
    regular_chain.push("source_han_regular".to_string());
    semibold_chain.push("source_han_medium".to_string());
    semibold_chain.push("source_han_regular".to_string());

    // 1. Apply Proportional Regular family
    if let Some(vec) = font_defs.families.get_mut(&FontFamily::Proportional) {
        let existing = vec.clone();
        vec.clear();
        for name in &regular_chain {
            if !vec.contains(name) {
                vec.push(name.clone());
            }
        }
        for name in existing {
            if !vec.contains(&name) {
                vec.push(name);
            }
        }
    }

    // 2. Apply Semibold (`medium`) family
    if let Some(default_prop) = font_defs.families.get(&FontFamily::Proportional) {
        for name in default_prop {
            if !semibold_chain.contains(name) {
                semibold_chain.push(name.clone());
            }
        }
    }
    font_defs.families.insert(medium_family(), semibold_chain);

    // 3. Monospace family: crisp system monospace first for keycaps/timers, then native UI CJK fallback
    let mono_tweak = FontTweak {
        scale: 0.96,
        ..Default::default()
    };
    let mut mono_chain: Vec<String> = Vec::new();
    if let Some((data, src)) = load_first_candidate(&[
        FontCandidate {
            path: "C:\\Windows\\Fonts\\CascadiaMono.ttf",
            index: 0,
            tweak: mono_tweak,
        },
        FontCandidate {
            path: "C:\\Windows\\Fonts\\CascadiaCode.ttf",
            index: 0,
            tweak: mono_tweak,
        },
        FontCandidate {
            path: "C:\\Windows\\Fonts\\consola.ttf",
            index: 0,
            tweak: mono_tweak,
        },
        FontCandidate {
            path: "/System/Library/Fonts/Menlo.ttc",
            index: 0,
            tweak: mono_tweak,
        },
        FontCandidate {
            path: "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
            index: 0,
            tweak: mono_tweak,
        },
    ]) {
        log::info!("Loaded system monospace font: {}", src);
        font_defs.font_data.insert("mono_ui".to_string(), data);
        mono_chain.push("mono_ui".to_string());
    }
    for name in &regular_chain {
        if !mono_chain.contains(name) {
            mono_chain.push(name.clone());
        }
    }
    if let Some(vec) = font_defs.families.get_mut(&FontFamily::Monospace) {
        let existing = vec.clone();
        vec.clear();
        for name in mono_chain {
            if !vec.contains(&name) {
                vec.push(name);
            }
        }
        for name in existing {
            if !vec.contains(&name) {
                vec.push(name);
            }
        }
    }

    ctx.set_fonts(font_defs);
    log::info!("Configured native WinUI 3 font stack (Segoe UI + Microsoft YaHei UI with Source Han fallback)");
}

fn load_explicit_override(res_dir: &Path, filename: &str) -> Option<Vec<u8>> {
    let path = res_dir.join("fonts").join(filename);
    if path.exists() {
        if let Ok(bytes) = fs::read(&path) {
            log::info!("Loaded explicit font override: {}", path.display());
            return Some(bytes);
        }
    }
    None
}

fn load_first_candidate(candidates: &[FontCandidate]) -> Option<(FontData, &'static str)> {
    for c in candidates {
        let path = Path::new(c.path);
        if path.exists() {
            if let Ok(bytes) = fs::read(path) {
                let mut data = FontData::from_owned(bytes);
                data.index = c.index;
                data.tweak = c.tweak;
                return Some((data, c.path));
            }
        }
    }
    None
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

        let text = "双重 N-Back 脑力工坊 开始 暂停 训练 趋势 设置 档案 帮助 专注模式 许可证 版本 1.0.0 位置 颜色 图形 声音 · × + - — ⇄ ● ± ≥ ²";

        for font_id in [
            FontId::proportional(14.0),
            medium_font(28.0),
            FontId::monospace(13.0),
        ] {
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

        // Verify Latin + CJK vertical alignment metrics are balanced (no oversized CFF line height)
        ctx.fonts(|fonts| {
            let fid = FontId::proportional(14.0);
            let rh = fonts.row_height(&fid);
            let galley = fonts.layout_no_wrap("A中".to_string(), fid, Color32::WHITE);
            let g_latin = &galley.rows[0].glyphs[0];
            let g_cjk = &galley.rows[0].glyphs[1];
            let latin_center_y = g_latin.pos.y + g_latin.uv_rect.offset.y + g_latin.uv_rect.size.y * 0.5;
            let cjk_center_y = g_cjk.pos.y + g_cjk.uv_rect.offset.y + g_cjk.uv_rect.size.y * 0.5;
            println!(
                "14px row_height={:.2}, latin_y={:.2}..{:.2} (center={:.2}), cjk_y={:.2}..{:.2} (center={:.2}), diff={:.2}",
                rh,
                g_latin.pos.y + g_latin.uv_rect.offset.y,
                g_latin.pos.y + g_latin.uv_rect.offset.y + g_latin.uv_rect.size.y,
                latin_center_y,
                g_cjk.pos.y + g_cjk.uv_rect.offset.y,
                g_cjk.pos.y + g_cjk.uv_rect.offset.y + g_cjk.uv_rect.size.y,
                cjk_center_y,
                (cjk_center_y - latin_center_y).abs()
            );
            assert!(
                rh < 22.0,
                "Expected compact WinUI 3 row_height (<22px at 14px), got {:.2}",
                rh
            );
        });
    }
}
