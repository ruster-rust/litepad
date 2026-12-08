#![allow(dead_code, non_snake_case, non_camel_case_types, clippy::upper_case_acronyms)]

use std::ffi::c_void;
use std::path::PathBuf;
use std::ptr;
use std::sync::atomic::{AtomicPtr, Ordering};

pub type BOOL = i32;
pub type DWORD = u32;
pub type WORD = u16;
pub type BYTE = u8;
pub type UINT = u32;
pub type INT = i32;
pub type LONG = i32;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type ATOM = u16;
pub type COLORREF = u32;

pub type HANDLE = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type HMODULE = *mut c_void;
pub type HWND = *mut c_void;
pub type HMENU = *mut c_void;
pub type HICON = *mut c_void;
pub type HCURSOR = *mut c_void;
pub type HBRUSH = *mut c_void;
pub type HFONT = *mut c_void;
pub type HDC = *mut c_void;
pub type HACCEL = *mut c_void;
pub type HGDIOBJ = *mut c_void;

pub type WNDPROC = unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT;

// Window class styles
pub const CS_HREDRAW: u32 = 0x0002;
pub const CS_VREDRAW: u32 = 0x0001;

// Window styles
pub const WS_OVERLAPPED: u32 = 0x0000_0000;
pub const WS_POPUP: u32 = 0x8000_0000;
pub const WS_CHILD: u32 = 0x4000_0000;
pub const WS_VISIBLE: u32 = 0x1000_0000;
pub const WS_CAPTION: u32 = 0x00C0_0000;
pub const WS_BORDER: u32 = 0x0080_0000;
pub const WS_SYSMENU: u32 = 0x0008_0000;
pub const WS_THICKFRAME: u32 = 0x0004_0000;
pub const WS_MINIMIZEBOX: u32 = 0x0002_0000;
pub const WS_MAXIMIZEBOX: u32 = 0x0001_0000;
pub const WS_VSCROLL: u32 = 0x0020_0000;
pub const WS_HSCROLL: u32 = 0x0010_0000;
pub const WS_TABSTOP: u32 = 0x0001_0000;
pub const WS_CLIPCHILDREN: u32 = 0x0200_0000;
pub const WS_OVERLAPPEDWINDOW: u32 =
    WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX;

// Extended window styles
pub const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
pub const WS_EX_CLIENTEDGE: u32 = 0x0000_0200;

// Edit control styles
pub const ES_LEFT: u32 = 0x0000;
pub const ES_MULTILINE: u32 = 0x0004;
pub const ES_AUTOVSCROLL: u32 = 0x0040;
pub const ES_AUTOHSCROLL: u32 = 0x0080;
pub const ES_NOHIDESEL: u32 = 0x0100;

// Button styles
pub const BS_PUSHBUTTON: u32 = 0x0000;
pub const BS_DEFPUSHBUTTON: u32 = 0x0001;
pub const BS_AUTOCHECKBOX: u32 = 0x0003;
pub const BM_GETCHECK: u32 = 0x00F0;
pub const BM_SETCHECK: u32 = 0x00F1;
pub const BST_UNCHECKED: usize = 0;
pub const BST_CHECKED: usize = 1;

// Static control styles
pub const SS_LEFT: u32 = 0x0000;
pub const SS_CENTERIMAGE: u32 = 0x0200;

// Window messages
pub const WM_CREATE: u32 = 0x0001;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_SIZE: u32 = 0x0005;
pub const WM_SETFOCUS: u32 = 0x0007;
pub const WM_CLOSE: u32 = 0x0010;
pub const WM_ERASEBKGND: u32 = 0x0014;
pub const WM_SETFONT: u32 = 0x0030;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_KEYUP: u32 = 0x0101;
pub const WM_CHAR: u32 = 0x0102;
pub const WM_COMMAND: u32 = 0x0111;
pub const WM_CTLCOLOREDIT: u32 = 0x0133;
pub const WM_CTLCOLORBTN: u32 = 0x0135;
pub const WM_CTLCOLORDLG: u32 = 0x0136;
pub const WM_CTLCOLORSTATIC: u32 = 0x0138;
pub const WM_LBUTTONUP: u32 = 0x0202;
pub const WM_MOUSEWHEEL: u32 = 0x020A;
pub const WM_DPICHANGED: u32 = 0x02E0;
pub const WM_CUT: u32 = 0x0300;
pub const WM_COPY: u32 = 0x0301;
pub const WM_PASTE: u32 = 0x0302;
pub const WM_CLEAR: u32 = 0x0303;
pub const WM_APP: u32 = 0x8000;

// Edit messages & notifications
pub const EM_GETSEL: u32 = 0x00B0;
pub const EM_SETSEL: u32 = 0x00B1;
pub const EM_SCROLLCARET: u32 = 0x00B7;
pub const EM_GETMODIFY: u32 = 0x00B8;
pub const EM_SETMODIFY: u32 = 0x00B9;
pub const EM_LINEINDEX: u32 = 0x00BB;
pub const EM_REPLACESEL: u32 = 0x00C2;
pub const EM_SETLIMITTEXT: u32 = 0x00C5;
pub const EM_UNDO: u32 = 0x00C7;
pub const EM_LINEFROMCHAR: u32 = 0x00C9;
pub const EM_SETMARGINS: u32 = 0x00D3;
pub const EC_LEFTMARGIN: usize = 0x0001;
pub const EC_RIGHTMARGIN: usize = 0x0002;
pub const EN_CHANGE: u16 = 0x0300;

// Standard dialog button IDs
pub const IDOK: u16 = 1;
pub const IDCANCEL: u16 = 2;

// Menu flags
pub const MF_STRING: u32 = 0x0000_0000;
pub const MF_SEPARATOR: u32 = 0x0000_0800;
pub const MF_POPUP: u32 = 0x0000_0010;
pub const MF_BYCOMMAND: u32 = 0x0000_0000;
pub const MF_UNCHECKED: u32 = 0x0000_0000;
pub const MF_CHECKED: u32 = 0x0000_0008;

// MessageBox flags & returns
pub const MB_OK: u32 = 0x0000_0000;
pub const MB_YESNOCANCEL: u32 = 0x0000_0003;
pub const MB_ICONERROR: u32 = 0x0000_0010;
pub const MB_ICONQUESTION: u32 = 0x0000_0020;
pub const MB_ICONINFORMATION: u32 = 0x0000_0040;
pub const IDYES: i32 = 6;
pub const IDNO: i32 = 7;

// ShowWindow / sizing
pub const SW_SHOW: i32 = 5;
pub const CW_USEDEFAULT: i32 = 0x8000_0000u32 as i32;

// WindowLongPtr indices
pub const GWLP_WNDPROC: i32 = -4;
pub const GWLP_USERDATA: i32 = -21;

// Cursors & colors
pub const IDC_ARROW: *const u16 = 32512 as *const u16;
pub const COLOR_WINDOW: usize = 5;
pub const COLOR_BTNFACE: usize = 15;
pub const TRANSPARENT: i32 = 1;
pub const OPAQUE: i32 = 2;

// Font constants
pub const FW_NORMAL: i32 = 400;
pub const DEFAULT_CHARSET: u32 = 1;
pub const OUT_DEFAULT_PRECIS: u32 = 0;
pub const CLIP_DEFAULT_PRECIS: u32 = 0;
pub const CLEARTYPE_QUALITY: u32 = 5;
pub const FIXED_PITCH: u32 = 1;
pub const FF_MODERN: u32 = 3 << 4;
pub const DEFAULT_PITCH: u32 = 0;
pub const FF_DONTCARE: u32 = 0;
pub const DEFAULT_GUI_FONT: i32 = 17;

// Accelerators & Virtual Keys
pub const FVIRTKEY: u8 = 0x01;
pub const FSHIFT: u8 = 0x04;
pub const FCONTROL: u8 = 0x08;
pub const FALT: u8 = 0x10;

pub const VK_BACK: usize = 0x08;
pub const VK_CONTROL: i32 = 0x11;
pub const VK_F3: u16 = 0x72;
pub const VK_OEM_PLUS: u16 = 0xBB;
pub const VK_OEM_MINUS: u16 = 0xBD;
pub const VK_NUMPAD0: u16 = 0x60;
pub const VK_ADD: u16 = 0x6B;
pub const VK_SUBTRACT: u16 = 0x6D;
pub const MK_CONTROL: usize = 0x0008;

// GetDeviceCaps
pub const LOGPIXELSY: i32 = 90;

// OPENFILENAME flags
pub const OFN_OVERWRITEPROMPT: u32 = 0x0000_0002;
pub const OFN_HIDEREADONLY: u32 = 0x0000_0004;
pub const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
pub const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;

// DWM dark mode attributes
const DWMWA_USE_IMMERSIVE_DARK_MODE_BEFORE_20H1: u32 = 19;
const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;

// DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2 = (DPI_AWARENESS_CONTEXT)-4
const DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2: isize = -4;

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct POINT {
    pub x: LONG,
    pub y: LONG,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RECT {
    pub left: LONG,
    pub top: LONG,
    pub right: LONG,
    pub bottom: LONG,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: UINT,
    pub w_param: WPARAM,
    pub l_param: LPARAM,
    pub time: DWORD,
    pub pt: POINT,
}

impl Default for MSG {
    fn default() -> Self {
        Self {
            hwnd: ptr::null_mut(),
            message: 0,
            w_param: 0,
            l_param: 0,
            time: 0,
            pt: POINT::default(),
        }
    }
}

#[repr(C)]
pub struct WNDCLASSEXW {
    pub cb_size: UINT,
    pub style: UINT,
    pub lpfn_wnd_proc: Option<WNDPROC>,
    pub cb_cls_extra: INT,
    pub cb_wnd_extra: INT,
    pub h_instance: HINSTANCE,
    pub h_icon: HICON,
    pub h_cursor: HCURSOR,
    pub hbr_background: HBRUSH,
    pub lpsz_menu_name: *const u16,
    pub lpsz_class_name: *const u16,
    pub h_icon_sm: HICON,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ACCEL {
    pub f_virt: BYTE,
    pub key: WORD,
    pub cmd: WORD,
}

#[repr(C)]
pub struct OPENFILENAMEW {
    pub l_struct_size: DWORD,
    pub hwnd_owner: HWND,
    pub h_instance: HINSTANCE,
    pub lpstr_filter: *const u16,
    pub lpstr_custom_filter: *mut u16,
    pub n_max_cust_filter: DWORD,
    pub n_filter_index: DWORD,
    pub lpstr_file: *mut u16,
    pub n_max_file: DWORD,
    pub lpstr_file_title: *mut u16,
    pub n_max_file_title: DWORD,
    pub lpstr_initial_dir: *const u16,
    pub lpstr_title: *const u16,
    pub flags: DWORD,
    pub n_file_offset: WORD,
    pub n_file_extension: WORD,
    pub lpstr_def_ext: *const u16,
    pub l_cust_data: LPARAM,
    pub lpfn_hook: *const c_void,
    pub lp_template_name: *const u16,
    pub pv_reserved: *mut c_void,
    pub dw_reserved: DWORD,
    pub flags_ex: DWORD,
}

#[inline]
pub const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

#[inline]
pub const fn loword(v: usize) -> u16 {
    (v & 0xFFFF) as u16
}

#[inline]
pub const fn hiword(v: usize) -> u16 {
    ((v >> 16) & 0xFFFF) as u16
}

#[inline]
pub const fn make_lparam(low: u16, high: u16) -> LPARAM {
    ((low as usize) | ((high as usize) << 16)) as LPARAM
}

pub fn to_wide(s: &str) -> Vec<u16> {
    let mut v: Vec<u16> = s.encode_utf16().collect();
    v.push(0);
    v
}

pub fn from_wide_nul(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len])
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(lp_module_name: *const u16) -> HMODULE;
    pub fn LoadLibraryW(lp_lib_file_name: *const u16) -> HMODULE;
    pub fn GetProcAddress(h_module: HMODULE, lp_proc_name: *const u8) -> *const c_void;
    pub fn GetCurrentProcess() -> HANDLE;
    pub fn SetProcessWorkingSetSize(
        h_process: HANDLE,
        dw_minimum_working_set_size: usize,
        dw_maximum_working_set_size: usize,
    ) -> BOOL;
}

#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassExW(lpwcx: *const WNDCLASSEXW) -> ATOM;
    pub fn CreateWindowExW(
        dw_ex_style: DWORD,
        lp_class_name: *const u16,
        lp_window_name: *const u16,
        dw_style: DWORD,
        x: INT,
        y: INT,
        n_width: INT,
        n_height: INT,
        h_wnd_parent: HWND,
        h_menu: HMENU,
        h_instance: HINSTANCE,
        lp_param: *mut c_void,
    ) -> HWND;
    pub fn DestroyWindow(h_wnd: HWND) -> BOOL;
    pub fn ShowWindow(h_wnd: HWND, n_cmd_show: INT) -> BOOL;
    pub fn UpdateWindow(h_wnd: HWND) -> BOOL;
    pub fn InvalidateRect(h_wnd: HWND, lp_rect: *const RECT, b_erase: BOOL) -> BOOL;
    pub fn MoveWindow(
        h_wnd: HWND,
        x: INT,
        y: INT,
        n_width: INT,
        n_height: INT,
        b_repaint: BOOL,
    ) -> BOOL;
    pub fn GetClientRect(h_wnd: HWND, lp_rect: *mut RECT) -> BOOL;
    pub fn FillRect(h_dc: HDC, lprc: *const RECT, hbr: HBRUSH) -> INT;
    pub fn GetWindowRect(h_wnd: HWND, lp_rect: *mut RECT) -> BOOL;
    pub fn SetFocus(h_wnd: HWND) -> HWND;
    pub fn GetActiveWindow() -> HWND;
    pub fn SetWindowTextW(h_wnd: HWND, lp_string: *const u16) -> BOOL;
    pub fn GetWindowTextLengthW(h_wnd: HWND) -> INT;
    pub fn GetWindowTextW(h_wnd: HWND, lp_string: *mut u16, n_max_count: INT) -> INT;

    pub fn GetMessageW(
        lp_msg: *mut MSG,
        h_wnd: HWND,
        w_msg_filter_min: UINT,
        w_msg_filter_max: UINT,
    ) -> BOOL;
    pub fn TranslateMessage(lp_msg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(lp_msg: *const MSG) -> LRESULT;
    pub fn PostQuitMessage(n_exit_code: INT);
    pub fn DefWindowProcW(h_wnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
    pub fn CallWindowProcW(
        lp_prev_wnd_func: WNDPROC,
        h_wnd: HWND,
        msg: UINT,
        w_param: WPARAM,
        l_param: LPARAM,
    ) -> LRESULT;
    pub fn SendMessageW(h_wnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
    pub fn PostMessageW(h_wnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> BOOL;
    pub fn IsDialogMessageW(h_dlg: HWND, lp_msg: *mut MSG) -> BOOL;

    pub fn CreateMenu() -> HMENU;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn AppendMenuW(
        h_menu: HMENU,
        u_flags: UINT,
        u_id_new_item: usize,
        lp_new_item: *const u16,
    ) -> BOOL;
    pub fn CheckMenuItem(h_menu: HMENU, u_id_check_item: UINT, u_check: UINT) -> DWORD;
    pub fn DrawMenuBar(h_wnd: HWND) -> BOOL;

    pub fn CreateAcceleratorTableW(paccel: *const ACCEL, c_accel: INT) -> HACCEL;
    pub fn DestroyAcceleratorTable(h_accel: HACCEL) -> BOOL;
    pub fn TranslateAcceleratorW(h_wnd: HWND, h_acc_table: HACCEL, lp_msg: *mut MSG) -> INT;

    pub fn LoadCursorW(h_instance: HINSTANCE, lp_cursor_name: *const u16) -> HCURSOR;
    pub fn MessageBoxW(
        h_wnd: HWND,
        lp_text: *const u16,
        lp_caption: *const u16,
        u_type: UINT,
    ) -> INT;
    pub fn MessageBeep(u_type: UINT) -> BOOL;
    pub fn GetKeyState(n_virt_key: INT) -> i16;
    pub fn GetDC(h_wnd: HWND) -> HDC;
    pub fn ReleaseDC(h_wnd: HWND, h_dc: HDC) -> INT;
    pub fn SetProcessDPIAware() -> BOOL;

    #[cfg(target_pointer_width = "64")]
    pub fn GetWindowLongPtrW(h_wnd: HWND, n_index: INT) -> isize;
    #[cfg(target_pointer_width = "64")]
    pub fn SetWindowLongPtrW(h_wnd: HWND, n_index: INT, dw_new_long: isize) -> isize;

    #[cfg(target_pointer_width = "32")]
    fn GetWindowLongW(h_wnd: HWND, n_index: INT) -> i32;
    #[cfg(target_pointer_width = "32")]
    fn SetWindowLongW(h_wnd: HWND, n_index: INT, dw_new_long: i32) -> i32;
}

#[cfg(target_pointer_width = "32")]
#[inline]
pub unsafe fn GetWindowLongPtrW(h_wnd: HWND, n_index: INT) -> isize {
    GetWindowLongW(h_wnd, n_index) as isize
}

#[cfg(target_pointer_width = "32")]
#[inline]
pub unsafe fn SetWindowLongPtrW(h_wnd: HWND, n_index: INT, dw_new_long: isize) -> isize {
    SetWindowLongW(h_wnd, n_index, dw_new_long as i32) as isize
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateFontW(
        c_height: INT,
        c_width: INT,
        c_escapement: INT,
        c_orientation: INT,
        c_weight: INT,
        b_italic: DWORD,
        b_underline: DWORD,
        b_strike_out: DWORD,
        i_char_set: DWORD,
        i_out_precision: DWORD,
        i_clip_precision: DWORD,
        i_quality: DWORD,
        i_pitch_and_family: DWORD,
        psz_face_name: *const u16,
    ) -> HFONT;
    pub fn CreateSolidBrush(color: COLORREF) -> HBRUSH;
    pub fn DeleteObject(ho: HGDIOBJ) -> BOOL;
    pub fn GetStockObject(i: INT) -> HGDIOBJ;
    pub fn SetTextColor(hdc: HDC, color: COLORREF) -> COLORREF;
    pub fn SetBkColor(hdc: HDC, color: COLORREF) -> COLORREF;
    pub fn SetBkMode(hdc: HDC, mode: INT) -> INT;
    pub fn GetDeviceCaps(hdc: HDC, index: INT) -> INT;
}

/// Enable Per-Monitor DPI Awareness v2 if available (Windows 10 1703+),
/// falling back to system DPI awareness without linking shcore.dll.
pub fn enable_dpi_awareness() {
    unsafe {
        let user32_name = to_wide("user32.dll");
        let h = GetModuleHandleW(user32_name.as_ptr());
        if !h.is_null() {
            let p = GetProcAddress(h, b"SetProcessDpiAwarenessContext\0".as_ptr());
            if !p.is_null() {
                let func: unsafe extern "system" fn(isize) -> BOOL = std::mem::transmute(p);
                if func(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) != 0 {
                    return;
                }
            }
        }
        SetProcessDPIAware();
    }
}

/// Get window DPI (uses GetDpiForWindow if present, else GDI LOGPIXELSY).
pub fn get_window_dpi(hwnd: HWND) -> i32 {
    unsafe {
        let user32_name = to_wide("user32.dll");
        let h = GetModuleHandleW(user32_name.as_ptr());
        if !h.is_null() {
            let p = GetProcAddress(h, b"GetDpiForWindow\0".as_ptr());
            if !p.is_null() {
                let func: unsafe extern "system" fn(HWND) -> UINT = std::mem::transmute(p);
                let dpi = func(hwnd);
                if dpi > 0 {
                    return dpi as i32;
                }
            }
        }
        let hdc = GetDC(hwnd);
        let dpi = if !hdc.is_null() {
            let d = GetDeviceCaps(hdc, LOGPIXELSY);
            ReleaseDC(hwnd, hdc);
            d
        } else {
            96
        };
        if dpi > 0 { dpi } else { 96 }
    }
}

/// Ask Windows to trim unused pages from the process working set.
/// Useful right after closing the heavy Explorer file dialog or freeing large buffers.
pub fn trim_working_set() {
    unsafe {
        SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}

/// Toggle immersive dark titlebar via dynamically loaded dwmapi.dll (zero startup overhead).
pub fn set_dark_titlebar(hwnd: HWND, dark: bool) {
    static DWM_MOD: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
    unsafe {
        let mut h = DWM_MOD.load(Ordering::Relaxed);
        if h.is_null() {
            let name = to_wide("dwmapi.dll");
            h = LoadLibraryW(name.as_ptr());
            if h.is_null() {
                return;
            }
            DWM_MOD.store(h, Ordering::Relaxed);
        }
        let p = GetProcAddress(h, b"DwmSetWindowAttribute\0".as_ptr());
        if p.is_null() {
            return;
        }
        let func: unsafe extern "system" fn(HWND, DWORD, *const c_void, DWORD) -> i32 =
            std::mem::transmute(p);
        let val: BOOL = if dark { 1 } else { 0 };
        let hr = func(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &val as *const BOOL as *const c_void,
            std::mem::size_of::<BOOL>() as DWORD,
        );
        if hr != 0 {
            let _ = func(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE_BEFORE_20H1,
                &val as *const BOOL as *const c_void,
                std::mem::size_of::<BOOL>() as DWORD,
            );
        }
    }
}

/// Dynamically load comdlg32.dll only when Open/Save As is requested so startup RAM stays tiny.
fn load_comdlg32() -> HMODULE {
    static COMDLG_MOD: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
    let h = COMDLG_MOD.load(Ordering::Relaxed);
    if !h.is_null() {
        return h;
    }
    unsafe {
        let name = to_wide("comdlg32.dll");
        let loaded = LoadLibraryW(name.as_ptr());
        if !loaded.is_null() {
            COMDLG_MOD.store(loaded, Ordering::Relaxed);
        }
        loaded
    }
}

pub fn file_dialog(hwnd: HWND, save: bool, initial_name: Option<&str>) -> Option<PathBuf> {
    let h = load_comdlg32();
    if h.is_null() {
        return None;
    }

    let proc_name: &[u8] = if save {
        b"GetSaveFileNameW\0"
    } else {
        b"GetOpenFileNameW\0"
    };

    unsafe {
        let p = GetProcAddress(h, proc_name.as_ptr());
        if p.is_null() {
            return None;
        }
        let func: unsafe extern "system" fn(*mut OPENFILENAMEW) -> BOOL = std::mem::transmute(p);

        // Filter: "Text Files (*.txt)\0*.txt\0All Files (*.*)\0*.*\0\0"
        let filter: Vec<u16> = "Text Files (*.txt)\0*.txt\0All Files (*.*)\0*.*\0\0"
            .encode_utf16()
            .collect();
        let def_ext = to_wide("txt");

        let mut file_buf = vec![0u16; 4096];
        if let Some(name) = initial_name {
            let wide: Vec<u16> = name.encode_utf16().collect();
            let copy_len = wide.len().min(file_buf.len() - 1);
            file_buf[..copy_len].copy_from_slice(&wide[..copy_len]);
        }

        let mut ofn = OPENFILENAMEW {
            l_struct_size: std::mem::size_of::<OPENFILENAMEW>() as DWORD,
            hwnd_owner: hwnd,
            h_instance: ptr::null_mut(),
            lpstr_filter: filter.as_ptr(),
            lpstr_custom_filter: ptr::null_mut(),
            n_max_cust_filter: 0,
            n_filter_index: 1,
            lpstr_file: file_buf.as_mut_ptr(),
            n_max_file: file_buf.len() as DWORD,
            lpstr_file_title: ptr::null_mut(),
            n_max_file_title: 0,
            lpstr_initial_dir: ptr::null(),
            lpstr_title: ptr::null(),
            flags: if save {
                OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_HIDEREADONLY
            } else {
                OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_HIDEREADONLY
            },
            n_file_offset: 0,
            n_file_extension: 0,
            lpstr_def_ext: def_ext.as_ptr(),
            l_cust_data: 0,
            lpfn_hook: ptr::null(),
            lp_template_name: ptr::null(),
            pv_reserved: ptr::null_mut(),
            dw_reserved: 0,
            flags_ex: 0,
        };

        let ok = func(&mut ofn);
        // Reclaim transient pages allocated by Explorer common file dialog
        trim_working_set();

        if ok != 0 {
            let path = from_wide_nul(&file_buf);
            if !path.is_empty() {
                return Some(PathBuf::from(path));
            }
        }
        None
    }
}
