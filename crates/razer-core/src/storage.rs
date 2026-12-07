use crate::models::MouseProfile;
use crate::portability::{ProfileBundle, ProfilePreset};
use crate::validation::{ProfileSafetyLimits, ProfileSafetyValidator};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub enum ProfileLoadOutcome {
    Loaded(ProfileBundle),
    FirstRun(ProfileBundle),
    Recovered {
        bundle: ProfileBundle,
        quarantine_path: PathBuf,
        reason: String,
    },
}

impl ProfileLoadOutcome {
    pub fn bundle(&self) -> &ProfileBundle {
        match self {
            Self::Loaded(b) | Self::FirstRun(b) | Self::Recovered { bundle: b, .. } => b,
        }
    }
}

pub struct ProfileStore {
    path: PathBuf,
}

impl ProfileStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn default_bundle() -> ProfileBundle {
        let presets = ProfilePreset::all();
        let fps = presets[0].make_profile();
        let work = presets[1].make_profile();
        let selected = fps.id;
        ProfileBundle::new(Some(selected), vec![fps, work])
    }

    pub fn load_or_recover(&self) -> ProfileLoadOutcome {
        if !self.path.exists() {
            let defaults = Self::default_bundle();
            let _ = self.save(&defaults);
            return ProfileLoadOutcome::FirstRun(defaults);
        }

        let meta = match fs::symlink_metadata(&self.path) {
            Ok(m) => m,
            Err(e) => return self.quarantine_and_reset(&format!("metadata failed: {e}")),
        };
        if meta.file_type().is_symlink() || !meta.file_type().is_file() {
            return self.quarantine_and_reset("profile file must be a regular file");
        }
        if meta.len() as usize > ProfileSafetyLimits::MAXIMUM_FILE_BYTES {
            return self.quarantine_and_reset("profile file exceeds 1 MiB limit");
        }

        let bytes = match fs::read(&self.path) {
            Ok(b) => b,
            Err(e) => return self.quarantine_and_reset(&format!("read failed: {e}")),
        };

        let mut bundle: ProfileBundle = match serde_json::from_slice(&bytes) {
            Ok(b) => b,
            Err(e) => return self.quarantine_and_reset(&format!("corrupt JSON: {e}")),
        };
        for p in &mut bundle.profiles {
            p.migrate_button2_alias();
        }
        if let Err(e) = ProfileSafetyValidator::validate_bundle(&bundle.profiles) {
            return self.quarantine_and_reset(&format!("validation error: {e}"));
        }
        ProfileLoadOutcome::Loaded(bundle)
    }

    fn quarantine_and_reset(&self, reason: &str) -> ProfileLoadOutcome {
        let quarantine = PathBuf::from(format!("{}.corrupt", self.path.display()));
        let _ = fs::rename(&self.path, &quarantine);
        let defaults = Self::default_bundle();
        let _ = self.save(&defaults);
        ProfileLoadOutcome::Recovered {
            bundle: defaults,
            quarantine_path: quarantine,
            reason: reason.to_owned(),
        }
    }

    pub fn save(&self, bundle: &ProfileBundle) -> Result<(), String> {
        ProfileSafetyValidator::validate_bundle(&bundle.profiles).map_err(|e| e.to_string())?;
        if let Some(parent) = self.path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_vec_pretty(bundle).map_err(|e| e.to_string())?;
        let tmp = sibling_tmp_path(&self.path);
        let mut f = fs::File::create(&tmp).map_err(|e| e.to_string())?;
        f.write_all(&json).map_err(|e| e.to_string())?;
        f.sync_all().map_err(|e| e.to_string())?;
        drop(f);
        fs::rename(&tmp, &self.path).map_err(|e| e.to_string())?;
        Ok(())
    }
}

fn sibling_tmp_path(target: &Path) -> PathBuf {
    PathBuf::from(format!("{}.tmp", target.display()))
}

pub fn default_profiles_vec() -> Vec<MouseProfile> {
    ProfilePreset::all().into_iter().map(|p| p.make_profile()).collect()
}
