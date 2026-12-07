use crate::device::DeviceDescriptor;
use crate::models::{
    ButtonAction, KeyboardShortcut, MouseButtonTarget, MouseProfile, PhysicalControl,
    SoftwareWheelSettings,
};
use std::collections::HashSet;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum RazerValidationError {
    #[error("At least one DPI stage is required.")]
    EmptyDpiStages,
    #[error("Active DPI stage {stage} is invalid for {stage_count} stages.")]
    InvalidActiveStage { stage: usize, stage_count: usize },
    #[error("DPI {0} is outside supported range 100-30000.")]
    InvalidDpi(u16),
    #[error("DPI Y stages count ({actual}) must match X stages count ({expected}).")]
    MismatchedDpiStagesY { expected: usize, actual: usize },
    #[error("Polling rate {0} Hz is not supported. Use 125, 500, or 1000 Hz.")]
    UnsupportedPollingRate(u16),
    #[error("Too many DPI stages ({0}). Maximum is 5.")]
    TooManyDpiStages(usize),
    #[error("Wheel speed multiplier must be a finite value between 0.25 and 3.0.")]
    InvalidWheelSpeedMultiplier,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedStagesXy {
    pub stages_x: Vec<u16>,
    pub stages_y: Vec<u16>,
    pub active_stage: usize,
}

pub struct ProfileValidator;

impl ProfileValidator {
    pub fn validate_dpi(dpi: u16) -> Result<u16, RazerValidationError> {
        if (DeviceDescriptor::MIN_DPI..=DeviceDescriptor::MAX_DPI).contains(&dpi) {
            Ok(dpi)
        } else {
            Err(RazerValidationError::InvalidDpi(dpi))
        }
    }

    pub fn validate_stages(stages: &[u16], active_stage: usize) -> Result<(), RazerValidationError> {
        if stages.is_empty() {
            return Err(RazerValidationError::EmptyDpiStages);
        }
        if stages.len() > DeviceDescriptor::MAX_DPI_STAGES {
            return Err(RazerValidationError::TooManyDpiStages(stages.len()));
        }
        if active_stage < 1 || active_stage > stages.len() {
            return Err(RazerValidationError::InvalidActiveStage {
                stage: active_stage,
                stage_count: stages.len(),
            });
        }
        for &dpi in stages {
            Self::validate_dpi(dpi)?;
        }
        Ok(())
    }

    pub fn validate_stages_xy(
        stages_x: &[u16],
        stages_y: &[u16],
        active_stage: usize,
    ) -> Result<ValidatedStagesXy, RazerValidationError> {
        Self::validate_stages(stages_x, active_stage)?;
        if stages_y.len() != stages_x.len() {
            return Err(RazerValidationError::MismatchedDpiStagesY {
                expected: stages_x.len(),
                actual: stages_y.len(),
            });
        }
        for &dpi in stages_y {
            Self::validate_dpi(dpi)?;
        }
        Ok(ValidatedStagesXy {
            stages_x: stages_x.to_vec(),
            stages_y: stages_y.to_vec(),
            active_stage,
        })
    }

    pub fn validate_polling_rate(hz: u16) -> Result<(), RazerValidationError> {
        if DeviceDescriptor::SUPPORTED_POLLING_RATES.contains(&hz) {
            Ok(())
        } else {
            Err(RazerValidationError::UnsupportedPollingRate(hz))
        }
    }

    pub fn validate_wheel_speed(multiplier: f64) -> Result<(), RazerValidationError> {
        if multiplier.is_finite()
            && (SoftwareWheelSettings::MIN_SPEED_MULTIPLIER
                ..=SoftwareWheelSettings::MAX_SPEED_MULTIPLIER)
                .contains(&multiplier)
        {
            Ok(())
        } else {
            Err(RazerValidationError::InvalidWheelSpeedMultiplier)
        }
    }
}

pub struct ProfileSafetyLimits;

impl ProfileSafetyLimits {
    pub const MAXIMUM_FILE_BYTES: usize = 1_048_576;
    pub const MAXIMUM_PROFILES: usize = 50;
    pub const MAXIMUM_PROFILE_NAME_BYTES: usize = 256;
    pub const MAXIMUM_URL_BYTES: usize = 2_048;
    pub const MAXIMUM_APP_PATH_BYTES: usize = 4_096;
    pub const MAXIMUM_ASSOCIATED_APPS_PER_PROFILE: usize = 32;
    pub const MAXIMUM_BUNDLE_ID_BYTES: usize = 256;
    pub const ALLOWED_MODIFIER_MASK: u64 = 0x001E_0000;
    pub const MAXIMUM_VIRTUAL_KEY_CODE: u16 = 127;
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ProfileSafetyError {
    #[error("Profile bundle must contain 1..=50 profiles, got {0}.")]
    InvalidProfileCount(usize),
    #[error("Duplicate profile ID {0}.")]
    DuplicateProfileId(Uuid),
    #[error("Profile names must not be blank.")]
    InvalidProfileName,
    #[error("Profile name is {0} UTF-8 bytes; maximum is 256.")]
    ProfileNameTooLong(usize),
    #[error(transparent)]
    InvalidHardware(#[from] RazerValidationError),
    #[error("Profile shortcut contains unsupported modifiers or key code.")]
    InvalidShortcut,
    #[error("Profile URL must be an HTTP(S) URL with a host.")]
    InvalidUrl,
    #[error("Profile URL exceeds 2048 bytes.")]
    UrlTooLong(usize),
    #[error("Profile application path must be an absolute .app bundle.")]
    InvalidAppPath,
    #[error("Profile application path exceeds 4096 bytes.")]
    AppPathTooLong(usize),
    #[error("Profile has {0} associated apps; maximum is 32.")]
    TooManyAssociatedApps(usize),
    #[error("Invalid application bundle identifier: {0}")]
    InvalidBundleId(String),
    #[error("Bundle identifier exceeds 256 bytes.")]
    BundleIdTooLong(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonMappingWarning {
    PrimaryClickUnavailable,
}

impl ButtonMappingWarning {
    pub const fn message(self) -> &'static str {
        match self {
            Self::PrimaryClickUnavailable => {
                "A primary click is unavailable. Keep at least one left-click and one right-click action, or use the emergency shortcut (⌃⌥⌘R) to pause the remapper."
            }
        }
    }
}

pub struct ProfileSafetyValidator;

impl ProfileSafetyValidator {
    pub fn mapping_warnings(profile: &MouseProfile) -> Vec<ButtonMappingWarning> {
        let mut warnings = Vec::new();
        let has_left = PhysicalControl::ALL
            .into_iter()
            .any(|c| Self::emits(MouseButtonTarget::Left, c, profile.button_mappings.get(&c)));
        let has_right = PhysicalControl::ALL
            .into_iter()
            .any(|c| Self::emits(MouseButtonTarget::Right, c, profile.button_mappings.get(&c)));
        if !has_left || !has_right {
            warnings.push(ButtonMappingWarning::PrimaryClickUnavailable);
        }
        warnings
    }

    fn emits(
        target: MouseButtonTarget,
        control: PhysicalControl,
        action: Option<&ButtonAction>,
    ) -> bool {
        match action.unwrap_or(&ButtonAction::Passthrough) {
            ButtonAction::Passthrough => {
                (control == PhysicalControl::LeftClick && target == MouseButtonTarget::Left)
                    || (control == PhysicalControl::RightClick && target == MouseButtonTarget::Right)
            }
            ButtonAction::MouseButton(t) => *t == target,
            _ => false,
        }
    }

    pub fn validate_bundle(profiles: &[MouseProfile]) -> Result<Vec<String>, ProfileSafetyError> {
        if profiles.is_empty() || profiles.len() > ProfileSafetyLimits::MAXIMUM_PROFILES {
            return Err(ProfileSafetyError::InvalidProfileCount(profiles.len()));
        }
        let mut seen = HashSet::with_capacity(profiles.len());
        let mut warnings = Vec::new();
        for p in profiles {
            if !seen.insert(p.id) {
                return Err(ProfileSafetyError::DuplicateProfileId(p.id));
            }
            Self::validate_profile(p)?;
            for w in Self::mapping_warnings(p) {
                warnings.push(format!("{}: {}", p.name, w.message()));
            }
        }
        Ok(warnings)
    }

    pub fn validate_profile(profile: &MouseProfile) -> Result<(), ProfileSafetyError> {
        let trimmed_name = profile.name.trim();
        if trimmed_name.is_empty() {
            return Err(ProfileSafetyError::InvalidProfileName);
        }
        if trimmed_name.len() > ProfileSafetyLimits::MAXIMUM_PROFILE_NAME_BYTES {
            return Err(ProfileSafetyError::ProfileNameTooLong(trimmed_name.len()));
        }
        ProfileValidator::validate_stages_xy(
            &profile.dpi_stages,
            &profile.resolved_dpi_stages_y(),
            profile.active_stage,
        )?;
        ProfileValidator::validate_polling_rate(profile.polling_rate_hz)?;
        ProfileValidator::validate_wheel_speed(profile.wheel_settings.software.vertical_speed_multiplier)?;

        if profile.associated_app_bundle_ids.len() > ProfileSafetyLimits::MAXIMUM_ASSOCIATED_APPS_PER_PROFILE {
            return Err(ProfileSafetyError::TooManyAssociatedApps(
                profile.associated_app_bundle_ids.len(),
            ));
        }
        for bid in &profile.associated_app_bundle_ids {
            Self::validate_bundle_id(bid)?;
        }
        for action in profile.button_mappings.values() {
            Self::validate_action(action)?;
        }
        if let Some(a) = &profile.wheel_settings.software.wheel_up_action {
            Self::validate_action(a)?;
        }
        if let Some(a) = &profile.wheel_settings.software.wheel_down_action {
            Self::validate_action(a)?;
        }
        Ok(())
    }

    pub fn validate_bundle_id(bundle_id: &str) -> Result<(), ProfileSafetyError> {
        let trimmed = bundle_id.trim();
        if trimmed.len() > ProfileSafetyLimits::MAXIMUM_BUNDLE_ID_BYTES {
            return Err(ProfileSafetyError::BundleIdTooLong(trimmed.len()));
        }
        let valid = !trimmed.is_empty()
            && trimmed.contains('.')
            && !trimmed.starts_with('.')
            && !trimmed.ends_with('.')
            && trimmed
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-' || b == b'_');
        if valid {
            Ok(())
        } else {
            Err(ProfileSafetyError::InvalidBundleId(bundle_id.to_owned()))
        }
    }

    pub fn validate_action(action: &ButtonAction) -> Result<(), ProfileSafetyError> {
        match action {
            ButtonAction::KeyboardShortcut(KeyboardShortcut {
                key_code,
                modifier_flags,
            }) => {
                if *key_code > ProfileSafetyLimits::MAXIMUM_VIRTUAL_KEY_CODE
                    || (*modifier_flags & !ProfileSafetyLimits::ALLOWED_MODIFIER_MASK) != 0
                {
                    return Err(ProfileSafetyError::InvalidShortcut);
                }
            }
            ButtonAction::OpenUrl(raw) => {
                let t = raw.trim();
                if t.len() > ProfileSafetyLimits::MAXIMUM_URL_BYTES {
                    return Err(ProfileSafetyError::UrlTooLong(t.len()));
                }
                let lower = t.to_ascii_lowercase();
                let rest = if let Some(r) = lower.strip_prefix("https://") {
                    r
                } else if let Some(r) = lower.strip_prefix("http://") {
                    r
                } else {
                    return Err(ProfileSafetyError::InvalidUrl);
                };
                let host = rest.split(['/', '?', '#']).next().unwrap_or("");
                if host.is_empty() || host.contains(char::is_whitespace) {
                    return Err(ProfileSafetyError::InvalidUrl);
                }
            }
            ButtonAction::OpenApp(raw) => {
                let t = raw.trim();
                if t.len() > ProfileSafetyLimits::MAXIMUM_APP_PATH_BYTES {
                    return Err(ProfileSafetyError::AppPathTooLong(t.len()));
                }
                if !t.starts_with('/') || !t.ends_with(".app") || t.contains("..") {
                    return Err(ProfileSafetyError::InvalidAppPath);
                }
            }
            _ => {}
        }
        Ok(())
    }
}
