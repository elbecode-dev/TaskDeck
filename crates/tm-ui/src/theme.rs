//! Theme: the navy palette for dark mode, a light one, and the
//! blue heat-map gradient used by the table value cells.

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, AtomicU32, Ordering};

use egui::{self, Color32, CornerRadius, FontFamily, FontId, Visuals};
use tm_core::settings::{ColorTheme, TextSmoothing};

/// Semibold UI face (`Segoe UI Variable` `wght: 600` on Win11, bold fallback elsewhere).
/// How long the pointer rests before a tooltip opens.
const TOOLTIP_DELAY_S: f32 = 0.45;

pub fn font_semibold(size: f32) -> FontId {
    FontId::new(
        size,
        FontFamily::Name(Arc::from(crate::fonts::FAMILY_SEMIBOLD)),
    )
}

/// Display optical-size face for large KPI readouts (`Segoe UI Variable` `opsz: 36` on Win11).
pub fn font_display(size: f32) -> FontId {
    FontId::new(
        size,
        FontFamily::Name(Arc::from(crate::fonts::FAMILY_DISPLAY)),
    )
}

/// Small optical-size face for captions, axis ticks, and sublabels (`opsz: 8` on Win11).
pub fn font_small(size: f32) -> FontId {
    FontId::new(
        size,
        FontFamily::Name(Arc::from(crate::fonts::FAMILY_SMALL)),
    )
}

fn named_family_in(ui: &egui::Ui, name: &'static str, size: f32) -> FontId {
    if matches!(
        ui.style().text_styles.get(&egui::TextStyle::Heading),
        Some(id) if matches!(id.family, FontFamily::Name(_))
    ) {
        FontId::new(size, FontFamily::Name(Arc::from(name)))
    } else {
        FontId::proportional(size)
    }
}

/// Like [`font_semibold`], falling back to `Proportional` in isolated widget
/// tests that run on a bare `egui::Context::default()` without `install_visuals`.
pub fn font_semibold_in(ui: &egui::Ui, size: f32) -> FontId {
    named_family_in(ui, crate::fonts::FAMILY_SEMIBOLD, size)
}

/// Like [`font_display`], with the same bare-context fallback as [`font_semibold_in`].
pub fn font_display_in(ui: &egui::Ui, size: f32) -> FontId {
    named_family_in(ui, crate::fonts::FAMILY_DISPLAY, size)
}

/// Like [`font_small`], with the same bare-context fallback as [`font_semibold_in`].
pub fn font_small_in(ui: &egui::Ui, size: f32) -> FontId {
    named_family_in(ui, crate::fonts::FAMILY_SMALL, size)
}

/// Whether the active renderer can display sub-pixel (`ClearType`) text.
///
/// This is an interlock, not a preference. An atlas rasterized with per-channel coverage
/// is only meaningful to a renderer that blends per channel. The software painter always
/// can; WGPU can only after its device enabled dual-source blending; Glow and unsupported
/// WGPU draw rainbow-tinted text. `main.rs` sets this once the renderer is known.
static SUBPIXEL_CAPABLE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The platform's text-rendering parameters, refreshed when Windows reports a monitor
/// placement/DPI change.
static SUBPIXEL_PARAMS: std::sync::Mutex<Option<tm_platform::text_rendering::Params>> =
    std::sync::Mutex::new(None);

/// Record that the active renderer blends per channel, and the display's parameters.
pub fn set_subpixel_capable(capable: bool, params: tm_platform::text_rendering::Params) {
    SUBPIXEL_CAPABLE.store(capable, Ordering::Relaxed);
    let _ = set_subpixel_params(params);
}

/// Update the display policy without changing the renderer capability.
///
/// This is used when the window moves to another monitor. The renderer is not recreated:
/// the next frame reads the new parameters from the atlas options and uploads them to the
/// renderer uniform. Returns whether the atlas/options actually need reinstalling.
pub fn set_subpixel_params(params: tm_platform::text_rendering::Params) -> bool {
    let mut current = SUBPIXEL_PARAMS.lock().unwrap_or_else(|e| e.into_inner());
    if *current == Some(params) {
        return false;
    }
    *current = Some(params);
    true
}

/// The sub-pixel mode to rasterize glyphs with, or `Off`.
pub fn subpixel_mode() -> egui::epaint::text::SubpixelMode {
    let params = *SUBPIXEL_PARAMS.lock().unwrap_or_else(|e| e.into_inner());
    resolve_subpixel_mode(
        SUBPIXEL_CAPABLE.load(Ordering::Relaxed),
        env_subpixel(),
        params,
    )
}

fn resolve_subpixel_mode(
    capable: bool,
    forced: Option<bool>,
    params: Option<tm_platform::text_rendering::Params>,
) -> egui::epaint::text::SubpixelMode {
    use egui::epaint::text::SubpixelMode;
    // The override can force off, but can never energize an unsupported renderer or a
    // platform policy whose channel order is unknown.
    if forced == Some(false) || !capable {
        return SubpixelMode::Off;
    }
    match params {
        Some(p) if p.enabled => {
            if p.bgr {
                SubpixelMode::Bgr
            } else {
                SubpixelMode::Rgb
            }
        }
        _ => SubpixelMode::Off,
    }
}

/// The display's text blend parameters, for the software renderer.
pub fn subpixel_params() -> tm_platform::text_rendering::Params {
    (*SUBPIXEL_PARAMS.lock().unwrap_or_else(|e| e.into_inner())).unwrap_or_default()
}

/// `TASKMAN_SUBPIXEL=0` forces sub-pixel text off. `=1` requests the supported policy for
/// A/B comparison, but never overrides a disabled platform policy or renderer capability.
fn env_subpixel() -> Option<bool> {
    static OVERRIDE: std::sync::OnceLock<Option<bool>> = std::sync::OnceLock::new();
    *OVERRIDE.get_or_init(|| match std::env::var("TASKMAN_SUBPIXEL").ok()?.trim() {
        "0" | "off" | "false" => Some(false),
        "1" | "on" | "true" => Some(true),
        _ => None,
    })
}

/// Active text profile. Process-global like the UI language, because
/// [`install_visuals`] is called from contexts that do not carry settings
/// (startup, per-frame theme re-check).
static SMOOTHING: AtomicU8 = AtomicU8::new(SMOOTHING_AT_START);
const SMOOTHING_AT_START: u8 = 0;

fn smoothing_code(v: TextSmoothing) -> u8 {
    match v {
        TextSmoothing::Sharp => 0,
        TextSmoothing::Standard => 1,
        TextSmoothing::Smooth => 2,
    }
}

/// Publish the user's text profile. Returns true when it changed, so
/// the caller can reinstall visuals; egui rebuilds the glyph atlas by itself
/// once the new text options reach it, so no restart is needed.
pub fn set_text_smoothing(v: TextSmoothing) -> bool {
    SMOOTHING.swap(smoothing_code(v), Ordering::Relaxed) != smoothing_code(v)
}

pub fn text_smoothing() -> TextSmoothing {
    match SMOOTHING.load(Ordering::Relaxed) {
        1 => TextSmoothing::Standard,
        2 => TextSmoothing::Smooth,
        _ => TextSmoothing::Sharp,
    }
}

/// A soft elliptical light in the window background. Center and radii are in
/// percent of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Light {
    pub at: (i16, i16),
    pub radius: (u16, u16),
    /// Premultiplied color at the center; it fades out to the rim.
    pub color: Color32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// Colors of the gradient behind the floating panels, row by row: top
    /// left, top middle, top right, then the middle and the bottom row.
    pub backdrop: [Color32; 9],
    /// Lights on top of the backdrop; a transparent one is not painted.
    pub lights: [Light; 3],
    /// See-through fill of a side panel and of cards (premultiplied).
    pub glass: Color32,
    /// The same for the middle panel that holds the page.
    pub glass_content: Color32,
    /// Second accent: bars and selections run from `accent` towards it.
    pub accent_alt: Color32,
    pub window_bg: Color32,
    pub panel_bg: Color32,
    pub card_bg: Color32,
    pub card_bg_hover: Color32,
    /// Inset surface for a graph cell sitting ON a highlighted card. A
    /// sparkline that keeps `card_bg` while its card is selected or hovered
    /// paints the same colour as the card behind it, so the cell dissolves
    /// into the row exactly when the user is pointing at it.
    pub card_bg_sunken: Color32,
    pub sidebar_bg: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub accent: Color32,
    pub accent_text: Color32,
    pub cpu_graph: Color32,
    pub memory_graph: Color32,
    pub disk_graph: Color32,
    pub network_graph: Color32,
    pub gpu_graph: Color32,
    /// Partner colours for the three charts that overlay two series at once.
    ///
    /// These used to be `gamma_multiply(0.6)` of the resource colour, which is
    /// not a shade at all: it scales the ALPHA along with the components, so
    /// both halves of a pair were the same hue and told apart only by how much
    /// background showed through — and the chart's own area fill then thinned
    /// that further. Each partner is now an opaque colour of its own, chosen
    /// to differ in HUE from its primary, which is what still reads at a
    /// glance on a 160 px tall graph.
    pub cpu_kernel_graph: Color32,
    pub disk_write_graph: Color32,
    pub network_send_graph: Color32,
    pub stroke: Color32,
    pub chart_grid: Color32,
    /// Top of the heat gradient (the column's busiest process).
    pub heat_high: Color32,
    /// Efficiency-mode leaf.
    pub ok_green: Color32,
    /// Suspended/paused status glyph.
    pub warn_orange: Color32,
}

/// DriveDeck's look on a dark color scheme (`#151d2b`, violet running to
/// cyan): three soft lights on the ground and thin white glass on top.
pub const DARK: Palette = Palette {
    backdrop: [Color32::from_rgb(0x15, 0x1d, 0x2b); 9],
    lights: [
        Light {
            at: (24, -8),
            radius: (36, 38),
            color: Color32::from_rgba_premultiplied(36, 25, 69, 102),
        },
        Light {
            at: (78, 108),
            radius: (32, 41),
            color: Color32::from_rgba_premultiplied(9, 40, 50, 84),
        },
        Light {
            at: (96, 0),
            radius: (24, 31),
            color: Color32::from_rgba_premultiplied(35, 15, 37, 61),
        },
    ],
    glass: Color32::from_rgba_premultiplied(11, 11, 11, 11),
    glass_content: Color32::from_rgba_premultiplied(5, 5, 5, 5),
    window_bg: Color32::from_rgb(0x15, 0x1d, 0x2b),
    panel_bg: Color32::from_rgb(0x20, 0x27, 0x35),
    card_bg: Color32::from_rgb(0x22, 0x2a, 0x37),
    card_bg_hover: Color32::from_rgb(0x2f, 0x37, 0x46),
    card_bg_sunken: Color32::from_rgb(0x1a, 0x22, 0x30),
    sidebar_bg: Color32::from_rgb(0x20, 0x27, 0x35),
    text: Color32::from_rgb(0xe7, 0xeb, 0xf0),
    text_dim: Color32::from_rgb(0xa4, 0xab, 0xb6),
    accent: Color32::from_rgb(0x8d, 0x66, 0xff),
    accent_alt: Color32::from_rgb(0x4c, 0xc9, 0xf0),
    accent_text: Color32::from_rgb(0x0f, 0x0a, 0x24),
    cpu_graph: Color32::from_rgb(0x8d, 0x66, 0xff),
    memory_graph: Color32::from_rgb(0xe0, 0x7b, 0xe0),
    disk_graph: Color32::from_rgb(0x4c, 0xc9, 0xf0),
    network_graph: Color32::from_rgb(0x3f, 0xe0, 0xb0),
    gpu_graph: Color32::from_rgb(0x6f, 0x8d, 0xff),
    cpu_kernel_graph: Color32::from_rgb(0x0a, 0x4e, 0xc2),
    disk_write_graph: Color32::from_rgb(0xff, 0x64, 0x82),
    network_send_graph: Color32::from_rgb(0xff, 0x64, 0x82),
    stroke: Color32::from_rgb(0x2b, 0x34, 0x43),
    chart_grid: Color32::from_rgb(0x2b, 0x33, 0x42),
    heat_high: Color32::from_rgb(0x51, 0x42, 0x95),
    ok_green: Color32::from_rgb(0x30, 0xd1, 0x58),
    warn_orange: Color32::from_rgb(0xff, 0x9f, 0x0a),
};

pub const LIGHT: Palette = Palette {
    backdrop: [
        Color32::from_rgb(0xbf, 0xea, 0xf2),
        Color32::from_rgb(0xcf, 0xe2, 0xfd),
        Color32::from_rgb(0xd5, 0xd4, 0xfb),
        Color32::from_rgb(0xd6, 0xec, 0xfa),
        Color32::from_rgb(0xe4, 0xee, 0xfd),
        Color32::from_rgb(0xe2, 0xe3, 0xfc),
        Color32::from_rgb(0xc8, 0xee, 0xe8),
        Color32::from_rgb(0xdb, 0xe6, 0xfc),
        Color32::from_rgb(0xe8, 0xdc, 0xf8),
    ],
    lights: [
        Light {
            at: (0, 0),
            radius: (0, 0),
            color: Color32::TRANSPARENT,
        },
        Light {
            at: (0, 0),
            radius: (0, 0),
            color: Color32::TRANSPARENT,
        },
        Light {
            at: (0, 0),
            radius: (0, 0),
            color: Color32::TRANSPARENT,
        },
    ],
    glass: Color32::from_rgba_premultiplied(0xa8, 0xa8, 0xa8, 0xa8),
    glass_content: Color32::from_rgba_premultiplied(0xa8, 0xa8, 0xa8, 0xa8),
    accent_alt: Color32::from_rgb(0x0a, 0x9b, 0xc4),
    window_bg: Color32::from_rgb(0xdb, 0xe8, 0xfb),
    panel_bg: Color32::from_rgb(0xf4, 0xf8, 0xff),
    card_bg: Color32::from_rgb(0xff, 0xff, 0xff),
    card_bg_hover: Color32::from_rgb(0xe3, 0xee, 0xff),
    card_bg_sunken: Color32::from_rgb(0xe8, 0xf0, 0xfd),
    sidebar_bg: Color32::from_rgb(0xee, 0xf4, 0xff),
    text: Color32::from_rgb(0x16, 0x21, 0x3d),
    text_dim: Color32::from_rgb(0x4f, 0x5e, 0x85),
    accent: Color32::from_rgb(0x1a, 0x5f, 0xd0),
    accent_text: Color32::WHITE,
    cpu_graph: Color32::from_rgb(0x0a, 0x74, 0xd0),
    memory_graph: Color32::from_rgb(0x74, 0x4d, 0xa9),
    disk_graph: Color32::from_rgb(0x2f, 0x82, 0x2f),
    network_graph: Color32::from_rgb(0x9b, 0x3f, 0x82),
    gpu_graph: Color32::from_rgb(0x3f, 0x51, 0xb5),
    // Same three hue relationships, re-tuned against a white card: the dark
    // theme's tones would all read as pastel smears on it.
    cpu_kernel_graph: Color32::from_rgb(0x5a, 0x3e, 0xa8),
    disk_write_graph: Color32::from_rgb(0xb0, 0x6a, 0x00),
    network_send_graph: Color32::from_rgb(0x0e, 0x7a, 0x6b),
    stroke: Color32::from_rgb(0xbc, 0xcf, 0xee),
    chart_grid: Color32::from_rgb(0xd5, 0xe2, 0xf7),
    heat_high: Color32::from_rgb(0x94, 0xbc, 0xfa),
    ok_green: Color32::from_rgb(0x0f, 0x7b, 0x0f),
    warn_orange: Color32::from_rgb(0x98, 0x5a, 0x00),
};

/// Inner margin of framed text fields. egui would derive it from the button
/// padding, which makes the filter boxes taller than the rows around them.
pub const FIELD_MARGIN: egui::Margin = egui::Margin::symmetric(4, 2);

/// The chosen accent colours, as an index into [`ColorTheme::ALL`].
/// Process-global like [`SMOOTHING`].
static COLOR_THEME: AtomicU8 = AtomicU8::new(0);
/// The desktop's accent colour as `0x01RRGGBB`; zero when it names none.
static DESKTOP_ACCENT: AtomicU32 = AtomicU32::new(0);

/// Publish the user's colour theme. [`ensure_visuals`] picks it up.
pub fn set_color_theme(theme: ColorTheme) {
    let index = ColorTheme::ALL.iter().position(|t| *t == theme);
    COLOR_THEME.store(index.unwrap_or(0) as u8, Ordering::Relaxed);
}

pub fn color_theme() -> ColorTheme {
    ColorTheme::ALL
        .get(usize::from(COLOR_THEME.load(Ordering::Relaxed)))
        .copied()
        .unwrap_or_default()
}

pub fn set_desktop_accent(rgb: Option<[u8; 3]>) {
    let packed = rgb.map_or(0, |[r, g, b]| u32::from_be_bytes([1, r, g, b]));
    DESKTOP_ACCENT.store(packed, Ordering::Relaxed);
}

pub fn desktop_accent() -> Option<Color32> {
    let [set, r, g, b] = DESKTOP_ACCENT.load(Ordering::Relaxed).to_be_bytes();
    (set != 0).then(|| Color32::from_rgb(r, g, b))
}

/// Active palette derived from egui's dark-mode flag.
pub fn palette(ui: &egui::Ui) -> Palette {
    current_palette(ui.visuals().dark_mode)
}

/// The palette of the chosen colour theme in dark or light.
pub fn current_palette(dark: bool) -> Palette {
    themed(dark, color_theme(), desktop_accent())
}

/// [`DARK`] or [`LIGHT`] in the colours of `theme`. Surfaces stay as they are
/// on dark and take a hint of the accent on light.
pub fn themed(dark: bool, theme: ColorTheme, desktop: Option<Color32>) -> Palette {
    let base = if dark { DARK } else { LIGHT };
    let rgb = |hex: u32| {
        let [_, r, g, b] = hex.to_be_bytes();
        Color32::from_rgb(r, g, b)
    };
    let pick = |on_dark: (u32, u32), on_light: (u32, u32)| {
        let (accent, alt) = if dark { on_dark } else { on_light };
        (rgb(accent), rgb(alt))
    };
    let (accent, alt) = match theme {
        ColorTheme::Aurora => return base,
        ColorTheme::Ocean => pick((0x22_c3d6, 0x4c_8dff), (0x0a_7489, 0x1a_5fd0)),
        ColorTheme::Forest => pick((0x3e_cf8e, 0xa8_e05f), (0x0f_7b4a, 0x4d_7c0f)),
        ColorTheme::Amber => pick((0xf5_a524, 0xff_6b5a), (0x8f_5600, 0xb3_431f)),
        ColorTheme::Rose => pick((0xff_6fae, 0xb3_7dff), (0xb8_235f, 0x7a_3fc0)),
        ColorTheme::Desktop => {
            let Some(color) = desktop else { return base };
            let accent = legible(color, base.card_bg, dark);
            let toward = if dark { Color32::WHITE } else { Color32::BLACK };
            (accent, lerp_rgb(accent, toward, 0.3))
        }
    };
    tinted(base, dark, theme, accent, alt)
}

/// WCAG contrast of two opaque colours, between 1 and 21.
fn contrast(a: Color32, b: Color32) -> f32 {
    let luminance = |color: Color32| {
        let linear = |byte: u8| {
            let value = f32::from(byte) / 255.0;
            if value <= 0.040_45 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(color.r()) + 0.7152 * linear(color.g()) + 0.0722 * linear(color.b())
    };
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// A desktop accent can be any colour: move it away from `surface` until text
/// and lines in it can be read.
fn legible(color: Color32, surface: Color32, dark: bool) -> Color32 {
    let toward = if dark { Color32::WHITE } else { Color32::BLACK };
    (0..=20u8)
        .map(|step| lerp_rgb(color, toward, f32::from(step) / 20.0))
        .find(|candidate| contrast(*candidate, surface) >= 4.7)
        .unwrap_or(toward)
}

fn tinted(base: Palette, dark: bool, theme: ColorTheme, accent: Color32, alt: Color32) -> Palette {
    let mut p = base;
    p.accent = accent;
    p.accent_alt = alt;
    p.cpu_graph = accent;
    p.cpu_kernel_graph = Color32::from_rgb(0x8d, 0x66, 0xff);
    if dark {
        // The lights keep their place and strength, only the colour changes.
        let glow = |color: Color32, alpha: u8| {
            let channel = |byte: u8| (f32::from(byte) * 0.62 * f32::from(alpha) / 255.0) as u8;
            Color32::from_rgba_premultiplied(
                channel(color.r()),
                channel(color.g()),
                channel(color.b()),
                alpha,
            )
        };
        p.lights[0].color = glow(accent, 102);
        p.lights[1].color = glow(alt, 84);
        p.lights[2].color = glow(lerp_rgb(accent, alt, 0.5), 61);
        p.accent_text = lerp_rgb(accent, Color32::BLACK, 0.86);
        p.heat_high = lerp_rgb(p.card_bg, accent, 0.45);
    } else {
        let tint = |color: Color32, t: f32| lerp_rgb(Color32::WHITE, color, t);
        p.cpu_kernel_graph = Color32::from_rgb(0x5a, 0x3e, 0xa8);
        p.backdrop = std::array::from_fn(|i| {
            let across = (i % 3) as f32 / 2.0;
            let down = (i / 3) as f32;
            tint(lerp_rgb(alt, accent, across), 0.22 - 0.03 * down)
        });
        p.window_bg = tint(accent, 0.13);
        p.panel_bg = tint(accent, 0.035);
        p.sidebar_bg = tint(accent, 0.065);
        p.card_bg_hover = tint(accent, 0.11);
        p.card_bg_sunken = tint(accent, 0.08);
        p.stroke = tint(accent, 0.27);
        p.chart_grid = tint(accent, 0.16);
        p.heat_high = tint(accent, 0.45);
    }
    // The processor line takes the accent; the graph that already had a
    // colour like it moves to amber.
    let amber = if dark {
        Color32::from_rgb(0xf5, 0xa5, 0x24)
    } else {
        Color32::from_rgb(0x98, 0x5a, 0x00)
    };
    match theme {
        ColorTheme::Ocean => p.disk_graph = amber,
        ColorTheme::Forest => p.network_graph = amber,
        ColorTheme::Rose => p.memory_graph = amber,
        _ => {}
    }
    if theme == ColorTheme::Ocean && !dark {
        p.disk_write_graph = Color32::from_rgb(0x74, 0x4d, 0xa9);
    }
    p
}

pub fn apply_startup(ctx: &egui::Context) {
    // Follow the OS theme preference by default; user override handled in settings.
    ctx.set_theme(egui::ThemePreference::System);
    install_visuals(ctx);
}

/// Force the glyph atlas to be rebuilt with the current text options.
/// `install_visuals` alone is enough — egui compares the incoming
/// `TextOptions` against the atlas's and recreates it on a difference — but
/// the repaint request makes the change visible immediately instead of at the
/// next unrelated event.
pub fn refresh_text_rendering(ctx: &egui::Context) {
    install_visuals(ctx);
    ctx.request_repaint();
}

/// The text-rendering half of the visuals: exactly what
/// [`apply_text_aa`] derives from the smoothing setting and the display's
/// ClearType parameters.
///
/// Two different values mean the glyph atlas has to be rasterized again, so
/// this — not just the weight setting — is what [`ensure_visuals`] compares.
/// The parameters can change without the dark/light mode or the weight
/// moving: a monitor with its own ClearType calibration, or the startup
/// query landing after the first frame on a slow display stack.
fn text_aa_state(theme: egui::Theme) -> egui::epaint::TextOptions {
    let mut opts = egui::epaint::TextOptions::default();
    apply_text_aa(&mut opts, theme);
    opts
}

/// Re-install custom visuals when the active dark/light mode or the glyph
/// rendering changed. Cheap enough to call every frame.
pub fn ensure_visuals(ctx: &egui::Context) {
    let state = (
        ctx.style_of(egui::Theme::Dark).visuals.dark_mode,
        text_aa_state(egui::Theme::Dark),
        text_aa_state(egui::Theme::Light),
        [current_palette(true).accent, current_palette(false).accent],
    );
    let applied = ctx.data(|d| {
        d.get_temp::<(
            bool,
            egui::epaint::TextOptions,
            egui::epaint::TextOptions,
            [Color32; 2],
        )>(egui::Id::unique("tm-visuals-dark"))
    });
    if applied != Some(state) {
        install_visuals(ctx);
        ctx.data_mut(|d| d.insert_temp(egui::Id::unique("tm-visuals-dark"), state));
    }
}

pub fn install_visuals(ctx: &egui::Context) {
    crate::fonts::ensure_named_families(ctx);
    for theme in [egui::Theme::Dark, egui::Theme::Light] {
        ctx.style_mut_of(theme, |style| {
            if theme == egui::Theme::Dark {
                style.visuals = dark_visuals();
            } else {
                style.visuals = light_visuals();
            }
            apply_text_aa(&mut style.visuals.text_options, theme);
            // Centralized text-style ladder so egui widgets and the
            // hand-painted chrome share one scale, matched to Win11 TM's
            // measured sizes: body/button/table text 13, dialog section
            // headings = tab titles 15.5 (semibold), small 11.0 (small optical
            // size), monospace 12.0 (debug overlay & diagnostic hex values).
            // Without this, egui's defaults (13.0/18.0) leak into every
            // dialog, menu and label next to 13 px chrome.
            style.text_styles = [
                (egui::TextStyle::Small, font_small(12.0)),
                (egui::TextStyle::Body, FontId::proportional(14.0)),
                (egui::TextStyle::Button, FontId::proportional(14.0)),
                (egui::TextStyle::Heading, font_semibold(15.5)),
                (egui::TextStyle::Monospace, FontId::monospace(12.0)),
            ]
            .into();
            style.visuals.window_corner_radius = CornerRadius::same(8);
            style.visuals.menu_corner_radius = CornerRadius::same(8);
            // No grip: it would lie on top of the button in a dialog's lower
            // right corner. Dialogs resize at every edge and corner, and the
            // pointer and the highlighted edge show it.
            style.visuals.resize_corner_size = 0.0;
            // Allow tooltip delay to rely on a single scheduled repaint after
            // `tooltip_delay` rather than calling `request_repaint()` every
            // frame while the pointer moves over a tooltipped widget.
            style.interaction.show_tooltips_only_when_still = false;
            // A tooltip waits until the pointer rests, also from one row to
            // the next, so that running down a list does not drag a box over
            // the rows below.
            style.interaction.tooltip_delay = TOOLTIP_DELAY_S;
            style.interaction.tooltip_grace_time = 0.0;
            // Room inside tooltips and menus, and a soft edge under them.
            style.spacing.menu_margin = egui::Margin::symmetric(10, 8);
            style.visuals.popup_shadow = egui::Shadow {
                offset: [0, 6],
                blur: 18,
                spread: 0,
                color: Color32::from_black_alpha(if style.visuals.dark_mode { 110 } else { 40 }),
            };
            // Menus, dialogs, tooltips and hover highlights appear at once.
            // egui fades each of them in over 0.2 s by default, which delays
            // what the user asked for and repaints on every refresh meanwhile.
            style.animation_time = 0.0;
            // The same for a list that brings the keyboard's row into view.
            style.scroll_animation = egui::style::ScrollAnimation::none();
            style.spacing.item_spacing = egui::vec2(8.0, 6.0);
            style.spacing.button_padding = egui::vec2(10.0, 4.0);
            style.spacing.interact_size = egui::vec2(40.0, 18.0);
            // Win11-style scroll bars: a thin idle handle that expands on
            // hover — but with their full lane RESERVED, never painted over
            // the content.
            //
            // `floating` here means "draw like an overlay bar" (thin handle,
            // hover expansion, foreground color). `floating_allocated_width`
            // is what decides whether the bar costs layout space: at 0 the
            // bar sits INSIDE the viewport and covers the last ~14 px of
            // every row, card and dialog it belongs to. Reserving the full
            // bar width (`bar_width` + `bar_outer_margin`) moves it just
            // outside the content rect, so nothing is ever occluded and the
            // handle still animates within its own lane.
            //
            // Do NOT "simplify" this to `floating: false`. egui decides
            // whether a bar is needed against the OUTER rect for floating
            // bars and against the shrunken INNER rect for solid ones — with
            // solid bars, content whose height depends on its width (wrapped
            // labels) can flip the bar on and off every frame.
            style.spacing.scroll = egui::style::ScrollStyle {
                floating: true,
                bar_width: 12.0,
                floating_width: 5.0,
                floating_allocated_width: 14.0,
                bar_inner_margin: 2.0,
                bar_outer_margin: 2.0,
                foreground_color: true,
                // Visible while idle — a scrollbar you can't see is useless.
                dormant_handle_opacity: 0.5,
                dormant_background_opacity: 0.0,
                active_handle_opacity: 0.65,
                active_background_opacity: 0.30,
                interact_handle_opacity: 1.0,
                interact_background_opacity: 0.45,
                // No fade-out gradients at the edges of a scroll area. egui
                // paints a 20 px background-coloured ramp at the top and
                // bottom of anything scrollable, which over a dense table of
                // rows reads as a shadow lying on the list — a second,
                // moving edge next to the header and the window frame. Task
                // Manager's lists have hard edges; so do these.
                fade: egui::style::ScrollFadeStyle {
                    strength: 0.0,
                    ..Default::default()
                },
                // Lists stop at their edge instead of bouncing past it, like
                // Task Manager's.
                kinetic: egui::style::KineticScrollStyle {
                    rubber_band: false,
                    ..Default::default()
                },
                ..Default::default()
            };
        });
    }
}

/// Glyph anti-aliasing, as close to the Windows UI look as egui allows.
///
/// The fork stores per-channel LCD coverage in the atlas's RGB channels. The software
/// painter always consumes it; WGPU does so through a dual-source font-atlas pipeline
/// when the device enabled that feature. Glow and unsupported WGPU adapters remain on the
/// grayscale path, so the renderer interlock above decides whether LCD rasterization is
/// valid at all.
fn apply_text_aa(opts: &mut egui::epaint::TextOptions, theme: egui::Theme) {
    let smoothing = env_smoothing().unwrap_or_else(text_smoothing);
    configure_text_options(opts, smoothing, theme, subpixel_mode(), &subpixel_params());
}

/// Every text option the app derives from a text profile, the theme, the renderer-gated
/// sub-pixel mode and the platform's parameters.
///
/// The one definition, shared with `text_compare` so its measurements are of what the app
/// renders. Only `Sharp` depends on the theme.
pub fn configure_text_options(
    opts: &mut egui::epaint::TextOptions,
    smoothing: TextSmoothing,
    theme: egui::Theme,
    subpixel: egui::epaint::text::SubpixelMode,
    params: &tm_platform::text_rendering::Params,
) {
    use tm_platform::text_rendering::HintStyleChoice;

    opts.subpixel = subpixel;
    opts.cleartype_level = params.cleartype_level;
    opts.lcd_filter = lcd_filter(smoothing, params.lcd_filter);

    // The renderer turns coverage into alpha, for LCD and for grayscale text
    // (`epaint::text::GlyphBlend`).
    opts.color_transfer_function = egui::epaint::FontColorTransferFunction::AtBlend;
    let weight = TextWeight::new(smoothing, theme, params);
    opts.text_gamma = weight.gamma;
    opts.text_contrast = weight.contrast;
    opts.text_grayscale_contrast = weight.grayscale_contrast;

    // Glyphs at quarter pixels, because rounding each one to a whole pixel makes the gaps
    // between letters uneven. Only a Linux desktop that asks for medium or full hinting wants
    // whole pixels: that hinting puts the stems on them.
    opts.subpixel_binning = !matches!(
        params.hint_style,
        HintStyleChoice::Medium | HintStyleChoice::Full
    );
    opts.font_hinting = params.hint_style != HintStyleChoice::None;
    // `max_texture_side` is not set here: `Context::update_fonts_mut` overwrites it on every
    // pass with the renderer's own limit.
}

/// Map platform LCD filter preference and text profile to epaint's 5-tap filter.
pub fn lcd_filter(
    smoothing: TextSmoothing,
    choice: tm_platform::text_rendering::LcdFilterChoice,
) -> egui::epaint::LcdFilter {
    use tm_platform::text_rendering::LcdFilterChoice;
    match (smoothing, choice) {
        // `LIGHT` averages three stripes, like DirectWrite does.
        (TextSmoothing::Sharp | TextSmoothing::Standard, LcdFilterChoice::PlatformDefault)
        | (_, LcdFilterChoice::Light) => egui::epaint::LcdFilter::LIGHT,
        (TextSmoothing::Smooth, LcdFilterChoice::PlatformDefault)
        | (_, LcdFilterChoice::Default) => egui::epaint::LcdFilter::FREETYPE_DEFAULT,
        // fontconfig's legacy filter and epaint's classic ClearType filter have the same
        // role; use the normalized five-tap approximation rather than inventing an
        // unverified FreeType coefficient table.
        (_, LcdFilterChoice::Legacy) => egui::epaint::LcdFilter::CLASSIC,
        (_, LcdFilterChoice::None) => egui::epaint::LcdFilter::NONE,
    }
}

/// The parameters of `epaint::text::GlyphBlend` for a text profile.
#[derive(Clone, Copy, Debug, PartialEq)]
struct TextWeight {
    gamma: f32,
    contrast: f32,
    grayscale_contrast: f32,
}

impl TextWeight {
    /// Factor on the gamma for `Sharp` in the dark theme. Less gamma thins light text, but makes
    /// dark text heavier, so the light theme keeps the platform's gamma.
    const SHARP_DARK_GAMMA: f32 = 0.72;
    /// Taken off both contrasts for `Sharp` in the light theme, which thins dark text.
    const SHARP_LIGHT_CONTRAST: f32 = 0.5;

    /// `Sharp` is about a tenth thinner than native text (`text_compare` measures it). On a
    /// platform that blends plainly (Linux) there is no correction to take away, and `Sharp`
    /// has the same weight as `Standard`.
    fn new(
        smoothing: TextSmoothing,
        theme: egui::Theme,
        params: &tm_platform::text_rendering::Params,
    ) -> Self {
        let native = Self {
            gamma: params.gamma,
            contrast: params.contrast,
            grayscale_contrast: params.grayscale_contrast,
        };
        if smoothing != TextSmoothing::Sharp {
            return native;
        }
        match theme {
            // Without contrast, the few dark texts of this theme keep their weight.
            egui::Theme::Dark => Self {
                gamma: (native.gamma * Self::SHARP_DARK_GAMMA).max(1.0),
                contrast: 0.0,
                grayscale_contrast: 0.0,
            },
            egui::Theme::Light => {
                let less = |contrast: f32| (contrast - Self::SHARP_LIGHT_CONTRAST).max(0.0);
                Self {
                    gamma: native.gamma,
                    contrast: less(native.contrast),
                    grayscale_contrast: less(native.grayscale_contrast),
                }
            }
        }
    }
}

/// `TASKMAN_TEXT_SMOOTHING=sharp|standard|smooth` overrides the setting for
/// A/B comparisons without touching the user's config.
fn env_smoothing() -> Option<TextSmoothing> {
    static OVERRIDE: std::sync::OnceLock<Option<TextSmoothing>> = std::sync::OnceLock::new();
    *OVERRIDE.get_or_init(|| {
        let raw = std::env::var("TASKMAN_TEXT_SMOOTHING").ok()?;
        match raw.trim().to_ascii_lowercase().as_str() {
            "sharp" => Some(TextSmoothing::Sharp),
            "standard" => Some(TextSmoothing::Standard),
            "smooth" => Some(TextSmoothing::Smooth),
            _ => None,
        }
    })
}

pub fn dark_visuals() -> Visuals {
    let accent = current_palette(true).accent;
    let mut v = Visuals::dark();
    v.panel_fill = DARK.panel_bg;
    v.extreme_bg_color = DARK.window_bg;
    v.faint_bg_color = Color32::from_rgb(0x1b, 0x23, 0x32);
    v.window_fill = Color32::from_rgb(0x1e, 0x26, 0x36);
    v.selection.bg_fill = accent.gamma_multiply(0.35);
    v.selection.stroke = egui::Stroke::new(1.0, accent);
    // Checkbox/radio/slider backgrounds MUST contrast with the window fill
    // (`window_fill`): a same-color fill with no stroke renders the control box
    // invisible until the first hover switches to the `hovered` visuals.
    // Keep `weak_bg_fill` for buttons; give must-fill widgets their own look.
    v.widgets.inactive.bg_fill = Color32::from_rgb(0x28, 0x30, 0x40);
    v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(0x6b, 0x74, 0x86));
    v.widgets.inactive.fg_stroke = egui::Stroke::new(1.6, Color32::from_rgb(0xd4, 0xd4, 0xd4));
    v.widgets.hovered.bg_fill = Color32::from_rgb(0x32, 0x3b, 0x4d);
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(0x9a, 0xa3, 0xb4));
    v.widgets.hovered.fg_stroke = egui::Stroke::new(1.6, Color32::WHITE);
    v.widgets.active.bg_fill = Color32::from_rgb(0x3a, 0x43, 0x56);
    v.widgets.active.bg_stroke = egui::Stroke::new(1.0, accent);
    v.widgets.active.fg_stroke = egui::Stroke::new(1.6, Color32::WHITE);
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(0x25, 0x2d, 0x3c);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x2f, 0x38, 0x49);
    v.widgets.active.weak_bg_fill = Color32::from_rgb(0x36, 0x3f, 0x52);
    set_widget_corners(&mut v);
    v.override_text_color = Some(DARK.text);
    v
}

pub fn light_visuals() -> Visuals {
    let pal = current_palette(false);
    let mut v = Visuals::light();
    v.panel_fill = pal.panel_bg;
    v.extreme_bg_color = pal.window_bg;
    v.faint_bg_color = Color32::from_rgb(0xe8, 0xf0, 0xfd);
    v.window_fill = Color32::WHITE;
    v.selection.bg_fill = pal.accent.gamma_multiply(0.30);
    v.selection.stroke = egui::Stroke::new(1.0, pal.accent);
    // Same treatment as dark mode: visible border + fill for must-fill
    // widgets so checkboxes never blend into the dialog background.
    v.widgets.inactive.bg_fill = Color32::WHITE;
    v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(0x7d, 0x93, 0xbd));
    v.widgets.inactive.fg_stroke = egui::Stroke::new(1.6, Color32::from_rgb(0x24, 0x35, 0x5c));
    v.widgets.hovered.bg_fill = Color32::from_rgb(0xe3, 0xee, 0xff);
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, pal.accent);
    v.widgets.hovered.fg_stroke = egui::Stroke::new(1.6, Color32::from_rgb(0x0e, 0x18, 0x33));
    v.widgets.active.bg_fill = Color32::from_rgb(0xd3, 0xe4, 0xff);
    v.widgets.active.bg_stroke = egui::Stroke::new(1.0, pal.accent);
    v.widgets.active.fg_stroke = egui::Stroke::new(1.6, Color32::BLACK);
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(0xdd, 0xe8, 0xfb);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0xcf, 0xe0, 0xfc);
    v.widgets.active.weak_bg_fill = Color32::from_rgb(0xc0, 0xd6, 0xfb);
    // The blue surfaces above belong to the default theme.
    if pal != LIGHT {
        let tint = |t: f32| lerp_rgb(Color32::WHITE, pal.accent, t);
        v.faint_bg_color = pal.card_bg_sunken;
        v.widgets.inactive.bg_stroke.color = lerp_rgb(pal.text_dim, pal.accent, 0.5);
        v.widgets.noninteractive.bg_stroke.color = pal.stroke;
        v.widgets.hovered.bg_fill = tint(0.11);
        v.widgets.active.bg_fill = tint(0.18);
        v.widgets.inactive.weak_bg_fill = tint(0.12);
        v.widgets.hovered.weak_bg_fill = tint(0.18);
        v.widgets.active.weak_bg_fill = tint(0.24);
    }
    set_widget_corners(&mut v);
    v.override_text_color = Some(LIGHT.text);
    v
}

/// Rounded controls, matching the panels. egui's own defaults change between
/// releases.
fn set_widget_corners(v: &mut Visuals) {
    let w = &mut v.widgets;
    for state in [
        &mut w.noninteractive,
        &mut w.inactive,
        &mut w.active,
        &mut w.open,
    ] {
        state.corner_radius = CornerRadius::same(7);
    }
    w.hovered.corner_radius = CornerRadius::same(8);
}

/// The tint behind a numeric table cell, for a share `[0..=1]` of the column
/// maximum: the accent, translucent so the glass and the row highlight show
/// through. An idle cell is not tinted at all. The ramp is ease-out (`sqrt`):
/// with one busy process the rest of a column sits near zero.
pub fn heat_tint(pal: &Palette, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    if t <= 0.0 {
        return Color32::TRANSPARENT;
    }
    pal.accent.gamma_multiply(0.06 + 0.32 * t.sqrt())
}

/// A subordinate tone of `color`: mixed `factor` of the way from the card
/// surface towards the full colour, and OPAQUE.
///
/// `Color32::gamma_multiply` looks like it does this but scales the alpha too,
/// so "a quieter shade" came out as "the same colour at 62 % opacity". That
/// darkens on the dark theme and washes out on the light one — and since
/// `widgets::chart` already paints series fills translucent, the two alphas
/// compounded until a subordinate series barely existed. Mixing towards the
/// card keeps the intended quietness in both themes without spending alpha.
pub fn toned(pal: &Palette, color: Color32, factor: f32) -> Color32 {
    lerp_rgb(pal.card_bg, color, factor.clamp(0.0, 1.0))
}

fn lerp_rgb(a: Color32, b: Color32, f: f32) -> Color32 {
    let ch = |a: u8, b: u8| {
        (a as f32 + (b as f32 - a as f32) * f)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Color32::from_rgb(ch(a.r(), b.r()), ch(a.g(), b.g()), ch(a.b(), b.b()))
}

/// Palette for a context (outside of any Ui).
pub fn palette_ctx(ctx: &egui::Context) -> Palette {
    current_palette(ctx.theme() == egui::Theme::Dark)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subpixel_override_can_force_off_but_never_bypasses_platform_or_renderer_capability() {
        use egui::epaint::text::SubpixelMode;

        let rgb = tm_platform::text_rendering::Params {
            enabled: true,
            ..Default::default()
        };
        let bgr = tm_platform::text_rendering::Params { bgr: true, ..rgb };
        let disabled = tm_platform::text_rendering::Params {
            enabled: false,
            ..rgb
        };

        assert_eq!(
            resolve_subpixel_mode(true, None, Some(bgr)),
            SubpixelMode::Bgr
        );
        assert_eq!(
            resolve_subpixel_mode(true, Some(true), Some(rgb)),
            SubpixelMode::Rgb
        );
        assert_eq!(
            resolve_subpixel_mode(true, Some(false), Some(rgb)),
            SubpixelMode::Off
        );
        assert_eq!(
            resolve_subpixel_mode(false, Some(true), Some(rgb)),
            SubpixelMode::Off
        );
        assert_eq!(
            resolve_subpixel_mode(true, Some(true), Some(disabled)),
            SubpixelMode::Off
        );
    }

    #[test]
    fn fontconfig_lcdfilter_choices_map_to_filter_tables() {
        use tm_platform::text_rendering::LcdFilterChoice;
        // Windows names no filter: `LIGHT` is DirectWrite's own.
        assert_eq!(
            lcd_filter(TextSmoothing::Sharp, LcdFilterChoice::PlatformDefault),
            egui::epaint::LcdFilter::LIGHT
        );
        assert_eq!(
            lcd_filter(TextSmoothing::Standard, LcdFilterChoice::PlatformDefault),
            egui::epaint::LcdFilter::LIGHT
        );
        assert_eq!(
            lcd_filter(TextSmoothing::Smooth, LcdFilterChoice::PlatformDefault),
            egui::epaint::LcdFilter::FREETYPE_DEFAULT
        );
        // Explicit Linux Fontconfig `lcdfilter: default` is respected even under `Sharp`.
        assert_eq!(
            lcd_filter(TextSmoothing::Sharp, LcdFilterChoice::Default),
            egui::epaint::LcdFilter::FREETYPE_DEFAULT
        );
        assert_eq!(
            lcd_filter(TextSmoothing::Standard, LcdFilterChoice::Default),
            egui::epaint::LcdFilter::FREETYPE_DEFAULT
        );
        assert_eq!(
            lcd_filter(TextSmoothing::Smooth, LcdFilterChoice::Default),
            egui::epaint::LcdFilter::FREETYPE_DEFAULT
        );
        assert_eq!(
            lcd_filter(TextSmoothing::Standard, LcdFilterChoice::Light),
            egui::epaint::LcdFilter::LIGHT
        );
        assert_eq!(
            lcd_filter(TextSmoothing::Sharp, LcdFilterChoice::Legacy),
            egui::epaint::LcdFilter::CLASSIC
        );
        assert_eq!(
            lcd_filter(TextSmoothing::Sharp, LcdFilterChoice::None),
            egui::epaint::LcdFilter::NONE
        );
    }

    fn options(
        smoothing: TextSmoothing,
        theme: egui::Theme,
        params: &tm_platform::text_rendering::Params,
    ) -> egui::epaint::TextOptions {
        let mut opts = egui::epaint::TextOptions::default();
        configure_text_options(
            &mut opts,
            smoothing,
            theme,
            egui::epaint::text::SubpixelMode::Rgb,
            params,
        );
        opts
    }

    /// Standard text must look like the platform's: its parameters reach the renderer unchanged.
    #[test]
    fn standard_uses_the_platforms_blend_parameters() {
        let tuned = tm_platform::text_rendering::Params {
            gamma: 2.0,
            contrast: 1.5,
            grayscale_contrast: 0.7,
            ..Default::default()
        };
        for smoothing in [TextSmoothing::Standard, TextSmoothing::Smooth] {
            for theme in [egui::Theme::Dark, egui::Theme::Light] {
                let opts = options(smoothing, theme, &tuned);
                assert_eq!(
                    (
                        opts.text_gamma,
                        opts.text_contrast,
                        opts.text_grayscale_contrast
                    ),
                    (2.0, 1.5, 0.7)
                );
            }
        }
    }

    /// Until the settings are loaded, the app must draw with the default profile. Otherwise the
    /// first frame builds an atlas that is thrown away.
    #[test]
    fn the_profile_before_the_settings_are_loaded_is_the_default() {
        assert_eq!(smoothing_code(TextSmoothing::default()), SMOOTHING_AT_START);
        assert_eq!(SMOOTHING_AT_START, 0, "`text_smoothing` falls back to it");
    }

    /// Regression: glyphs were rounded to whole pixels, up to a pixel off, in every profile but
    /// Smooth.
    #[test]
    fn glyphs_sit_on_quarter_pixels_unless_full_hinting_was_asked_for() {
        use tm_platform::text_rendering::{HintStyleChoice, Params};
        for smoothing in [
            TextSmoothing::Sharp,
            TextSmoothing::Standard,
            TextSmoothing::Smooth,
        ] {
            for (hint_style, quarter_pixels) in [
                (HintStyleChoice::Default, true),
                (HintStyleChoice::None, true),
                (HintStyleChoice::Slight, true),
                (HintStyleChoice::Medium, false),
                (HintStyleChoice::Full, false),
            ] {
                let params = Params {
                    hint_style,
                    ..Default::default()
                };
                assert_eq!(
                    options(smoothing, egui::Theme::Dark, &params).subpixel_binning,
                    quarter_pixels,
                    "{smoothing:?} {hint_style:?}"
                );
            }
        }
    }

    #[test]
    fn heat_tint_leaves_idle_cells_clear_and_rises_with_the_share() {
        for pal in [DARK, LIGHT] {
            assert_eq!(heat_tint(&pal, 0.0), Color32::TRANSPARENT);
            assert_eq!(heat_tint(&pal, -3.0), Color32::TRANSPARENT, "clamped");
            assert_eq!(heat_tint(&pal, 7.0), heat_tint(&pal, 1.0), "clamped");
            assert!(heat_tint(&pal, 0.05).a() >= 24, "5% of the maximum is seen");
            assert!(heat_tint(&pal, 1.0).a() < 128, "the glass shows through");
            let mut previous = 0;
            for step in 1..=20 {
                let next = heat_tint(&pal, step as f32 / 20.0).a();
                assert!(next >= previous, "step {step} regressed");
                previous = next;
            }
        }
    }

    /// Weighted channel distance, the crude stand-in for "tells apart at a
    /// glance" used by the pairing test below.
    fn distance(a: Color32, b: Color32) -> i32 {
        let d = |x: u8, y: u8| (x as i32 - y as i32).abs();
        (2 * d(a.r(), b.r()) + 5 * d(a.g(), b.g()) + d(a.b(), b.b())) / 8
    }

    /// Both halves of an overlaid pair must be OPAQUE and far enough apart to
    /// read as two series.
    ///
    /// Opacity is the part that regressed: the partners were
    /// `gamma_multiply(0.6)` of the primary, and that scales alpha along with
    /// the components — so "the darker one" was really "the same colour, more
    /// background showing through", which `widgets::chart` then painted behind
    /// its own translucent area fill. Disk read/write, network send/receive
    /// and CPU user/kernel all came out as one smear.
    #[test]
    fn paired_series_are_opaque_and_far_apart() {
        for pal in [DARK, LIGHT] {
            for (name, primary, partner) in [
                ("cpu", pal.cpu_graph, pal.cpu_kernel_graph),
                ("disk", pal.disk_graph, pal.disk_write_graph),
                ("network", pal.network_graph, pal.network_send_graph),
            ] {
                assert_eq!(primary.a(), 255, "{name} primary is translucent");
                assert_eq!(partner.a(), 255, "{name} partner is translucent");
                let d = distance(primary, partner);
                assert!(d >= 50, "{name}: {primary:?} vs {partner:?} is only {d}");
                // Each half must also stand clear of the card it is drawn on.
                for c in [primary, partner] {
                    let d = distance(c, pal.card_bg);
                    assert!(d >= 40, "{name}: {c:?} is only {d} off the card");
                }
            }
        }
    }

    /// A subordinate tone stays opaque and moves towards the CARD, not towards
    /// black — the light theme would otherwise make the quiet series the
    /// loudest thing on the page.
    #[test]
    fn a_subordinate_tone_is_opaque_and_sits_between_card_and_colour() {
        for pal in [DARK, LIGHT] {
            let quiet = toned(&pal, pal.memory_graph, 0.62);
            assert_eq!(quiet.a(), 255);
            assert!(distance(quiet, pal.card_bg) < distance(pal.memory_graph, pal.card_bg));
            assert!(distance(quiet, pal.card_bg) >= 30, "faded into the card");
            assert_eq!(toned(&pal, pal.memory_graph, 1.0), pal.memory_graph);
            assert_eq!(toned(&pal, pal.memory_graph, 0.0), pal.card_bg);
        }
    }

    #[test]
    fn installed_text_styles_and_light_visuals_match_contract() {
        let ctx = egui::Context::default();
        install_visuals(&ctx);
        for theme in [egui::Theme::Dark, egui::Theme::Light] {
            let style = ctx.style_of(theme);
            assert_eq!(
                style.text_styles[&egui::TextStyle::Monospace],
                FontId::monospace(12.0),
                "TextStyle::Monospace must use the Monospace family"
            );
            assert_eq!(
                style.text_styles[&egui::TextStyle::Heading],
                font_semibold(15.5)
            );
            assert_eq!(style.text_styles[&egui::TextStyle::Small], font_small(12.0));
            // egui changes these defaults between releases; the look must not follow.
            assert_eq!(style.spacing.interact_size, egui::vec2(40.0, 18.0));
            assert_eq!(
                style.visuals.widgets.inactive.corner_radius,
                CornerRadius::same(7)
            );
            assert_eq!(
                style.visuals.widgets.hovered.corner_radius,
                CornerRadius::same(8)
            );
            assert!(!style.spacing.scroll.kinetic.rubber_band);
        }
        assert_eq!(light_visuals().override_text_color, Some(LIGHT.text));
        assert_eq!(dark_visuals().override_text_color, Some(DARK.text));
    }

    /// Sharp thins the text of its theme, and does not thicken text of the other polarity, such
    /// as the light text on a dark toast in the light theme.
    #[test]
    fn sharp_is_thinner_than_standard() {
        use egui::epaint::text::GlyphBlend;
        let windows = tm_platform::text_rendering::Params::default();
        for (theme, own, other) in [
            (
                egui::Theme::Dark,
                [[1.0; 3], [0.8; 3]],
                [[0.1; 3], [0.0; 3]],
            ),
            (
                egui::Theme::Light,
                [[0.1; 3], [0.0; 3]],
                [[1.0; 3], [0.8; 3]],
            ),
        ] {
            let sharp = GlyphBlend::from(&options(TextSmoothing::Sharp, theme, &windows));
            let standard = GlyphBlend::from(&options(TextSmoothing::Standard, theme, &windows));
            // LCD and grayscale alpha, averaged over all coverages: the weight of a glyph's edges.
            let weights = |blend: &GlyphBlend, text: [f32; 3]| {
                let mean = |alpha: &dyn Fn(f32) -> f32| {
                    (1..255).map(|c| alpha(c as f32 / 255.0)).sum::<f32>() / 254.0
                };
                [
                    mean(&|coverage| blend.lcd_alpha([coverage; 3], text)[0]),
                    mean(&|coverage| blend.grayscale_alpha(coverage, text)),
                ]
            };
            for (texts, max) in [(own, 0.95), (other, 1.03)] {
                for text in texts {
                    for (thin, normal) in weights(&sharp, text)
                        .into_iter()
                        .zip(weights(&standard, text))
                    {
                        assert!(
                            thin <= normal * max && thin > normal * 0.75,
                            "{theme:?}, text {text:?}: {thin} against {normal}"
                        );
                    }
                }
            }
        }
    }

    /// Linux blends plainly, in every profile.
    #[test]
    fn plain_blending_stays_plain() {
        let linux = tm_platform::text_rendering::Params {
            gamma: 1.0,
            contrast: 0.0,
            grayscale_contrast: 0.0,
            ..Default::default()
        };
        for smoothing in [
            TextSmoothing::Sharp,
            TextSmoothing::Standard,
            TextSmoothing::Smooth,
        ] {
            let opts = options(smoothing, egui::Theme::Dark, &linux);
            assert_eq!(
                (
                    opts.text_gamma,
                    opts.text_contrast,
                    opts.text_grayscale_contrast
                ),
                (1.0, 0.0, 0.0),
                "{smoothing:?}"
            );
        }
    }

    #[test]
    fn every_color_theme_stays_readable_and_keeps_its_series_apart() {
        let desktops = [
            None,
            Some(Color32::from_rgb(0x20, 0x20, 0x30)),
            Some(Color32::from_rgb(0xff, 0xf0, 0x80)),
        ];
        for theme in ColorTheme::ALL {
            for dark in [true, false] {
                for desktop in desktops {
                    let p = themed(dark, theme, desktop);
                    let name = format!("{theme:?} dark={dark} desktop={desktop:?}");
                    assert!(
                        contrast(p.accent, p.card_bg) >= 3.0,
                        "accent on card: {name}"
                    );
                    assert!(
                        contrast(p.accent_text, p.accent) >= 4.5,
                        "text on accent: {name}"
                    );
                    assert!(contrast(p.text, p.sidebar_bg) >= 7.0, "text: {name}");
                    // The sidebar shows these side by side.
                    let series = [p.cpu_graph, p.memory_graph, p.disk_graph, p.network_graph];
                    for (i, a) in series.iter().enumerate() {
                        for b in &series[i + 1..] {
                            assert_ne!(a, b, "two resources in one colour: {name}");
                        }
                    }
                    assert_ne!(p.cpu_graph, p.cpu_kernel_graph, "{name}");
                }
            }
        }
    }

    #[test]
    fn the_default_theme_is_the_unchanged_palette() {
        assert_eq!(themed(true, ColorTheme::Aurora, None), DARK);
        assert_eq!(themed(false, ColorTheme::Aurora, None), LIGHT);
        // A desktop that names no colour falls back to it.
        assert_eq!(themed(true, ColorTheme::Desktop, None), DARK);
    }
}
