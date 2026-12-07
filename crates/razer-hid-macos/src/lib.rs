use razer_core::{
    DeviceDescriptor, MockTransport, MockViperDevice, RazerCommandClient, RazerCommandError,
    RazerReport, RazerTransport,
};
#[cfg(target_os = "macos")]
use std::sync::Arc;

#[cfg(target_os = "macos")]
pub mod macos_iokit {
    use core::ffi::{c_char, c_void};
    use razer_core::{DeviceDescriptor, RazerCommandError, RazerReport, RazerReportStatus};
    use std::ptr::{null, null_mut};
    use std::sync::Mutex;
    use std::thread;
    use std::time::Duration;

    pub type CFIndex = isize;
    pub type CFAllocatorRef = *const c_void;
    pub type CFTypeRef = *const c_void;
    pub type CFDictionaryRef = *const c_void;
    pub type CFMutableDictionaryRef = *mut c_void;
    pub type CFStringRef = *const c_void;
    pub type CFNumberRef = *const c_void;
    pub type CFSetRef = *const c_void;
    pub type IOReturn = i32;
    pub type IOHIDManagerRef = *mut c_void;
    pub type IOHIDDeviceRef = *mut c_void;
    pub type IOHIDReportType = u32;

    pub const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;
    pub const K_CF_NUMBER_SINT32_TYPE: CFIndex = 3;
    pub const K_IO_HID_REPORT_TYPE_FEATURE: IOHIDReportType = 2;
    pub const K_IO_RETURN_SUCCESS: IOReturn = 0;

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        pub fn CFDictionaryCreateMutable(
            allocator: CFAllocatorRef,
            capacity: CFIndex,
            key_callbacks: *const c_void,
            value_callbacks: *const c_void,
        ) -> CFMutableDictionaryRef;
        pub fn CFDictionarySetValue(
            the_dict: CFMutableDictionaryRef,
            key: *const c_void,
            value: *const c_void,
        );
        pub fn CFStringCreateWithCString(
            alloc: CFAllocatorRef,
            c_str: *const c_char,
            encoding: u32,
        ) -> CFStringRef;
        pub fn CFNumberCreate(
            allocator: CFAllocatorRef,
            the_type: CFIndex,
            value_ptr: *const c_void,
        ) -> CFNumberRef;
        pub fn CFNumberGetValue(
            number: CFNumberRef,
            the_type: CFIndex,
            value_ptr: *mut c_void,
        ) -> bool;
        pub fn CFSetGetCount(the_set: CFSetRef) -> CFIndex;
        pub fn CFSetGetValues(the_set: CFSetRef, values: *mut *const c_void);
        pub fn CFRelease(cf: CFTypeRef);
        pub fn CFRetain(cf: CFTypeRef) -> CFTypeRef;
        pub static kCFTypeDictionaryKeyCallBacks: c_void;
        pub static kCFTypeDictionaryValueCallBacks: c_void;
    }

    #[link(name = "IOKit", kind = "framework")]
    unsafe extern "C" {
        pub fn IOHIDManagerCreate(allocator: CFAllocatorRef, options: u32) -> IOHIDManagerRef;
        pub fn IOHIDManagerSetDeviceMatching(manager: IOHIDManagerRef, matching: CFDictionaryRef);
        pub fn IOHIDManagerOpen(manager: IOHIDManagerRef, options: u32) -> IOReturn;
        pub fn IOHIDManagerClose(manager: IOHIDManagerRef, options: u32) -> IOReturn;
        pub fn IOHIDManagerCopyDevices(manager: IOHIDManagerRef) -> CFSetRef;
        pub fn IOHIDDeviceGetProperty(device: IOHIDDeviceRef, key: CFStringRef) -> CFTypeRef;
        pub fn IOHIDDeviceOpen(device: IOHIDDeviceRef, options: u32) -> IOReturn;
        pub fn IOHIDDeviceSetReport(
            device: IOHIDDeviceRef,
            report_type: IOHIDReportType,
            report_id: CFIndex,
            report: *const u8,
            report_length: CFIndex,
        ) -> IOReturn;
        pub fn IOHIDDeviceGetReport(
            device: IOHIDDeviceRef,
            report_type: IOHIDReportType,
            report_id: CFIndex,
            report: *mut u8,
            p_report_length: *mut CFIndex,
        ) -> IOReturn;
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        pub fn CGPreflightListenEventAccess() -> bool;
        pub fn CGRequestListenEventAccess() -> bool;
        pub fn CGPreflightPostEventAccess() -> bool;
        pub fn CGRequestPostEventAccess() -> bool;
    }

    pub struct MacOsPermissionSnapshot {
        pub input_monitoring: bool,
        pub accessibility_post: bool,
    }

    pub fn query_permissions() -> MacOsPermissionSnapshot {
        // Safety: CoreGraphics preflight functions take no pointers and return booleans.
        unsafe {
            MacOsPermissionSnapshot {
                input_monitoring: CGPreflightListenEventAccess(),
                accessibility_post: CGPreflightPostEventAccess(),
            }
        }
    }

    /// Live IOKit HID handle to a connected Razer Viper V3 HyperSpeed (1532:00B8).
    pub struct IOKitViperSession {
        manager: IOHIDManagerRef,
        device: IOHIDDeviceRef,
        io_lock: Mutex<()>,
    }

    // Safety: HID operations are serialized under `io_lock`.
    unsafe impl Send for IOKitViperSession {}
    unsafe impl Sync for IOKitViperSession {}

    impl Drop for IOKitViperSession {
        fn drop(&mut self) {
            unsafe {
                if !self.device.is_null() {
                    CFRelease(self.device);
                }
                if !self.manager.is_null() {
                    IOHIDManagerClose(self.manager, 0);
                    CFRelease(self.manager);
                }
            }
        }
    }

    impl IOKitViperSession {
        pub fn open_first_matching() -> Option<Self> {
            unsafe {
                let manager = IOHIDManagerCreate(null(), 0);
                if manager.is_null() {
                    return None;
                }
                let dict = CFDictionaryCreateMutable(
                    null(),
                    2,
                    &kCFTypeDictionaryKeyCallBacks as *const _ as *const c_void,
                    &kCFTypeDictionaryValueCallBacks as *const _ as *const c_void,
                );
                let vid_key = CFStringCreateWithCString(
                    null(),
                    c"VendorID".as_ptr(),
                    K_CF_STRING_ENCODING_UTF8,
                );
                let pid_key = CFStringCreateWithCString(
                    null(),
                    c"ProductID".as_ptr(),
                    K_CF_STRING_ENCODING_UTF8,
                );
                let vid_val: i32 = DeviceDescriptor::VENDOR_ID as i32;
                let pid_val: i32 = DeviceDescriptor::PRODUCT_ID as i32;
                let vid_num = CFNumberCreate(
                    null(),
                    K_CF_NUMBER_SINT32_TYPE,
                    &vid_val as *const _ as *const c_void,
                );
                let pid_num = CFNumberCreate(
                    null(),
                    K_CF_NUMBER_SINT32_TYPE,
                    &pid_val as *const _ as *const c_void,
                );
                CFDictionarySetValue(dict, vid_key, vid_num);
                CFDictionarySetValue(dict, pid_key, pid_num);
                IOHIDManagerSetDeviceMatching(manager, dict);
                CFRelease(vid_key);
                CFRelease(pid_key);
                CFRelease(vid_num);
                CFRelease(pid_num);
                CFRelease(dict);

                if IOHIDManagerOpen(manager, 0) != K_IO_RETURN_SUCCESS {
                    CFRelease(manager);
                    return None;
                }

                let set = IOHIDManagerCopyDevices(manager);
                if set.is_null() {
                    IOHIDManagerClose(manager, 0);
                    CFRelease(manager);
                    return None;
                }
                let count = CFSetGetCount(set);
                if count <= 0 {
                    CFRelease(set);
                    IOHIDManagerClose(manager, 0);
                    CFRelease(manager);
                    return None;
                }
                let mut devs = vec![null::<c_void>(); count as usize];
                CFSetGetValues(set, devs.as_mut_ptr());

                let report_key = CFStringCreateWithCString(
                    null(),
                    c"MaxFeatureReportSize".as_ptr(),
                    K_CF_STRING_ENCODING_UTF8,
                );
                let mut chosen: IOHIDDeviceRef = null_mut();
                for dev_ptr in devs {
                    let dev = dev_ptr as IOHIDDeviceRef;
                    let prop = IOHIDDeviceGetProperty(dev, report_key);
                    let mut size: i32 = 0;
                    if !prop.is_null()
                        && CFNumberGetValue(
                            prop as CFNumberRef,
                            K_CF_NUMBER_SINT32_TYPE,
                            &mut size as *mut _ as *mut c_void,
                        )
                        && size >= DeviceDescriptor::FEATURE_REPORT_LENGTH as i32
                        && IOHIDDeviceOpen(dev, 0) == K_IO_RETURN_SUCCESS
                    {
                        CFRetain(dev);
                        chosen = dev;
                        break;
                    }
                }
                CFRelease(report_key);
                CFRelease(set);

                if chosen.is_null() {
                    IOHIDManagerClose(manager, 0);
                    CFRelease(manager);
                    None
                } else {
                    Some(Self {
                        manager,
                        device: chosen,
                        io_lock: Mutex::new(()),
                    })
                }
            }
        }

        pub fn send_and_receive(&self, request: RazerReport) -> Result<RazerReport, RazerCommandError> {
            let _guard = self
                .io_lock
                .lock()
                .map_err(|_| RazerCommandError::Transport("IOKit lock poisoned".into()))?;
            let tx = request.to_bytes();
            let set_rc = unsafe {
                IOHIDDeviceSetReport(
                    self.device,
                    K_IO_HID_REPORT_TYPE_FEATURE,
                    0,
                    tx.as_ptr(),
                    tx.len() as CFIndex,
                )
            };
            if set_rc != K_IO_RETURN_SUCCESS {
                return Err(RazerCommandError::Transport(format!(
                    "IOHIDDeviceSetReport failed: {set_rc:#x}"
                )));
            }

            for attempt in 0..DeviceDescriptor::MAX_COMMAND_RETRIES {
                let wait_ms = if attempt == 0 {
                    DeviceDescriptor::RESPONSE_WAIT_MS
                } else {
                    DeviceDescriptor::RESPONSE_POLL_INTERVAL_MS
                };
                thread::sleep(Duration::from_millis(wait_ms));
                let mut rx = [0u8; DeviceDescriptor::FEATURE_REPORT_LENGTH];
                let mut rx_len = rx.len() as CFIndex;
                let get_rc = unsafe {
                    IOHIDDeviceGetReport(
                        self.device,
                        K_IO_HID_REPORT_TYPE_FEATURE,
                        0,
                        rx.as_mut_ptr(),
                        &mut rx_len,
                    )
                };
                if get_rc != K_IO_RETURN_SUCCESS {
                    return Err(RazerCommandError::Transport(format!(
                        "IOHIDDeviceGetReport failed: {get_rc:#x}"
                    )));
                }
                let parsed = RazerReport::from_bytes(&rx[..rx_len as usize])?;
                if parsed.response_status() != Some(RazerReportStatus::Busy)
                    && parsed.response_status() != Some(RazerReportStatus::NewCommand)
                {
                    return Ok(parsed);
                }
            }
            Err(RazerCommandError::BusyTimeout)
        }
    }
}

/// Unified transport backend: uses live macOS IOKit HID when plugged in on macOS,
/// or seamlessly falls back to the deterministic Viper V3 HyperSpeed simulator.
#[derive(Clone)]
pub enum ViperTransportBackend {
    #[cfg(target_os = "macos")]
    LiveMacOs(Arc<macos_iokit::IOKitViperSession>),
    Simulator(MockTransport),
}

impl Default for ViperTransportBackend {
    fn default() -> Self {
        Self::open_best_available()
    }
}

impl ViperTransportBackend {
    pub fn open_best_available() -> Self {
        #[cfg(target_os = "macos")]
        {
            if let Some(session) = macos_iokit::IOKitViperSession::open_first_matching() {
                return Self::LiveMacOs(Arc::new(session));
            }
        }
        Self::new_simulator()
    }

    pub fn new_simulator() -> Self {
        Self::Simulator(MockTransport::new(MockViperDevice::default()))
    }

    pub fn is_live_hardware(&self) -> bool {
        #[cfg(target_os = "macos")]
        if matches!(self, Self::LiveMacOs(_)) {
            return true;
        }
        false
    }

    pub fn backend_name(&self) -> &'static str {
        #[cfg(target_os = "macos")]
        {
            if matches!(self, Self::LiveMacOs(_)) {
                return "macOS IOKit Live HID (1532:00B8)";
            }
            "macOS Simulator Fallback (no mouse attached)"
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = DeviceDescriptor::VENDOR_ID;
            "Simulator HID Backend (non-macOS)"
        }
    }

    pub fn command_client(&self) -> RazerCommandClient<Self> {
        RazerCommandClient::new(self.clone())
    }
}

impl RazerTransport for ViperTransportBackend {
    fn is_connected(&self) -> bool {
        match self {
            #[cfg(target_os = "macos")]
            Self::LiveMacOs(_) => true,
            Self::Simulator(m) => m.is_connected(),
        }
    }

    fn send_and_receive(&self, request: RazerReport) -> Result<RazerReport, RazerCommandError> {
        match self {
            #[cfg(target_os = "macos")]
            Self::LiveMacOs(session) => session.send_and_receive(request),
            Self::Simulator(m) => m.send_and_receive(request),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulator_backend_reads_viper_state() {
        let backend = ViperTransportBackend::new_simulator();
        assert!(backend.is_connected());
        let state = backend.command_client().read_state().unwrap();
        assert_eq!(state.dpi_x, Some(1600));
        assert_eq!(state.polling_rate_hz, Some(1000));
    }
}
