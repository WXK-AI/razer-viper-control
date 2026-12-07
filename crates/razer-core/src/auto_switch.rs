use crate::models::MouseProfile;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppProfileSwitchDecision {
    NoChange,
    SwitchTo {
        profile_id: Uuid,
        trigger_app_name: Option<String>,
        is_auto_revert: bool,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AppProfileSwitchCoordinator {
    pub base_profile_id: Option<Uuid>,
    pub active_auto_profile_id: Option<Uuid>,
}

impl AppProfileSwitchCoordinator {
    pub fn handle_activated_app(
        &mut self,
        bundle_id: Option<&str>,
        app_name: Option<&str>,
        profiles: &[MouseProfile],
        current_selected_id: Option<Uuid>,
        auto_switch_enabled: bool,
        own_bundle_id: &str,
    ) -> AppProfileSwitchDecision {
        if !auto_switch_enabled {
            return AppProfileSwitchDecision::NoChange;
        }
        let Some(raw) = bundle_id.map(str::trim).filter(|s| !s.is_empty()) else {
            return AppProfileSwitchDecision::NoChange;
        };
        let normalized_own = own_bundle_id.trim();
        if !normalized_own.is_empty() && raw.eq_ignore_ascii_case(normalized_own) {
            return AppProfileSwitchDecision::NoChange;
        }

        if let Some(matched) = profiles.iter().find(|p| {
            p.associated_app_bundle_ids
                .iter()
                .any(|b| b.eq_ignore_ascii_case(raw))
        }) {
            if self.active_auto_profile_id.is_none() {
                self.base_profile_id = current_selected_id;
            }
            self.active_auto_profile_id = Some(matched.id);
            if Some(matched.id) == current_selected_id {
                return AppProfileSwitchDecision::NoChange;
            }
            return AppProfileSwitchDecision::SwitchTo {
                profile_id: matched.id,
                trigger_app_name: app_name.map(str::to_owned),
                is_auto_revert: false,
            };
        }

        if self.active_auto_profile_id.is_none() {
            return AppProfileSwitchDecision::NoChange;
        }
        self.active_auto_profile_id = None;
        if let Some(base_id) = self.base_profile_id
            && profiles.iter().any(|p| p.id == base_id)
            && Some(base_id) != current_selected_id
        {
            return AppProfileSwitchDecision::SwitchTo {
                profile_id: base_id,
                trigger_app_name: None,
                is_auto_revert: true,
            };
        }
        AppProfileSwitchDecision::NoChange
    }

    pub fn record_manual_selection(&mut self, profile_id: Uuid) {
        self.active_auto_profile_id = None;
        self.base_profile_id = Some(profile_id);
    }

    pub fn handle_profile_deleted(&mut self, profile_id: Uuid) {
        if self.base_profile_id == Some(profile_id) {
            self.base_profile_id = None;
        }
        if self.active_auto_profile_id == Some(profile_id) {
            self.active_auto_profile_id = None;
        }
    }
}
