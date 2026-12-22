//! Curated WCAG-safe dark Antigravity 2.0 Hub surface tint presets.
//!
//! Pairs each Space's vibrant shortcut badge color with a subtle dark
//! `hubSurfaceBackgroundColor` that keeps Antigravity 2.0's light UI text legible
//! while making side-by-side windows instantly distinguishable at a glance.

use serde::{Deserialize, Serialize};

/// Maps a Space's visual swatch color in CoGravity to a subtle, high-contrast dark
/// `hubSurfaceBackgroundColor` safe for Antigravity 2.0's dark UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpaceThemePreset {
    pub id: String,
    pub label: String,
    pub badge_color: String,
    pub hub_surface_color: String,
}

const PRESETS: &[(&str, &str, &str, &str)] = &[
    ("indigo", "Nebula Indigo", "#6366f1", "#0b0d1a"),
    ("emerald", "Aurora Emerald", "#10b981", "#071410"),
    ("amber", "Solar Amber", "#f59e0b", "#161007"),
    ("rose", "Nova Rose", "#ec4899", "#160911"),
    ("cyan", "Glacier Cyan", "#06b6d4", "#071318"),
    ("obsidian", "Pure Obsidian", "#94a3b8", "#070708"),
];

pub fn all_themes() -> Vec<SpaceThemePreset> {
    PRESETS
        .iter()
        .map(|(id, label, badge, hub)| SpaceThemePreset {
            id: (*id).to_string(),
            label: (*label).to_string(),
            badge_color: (*badge).to_string(),
            hub_surface_color: (*hub).to_string(),
        })
        .collect()
}

pub fn resolve_theme(theme_id: &str) -> SpaceThemePreset {
    let trimmed = theme_id.trim().to_ascii_lowercase();
    for (id, label, badge, hub) in PRESETS {
        if *id == trimmed {
            return SpaceThemePreset {
                id: (*id).to_string(),
                label: (*label).to_string(),
                badge_color: (*badge).to_string(),
                hub_surface_color: (*hub).to_string(),
            };
        }
    }
    let (id, label, badge, hub) = PRESETS[0];
    SpaceThemePreset {
        id: id.to_string(),
        label: label.to_string(),
        badge_color: badge.to_string(),
        hub_surface_color: hub.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_known_and_fallback_themes() {
        assert_eq!(all_themes().len(), 6);
        assert_eq!(resolve_theme("emerald").hub_surface_color, "#071410");
        assert_eq!(resolve_theme("obsidian").hub_surface_color, "#070708");
        assert_eq!(resolve_theme("unknown-id").id, "indigo");
    }
}
