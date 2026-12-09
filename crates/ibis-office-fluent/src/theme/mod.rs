//! Fluent 2 design tokens, per-app Microsoft 365 Windows 11 accents,
//! WCAG 2.1 contrast utilities, and MIT Fluent UI System Icons.

pub mod icons;

use std::sync::OnceLock;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::contract::AppKind;

/// Embedded default Fluent 2 token configuration.
pub const DEFAULT_TOKENS_JSON: &str = include_str!("../../config/tokens.json");

static CACHED_TOKENS: OnceLock<FluentTokens> = OnceLock::new();

mod hex_rgb {
    use super::*;

    pub fn serialize<S: Serializer>(value: &u32, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&format!("#{:06X}", value & 0x00FF_FFFF))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
        let s = String::deserialize(deserializer)?;
        let trimmed = s.trim().trim_start_matches('#').trim_start_matches("0x");
        u32::from_str_radix(trimmed, 16)
            .map(|v| v & 0x00FF_FFFF)
            .map_err(serde::de::Error::custom)
    }
}

/// Fluent 2 surface & neutral color tokens for one appearance (Light or Dark).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SurfaceTokens {
    #[serde(with = "hex_rgb")]
    pub canvas: u32,
    #[serde(with = "hex_rgb")]
    pub shell_canvas: u32,
    #[serde(with = "hex_rgb")]
    pub card: u32,
    #[serde(with = "hex_rgb")]
    pub toolbar: u32,
    #[serde(with = "hex_rgb")]
    pub border: u32,
    #[serde(with = "hex_rgb")]
    pub divider: u32,
    #[serde(with = "hex_rgb")]
    pub text_primary: u32,
    #[serde(with = "hex_rgb")]
    pub text_secondary: u32,
    #[serde(with = "hex_rgb")]
    pub icon: u32,
    #[serde(with = "hex_rgb")]
    pub hover: u32,
    #[serde(with = "hex_rgb")]
    pub pressed: u32,
}

/// Light and Dark surface token sets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SurfaceSet {
    pub light: SurfaceTokens,
    pub dark: SurfaceTokens,
}

/// Accent colors for one application in one appearance (Light or Dark).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppAccent {
    #[serde(with = "hex_rgb")]
    pub accent: u32,
    #[serde(with = "hex_rgb")]
    pub hover: u32,
    #[serde(with = "hex_rgb")]
    pub active: u32,
    #[serde(with = "hex_rgb")]
    pub foreground: u32,
    #[serde(with = "hex_rgb")]
    pub selection_bg: u32,
}

/// Light and Dark accent pair for a single application.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppAccentPair {
    pub light: AppAccent,
    pub dark: AppAccent,
}

/// Per-application Microsoft 365 Windows 11 accents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccentSet {
    pub word: AppAccentPair,
    pub excel: AppAccentPair,
    pub powerpoint: AppAccentPair,
    pub default: AppAccentPair,
}

/// Fluent 2 corner radius tokens in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RadiusTokens {
    pub control: f32,
    pub card: f32,
}

/// Fluent 2 typography tokens (Windows 11 Microsoft 365 spec).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TypographyTokens {
    pub font_family: String,
    pub fallback_font_family: String,
    pub tab_size: f32,
    pub ribbon_button_size: f32,
    pub group_label_size: f32,
    pub status_bar_size: f32,
}

/// Complete Fluent 2 design token configuration loaded from `config/tokens.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FluentTokens {
    pub surfaces: SurfaceSet,
    pub accents: AccentSet,
    pub radii: RadiusTokens,
    pub typography: TypographyTokens,
}

/// Resolved concrete Fluent 2 palette for a specific [`AppKind`] and appearance mode.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FluentPalette {
    pub app: AppKind,
    pub dark: bool,
    pub canvas: u32,
    pub shell_canvas: u32,
    pub card: u32,
    pub toolbar: u32,
    pub border: u32,
    pub divider: u32,
    pub text_primary: u32,
    pub text_secondary: u32,
    pub icon: u32,
    pub hover: u32,
    pub pressed: u32,
    pub accent: u32,
    pub accent_hover: u32,
    pub accent_active: u32,
    pub accent_foreground: u32,
    pub selection_bg: u32,
    pub radius_control: f32,
    pub radius_card: f32,
}

/// Loads the embedded default Fluent 2 tokens (`config/tokens.json`).
pub fn load_tokens() -> &'static FluentTokens {
    CACHED_TOKENS.get_or_init(|| {
        serde_json::from_str(DEFAULT_TOKENS_JSON)
            .expect("embedded config/tokens.json must be valid FluentTokens JSON")
    })
}

/// Parses Fluent 2 tokens from a custom JSON string (e.g. user settings override).
pub fn load_tokens_with_override(json: &str) -> Result<FluentTokens, serde_json::Error> {
    serde_json::from_str(json)
}

impl FluentPalette {
    /// Resolves the concrete Fluent 2 palette for `kind` and `dark` using the embedded tokens.
    pub fn for_app(kind: AppKind, dark: bool) -> Self {
        Self::from_tokens(load_tokens(), kind, dark)
    }

    /// Resolves the concrete Fluent 2 palette from an explicit [`FluentTokens`] instance.
    pub fn from_tokens(tokens: &FluentTokens, kind: AppKind, dark: bool) -> Self {
        let surface = if dark {
            &tokens.surfaces.dark
        } else {
            &tokens.surfaces.light
        };
        let pair = match kind {
            AppKind::Word => &tokens.accents.word,
            AppKind::Excel => &tokens.accents.excel,
            AppKind::PowerPoint => &tokens.accents.powerpoint,
            AppKind::Pdf | AppKind::Diagram | AppKind::Start => &tokens.accents.default,
        };
        let accent = if dark { pair.dark } else { pair.light };

        Self {
            app: kind,
            dark,
            canvas: surface.canvas,
            shell_canvas: surface.shell_canvas,
            card: surface.card,
            toolbar: surface.toolbar,
            border: surface.border,
            divider: surface.divider,
            text_primary: surface.text_primary,
            text_secondary: surface.text_secondary,
            icon: surface.icon,
            hover: surface.hover,
            pressed: surface.pressed,
            accent: accent.accent,
            accent_hover: accent.hover,
            accent_active: accent.active,
            accent_foreground: accent.foreground,
            selection_bg: accent.selection_bg,
            radius_control: tokens.radii.control,
            radius_card: tokens.radii.card,
        }
    }

    /// Microsoft Office colored Title Bar & Tab Strip background.
    pub const fn header_bg(&self) -> u32 {
        match (self.app, self.dark) {
            (AppKind::Word, false) => 0x2B579A,
            (AppKind::Word, true) => 0x1B3A6B,
            (AppKind::Excel, false) => 0x217346,
            (AppKind::Excel, true) => 0x14482C,
            (AppKind::PowerPoint, false) => 0xB7472A,
            (AppKind::PowerPoint, true) => 0x7A2C19,
            (_, false) => 0x2B579A,
            (_, true) => 0x202020,
        }
    }

    /// Hover background for buttons/tabs sitting on the colored Office header.
    pub const fn header_hover(&self) -> u32 {
        match (self.app, self.dark) {
            (AppKind::Word, false) => 0x3E6DB5,
            (AppKind::Word, true) => 0x2A4F8A,
            (AppKind::Excel, false) => 0x2E8A57,
            (AppKind::Excel, true) => 0x1E5E3B,
            (AppKind::PowerPoint, false) => 0xCA5B3E,
            (AppKind::PowerPoint, true) => 0x933922,
            (_, false) => 0x3E6DB5,
            (_, true) => 0x383838,
        }
    }

    /// Search (`Alt+Q`) pill background inside the colored Office header.
    pub const fn header_search_bg(&self) -> u32 {
        match (self.app, self.dark) {
            (AppKind::Word, false) => 0xC6D6ED,
            (AppKind::Word, true) => 0x284D85,
            (AppKind::Excel, false) => 0xC8E6D5,
            (AppKind::Excel, true) => 0x1E5E3B,
            (AppKind::PowerPoint, false) => 0xF0CFC6,
            (AppKind::PowerPoint, true) => 0x913B25,
            (_, false) => 0xC6D6ED,
            (_, true) => 0x303030,
        }
    }

    /// Text & icon color inside the Search (`Alt+Q`) pill.
    pub const fn header_search_fg(&self) -> u32 {
        if self.dark { 0xEAEAEA } else { 0x1F2937 }
    }
}

/// Computes the WCAG 2.1 relative luminance of a 24-bit `0xRRGGBB` sRGB color in `[0.0, 1.0]`.
pub fn relative_luminance(hex: u32) -> f64 {
    fn channel(byte: u32) -> f64 {
        let c = (byte & 0xFF) as f64 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }

    let r = channel(hex >> 16);
    let g = channel(hex >> 8);
    let b = channel(hex);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Computes the WCAG 2.1 contrast ratio between two 24-bit `0xRRGGBB` sRGB colors in `[1.0, 21.0]`.
pub fn contrast_ratio(fg: u32, bg: u32) -> f64 {
    let l1 = relative_luminance(fg);
    let l2 = relative_luminance(bg);
    let (lighter, darker) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (lighter + 0.05) / (darker + 0.05)
}

/// Maps known upstream `ibis-office-shell` light-mode chrome RGB constants to their
/// Fluent 2 equivalents for the active `AppKind` and appearance mode.
///
/// Returns `None` for unmapped colors so `palette::rgb()` can fall back cleanly to
/// upstream behavior without disturbing custom or document colors.
pub fn map_shell_rgb(hex: u32, kind: AppKind, dark: bool) -> Option<u32> {
    let p = FluentPalette::for_app(kind, dark);
    match hex {
        0xf8fafd => Some(p.canvas),       // chrome::APP_BG
        0xedf2f7 => Some(p.toolbar),      // chrome::TOOLBAR_BG
        0xffffff => Some(p.card),         // chrome surface / card
        0xdadce0 => Some(p.border),       // chrome::BORDER
        0xc7c7c7 => Some(p.divider),      // chrome::DIVIDER
        0x1f1f1f => Some(p.text_primary), // chrome::TEXT
        0x5f6368 => Some(p.text_secondary), // chrome::TEXT_SECONDARY
        0x444746 => Some(p.icon),         // chrome::ICON
        0x2d599f => Some(p.accent),       // chrome::PRIMARY_BUTTON_BG
        0x3a6bb8 => Some(p.accent_hover), // chrome::PRIMARY_BUTTON_HOVER_BG
        0x234a85 => Some(p.accent_active), // chrome::PRIMARY_BUTTON_ACTIVE_BG
        0xe8f0fe => Some(p.selection_bg), // chrome::SELECTED_ROW_BG
        _ => None,
    }
}
