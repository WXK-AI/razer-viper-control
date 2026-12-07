use crate::device::DeviceDescriptor;
use crate::models::ScrollWheelMode;
use crate::validation::{ProfileValidator, RazerValidationError};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum RazerReportStatus {
    NewCommand = 0x00,
    Busy = 0x01,
    Successful = 0x02,
    Failure = 0x03,
    Timeout = 0x04,
    NotSupported = 0x05,
}

impl RazerReportStatus {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0x00 => Some(Self::NewCommand),
            0x01 => Some(Self::Busy),
            0x02 => Some(Self::Successful),
            0x03 => Some(Self::Failure),
            0x04 => Some(Self::Timeout),
            0x05 => Some(Self::NotSupported),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum RazerVariableStorage {
    NoStore = 0x00,
    VarStore = 0x01,
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum RazerReportError {
    #[error("Razer report must be {expected} bytes, got {actual}.")]
    InvalidLength { expected: usize, actual: usize },
    #[error("Razer report data size {0} exceeds the 80-byte argument field.")]
    InvalidDataSize(u8),
    #[error("DPI stage payload needs {required_bytes} argument bytes, only {available} available.")]
    TruncatedDpiStagesPayload {
        required_bytes: usize,
        available: usize,
    },
    #[error(transparent)]
    Validation(#[from] RazerValidationError),
}

/// Zero-heap-allocation 90-byte Razer HID feature report codec.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RazerReport {
    pub status: u8,
    pub transaction_id: u8,
    pub remaining_packets: u16,
    pub protocol_type: u8,
    pub data_size: u8,
    pub command_class: u8,
    pub command_id: u8,
    pub arguments: [u8; Self::ARGUMENT_LENGTH],
    pub crc: u8,
    pub reserved: u8,
}

impl Default for RazerReport {
    fn default() -> Self {
        Self::new()
    }
}

impl RazerReport {
    pub const LENGTH: usize = DeviceDescriptor::FEATURE_REPORT_LENGTH;
    pub const ARGUMENT_LENGTH: usize = 80;

    pub const fn new() -> Self {
        Self {
            status: 0,
            transaction_id: DeviceDescriptor::TRANSACTION_ID,
            remaining_packets: 0,
            protocol_type: 0,
            data_size: 0,
            command_class: 0,
            command_id: 0,
            arguments: [0u8; Self::ARGUMENT_LENGTH],
            crc: 0,
            reserved: 0,
        }
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, RazerReportError> {
        if bytes.len() != Self::LENGTH {
            return Err(RazerReportError::InvalidLength {
                expected: Self::LENGTH,
                actual: bytes.len(),
            });
        }
        let size = bytes[5];
        if size as usize > Self::ARGUMENT_LENGTH {
            return Err(RazerReportError::InvalidDataSize(size));
        }
        let mut arguments = [0u8; Self::ARGUMENT_LENGTH];
        arguments.copy_from_slice(&bytes[8..88]);
        Ok(Self {
            status: bytes[0],
            transaction_id: bytes[1],
            remaining_packets: u16::from_be_bytes([bytes[2], bytes[3]]),
            protocol_type: bytes[4],
            data_size: size,
            command_class: bytes[6],
            command_id: bytes[7],
            arguments,
            crc: bytes[88],
            reserved: bytes[89],
        })
    }

    /// Encodes the report onto the stack as a 90-byte wire packet (0 heap allocations).
    #[inline]
    pub fn to_bytes(&self) -> [u8; Self::LENGTH] {
        let mut out = [0u8; Self::LENGTH];
        out[0] = self.status;
        out[1] = self.transaction_id;
        let rem = self.remaining_packets.to_be_bytes();
        out[2] = rem[0];
        out[3] = rem[1];
        out[4] = self.protocol_type;
        out[5] = self.data_size;
        out[6] = self.command_class;
        out[7] = self.command_id;
        out[8..88].copy_from_slice(&self.arguments);
        out[88] = self.crc;
        out[89] = self.reserved;
        out
    }

    #[inline]
    pub fn calculate_crc(bytes: &[u8; Self::LENGTH]) -> u8 {
        let mut acc = 0u8;
        let mut i = 2;
        while i < 88 {
            acc ^= bytes[i];
            i += 1;
        }
        acc
    }

    #[inline]
    pub fn refresh_crc(&mut self) {
        let payload = self.to_bytes();
        self.crc = Self::calculate_crc(&payload);
    }

    #[inline]
    pub fn has_valid_crc(&self) -> bool {
        let payload = self.to_bytes();
        Self::calculate_crc(&payload) == self.crc
    }

    pub fn make_command(
        command_class: u8,
        command_id: u8,
        data_size: u8,
        arguments: &[u8],
    ) -> Self {
        let mut report = Self::new();
        report.data_size = data_size;
        report.command_class = command_class;
        report.command_id = command_id;
        let copy_len = arguments.len().min(Self::ARGUMENT_LENGTH);
        report.arguments[..copy_len].copy_from_slice(&arguments[..copy_len]);
        report.refresh_crc();
        report
    }

    // --- OpenRazer command builders ---

    pub fn get_battery_level() -> Self {
        Self::make_command(0x07, 0x80, 0x02, &[])
    }

    pub fn get_charging_status() -> Self {
        Self::make_command(0x07, 0x84, 0x02, &[])
    }

    pub fn get_polling_rate() -> Self {
        Self::make_command(0x00, 0x85, 0x01, &[])
    }

    pub fn set_polling_rate(hz: u16) -> Result<Self, RazerValidationError> {
        let encoded = match hz {
            1000 => 0x01,
            500 => 0x02,
            125 => 0x08,
            _ => return Err(RazerValidationError::UnsupportedPollingRate(hz)),
        };
        Ok(Self::make_command(0x00, 0x05, 0x01, &[encoded]))
    }

    pub fn get_dpi() -> Self {
        Self::make_command(0x04, 0x85, 0x07, &[RazerVariableStorage::NoStore as u8])
    }

    pub fn set_dpi(x: u16, y: u16) -> Result<Self, RazerValidationError> {
        ProfileValidator::validate_dpi(x)?;
        ProfileValidator::validate_dpi(y)?;
        let xb = x.to_be_bytes();
        let yb = y.to_be_bytes();
        Ok(Self::make_command(
            0x04,
            0x05,
            0x07,
            &[
                RazerVariableStorage::VarStore as u8,
                xb[0],
                xb[1],
                yb[0],
                yb[1],
                0x00,
                0x00,
            ],
        ))
    }

    pub fn get_dpi_stages() -> Self {
        Self::make_command(0x04, 0x86, 0x26, &[RazerVariableStorage::VarStore as u8])
    }

    pub fn set_dpi_stages(active_stage: usize, stages: &[u16]) -> Result<Self, RazerValidationError> {
        let pairs: Vec<(u16, u16)> = stages.iter().map(|&v| (v, v)).collect();
        Self::set_dpi_stages_xy(active_stage, &pairs)
    }

    pub fn set_dpi_stages_xy(
        active_stage: usize,
        stages: &[(u16, u16)],
    ) -> Result<Self, RazerValidationError> {
        let stages_x: Vec<u16> = stages.iter().map(|s| s.0).collect();
        let stages_y: Vec<u16> = stages.iter().map(|s| s.1).collect();
        ProfileValidator::validate_stages_xy(&stages_x, &stages_y, active_stage)?;

        let mut args = [0u8; Self::ARGUMENT_LENGTH];
        args[0] = RazerVariableStorage::VarStore as u8;
        args[1] = active_stage as u8;
        args[2] = stages.len() as u8;

        let mut offset = 3usize;
        for (index, &(x, y)) in stages.iter().enumerate() {
            let xb = x.to_be_bytes();
            let yb = y.to_be_bytes();
            args[offset] = index as u8;
            args[offset + 1] = xb[0];
            args[offset + 2] = xb[1];
            args[offset + 3] = yb[0];
            args[offset + 4] = yb[1];
            args[offset + 5] = 0x00;
            args[offset + 6] = 0x00;
            offset += 7;
        }
        Ok(Self::make_command(0x04, 0x06, 0x26, &args))
    }

    pub fn get_scroll_mode() -> Self {
        Self::make_command(0x02, 0x94, 0x02, &[RazerVariableStorage::VarStore as u8])
    }

    pub fn set_scroll_mode(mode: ScrollWheelMode) -> Self {
        Self::make_command(
            0x02,
            0x14,
            0x02,
            &[RazerVariableStorage::VarStore as u8, mode as u8],
        )
    }

    pub fn get_scroll_acceleration() -> Self {
        Self::make_command(0x02, 0x96, 0x02, &[RazerVariableStorage::VarStore as u8])
    }

    pub fn set_scroll_acceleration(enabled: bool) -> Self {
        Self::make_command(
            0x02,
            0x16,
            0x02,
            &[RazerVariableStorage::VarStore as u8, u8::from(enabled)],
        )
    }

    pub fn get_scroll_smart_reel() -> Self {
        Self::make_command(0x02, 0x97, 0x02, &[RazerVariableStorage::VarStore as u8])
    }

    pub fn set_scroll_smart_reel(enabled: bool) -> Self {
        Self::make_command(
            0x02,
            0x17,
            0x02,
            &[RazerVariableStorage::VarStore as u8, u8::from(enabled)],
        )
    }

    // --- Response decoders ---

    pub fn response_status(&self) -> Option<RazerReportStatus> {
        RazerReportStatus::from_u8(self.status)
    }

    pub fn decode_battery_percent(&self) -> u8 {
        let raw = self.arguments[1] as u16;
        ((raw * 100) / 255).min(100) as u8
    }

    pub fn decode_charging(&self) -> bool {
        self.arguments[1] != 0
    }

    pub fn decode_polling_rate_hz(&self) -> Option<u16> {
        match self.arguments[0] {
            0x01 => Some(1000),
            0x02 => Some(500),
            0x08 => Some(125),
            _ => None,
        }
    }

    pub fn decode_dpi(&self) -> (u16, u16) {
        let x = u16::from_be_bytes([self.arguments[1], self.arguments[2]]);
        let y = u16::from_be_bytes([self.arguments[3], self.arguments[4]]);
        (x, y)
    }

    pub fn decode_scroll_mode(&self) -> Option<ScrollWheelMode> {
        ScrollWheelMode::from_u8(self.arguments[1])
    }

    pub fn decode_bool_argument(&self) -> bool {
        self.arguments[1] != 0
    }

    pub fn decode_dpi_stages(&self) -> Result<(usize, Vec<(u16, u16)>), RazerReportError> {
        let declared_payload_len = self.data_size as usize;
        if declared_payload_len < 3 {
            return Err(RazerReportError::TruncatedDpiStagesPayload {
                required_bytes: 3,
                available: declared_payload_len,
            });
        }
        let active_stage = self.arguments[1] as usize;
        let count = self.arguments[2] as usize;
        if count == 0 {
            return Err(RazerValidationError::EmptyDpiStages.into());
        }
        if count > DeviceDescriptor::MAX_DPI_STAGES {
            return Err(RazerValidationError::TooManyDpiStages(count).into());
        }
        if active_stage < 1 || active_stage > count {
            return Err(RazerValidationError::InvalidActiveStage {
                stage: active_stage,
                stage_count: count,
            }
            .into());
        }
        let required_bytes = 3 + count * 7;
        if required_bytes > declared_payload_len {
            return Err(RazerReportError::TruncatedDpiStagesPayload {
                required_bytes,
                available: declared_payload_len,
            });
        }

        let mut stages = Vec::with_capacity(count);
        let mut offset = 4usize;
        for _ in 0..count {
            let x = u16::from_be_bytes([self.arguments[offset], self.arguments[offset + 1]]);
            let y = u16::from_be_bytes([self.arguments[offset + 2], self.arguments[offset + 3]]);
            ProfileValidator::validate_dpi(x)?;
            ProfileValidator::validate_dpi(y)?;
            stages.push((x, y));
            offset += 7;
        }
        Ok((active_stage, stages))
    }

    /// Formats the 90-byte wire report as space-separated hex pairs for live diagnostics.
    pub fn format_hex(&self) -> String {
        let bytes = self.to_bytes();
        let mut s = String::with_capacity(bytes.len() * 3);
        for (i, b) in bytes.iter().enumerate() {
            if i > 0 {
                s.push(' ');
            }
            use std::fmt::Write as _;
            let _ = write!(&mut s, "{b:02X}");
        }
        s
    }
}
