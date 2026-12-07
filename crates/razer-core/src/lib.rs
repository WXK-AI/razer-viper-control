pub mod auto_switch;
pub mod device;
pub mod hardware;
pub mod models;
pub mod portability;
pub mod protocol;
pub mod remapper;
pub mod storage;
pub mod telemetry;
pub mod validation;

pub use auto_switch::{AppProfileSwitchCoordinator, AppProfileSwitchDecision};
pub use device::DeviceDescriptor;
pub use hardware::{
    HardwareApplyField, HardwareApplyPlan, HardwareApplyReason, HardwareApplyResult,
    HardwarePendingDetector, HardwareProfileApplier, HardwareProfileSettings,
    LatestHardwareApplyGate, MockTransport, MockViperDevice, RazerCommandClient, RazerCommandError,
    RazerTransport,
};
pub use models::{
    ButtonAction, CapabilityResult, DeviceState, HardwareWheelSettings, HorizontalScrollModifier,
    KeyboardShortcut, MenuBarDisplayMode, MouseButtonTarget, MouseProfile, PhysicalControl,
    ProfileAccentColor, ScrollDirection, ScrollWheelMode, ShortcutPreset, SoftwareWheelSettings,
    WheelHardwareCapability, WheelSettings, key_code_name,
};
pub use portability::{
    ProfileBundle, ProfileImportMode, ProfileImportResult, ProfilePortability,
    ProfilePortabilityError, ProfilePreset,
};
pub use protocol::{RazerReport, RazerReportError, RazerReportStatus, RazerVariableStorage};
pub use remapper::{
    ButtonEventKind, ButtonRemapSession, CircuitBreakerDecision, RemapButtonOutcome,
    SYNTHETIC_MARKER, ScrollActionThrottle, ScrollAxisPair, ScrollAxisValues, ScrollDeltaScaler,
    TapDisableCircuitBreaker, matches_shortcut, resolve_button_action, scale_passthrough_scroll,
};
pub use storage::{ProfileLoadOutcome, ProfileStore, default_profiles_vec};
pub use telemetry::{
    AdaptivePollPolicy, BatteryHistoryStore, BatterySample, DeviceRemovalMonitoringStatus,
    Timestamp,
};
pub use validation::{
    ButtonMappingWarning, ProfileSafetyError, ProfileSafetyLimits, ProfileSafetyValidator,
    ProfileValidator, RazerValidationError, ValidatedStagesXy,
};
