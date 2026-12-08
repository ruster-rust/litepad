use std::ffi::c_void;
use std::ptr;

use crate::win32::*;

pub const WM_APP_FIND_ACTION: u32 = WM_APP + 1;
pub const FIND_ACT_NEXT: usize = 1;
pub const FIND_ACT_REPLACE: usize = 2;
pub const FIND_ACT_REPLACE_ALL: usize = 3;
pub const FIND_ACT_CLOSED: usize = 4;

const IDC_FIND_EDIT: usize = 201;
const IDC_REPLACE_EDIT: usize = 202;
const IDC_MATCH_CASE: usize = 203;
const IDC_BTN_FIND: usize = IDOK as usize;
const IDC_BTN_REPLACE: usize = 204;
const IDC_BTN_REPLACE_ALL: usize = 205;

const FIND_CLASS_NAME: &str = "RustNotepadFindDlg";

pub struct FindState {
    pub hwnd: HWND,
    pub owner: HWND,
    pub replace_mode: bool,
    pub dark_mode: bool,
    pub find_text: String,
    pub replace_text: String,
    pub match_case: bool,
    find_edit: HWND,
    replace_edit: HWND,
    case_check: HWND,
    font: HFONT,
    dark_bg: HBRUSH,
    dark_edit_bg: HBRUSH,
}

impl FindState {
    pub fn new(owner: HWND) -> Self {
        Self {
            hwnd: ptr::null_mut(),
            owner,
            replace_mode: false,
            dark_mode: false,
            find_text: String::new(),
            replace_text: String::new(),
            match_case: false,
            find_edit: ptr::null_mut(),
            replace_edit: ptr::null_mut(),
            case_check: ptr::null_mut(),
            font: ptr::null_mut(),
            dark_bg: ptr::null_mut(),
            dark_edit_bg: ptr::null_mut(),
        }
    }

    pub fn open(&mut self, hinstance: HINSTANCE, replace_mode: bool, dark_mode: bool) {
        self.dark_mode = dark_mode;
        if !self.hwnd.is_null() {
            if self.replace_mode == replace_mode {
                unsafe {
                    ShowWindow(self.hwnd, SW_SHOW);
                    SetFocus(self.find_edit);
                    SendMessageW(self.find_edit, EM_SETSEL, 0, -1);
                }
                return;
            }
            self.close();
        }

        self.replace_mode = replace_mode;
        register_find_class(hinstance);

        let dpi = get_window_dpi(self.owner);
        let s = |v: i32| (v * dpi + 48) / 96;

        let win_w = s(390);
        let win_h = if replace_mode { s(156) } else { s(118) };

        let mut owner_rc = RECT::default();
        unsafe { GetWindowRect(self.owner, &mut owner_rc) };
        let x = owner_rc.left + ((owner_rc.right - owner_rc.left - win_w) / 2).max(20);
        let y = owner_rc.top + s(70);

        let class_w = to_wide(FIND_CLASS_NAME);
        let title_w = to_wide(if replace_mode { "Replace" } else { "Find" });

        let state_ptr = self as *mut FindState as *mut c_void;
        unsafe {
            let hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                class_w.as_ptr(),
                title_w.as_ptr(),
                WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
                x,
                y,
                win_w,
                win_h,
                self.owner,
                ptr::null_mut(),
                hinstance,
                ptr::null_mut(),
            );
            if hwnd.is_null() {
                return;
            }
            self.hwnd = hwnd;
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);

            // UI font (Segoe UI, DPI-scaled)
            let face = to_wide("Segoe UI");
            self.font = CreateFontW(
                -((9 * dpi + 36) / 72),
                0,
                0,
                0,
                FW_NORMAL,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                CLEARTYPE_QUALITY,
                DEFAULT_PITCH | FF_DONTCARE,
                face.as_ptr(),
            );
            if self.dark_bg.is_null() {
                self.dark_bg = CreateSolidBrush(rgb(32, 32, 32));
            }
            if self.dark_edit_bg.is_null() {
                self.dark_edit_bg = CreateSolidBrush(rgb(45, 45, 45));
            }

            let static_cls = to_wide("STATIC");
            let edit_cls = to_wide("EDIT");
            let btn_cls = to_wide("BUTTON");

            // Row 1: Find what
            let lbl1 = to_wide("Find:");
            let h_lbl1 = CreateWindowExW(
                0,
                static_cls.as_ptr(),
                lbl1.as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT | SS_CENTERIMAGE,
                s(12),
                s(12),
                s(56),
                s(24),
                hwnd,
                ptr::null_mut(),
                hinstance,
                ptr::null_mut(),
            );
            let init_find = to_wide(&self.find_text);
            self.find_edit = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                edit_cls.as_ptr(),
                init_find.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_LEFT | ES_AUTOHSCROLL,
                s(72),
                s(12),
                s(200),
                s(24),
                hwnd,
                IDC_FIND_EDIT as HMENU,
                hinstance,
                ptr::null_mut(),
            );
            let btn_find_txt = to_wide("Find Next");
            let h_btn_find = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                btn_find_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_DEFPUSHBUTTON,
                s(280),
                s(11),
                s(84),
                s(26),
                hwnd,
                IDC_BTN_FIND as HMENU,
                hinstance,
                ptr::null_mut(),
            );

            apply_font(h_lbl1, self.font);
            apply_font(self.find_edit, self.font);
            apply_font(h_btn_find, self.font);

            let check_y = if replace_mode {
                let lbl2 = to_wide("Replace:");
                let h_lbl2 = CreateWindowExW(
                    0,
                    static_cls.as_ptr(),
                    lbl2.as_ptr(),
                    WS_CHILD | WS_VISIBLE | SS_LEFT | SS_CENTERIMAGE,
                    s(12),
                    s(44),
                    s(56),
                    s(24),
                    hwnd,
                    ptr::null_mut(),
                    hinstance,
                    ptr::null_mut(),
                );
                let init_rep = to_wide(&self.replace_text);
                self.replace_edit = CreateWindowExW(
                    WS_EX_CLIENTEDGE,
                    edit_cls.as_ptr(),
                    init_rep.as_ptr(),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_LEFT | ES_AUTOHSCROLL,
                    s(72),
                    s(44),
                    s(200),
                    s(24),
                    hwnd,
                    IDC_REPLACE_EDIT as HMENU,
                    hinstance,
                    ptr::null_mut(),
                );
                let btn_rep_txt = to_wide("Replace");
                let h_btn_rep = CreateWindowExW(
                    0,
                    btn_cls.as_ptr(),
                    btn_rep_txt.as_ptr(),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                    s(280),
                    s(43),
                    s(84),
                    s(26),
                    hwnd,
                    IDC_BTN_REPLACE as HMENU,
                    hinstance,
                    ptr::null_mut(),
                );
                let btn_all_txt = to_wide("Replace All");
                let h_btn_all = CreateWindowExW(
                    0,
                    btn_cls.as_ptr(),
                    btn_all_txt.as_ptr(),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                    s(280),
                    s(75),
                    s(84),
                    s(26),
                    hwnd,
                    IDC_BTN_REPLACE_ALL as HMENU,
                    hinstance,
                    ptr::null_mut(),
                );

                apply_font(h_lbl2, self.font);
                apply_font(self.replace_edit, self.font);
                apply_font(h_btn_rep, self.font);
                apply_font(h_btn_all, self.font);
                s(78)
            } else {
                self.replace_edit = ptr::null_mut();
                s(48)
            };

            let chk_txt = to_wide("Match case");
            self.case_check = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                chk_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX,
                s(72),
                check_y,
                s(110),
                s(22),
                hwnd,
                IDC_MATCH_CASE as HMENU,
                hinstance,
                ptr::null_mut(),
            );
            apply_font(self.case_check, self.font);
            SendMessageW(
                self.case_check,
                BM_SETCHECK,
                if self.match_case {
                    BST_CHECKED
                } else {
                    BST_UNCHECKED
                },
                0,
            );

            if self.dark_mode {
                set_dark_titlebar(hwnd, true);
            }

            SetFocus(self.find_edit);
            SendMessageW(self.find_edit, EM_SETSEL, 0, -1);
            InvalidateRect(hwnd, ptr::null(), 1);
        }
    }

    pub fn set_dark_mode(&mut self, dark: bool) {
        self.dark_mode = dark;
        if !self.hwnd.is_null() {
            set_dark_titlebar(self.hwnd, dark);
            unsafe {
                InvalidateRect(self.hwnd, ptr::null(), 1);
            }
        }
    }

    pub fn close(&mut self) {
        if !self.hwnd.is_null() {
            unsafe {
                DestroyWindow(self.hwnd);
            }
        }
    }

    pub fn sync_from_controls(&mut self) {
        if !self.find_edit.is_null() {
            self.find_text = read_window_string(self.find_edit);
        }
        if !self.replace_edit.is_null() {
            self.replace_text = read_window_string(self.replace_edit);
        }
        if !self.case_check.is_null() {
            unsafe {
                self.match_case = SendMessageW(self.case_check, BM_GETCHECK, 0, 0) as usize
                    == BST_CHECKED;
            }
        }
    }

    pub fn cleanup_gdi(&mut self) {
        unsafe {
            if !self.font.is_null() {
                DeleteObject(self.font);
                self.font = ptr::null_mut();
            }
            if !self.dark_bg.is_null() {
                DeleteObject(self.dark_bg);
                self.dark_bg = ptr::null_mut();
            }
            if !self.dark_edit_bg.is_null() {
                DeleteObject(self.dark_edit_bg);
                self.dark_edit_bg = ptr::null_mut();
            }
        }
    }
}

fn apply_font(hwnd: HWND, font: HFONT) {
    if !hwnd.is_null() && !font.is_null() {
        unsafe {
            SendMessageW(hwnd, WM_SETFONT, font as WPARAM, 1);
        }
    }
}

fn read_window_string(hwnd: HWND) -> String {
    unsafe {
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; (len + 1) as usize];
        let written = GetWindowTextW(hwnd, buf.as_mut_ptr(), len + 1);
        String::from_utf16_lossy(&buf[..written.max(0) as usize])
    }
}

fn register_find_class(hinstance: HINSTANCE) {
    use std::sync::Once;
    static REG: Once = Once::new();
    REG.call_once(|| {
        let cls = to_wide(FIND_CLASS_NAME);
        unsafe {
            let wc = WNDCLASSEXW {
                cb_size: std::mem::size_of::<WNDCLASSEXW>() as UINT,
                style: CS_HREDRAW | CS_VREDRAW,
                lpfn_wnd_proc: Some(find_wnd_proc),
                cb_cls_extra: 0,
                cb_wnd_extra: 0,
                h_instance: hinstance,
                h_icon: ptr::null_mut(),
                h_cursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
                hbr_background: (COLOR_BTNFACE + 1) as HBRUSH,
                lpsz_menu_name: ptr::null(),
                lpsz_class_name: cls.as_ptr(),
                h_icon_sm: ptr::null_mut(),
            };
            RegisterClassExW(&wc);
        }
    });
}

unsafe extern "system" fn find_wnd_proc(
    hwnd: HWND,
    msg: UINT,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut FindState;

    match msg {
        WM_COMMAND => {
            let id = loword(w_param) as usize;
            if !state_ptr.is_null() {
                let state = &mut *state_ptr;
                match id {
                    IDC_BTN_FIND => {
                        state.sync_from_controls();
                        SendMessageW(state.owner, WM_APP_FIND_ACTION, FIND_ACT_NEXT, 0);
                        return 0;
                    }
                    IDC_BTN_REPLACE => {
                        state.sync_from_controls();
                        SendMessageW(state.owner, WM_APP_FIND_ACTION, FIND_ACT_REPLACE, 0);
                        return 0;
                    }
                    IDC_BTN_REPLACE_ALL => {
                        state.sync_from_controls();
                        SendMessageW(state.owner, WM_APP_FIND_ACTION, FIND_ACT_REPLACE_ALL, 0);
                        return 0;
                    }
                    x if x == IDCANCEL as usize => {
                        DestroyWindow(hwnd);
                        return 0;
                    }
                    _ => {}
                }
            }
        }
        WM_ERASEBKGND => {
            if !state_ptr.is_null() {
                let state = &*state_ptr;
                if state.dark_mode && !state.dark_bg.is_null() {
                    let mut rc = RECT::default();
                    GetClientRect(hwnd, &mut rc);
                    FillRect(w_param as HDC, &rc, state.dark_bg);
                    return 1;
                }
            }
        }
        WM_CTLCOLORDLG | WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
            if !state_ptr.is_null() {
                let state = &*state_ptr;
                if state.dark_mode && !state.dark_bg.is_null() {
                    let hdc = w_param as HDC;
                    SetTextColor(hdc, rgb(230, 230, 230));
                    SetBkColor(hdc, rgb(32, 32, 32));
                    return state.dark_bg as LRESULT;
                }
            }
        }
        WM_CTLCOLOREDIT => {
            if !state_ptr.is_null() {
                let state = &*state_ptr;
                if state.dark_mode && !state.dark_edit_bg.is_null() {
                    let hdc = w_param as HDC;
                    SetTextColor(hdc, rgb(240, 240, 240));
                    SetBkColor(hdc, rgb(45, 45, 45));
                    return state.dark_edit_bg as LRESULT;
                }
            }
        }
        WM_CLOSE => {
            DestroyWindow(hwnd);
            return 0;
        }
        WM_DESTROY => {
            if !state_ptr.is_null() {
                let state = &mut *state_ptr;
                state.sync_from_controls();
                state.hwnd = ptr::null_mut();
                state.find_edit = ptr::null_mut();
                state.replace_edit = ptr::null_mut();
                state.case_check = ptr::null_mut();
                if !state.font.is_null() {
                    DeleteObject(state.font);
                    state.font = ptr::null_mut();
                }
                PostMessageW(state.owner, WM_APP_FIND_ACTION, FIND_ACT_CLOSED, 0);
            }
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, w_param, l_param)
}

#[inline]
fn fold_u16(u: u16) -> u16 {
    if u < 128 {
        if (b'A' as u16..=b'Z' as u16).contains(&u) {
            u + 32
        } else {
            u
        }
    } else if let Some(ch) = char::from_u32(u as u32) {
        let mut lower = ch.to_lowercase();
        if let (Some(first), None) = (lower.next(), lower.next()) {
            let code = first as u32;
            if code <= 0xFFFF {
                return code as u16;
            }
        }
        u
    } else {
        u
    }
}

#[inline]
pub fn slice_eq_utf16(a: &[u16], b: &[u16], match_case: bool) -> bool {
    if a.len() != b.len() {
        return false;
    }
    if match_case {
        a == b
    } else {
        a.iter().zip(b.iter()).all(|(&x, &y)| fold_u16(x) == fold_u16(y))
    }
}

/// Find `needle` in `haystack` starting at UTF-16 offset `start_from`, wrapping around once.
pub fn find_next_utf16(
    haystack: &[u16],
    needle: &[u16],
    start_from: usize,
    match_case: bool,
) -> Option<(usize, usize)> {
    let nlen = needle.len();
    if nlen == 0 || nlen > haystack.len() {
        return None;
    }
    let last_start = haystack.len() - nlen;
    let start = start_from.min(haystack.len());

    // Search forward from `start`
    if start <= last_start {
        for i in start..=last_start {
            if slice_eq_utf16(&haystack[i..i + nlen], needle, match_case) {
                return Some((i, i + nlen));
            }
        }
    }
    // Wrap around from beginning up to `start`
    let wrap_end = start.min(last_start + 1);
    for i in 0..wrap_end {
        if slice_eq_utf16(&haystack[i..i + nlen], needle, match_case) {
            return Some((i, i + nlen));
        }
    }
    None
}

/// Replace all occurrences of `needle` with `replacement` in `haystack`.
/// Returns `(new_nul_terminated_utf16, replacement_count)`.
pub fn replace_all_utf16(
    haystack: &[u16],
    needle: &[u16],
    replacement: &[u16],
    match_case: bool,
) -> (Vec<u16>, usize) {
    let nlen = needle.len();
    if nlen == 0 || nlen > haystack.len() {
        return (Vec::new(), 0);
    }
    let mut out = Vec::with_capacity(haystack.len() + 1);
    let mut count = 0usize;
    let mut i = 0usize;
    while i + nlen <= haystack.len() {
        if slice_eq_utf16(&haystack[i..i + nlen], needle, match_case) {
            out.extend_from_slice(replacement);
            i += nlen;
            count += 1;
        } else {
            out.push(haystack[i]);
            i += 1;
        }
    }
    if i < haystack.len() {
        out.extend_from_slice(&haystack[i..]);
    }
    out.push(0);
    (out, count)
}
