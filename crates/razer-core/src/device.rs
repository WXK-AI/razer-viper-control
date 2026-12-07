/// Hardware descriptor and limits for Razer Viper V3 HyperSpeed (USB 1532:00B8).
pub struct DeviceDescriptor;

impl DeviceDescriptor {
    pub const VENDOR_ID: u16 = 0x1532;
    pub const PRODUCT_ID: u16 = 0x00B8;
    pub const DEVICE_KEY: &'static str = "1532:00B8";
    pub const PRODUCT_NAME: &'static str = "Razer Viper V3 HyperSpeed";

    pub const FEATURE_REPORT_LENGTH: usize = 90;
    pub const TRANSACTION_ID: u8 = 0x1F;
    pub const RESPONSE_WAIT_MS: u64 = 15;
    pub const RESPONSE_POLL_INTERVAL_MS: u64 = 15;
    pub const RESPONSE_DEADLINE_MS: u64 = 200;
    pub const MAX_COMMAND_RETRIES: usize = 5;

    pub const MIN_DPI: u16 = 100;
    pub const MAX_DPI: u16 = 30_000;
    pub const MAX_DPI_STAGES: usize = 5;

    pub const SUPPORTED_POLLING_RATES: [u16; 3] = [125, 500, 1000];

    pub const PRIMARY_USAGE_PAGE: u32 = 1;
    pub const PRIMARY_USAGE: u32 = 2;
}
