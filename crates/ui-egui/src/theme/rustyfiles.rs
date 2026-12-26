//! RustyFiles-inspired Fluent Glass `ThemeDef` for WordCraft.
//!
//! Translates the RustyFiles palette (layered translucent washes over OS Mica/Acrylic/Vibrancy,
//! solid fallbacks when no OS material is available, OLED Black, and rounded corners everywhere:
//! `6 px` controls/buttons, `8 px` panels/surfaces/cards, `12 px` windows, `Full` pills) into
//! `craft::theme::ThemeDef`. Zero hard-coded colours belong in widgets.

use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock};

use craft::theme::{
    AccentSeeds, ColorToken, ContrastIntent, EdgeSeed, KnobShape, ModePins, ModeSeeds, Pins, Radius, RadiusSet, Rgba, Seeds, ShapeSeed, Status,
    ThemeDef, ThemeId, Variants, WellShape,
};

/// Default fallback accent when the OS does not supply one (e.g. headless or WASM).
pub const FALLBACK_ACCENT_LIGHT: Rgba = Rgba::rgb(0x3B, 0x5B, 0xDB);
pub const FALLBACK_ACCENT_DARK: Rgba = Rgba::rgb(0x60, 0xCD, 0xFF);

const fn alpha(r: u8, g: u8, b: u8, a: f32) -> Rgba {
    Rgba([r, g, b, (a * 255.0 + 0.5) as u8])
}

const fn white(a: f32) -> Rgba {
    alpha(0xFF, 0xFF, 0xFF, a)
}

const fn black(a: f32) -> Rgba {
    alpha(0x00, 0x00, 0x00, a)
}

fn shape() -> ShapeSeed {
    ShapeSeed {
        radius: Some(RadiusSet { sm: 4.0, control: 6.0, surface: 8.0, window: 12.0, panel: 8.0, button: 6.0, pill: Radius::Full.px() }),
        radius_offset: None,
        button_radius: Some(6.0),
        edge: Some(EdgeSeed::Flat),
        knob: Some(KnobShape::Round),
        wells: Some(WellShape::Round),
    }
}

fn light_pins(translucent: bool) -> Pins {
    use ColorToken as T;
    let mut colors = BTreeMap::new();
    if translucent {
        colors.insert(T::SurfaceBackground, alpha(0xF6, 0xF6, 0xF8, 0.08));
        colors.insert(T::SurfaceChrome, Rgba::TRANSPARENT);
        colors.insert(T::SurfaceCanvas, alpha(0xFF, 0xFF, 0xFF, 0.24));
        colors.insert(T::SurfacePage, alpha(0xFF, 0xFF, 0xFF, 0.24));
        colors.insert(T::SurfacePanel, alpha(0xFF, 0xFF, 0xFF, 0.46));
        colors.insert(T::SurfaceRaised, Rgba::rgb(0xFF, 0xFF, 0xFF));
        colors.insert(T::SurfaceSunken, Rgba::rgb(0xF6, 0xF6, 0xF8));
    } else {
        colors.insert(T::SurfaceBackground, Rgba::rgb(0xF3, 0xF3, 0xF3));
        colors.insert(T::SurfaceChrome, Rgba::rgb(0xF3, 0xF3, 0xF3));
        colors.insert(T::SurfaceCanvas, Rgba::rgb(0xFA, 0xFA, 0xFC));
        colors.insert(T::SurfacePage, Rgba::rgb(0xFA, 0xFA, 0xFC));
        colors.insert(T::SurfacePanel, Rgba::rgb(0xFF, 0xFF, 0xFF));
        colors.insert(T::SurfaceRaised, Rgba::rgb(0xF9, 0xF9, 0xF9));
        colors.insert(T::SurfaceSunken, Rgba::rgb(0xFF, 0xFF, 0xFF));
    }
    colors.insert(T::SurfaceControl, black(0.04));
    colors.insert(T::LineBorder, black(0.08));
    colors.insert(T::LineDivider, Rgba::TRANSPARENT);
    colors.insert(T::LineControlEdge, black(0.18));
    colors.insert(T::TextNormal, black(0.90));
    colors.insert(T::TextMuted, black(0.68));
    colors.insert(T::TextFaint, black(0.56));
    colors.insert(T::StateHover, black(0.04));
    colors.insert(T::StatePressed, black(0.07));
    colors.insert(T::StateSelected, black(0.06));
    colors.insert(T::StateSelectedHover, black(0.09));
    colors.insert(T::StatusBadFg, Rgba::rgb(0xC4, 0x2B, 0x1C));
    colors.insert(T::TextOnAccent, Rgba::WHITE);
    colors.insert(T::SurfaceShadow, black(0.16));
    Pins { colors, refs: BTreeMap::new() }
}

fn dark_pins(translucent: bool) -> Pins {
    use ColorToken as T;
    let mut colors = BTreeMap::new();
    if translucent {
        colors.insert(T::SurfaceBackground, alpha(0x18, 0x18, 0x1A, 0.14));
        colors.insert(T::SurfaceChrome, Rgba::TRANSPARENT);
        colors.insert(T::SurfaceCanvas, alpha(0x12, 0x12, 0x14, 0.24));
        colors.insert(T::SurfacePage, alpha(0x12, 0x12, 0x14, 0.24));
        colors.insert(T::SurfacePanel, alpha(0x22, 0x22, 0x26, 0.44));
        colors.insert(T::SurfaceRaised, Rgba::rgb(0x2B, 0x2B, 0x2E));
        colors.insert(T::SurfaceSunken, Rgba::rgb(0x1E, 0x1E, 0x21));
    } else {
        colors.insert(T::SurfaceBackground, Rgba::rgb(0x20, 0x20, 0x20));
        colors.insert(T::SurfaceChrome, Rgba::rgb(0x20, 0x20, 0x20));
        colors.insert(T::SurfaceCanvas, Rgba::rgb(0x14, 0x14, 0x14));
        colors.insert(T::SurfacePage, Rgba::rgb(0x14, 0x14, 0x14));
        colors.insert(T::SurfacePanel, Rgba::rgb(0x26, 0x26, 0x28));
        colors.insert(T::SurfaceRaised, Rgba::rgb(0x2C, 0x2C, 0x2E));
        colors.insert(T::SurfaceSunken, white(0.06));
    }
    colors.insert(T::SurfaceControl, white(0.055));
    colors.insert(T::LineBorder, white(0.09));
    colors.insert(T::LineDivider, Rgba::TRANSPARENT);
    colors.insert(T::LineControlEdge, white(0.18));
    colors.insert(T::TextNormal, white(0.94));
    colors.insert(T::TextMuted, white(0.74));
    colors.insert(T::TextFaint, white(0.60));
    colors.insert(T::StateHover, white(0.06));
    colors.insert(T::StatePressed, white(0.10));
    colors.insert(T::StateSelected, white(0.085));
    colors.insert(T::StateSelectedHover, white(0.12));
    colors.insert(T::StatusBadFg, Rgba::rgb(0xFF, 0x99, 0xA4));
    colors.insert(T::TextOnAccent, black(0.90));
    colors.insert(T::SurfaceShadow, black(0.45));
    Pins { colors, refs: BTreeMap::new() }
}

fn black_oled_pins() -> Pins {
    use ColorToken as T;
    let mut colors = BTreeMap::new();
    colors.insert(T::SurfaceBackground, Rgba::rgb(0x00, 0x00, 0x00));
    colors.insert(T::SurfaceChrome, Rgba::rgb(0x00, 0x00, 0x00));
    colors.insert(T::SurfaceCanvas, Rgba::rgb(0x00, 0x00, 0x00));
    colors.insert(T::SurfacePage, Rgba::rgb(0x00, 0x00, 0x00));
    colors.insert(T::SurfacePanel, Rgba::rgb(0x0A, 0x0A, 0x0A));
    colors.insert(T::SurfaceRaised, Rgba::rgb(0x0E, 0x0E, 0x10));
    colors.insert(T::SurfaceSunken, white(0.05));
    colors.insert(T::SurfaceControl, white(0.06));
    colors.insert(T::LineBorder, white(0.14));
    colors.insert(T::LineDivider, Rgba::TRANSPARENT);
    colors.insert(T::LineControlEdge, white(0.22));
    colors.insert(T::TextNormal, Rgba::WHITE);
    colors.insert(T::TextMuted, white(0.76));
    colors.insert(T::TextFaint, white(0.60));
    colors.insert(T::StateHover, white(0.08));
    colors.insert(T::StatePressed, white(0.12));
    colors.insert(T::StateSelected, white(0.11));
    colors.insert(T::StateSelectedHover, white(0.15));
    colors.insert(T::StatusBadFg, Rgba::rgb(0xFF, 0x99, 0xA4));
    colors.insert(T::TextOnAccent, black(0.92));
    colors.insert(T::SurfaceShadow, black(0.70));
    Pins { colors, refs: BTreeMap::new() }
}

fn high_contrast_light_pins() -> Pins {
    use ColorToken as T;
    let mut colors = BTreeMap::new();
    colors.insert(T::SurfaceBackground, Rgba::WHITE);
    colors.insert(T::SurfaceChrome, Rgba::WHITE);
    colors.insert(T::SurfaceCanvas, Rgba::WHITE);
    colors.insert(T::SurfacePage, Rgba::WHITE);
    colors.insert(T::SurfacePanel, Rgba::WHITE);
    colors.insert(T::SurfaceRaised, Rgba::WHITE);
    colors.insert(T::SurfaceSunken, Rgba::WHITE);
    colors.insert(T::TextNormal, Rgba::BLACK);
    Pins { colors, refs: BTreeMap::new() }
}

fn high_contrast_dark_pins() -> Pins {
    use ColorToken as T;
    let mut colors = BTreeMap::new();
    colors.insert(T::SurfaceBackground, Rgba::BLACK);
    colors.insert(T::SurfaceChrome, Rgba::BLACK);
    colors.insert(T::SurfaceCanvas, Rgba::BLACK);
    colors.insert(T::SurfacePage, Rgba::BLACK);
    colors.insert(T::SurfacePanel, Rgba::BLACK);
    colors.insert(T::SurfaceRaised, Rgba::rgb(0x0E, 0x0E, 0x10));
    colors.insert(T::SurfaceSunken, Rgba::BLACK);
    colors.insert(T::TextNormal, Rgba::WHITE);
    Pins { colors, refs: BTreeMap::new() }
}

fn build_theme(id: &str, name: &str, translucent: bool, black_oled: bool) -> Arc<ThemeDef> {
    let dark = if black_oled { black_oled_pins() } else { dark_pins(translucent) };
    let light = light_pins(translucent);
    let mut mode_seeds = ModeSeeds::default();
    mode_seeds.light.accent = Some(FALLBACK_ACCENT_LIGHT);
    mode_seeds.dark.accent = Some(FALLBACK_ACCENT_DARK);
    Arc::new(ThemeDef {
        id: ThemeId::parse(id).unwrap_or_else(|_| ThemeId::suite_default()),
        name: name.to_owned(),
        version: 1,
        seeds: Seeds {
            neutral: Rgba::rgb(0x6E, 0x6E, 0x73),
            accent: FALLBACK_ACCENT_LIGHT,
            status: Status {
                good: Rgba::rgb(0x30, 0xD1, 0x58),
                warn: Rgba::rgb(0xFF, 0x9F, 0x0A),
                bad: Rgba::rgb(0xFF, 0x45, 0x3A),
                info: FALLBACK_ACCENT_DARK,
            },
        },
        mode_seeds,
        shape: Some(shape()),
        variants: Variants::Both,
        pins: ModePins { light, dark },
        // High Contrast mode is always opaque so contrast checks evaluate exact solid surfaces.
        high_contrast: ModePins { light: high_contrast_light_pins(), dark: high_contrast_dark_pins() },
        contrast_intent: ContrastIntent::Standard,
        icon_pack: None,
        apps: BTreeMap::new(),
    })
}

/// Returns the cached `ThemeDef` for the requested translucency and OLED mode.
pub fn theme_def(translucent: bool, black_oled: bool) -> Arc<ThemeDef> {
    static SOLID: LazyLock<Arc<ThemeDef>> = LazyLock::new(|| build_theme("wordcraft.fluent_solid", "Fluent Rounded", false, false));
    static GLASS: LazyLock<Arc<ThemeDef>> = LazyLock::new(|| build_theme("wordcraft.fluent_glass", "Fluent Glass", true, false));
    static BLACK: LazyLock<Arc<ThemeDef>> = LazyLock::new(|| build_theme("wordcraft.fluent_black", "Black (OLED)", false, true));
    if black_oled {
        Arc::clone(&BLACK)
    } else if translucent {
        Arc::clone(&GLASS)
    } else {
        Arc::clone(&SOLID)
    }
}

/// Returns per-mode accent seeds from the OS accent colour (or WordCraft's fallback accents).
/// Darkens bright accents slightly in light mode and lifts dark accents slightly in dark mode so
/// labels and focus rings remain readable across macOS, Windows and Linux accent presets.
pub fn accent_seeds(os_accent: Option<Rgba>) -> AccentSeeds {
    match os_accent {
        None => AccentSeeds { light: FALLBACK_ACCENT_LIGHT, dark: FALLBACK_ACCENT_DARK },
        Some(c) => {
            let [r, g, b, _] = c.0;
            let mix = |ch: u8, target: u8, t: f32| (f32::from(ch) * (1.0 - t) + f32::from(target) * t).round().clamp(0.0, 255.0) as u8;
            let luma = 0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b);
            let light = if luma > 165.0 { Rgba::rgb(mix(r, 0, 0.22), mix(g, 0, 0.22), mix(b, 0, 0.22)) } else { Rgba::rgb(r, g, b) };
            let dark = if luma < 115.0 { Rgba::rgb(mix(r, 255, 0.32), mix(g, 255, 0.32), mix(b, 255, 0.32)) } else { Rgba::rgb(r, g, b) };
            AccentSeeds { light, dark }
        }
    }
}

/// Solid clear colour used by eframe when no OS translucent backdrop is active.
pub fn fallback_clear_color(dark: bool, black_oled: bool) -> [f32; 4] {
    if black_oled {
        [0.0, 0.0, 0.0, 1.0]
    } else if dark {
        [0x20 as f32 / 255.0, 0x20 as f32 / 255.0, 0x20 as f32 / 255.0, 1.0]
    } else {
        [0xF3 as f32 / 255.0, 0xF3 as f32 / 255.0, 0xF3 as f32 / 255.0, 1.0]
    }
}
