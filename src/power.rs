#![allow(dead_code)]

const INVALID_HANDLE_VALUE: isize = -1;

const POWER_REQUEST_CONTEXT_VERSION: u32 = 0;
const POWER_REQUEST_CONTEXT_SIMPLE_STRING: u32 = 0x0000_0001;

const POWER_REQUEST_DISPLAY_REQUIRED: u32 = 0;
const POWER_REQUEST_SYSTEM_REQUIRED: u32 = 1;
const POWER_REQUEST_EXECUTION_REQUIRED: u32 = 3;

const ES_SYSTEM_REQUIRED: u32 = 0x0000_0001;
const ES_DISPLAY_REQUIRED: u32 = 0x0000_0002;
const ES_CONTINUOUS: u32 = 0x8000_0000;

/// Exact 32-byte Win32 REASON_CONTEXT layout on 64-bit Windows.
#[repr(C)]
struct ReasonContext {
    version: u32,
    flags: u32,
    reason_union: [usize; 3],
}

#[link(name = "kernel32")]
extern "system" {
    fn PowerCreateRequest(context: *const ReasonContext) -> isize;
    fn PowerSetRequest(power_request: isize, request_type: u32) -> i32;
    fn PowerClearRequest(power_request: isize, request_type: u32) -> i32;
    fn SetThreadExecutionState(es_flags: u32) -> u32;
    fn CloseHandle(handle: isize) -> i32;
}

pub struct PowerEngine {
    handle: isize,
    system_held: bool,
    exec_held: bool,
    display_held: bool,
}

impl PowerEngine {
    pub fn new() -> Self {
        let reason: Vec<u16> = "TopHop timed keep-awake is active"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();

        let ctx = ReasonContext {
            version: POWER_REQUEST_CONTEXT_VERSION,
            flags: POWER_REQUEST_CONTEXT_SIMPLE_STRING,
            reason_union: [reason.as_ptr() as usize, 0, 0],
        };

        let handle = unsafe { PowerCreateRequest(&ctx) };
        let valid_handle = if handle == INVALID_HANDLE_VALUE { 0 } else { handle };

        Self {
            handle: valid_handle,
            system_held: false,
            exec_held: false,
            display_held: false,
        }
    }

    pub fn apply(&mut self, active: bool, keep_display_awake: bool) {
        let want_system = active;
        let want_display = active && keep_display_awake;

        if self.handle != 0 {
            self.sync_request(POWER_REQUEST_SYSTEM_REQUIRED, want_system, |s| &mut s.system_held);
            self.sync_request(POWER_REQUEST_EXECUTION_REQUIRED, want_system, |s| &mut s.exec_held);
            self.sync_request(POWER_REQUEST_DISPLAY_REQUIRED, want_display, |s| &mut s.display_held);
        }

        let mut flags = ES_CONTINUOUS;
        if want_system {
            flags |= ES_SYSTEM_REQUIRED;
        }
        if want_display {
            flags |= ES_DISPLAY_REQUIRED;
        }
        unsafe {
            SetThreadExecutionState(flags);
        }
    }

    pub fn pulse_display_if_needed(&self, active: bool, keep_display_awake: bool) {
        if active && keep_display_awake {
            unsafe {
                SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED);
            }
        }
    }

    pub fn shutdown(&mut self) {
        self.apply(false, false);
        if self.handle != 0 {
            unsafe {
                CloseHandle(self.handle);
            }
            self.handle = 0;
        }
    }

    fn sync_request<F>(&mut self, req_type: u32, want: bool, field: F)
    where
        F: Fn(&mut Self) -> &mut bool,
    {
        let current = *field(self);
        if want == current {
            return;
        }
        unsafe {
            if want {
                if PowerSetRequest(self.handle, req_type) != 0 {
                    *field(self) = true;
                }
            } else {
                let _ = PowerClearRequest(self.handle, req_type);
                *field(self) = false;
            }
        }
    }
}

impl Drop for PowerEngine {
    fn drop(&mut self) {
        self.shutdown();
    }
}