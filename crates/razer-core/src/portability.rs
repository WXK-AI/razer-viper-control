use crate::models::{ButtonAction, MouseProfile, PhysicalControl, ProfileAccentColor, ShortcutPreset};
use crate::validation::{ProfileSafetyError, ProfileSafetyLimits, ProfileSafetyValidator};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileBundle {
    #[serde(default = "default_legacy_schema")]
    pub schema_version: u32,
    pub selected_profile_id: Option<Uuid>,
    pub profiles: Vec<MouseProfile>,
}

const fn default_legacy_schema() -> u32 {
    ProfileBundle::LEGACY_SCHEMA_VERSION
}

impl ProfileBundle {
    pub const CURRENT_SCHEMA_VERSION: u32 = 2;
    pub const LEGACY_SCHEMA_VERSION: u32 = 1;

    pub fn new(selected_profile_id: Option<Uuid>, profiles: Vec<MouseProfile>) -> Self {
        Self {
            schema_version: Self::CURRENT_SCHEMA_VERSION,
            selected_profile_id,
            profiles,
        }
    }

    pub fn selected_profile(&self) -> Option<&MouseProfile> {
        if let Some(id) = self.selected_profile_id
            && let Some(p) = self.profiles.iter().find(|p| p.id == id)
        {
            return Some(p);
        }
        self.profiles.first()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileImportMode {
    Merge,
    ReplaceAll,
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ProfilePortabilityError {
    #[error("Import file is {actual} bytes; max is {maximum}.")]
    FileTooLarge { actual: usize, maximum: usize },
    #[error("Could not read profile JSON: {0}")]
    InvalidJson(String),
    #[error("Unsupported schema version {0}.")]
    UnsupportedSchemaVersion(u32),
    #[error("Validation failed: {0}")]
    Validation(#[from] ProfileSafetyError),
    #[error("Import would result in {total} profiles; max is {maximum}.")]
    ExceedsMaximumProfiles { total: usize, maximum: usize },
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProfileImportResult {
    pub bundle: ProfileBundle,
    pub imported_count: usize,
    pub warnings: Vec<String>,
}

pub struct ProfilePortability;

impl ProfilePortability {
    pub fn export_bundle_json(bundle: &ProfileBundle) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(bundle)
    }

    pub fn import_bundle(
        raw_json: &[u8],
        existing: &ProfileBundle,
        mode: ProfileImportMode,
    ) -> Result<ProfileImportResult, ProfilePortabilityError> {
        if raw_json.len() > ProfileSafetyLimits::MAXIMUM_FILE_BYTES {
            return Err(ProfilePortabilityError::FileTooLarge {
                actual: raw_json.len(),
                maximum: ProfileSafetyLimits::MAXIMUM_FILE_BYTES,
            });
        }
        let decoded: ProfileBundle = serde_json::from_slice(raw_json)
            .map_err(|e| ProfilePortabilityError::InvalidJson(e.to_string()))?;

        if decoded.schema_version < ProfileBundle::LEGACY_SCHEMA_VERSION
            || decoded.schema_version > ProfileBundle::CURRENT_SCHEMA_VERSION
        {
            return Err(ProfilePortabilityError::UnsupportedSchemaVersion(
                decoded.schema_version,
            ));
        }

        let mut sanitized = decoded.profiles;
        let mut warnings = Vec::new();
        let mut disarmed = 0usize;
        for p in &mut sanitized {
            p.migrate_button2_alias();
            if p.remapper_enabled {
                p.remapper_enabled = false;
                disarmed += 1;
            }
        }
        if disarmed > 0 {
            warnings.push(format!(
                "Software remapping was turned off on {disarmed} imported profile(s) for safety."
            ));
        }

        let imported_count = sanitized.len();
        let candidate = match mode {
            ProfileImportMode::ReplaceAll => {
                let selected = decoded
                    .selected_profile_id
                    .filter(|id| sanitized.iter().any(|p| p.id == *id))
                    .or_else(|| sanitized.first().map(|p| p.id));
                ProfileBundle::new(selected, sanitized)
            }
            ProfileImportMode::Merge => {
                if sanitized.is_empty() {
                    return Err(ProfileSafetyError::InvalidProfileCount(0).into());
                }
                let total = existing.profiles.len() + sanitized.len();
                if total > ProfileSafetyLimits::MAXIMUM_PROFILES {
                    return Err(ProfilePortabilityError::ExceedsMaximumProfiles {
                        total,
                        maximum: ProfileSafetyLimits::MAXIMUM_PROFILES,
                    });
                }
                let mut seen: HashSet<Uuid> = existing.profiles.iter().map(|p| p.id).collect();
                for p in &mut sanitized {
                    if !seen.insert(p.id) {
                        p.id = Uuid::new_v4();
                        seen.insert(p.id);
                    }
                }
                let selected = sanitized.first().map(|p| p.id).or(existing.selected_profile_id);
                let mut merged = existing.profiles.clone();
                merged.extend(sanitized);
                ProfileBundle::new(selected, merged)
            }
        };

        let val_warnings = ProfileSafetyValidator::validate_bundle(&candidate.profiles)?;
        warnings.extend(val_warnings);
        Ok(ProfileImportResult {
            bundle: candidate,
            imported_count,
            warnings,
        })
    }
}

#[derive(Debug, Clone)]
pub struct ProfilePreset {
    pub id: &'static str,
    pub name: &'static str,
    pub subtitle: &'static str,
    pub accent: ProfileAccentColor,
    pub dpi_stages: Vec<u16>,
    pub active_stage: usize,
    pub polling_rate_hz: u16,
    pub back_forward_bindings: bool,
}

impl ProfilePreset {
    pub fn make_profile(&self) -> MouseProfile {
        let mut p = MouseProfile::new(
            self.name,
            self.dpi_stages.clone(),
            self.active_stage,
            self.polling_rate_hz,
        );
        p.accent_color_name = Some(match self.accent {
            ProfileAccentColor::Emerald => "emerald",
            ProfileAccentColor::Blue => "blue",
            ProfileAccentColor::Purple => "purple",
            ProfileAccentColor::Teal => "teal",
            _ => "emerald",
        }
        .into());
        if self.back_forward_bindings {
            p.button_mappings.insert(
                PhysicalControl::SideButton1,
                ButtonAction::KeyboardShortcut(ShortcutPreset::MACOS_PRESETS[0].shortcut),
            );
            p.button_mappings.insert(
                PhysicalControl::SideButton2,
                ButtonAction::KeyboardShortcut(ShortcutPreset::MACOS_PRESETS[1].shortcut),
            );
        }
        p.remapper_enabled = false;
        p
    }

    pub fn all() -> Vec<Self> {
        vec![
            Self {
                id: "competitive-fps",
                name: "Competitive FPS",
                subtitle: "Low-latency 1000 Hz • 400 / 800 / 1600 DPI",
                accent: ProfileAccentColor::Emerald,
                dpi_stages: vec![400, 800, 1600],
                active_stage: 2,
                polling_rate_hz: 1000,
                back_forward_bindings: false,
            },
            Self {
                id: "macos-productivity",
                name: "macOS Productivity",
                subtitle: "500 Hz • 800–3200 DPI • Side buttons Back/Forward",
                accent: ProfileAccentColor::Blue,
                dpi_stages: vec![800, 1600, 2400, 3200],
                active_stage: 2,
                polling_rate_hz: 500,
                back_forward_bindings: true,
            },
            Self {
                id: "creative-precision",
                name: "Creative & Precision",
                subtitle: "1000 Hz • Fine 400 / 800 / 1200 / 2400 DPI",
                accent: ProfileAccentColor::Purple,
                dpi_stages: vec![400, 800, 1200, 2400],
                active_stage: 3,
                polling_rate_hz: 1000,
                back_forward_bindings: false,
            },
            Self {
                id: "travel-battery-saver",
                name: "Travel / Battery Saver",
                subtitle: "125 Hz extended battery • 800 / 1600 DPI",
                accent: ProfileAccentColor::Teal,
                dpi_stages: vec![800, 1600],
                active_stage: 2,
                polling_rate_hz: 125,
                back_forward_bindings: false,
            },
        ]
    }
}
