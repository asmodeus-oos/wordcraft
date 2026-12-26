//! Verification tests for the RustyFiles-inspired UI redesign:
//! - Theme resolution & WCAG contrast across Light, Dark, Black (OLED), High Contrast & OS accents
//! - Static regression guard forbidding new `CornerRadius::ZERO` in UI chrome
//! - Runtime painted-shape audit (`no_sharp_ui_corners`) across document/panes/backstage/options/dialogs
//! - `Appearance::Black` and `BackdropMaterial` serde & command round-trips

use super::*;
use crate::theme::{Appearance, BackdropMaterial, rustyfiles};

#[test]
fn rustyfiles_theme_resolves_without_contrast_warnings() {
    use craft::theme::{Appearance as ThemeAppearance, Contrast, Mode, Rgba, Size, TextSize, resolve};

    let accents: [Option<Rgba>; 6] = [
        None,
        Some(Rgba::rgb(0x00, 0x7A, 0xFF)), // macOS Blue
        Some(Rgba::rgb(0xFF, 0x2D, 0x55)), // macOS Pink
        Some(Rgba::rgb(0xFF, 0xCC, 0x00)), // macOS Yellow (bright)
        Some(Rgba::rgb(0x1B, 0x26, 0x3B)), // Deep Navy (dark)
        Some(Rgba::rgb(0x30, 0xD1, 0x58)), // Green
    ];
    for (translucent, black) in [(false, false), (true, false), (false, true)] {
        let base = rustyfiles::theme_def(translucent, black);
        for accent in accents {
            let def = base.with_accents(rustyfiles::accent_seeds(accent));
            for mode in [Mode::Light, Mode::Dark] {
                if black && mode == Mode::Light {
                    continue;
                }
                for contrast in [Contrast::Standard, Contrast::High] {
                    let appearance = make_appearance(mode, contrast, Size::Comfortable, TextSize::Small);
                    let resolved = resolve(&def, appearance, None);
                    assert_eq!(
                        resolved.warnings,
                        Vec::new(),
                        "unexpected contrast warnings for translucent={translucent} black={black} mode={mode:?} contrast={contrast:?} accent={accent:?}: {:?}",
                        resolved.warnings
                    );
                    assert!(resolved.tokens.shape.radius.control >= 6.0);
                    assert!(resolved.tokens.shape.radius.button >= 6.0);
                    assert!(resolved.tokens.shape.radius.surface >= 8.0);
                    assert!(resolved.tokens.shape.radius.panel >= 8.0);
                    assert!(resolved.tokens.shape.radius.window >= 12.0);
                }
            }
        }
    }

    fn make_appearance(
        mode: craft::theme::Mode,
        contrast: craft::theme::Contrast,
        size: craft::theme::Size,
        text_size: craft::theme::TextSize,
    ) -> ThemeAppearance {
        ThemeAppearance { mode, contrast, size, text_size, reduced_motion: false }
    }
}

#[test]
fn appearance_black_and_backdrop_material_round_trip() {
    for a in Appearance::ALL {
        let json = serde_json::to_string(&a).unwrap();
        let back: Appearance = serde_json::from_str(&json).unwrap();
        assert_eq!(back, a);
    }
    assert_eq!(serde_json::from_str::<Appearance>("\"bogus\"").unwrap(), Appearance::System);

    for m in BackdropMaterial::ALL {
        let json = serde_json::to_string(&m).unwrap();
        let back: BackdropMaterial = serde_json::from_str(&json).unwrap();
        assert_eq!(back, m);
    }
    assert_eq!(serde_json::from_str::<BackdropMaterial>("\"bogus\"").unwrap(), BackdropMaterial::Automatic);

    let mut a = app();
    a.run("ui.theme", json!({"value": "black"})).unwrap();
    assert_eq!(a.ui.theme, Appearance::Black);
    a.ui.theme = Appearance::Light;
    a.run("view.interfaceTheme", json!({"value": "black"})).unwrap();
    assert_eq!(a.ui.theme, Appearance::Black);

    a.run("ui.backdropMaterial", json!({"value": "acrylic"})).unwrap();
    assert_eq!(a.ui.backdrop_material, BackdropMaterial::Acrylic);
    a.run("ui.backdropMaterial", json!({"value": "solid"})).unwrap();
    assert_eq!(a.ui.backdrop_material, BackdropMaterial::Solid);
    assert!(a.run("ui.backdropMaterial", json!({"value": "glassy"})).is_err());
}

#[test]
fn no_new_zero_corner_radius_in_ui_source() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let allowlist = [
        // Literal geometric square enclosure glyph preview (must remain square).
        "dialogs/enclose.rs",
        // Table cell interior fill drawn inside a 6 px rounded preview card.
        "dialogs/dialogs_table_style.rs",
    ];
    let mut offenders = Vec::new();
    visit_rs(&root, &root, &mut |rel, contents| {
        if rel.contains("/tests") || rel.ends_with("tests.rs") || rel.contains("rustyfiles_ui.rs") {
            return;
        }
        if allowlist.iter().any(|allowed| rel.ends_with(allowed)) {
            return;
        }
        for (line_no, line) in contents.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") {
                continue;
            }
            if trimmed.contains("CornerRadius::ZERO") || trimmed.contains("CornerRadius::same(0)") {
                offenders.push(format!("{rel}:{}: {trimmed}", line_no + 1));
            }
        }
    });
    assert!(offenders.is_empty(), "unexpected sharp-corner sites in UI source:\n{}", offenders.join("\n"));

    fn visit_rs(base: &std::path::Path, dir: &std::path::Path, f: &mut impl FnMut(&str, &str)) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                visit_rs(base, &path, f);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let rel = path.strip_prefix(base).unwrap_or(&path).to_string_lossy().replace('\\', "/");
                if let Ok(contents) = std::fs::read_to_string(&path) {
                    f(&rel, &contents);
                }
            }
        }
    }
}

#[test]
fn runtime_ui_chrome_has_no_sharp_corners() {
    let mut sharp: Vec<String> = Vec::new();
    let window_size = egui::vec2(1440.0, 900.0);

    for (mode_name, theme) in [("light", Appearance::Light), ("dark", Appearance::Dark), ("black", Appearance::Black)] {
        let mut h = harness(app());
        h.state_mut().ui.theme = theme;
        h.state_mut().run("view.navigationPane", json!({"value": true})).unwrap();
        h.state_mut().run("view.stylesPane", json!({"value": true})).unwrap();
        for (scene, setup) in [("document", 0_u8), ("backstage_home", 1), ("backstage_options", 2), ("font_dialog", 3)] {
            match setup {
                0 => {
                    h.state_mut().ui.backstage = false;
                }
                1 => {
                    h.state_mut().ui.backstage = true;
                    h.state_mut().ui.backstage_page = "home".into();
                }
                2 => {
                    h.state_mut().ui.backstage = true;
                    h.state_mut().ui.backstage_page = "options".into();
                }
                _ => {
                    h.state_mut().ui.backstage = false;
                    let _ = h.state_mut().run("ui.dialog", json!({"name": "font"}));
                }
            }
            h.run_steps(2);
            collect_sharp(&h.output().shapes, window_size, &format!("{mode_name}/{scene}"), &mut sharp);
        }
    }
    assert!(
        sharp.is_empty(),
        "found sharp-cornered UI chrome rects ({}):\n{}",
        sharp.len(),
        sharp.iter().take(40).cloned().collect::<Vec<_>>().join("\n")
    );

    fn collect_sharp(shapes: &[egui::epaint::ClippedShape], win: egui::Vec2, tag: &str, out: &mut Vec<String>) {
        for clipped in shapes {
            visit_shape(&clipped.shape, win, tag, out);
        }
    }

    fn visit_shape(shape: &egui::Shape, win: egui::Vec2, tag: &str, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Vec(list) => {
                for s in list {
                    visit_shape(s, win, tag, out);
                }
            }
            egui::Shape::Rect(r) => {
                let w = r.rect.width();
                let h = r.rect.height();
                // Ignore invisible zero-fill/zero-stroke layout/hit boxes.
                let is_invisible = r.fill == egui::Color32::TRANSPARENT && r.stroke.width == 0.0;
                // Ignore hairline dividers/rules (<= 1.5 px thick) and full-width OS-clipped chrome bars.
                let is_hairline = w <= 1.5 || h <= 1.5;
                let is_full_window_bar = w >= win.x - 4.0;
                // Ignore tiny degenerate rects and WYSIWYG document page sheet / cast shadow / scroll area.
                let is_tiny = w < 4.0 || h < 4.0;
                let is_doc_area = ((tag.ends_with("/document") || tag.ends_with("/font_dialog")) && w > 400.0 && h > 400.0)
                    || (tag.ends_with("/backstage_home") && h > win.y * 2.0);
                // Ignore ruler tab-stop marker glyph (tiny trapezoid-like chip inside ruler track).
                let is_ruler_tab_marker = w <= 14.0 && h <= 8.0 && r.rect.center().y > 165.0 && r.rect.center().y < 190.0;
                if !is_invisible
                    && !is_hairline
                    && !is_full_window_bar
                    && !is_tiny
                    && !is_doc_area
                    && !is_ruler_tab_marker
                    && r.corner_radius == egui::CornerRadius::ZERO
                {
                    out.push(format!("{tag}: rect={:?} fill={:?} stroke={:?}", r.rect, r.fill, r.stroke));
                }
            }
            _ => {}
        }
    }
}
