//! Per-application MS Office shortcut profiles (`FluentWord`, `FluentExcel`, `FluentPowerPoint`)
//! and the Alt KeyTips sequential keyboard navigation engine.

pub mod keytips;

use std::collections::HashMap;
use std::fmt;
use std::path::PathBuf;

use crate::contract::{AppKind, KeyBindingSpec, KeymapProfile};

/// Embedded default MS Office Windows keymap for Word (`FluentWord`).
pub const EMBEDDED_WORD_KEYMAP: &str = include_str!("../../config/keymap_word.toml");

/// Embedded default MS Office Windows keymap for Excel (`FluentExcel`).
pub const EMBEDDED_EXCEL_KEYMAP: &str = include_str!("../../config/keymap_excel.toml");

/// Embedded default MS Office Windows keymap for PowerPoint (`FluentPowerPoint`).
pub const EMBEDDED_PPTX_KEYMAP: &str = include_str!("../../config/keymap_pptx.toml");

/// Errors returned when loading or merging a keymap profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeymapError {
    /// Requested an [`AppKind`] that does not have a dedicated Office shortcut profile.
    UnsupportedApp(AppKind),
    /// Failed to parse a keymap TOML document.
    Parse(String),
    /// User override file targeted a different [`AppKind`] than requested.
    AppMismatch { expected: AppKind, actual: AppKind },
}

impl fmt::Display for KeymapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedApp(kind) => {
                write!(f, "no dedicated MS Office keymap profile for {kind:?}")
            }
            Self::Parse(msg) => write!(f, "failed to parse keymap TOML: {msg}"),
            Self::AppMismatch { expected, actual } => {
                write!(
                    f,
                    "keymap override app mismatch: expected {expected:?}, got {actual:?}"
                )
            }
        }
    }
}

impl std::error::Error for KeymapError {}

/// A duplicate/conflicting keystroke binding within the same profile and context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeymapConflict {
    pub context: String,
    pub normalized_keystroke: String,
    pub first_command_id: String,
    pub second_command_id: String,
}

/// Returns the filename used for an app's keymap TOML file.
pub const fn profile_filename(kind: AppKind) -> Option<&'static str> {
    match kind {
        AppKind::Word => Some("keymap_word.toml"),
        AppKind::Excel => Some("keymap_excel.toml"),
        AppKind::PowerPoint => Some("keymap_pptx.toml"),
        AppKind::Pdf | AppKind::Diagram | AppKind::Start => None,
    }
}

/// Returns the optional user-settings override path for `kind`, if a user config
/// directory is configured in the environment.
pub fn user_override_path(kind: AppKind) -> Option<PathBuf> {
    let filename = profile_filename(kind)?;
    let base = std::env::var_os("IBIS_FLUENT_CONFIG_DIR")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("XDG_CONFIG_HOME")
                .map(|p| PathBuf::from(p).join("ibis-office-fluent"))
        })
        .or_else(|| {
            std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join("ibis-office-fluent"))
        })
        .or_else(|| {
            std::env::var_os("HOME")
                .map(|p| PathBuf::from(p).join(".config").join("ibis-office-fluent"))
        })?;
    Some(base.join(filename))
}

/// Loads the embedded default [`KeymapProfile`] for `kind` without reading the filesystem.
pub fn load_embedded_profile(kind: AppKind) -> Result<KeymapProfile, KeymapError> {
    let raw = match kind {
        AppKind::Word => EMBEDDED_WORD_KEYMAP,
        AppKind::Excel => EMBEDDED_EXCEL_KEYMAP,
        AppKind::PowerPoint => EMBEDDED_PPTX_KEYMAP,
        other => return Err(KeymapError::UnsupportedApp(other)),
    };
    KeymapProfile::from_toml(raw).map_err(|e| KeymapError::Parse(e.to_string()))
}

/// Loads the [`KeymapProfile`] for `kind`, merging an optional user-settings override
/// TOML file if present on disk, and falling back cleanly to the embedded defaults.
pub fn load_profile(kind: AppKind) -> Result<KeymapProfile, KeymapError> {
    let base = load_embedded_profile(kind)?;
    if let Some(path) = user_override_path(kind)
        && let Ok(override_toml) = std::fs::read_to_string(&path)
        && let Ok(merged) = merge_override(base.clone(), &override_toml)
    {
        return Ok(merged);
    }
    Ok(base)
}

/// Loads the embedded [`KeymapProfile`] for `kind` and merges `override_toml` on top.
///
/// Any binding in `override_toml` whose normalized keystroke and effective context
/// match an existing binding replaces it; new bindings are appended.
pub fn load_profile_with_override(
    kind: AppKind,
    override_toml: &str,
) -> Result<KeymapProfile, KeymapError> {
    let base = load_embedded_profile(kind)?;
    merge_override(base, override_toml)
}

fn merge_override(
    mut base: KeymapProfile,
    override_toml: &str,
) -> Result<KeymapProfile, KeymapError> {
    let custom = KeymapProfile::from_toml(override_toml)
        .map_err(|e| KeymapError::Parse(e.to_string()))?;
    if custom.app != base.app {
        return Err(KeymapError::AppMismatch {
            expected: base.app,
            actual: custom.app,
        });
    }

    for entry in custom.bindings {
        let target_key = normalize_keystroke(&entry.keystroke);
        let target_ctx = effective_context_str(&base.context, entry.context.as_deref());
        if let Some(existing) = base.bindings.iter_mut().find(|b| {
            normalize_keystroke(&b.keystroke) == target_key
                && effective_context_str(&base.context, b.context.as_deref()) == target_ctx
        }) {
            *existing = entry;
        } else {
            base.bindings.push(entry);
        }
    }

    Ok(base)
}

/// Normalizes a keystroke string into canonical lowercase modifier order
/// (`ctrl`, `alt`, `shift`, `cmd`, followed by key) joined by `+`.
///
/// Accepts both MS Office style (`Ctrl+Shift+V`, `Alt+=`) and GPUI style (`ctrl-shift-v`).
pub fn normalize_keystroke(keystroke: &str) -> String {
    let trimmed = keystroke.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    let tokens: Vec<&str> = if trimmed == "+" || trimmed == "-" {
        vec![trimmed]
    } else if trimmed.contains('+') {
        if let Some(prefix) = trimmed.strip_suffix("++") {
            let mut parts: Vec<&str> = prefix.split('+').filter(|s| !s.is_empty()).collect();
            parts.push("+");
            parts
        } else {
            trimmed.split('+').filter(|s| !s.is_empty()).collect()
        }
    } else if trimmed.contains('-') {
        if let Some(prefix) = trimmed.strip_suffix("--") {
            let mut parts: Vec<&str> = prefix.split('-').filter(|s| !s.is_empty()).collect();
            parts.push("-");
            parts
        } else {
            trimmed.split('-').filter(|s| !s.is_empty()).collect()
        }
    } else {
        vec![trimmed]
    };

    let mut has_ctrl = false;
    let mut has_alt = false;
    let mut has_shift = false;
    let mut has_cmd = false;
    let mut key_parts: Vec<String> = Vec::new();

    for (idx, raw) in tokens.iter().enumerate() {
        let lower = raw.trim().to_ascii_lowercase();
        let is_last = idx + 1 == tokens.len();
        if !is_last {
            match lower.as_str() {
                "ctrl" | "control" => {
                    has_ctrl = true;
                    continue;
                }
                "alt" | "option" | "opt" => {
                    has_alt = true;
                    continue;
                }
                "shift" => {
                    has_shift = true;
                    continue;
                }
                "cmd" | "command" | "meta" | "super" | "platform" => {
                    has_cmd = true;
                    continue;
                }
                _ => {}
            }
        }
        key_parts.push(lower);
    }

    let mut out = Vec::with_capacity(5);
    if has_ctrl {
        out.push("ctrl".to_string());
    }
    if has_alt {
        out.push("alt".to_string());
    }
    if has_shift {
        out.push("shift".to_string());
    }
    if has_cmd {
        out.push("cmd".to_string());
    }
    out.extend(key_parts);
    out.join("+")
}

fn effective_context<'a>(profile: &'a KeymapProfile, sub_context: Option<&'a str>) -> &'a str {
    effective_context_str(&profile.context, sub_context)
}

fn effective_context_str<'a>(profile_context: &'a str, sub_context: Option<&'a str>) -> &'a str {
    sub_context.unwrap_or(profile_context)
}

/// Detects duplicate/conflicting keystroke bindings within the same profile and sub-context.
pub fn detect_conflicts(profile: &KeymapProfile) -> Vec<KeymapConflict> {
    let mut seen: HashMap<(String, String), String> = HashMap::new();
    let mut conflicts = Vec::new();

    for binding in &profile.bindings {
        let ctx = effective_context(profile, binding.context.as_deref()).to_string();
        let norm = normalize_keystroke(&binding.keystroke);
        let key = (ctx.clone(), norm.clone());
        if let Some(first_cmd) = seen.get(&key) {
            conflicts.push(KeymapConflict {
                context: ctx,
                normalized_keystroke: norm,
                first_command_id: first_cmd.clone(),
                second_command_id: binding.command_id.clone(),
            });
        } else {
            seen.insert(key, binding.command_id.clone());
        }
    }

    conflicts
}

/// Looks up a keybinding in `profile` by keystroke (normalized) and optional `sub_context`.
///
/// When `sub_context` is `Some(ctx)`, an exact match on `binding.context == Some(ctx)` takes
/// precedence over a profile-level binding (`binding.context == None`).
pub fn lookup_binding<'a>(
    profile: &'a KeymapProfile,
    keystroke: &str,
    sub_context: Option<&str>,
) -> Option<&'a KeyBindingSpec> {
    let target = normalize_keystroke(keystroke);

    if let Some(sub) = sub_context
        && let Some(found) = profile.bindings.iter().find(|b| {
            b.context.as_deref() == Some(sub) && normalize_keystroke(&b.keystroke) == target
        })
    {
        return Some(found);
    }

    profile.bindings.iter().find(|b| {
        (b.context.is_none() || b.context.as_deref() == Some(profile.context.as_str()))
            && normalize_keystroke(&b.keystroke) == target
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_keystroke_handles_modifiers_and_symbols() {
        assert_eq!(normalize_keystroke("Ctrl+Shift+V"), "ctrl+shift+v");
        assert_eq!(normalize_keystroke("SHIFT+CTRL+v"), "ctrl+shift+v");
        assert_eq!(normalize_keystroke("ctrl-shift-v"), "ctrl+shift+v");
        assert_eq!(normalize_keystroke("Alt+="), "alt+=");
        assert_eq!(normalize_keystroke("Ctrl++"), "ctrl++");
        assert_eq!(normalize_keystroke("ctrl--"), "ctrl+-");
        assert_eq!(normalize_keystroke("F12"), "f12");
    }
}
