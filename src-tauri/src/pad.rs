#[cfg(windows)]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut std::ffi::c_void;
    fn GetProcAddress(module: *mut std::ffi::c_void, name: *const u8) -> *mut std::ffi::c_void;
}

#[cfg(windows)]
#[repr(C)]
#[allow(dead_code)]
struct XInputGamepad {
    buttons: u16,
    left_trigger: u8,
    right_trigger: u8,
    thumb_lx: i16,
    thumb_ly: i16,
    thumb_rx: i16,
    thumb_ry: i16,
}

#[cfg(windows)]
#[repr(C)]
#[allow(dead_code)]
struct XInputState {
    packet_number: u32,
    gamepad: XInputGamepad,
}

#[cfg(windows)]
type XInputGetStateFn = unsafe extern "system" fn(u32, *mut XInputState) -> u32;

pub fn connected_index() -> Option<u32> {
    #[cfg(windows)]
    {
        probe()
    }
    #[cfg(not(windows))]
    {
        None
    }
}

#[cfg(windows)]
fn probe() -> Option<u32> {
    unsafe {
        let wide: Vec<u16> = "xinput1_4.dll\0".encode_utf16().collect();
        let module = LoadLibraryW(wide.as_ptr());
        if module.is_null() {
            return None;
        }
        let get_state = GetProcAddress(module, b"XInputGetState\0".as_ptr());
        if get_state.is_null() {
            return None;
        }
        let get_state: XInputGetStateFn = std::mem::transmute(get_state);
        for index in 0..4 {
            let mut state = std::mem::zeroed();
            if get_state(index, &mut state) == 0 {
                return Some(index);
            }
        }
        None
    }
}
