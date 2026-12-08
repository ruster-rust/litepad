#![windows_subsystem = "windows"]

mod find;
mod io;
mod win32;

use std::path::{Path, PathBuf};
use std::ptr;

use find::{
    find_next_utf16, replace_all_utf16, slice_eq_utf16, FindState, FIND_ACT_CLOSED, FIND_ACT_NEXT,
    FIND_ACT_REPLACE, FIND_ACT_REPLACE_ALL, WM_APP_FIND_ACTION,
};
use io::{load_file, save_file, Encoding, LineEnding};
use win32::*;

const MAIN_CLASS_NAME: &str = "RustMinimalNotepadWnd";
const EDIT_CTRL_ID: usize = 101;
const STATUS_CTRL_ID: usize = 102;

// Menu command IDs
const IDM_FILE_NEW: u16 = 1001;
const IDM_FILE_OPEN: u16 = 1002;
const IDM_FILE_SAVE: u16 = 1003;
const IDM_FILE_SAVE_AS: u16 = 1004;
const IDM_FILE_EXIT: u16 = 1005;

const IDM_EDIT_UNDO: u16 = 2001;
const IDM_EDIT_CUT: u16 = 2002;
const IDM_EDIT_COPY: u16 = 2003;
const IDM_EDIT_PASTE: u16 = 2004;
const IDM_EDIT_DELETE: u16 = 2005;
const IDM_EDIT_FIND: u16 = 2006;
const IDM_EDIT_FIND_NEXT: u16 = 2007;
const IDM_EDIT_REPLACE: u16 = 2008;
const IDM_EDIT_SELECT_ALL: u16 = 2009;

const IDM_VIEW_WRAP: u16 = 3001;
const IDM_VIEW_ZOOM_IN: u16 = 3002;
const IDM_VIEW_ZOOM_OUT: u16 = 3003;
const IDM_VIEW_ZOOM_RESET: u16 = 3004;
const IDM_VIEW_STATUS: u16 = 3005;
const IDM_VIEW_DARK: u16 = 3006;

struct AppState {
    hinstance: HINSTANCE,
    hwnd: HWND,
    edit: HWND,
    status: HWND,
    menu: HMENU,
    orig_edit_proc: Option<WNDPROC>,
    editor_font: HFONT,
    status_font: HFONT,
    dark_edit_bg: HBRUSH,
    dark_status_bg: HBRUSH,
    light_status_bg: HBRUSH,
    dpi: i32,
    zoom_pct: i32,
    word_wrap: bool,
    show_status: bool,
    dark_mode: bool,
    path: Option<PathBuf>,
    encoding: Encoding,
    line_ending: LineEnding,
    dirty: bool,
    find: FindState,
}

impl AppState {
    fn new(hinstance: HINSTANCE, hwnd: HWND, menu: HMENU) -> Box<Self> {
        let dpi = get_window_dpi(hwnd);
        let mut app = Box::new(Self {
            hinstance,
            hwnd,
            edit: ptr::null_mut(),
            status: ptr::null_mut(),
            menu,
            orig_edit_proc: None,
            editor_font: ptr::null_mut(),
            status_font: ptr::null_mut(),
            dark_edit_bg: unsafe { CreateSolidBrush(rgb(28, 28, 28)) },
            dark_status_bg: unsafe { CreateSolidBrush(rgb(38, 38, 38)) },
            light_status_bg: unsafe { CreateSolidBrush(rgb(243, 243, 243)) },
            dpi,
            zoom_pct: 100,
            word_wrap: true,
            show_status: true,
            dark_mode: false,
            path: None,
            encoding: Encoding::Utf8,
            line_ending: LineEnding::Crlf,
            dirty: false,
            find: FindState::new(hwnd),
        });
        app.rebuild_fonts();
        app.create_status_bar();
        app.create_edit_control();
        app.sync_menu_checks();
        app.update_title();
        app.update_status_bar();
        app
    }

    fn scale(&self, px: i32) -> i32 {
        (px * self.dpi + 48) / 96
    }

    fn rebuild_fonts(&mut self) {
        unsafe {
            if !self.editor_font.is_null() {
                DeleteObject(self.editor_font);
            }
            if !self.status_font.is_null() {
                DeleteObject(self.status_font);
            }

            let pt = ((11 * self.zoom_pct + 50) / 100).clamp(6, 72);
            let height = -((pt * self.dpi + 36) / 72);
            let mono_face = to_wide("Consolas");
            self.editor_font = CreateFontW(
                height,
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
                FIXED_PITCH | FF_MODERN,
                mono_face.as_ptr(),
            );

            let ui_height = -((9 * self.dpi + 36) / 72);
            let ui_face = to_wide("Segoe UI");
            self.status_font = CreateFontW(
                ui_height,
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
                ui_face.as_ptr(),
            );

            if !self.edit.is_null() {
                SendMessageW(self.edit, WM_SETFONT, self.editor_font as WPARAM, 1);
            }
            if !self.status.is_null() {
                SendMessageW(self.status, WM_SETFONT, self.status_font as WPARAM, 1);
            }
        }
    }

    fn create_status_bar(&mut self) {
        let cls = to_wide("STATIC");
        let empty = to_wide("");
        unsafe {
            self.status = CreateWindowExW(
                0,
                cls.as_ptr(),
                empty.as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT | SS_CENTERIMAGE,
                0,
                0,
                0,
                0,
                self.hwnd,
                STATUS_CTRL_ID as HMENU,
                self.hinstance,
                ptr::null_mut(),
            );
            if !self.status.is_null() && !self.status_font.is_null() {
                SendMessageW(self.status, WM_SETFONT, self.status_font as WPARAM, 1);
            }
        }
    }

    fn create_edit_control(&mut self) {
        let cls = to_wide("EDIT");
        let empty = to_wide("");
        let mut style = WS_CHILD
            | WS_VISIBLE
            | WS_VSCROLL
            | ES_LEFT
            | ES_MULTILINE
            | ES_AUTOVSCROLL
            | ES_NOHIDESEL;
        if !self.word_wrap {
            style |= WS_HSCROLL | ES_AUTOHSCROLL;
        }

        let app_ptr = self as *mut AppState as isize;
        unsafe {
            let edit = CreateWindowExW(
                0,
                cls.as_ptr(),
                empty.as_ptr(),
                style,
                0,
                0,
                0,
                0,
                self.hwnd,
                EDIT_CTRL_ID as HMENU,
                self.hinstance,
                ptr::null_mut(),
            );
            self.edit = edit;
            // Remove Win32 EDIT's legacy 30,000-char default cap
            SendMessageW(edit, EM_SETLIMITTEXT, 0, 0);
            if !self.editor_font.is_null() {
                SendMessageW(edit, WM_SETFONT, self.editor_font as WPARAM, 1);
            }
            let margin = self.scale(6).clamp(2, 32) as u16;
            SendMessageW(
                edit,
                EM_SETMARGINS,
                EC_LEFTMARGIN | EC_RIGHTMARGIN,
                make_lparam(margin, margin),
            );
            SetWindowLongPtrW(edit, GWLP_USERDATA, app_ptr);
            let prev = SetWindowLongPtrW(
                edit,
                GWLP_WNDPROC,
                edit_subclass_proc as *const () as usize as isize,
            );
            self.orig_edit_proc = if prev != 0 {
                Some(std::mem::transmute::<isize, WNDPROC>(prev))
            } else {
                None
            };
        }
    }

    fn destroy_edit_control(&mut self) {
        if !self.edit.is_null() {
            unsafe {
                if let Some(prev) = self.orig_edit_proc.take() {
                    SetWindowLongPtrW(self.edit, GWLP_WNDPROC, prev as usize as isize);
                }
                DestroyWindow(self.edit);
            }
            self.edit = ptr::null_mut();
        }
    }

    fn layout(&self) {
        let mut rc = RECT::default();
        unsafe { GetClientRect(self.hwnd, &mut rc) };
        let w = (rc.right - rc.left).max(0);
        let h = (rc.bottom - rc.top).max(0);
        let status_h = if self.show_status { self.scale(22) } else { 0 };
        let edit_h = (h - status_h).max(0);

        unsafe {
            if !self.edit.is_null() {
                MoveWindow(self.edit, 0, 0, w, edit_h, 1);
            }
            if !self.status.is_null() {
                if self.show_status {
                    ShowWindow(self.status, SW_SHOW);
                    MoveWindow(self.status, 0, edit_h, w, status_h, 1);
                } else {
                    ShowWindow(self.status, 0);
                }
            }
        }
    }

    fn sync_menu_checks(&self) {
        unsafe {
            CheckMenuItem(
                self.menu,
                IDM_VIEW_WRAP as UINT,
                MF_BYCOMMAND | if self.word_wrap { MF_CHECKED } else { MF_UNCHECKED },
            );
            CheckMenuItem(
                self.menu,
                IDM_VIEW_STATUS as UINT,
                MF_BYCOMMAND
                    | if self.show_status {
                        MF_CHECKED
                    } else {
                        MF_UNCHECKED
                    },
            );
            CheckMenuItem(
                self.menu,
                IDM_VIEW_DARK as UINT,
                MF_BYCOMMAND | if self.dark_mode { MF_CHECKED } else { MF_UNCHECKED },
            );
        }
    }

    fn update_title(&self) {
        let name = self
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("Untitled");
        let title = if self.dirty {
            format!("*{name} - Note Pad")
        } else {
            format!("{name} - Note Pad")
        };
        let wide = to_wide(&title);
        unsafe {
            SetWindowTextW(self.hwnd, wide.as_ptr());
        }
    }

    fn update_status_bar(&self) {
        if !self.show_status || self.status.is_null() || self.edit.is_null() {
            return;
        }
        unsafe {
            let mut sel_start: u32 = 0;
            let mut sel_end: u32 = 0;
            SendMessageW(
                self.edit,
                EM_GETSEL,
                &mut sel_start as *mut u32 as WPARAM,
                &mut sel_end as *mut u32 as LPARAM,
            );
            let pos = sel_end as usize;
            let line = SendMessageW(self.edit, EM_LINEFROMCHAR, pos, 0).max(0) as usize;
            let line_start = SendMessageW(self.edit, EM_LINEINDEX, line, 0).max(0) as usize;
            let col = pos.saturating_sub(line_start);

            let text = format!(
                "  Ln {}, Col {}    |    {}%    |    {}    |    {}",
                line + 1,
                col + 1,
                self.zoom_pct,
                self.line_ending.label(),
                self.encoding.label()
            );
            let wide = to_wide(&text);
            SetWindowTextW(self.status, wide.as_ptr());
        }
    }

    fn get_edit_utf16(&self) -> Vec<u16> {
        unsafe {
            let len = GetWindowTextLengthW(self.edit);
            if len <= 0 {
                return Vec::new();
            }
            let mut buf = vec![0u16; (len + 1) as usize];
            let written = GetWindowTextW(self.edit, buf.as_mut_ptr(), len + 1);
            buf.truncate(written.max(0) as usize);
            buf
        }
    }

    fn set_dirty(&mut self, dirty: bool) {
        if self.dirty != dirty {
            self.dirty = dirty;
            self.update_title();
        }
        unsafe {
            SendMessageW(self.edit, EM_SETMODIFY, if dirty { 1 } else { 0 }, 0);
        }
    }

    fn confirm_discard_changes(&mut self) -> bool {
        if !self.dirty {
            return true;
        }
        let name = self
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("Untitled");
        let msg = to_wide(&format!("Do you want to save changes to {name}?"));
        let cap = to_wide("Note Pad");
        let res = unsafe {
            MessageBoxW(
                self.hwnd,
                msg.as_ptr(),
                cap.as_ptr(),
                MB_YESNOCANCEL | MB_ICONQUESTION,
            )
        };
        match res {
            IDYES => self.cmd_save(),
            IDNO => true,
            _ => false,
        }
    }

    fn show_error(&self, message: &str) {
        let msg = to_wide(message);
        let cap = to_wide("Note Pad");
        unsafe {
            MessageBoxW(self.hwnd, msg.as_ptr(), cap.as_ptr(), MB_OK | MB_ICONERROR);
        }
    }

    fn open_path(&mut self, path: &Path) {
        match load_file(path) {
            Ok(loaded) => {
                unsafe {
                    SetWindowTextW(self.edit, loaded.wide_text.as_ptr());
                    SendMessageW(self.edit, EM_SETSEL, 0, 0);
                }
                drop(loaded.wide_text);
                self.path = Some(path.to_path_buf());
                self.encoding = loaded.encoding;
                self.line_ending = loaded.line_ending;
                self.set_dirty(false);
                self.update_title();
                self.update_status_bar();
                trim_working_set();
            }
            Err(e) => {
                self.show_error(&format!("Could not open file:\n{}\n\n{}", path.display(), e));
            }
        }
    }

    fn cmd_new(&mut self) {
        if !self.confirm_discard_changes() {
            return;
        }
        let empty = to_wide("");
        unsafe {
            SetWindowTextW(self.edit, empty.as_ptr());
        }
        self.path = None;
        self.encoding = Encoding::Utf8;
        self.line_ending = LineEnding::Crlf;
        self.set_dirty(false);
        self.update_title();
        self.update_status_bar();
        trim_working_set();
    }

    fn cmd_open(&mut self) {
        if !self.confirm_discard_changes() {
            return;
        }
        if let Some(path) = file_dialog(self.hwnd, false, None) {
            self.open_path(&path);
        }
    }

    fn cmd_save(&mut self) -> bool {
        if let Some(path) = self.path.clone() {
            self.write_to_path(&path)
        } else {
            self.cmd_save_as()
        }
    }

    fn cmd_save_as(&mut self) -> bool {
        let suggested = self
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str());
        if let Some(path) = file_dialog(self.hwnd, true, suggested) {
            if self.write_to_path(&path) {
                self.path = Some(path);
                self.update_title();
                return true;
            }
        }
        false
    }

    fn write_to_path(&mut self, path: &Path) -> bool {
        let wide = self.get_edit_utf16();
        let res = save_file(path, &wide, self.encoding, self.line_ending);
        drop(wide);
        match res {
            Ok(()) => {
                self.set_dirty(false);
                true
            }
            Err(e) => {
                self.show_error(&format!("Could not save file:\n{}\n\n{}", path.display(), e));
                false
            }
        }
    }

    fn toggle_word_wrap(&mut self) {
        let text = self.get_edit_utf16();
        let mut sel_start: u32 = 0;
        let mut sel_end: u32 = 0;
        let was_dirty = self.dirty;
        unsafe {
            SendMessageW(
                self.edit,
                EM_GETSEL,
                &mut sel_start as *mut u32 as WPARAM,
                &mut sel_end as *mut u32 as LPARAM,
            );
        }

        self.word_wrap = !self.word_wrap;
        self.destroy_edit_control();
        self.create_edit_control();
        self.layout();

        let mut nul_text = text;
        nul_text.push(0);
        unsafe {
            SetWindowTextW(self.edit, nul_text.as_ptr());
            SendMessageW(self.edit, EM_SETSEL, sel_start as WPARAM, sel_end as LPARAM);
            SendMessageW(self.edit, EM_SCROLLCARET, 0, 0);
            SetFocus(self.edit);
        }
        drop(nul_text);

        self.set_dirty(was_dirty);
        self.sync_menu_checks();
        self.update_status_bar();
    }

    fn adjust_zoom(&mut self, delta_pct: i32) {
        let new_zoom = if delta_pct == 0 {
            100
        } else {
            (self.zoom_pct + delta_pct).clamp(50, 400)
        };
        if new_zoom != self.zoom_pct {
            self.zoom_pct = new_zoom;
            self.rebuild_fonts();
            self.update_status_bar();
        }
    }

    fn toggle_status_bar(&mut self) {
        self.show_status = !self.show_status;
        self.sync_menu_checks();
        self.layout();
        self.update_status_bar();
    }

    fn toggle_dark_mode(&mut self) {
        self.dark_mode = !self.dark_mode;
        self.sync_menu_checks();
        set_dark_titlebar(self.hwnd, self.dark_mode);
        self.find.set_dark_mode(self.dark_mode);
        unsafe {
            InvalidateRect(self.edit, ptr::null(), 1);
            InvalidateRect(self.status, ptr::null(), 1);
            InvalidateRect(self.hwnd, ptr::null(), 1);
        }
    }

    fn prefill_find_from_selection(&mut self) {
        let mut sel_start: u32 = 0;
        let mut sel_end: u32 = 0;
        unsafe {
            SendMessageW(
                self.edit,
                EM_GETSEL,
                &mut sel_start as *mut u32 as WPARAM,
                &mut sel_end as *mut u32 as LPARAM,
            );
        }
        let s = sel_start as usize;
        let e = sel_end as usize;
        if s < e && (e - s) <= 200 {
            let text = self.get_edit_utf16();
            if e <= text.len() {
                let slice = &text[s..e];
                if !slice.contains(&(b'\r' as u16)) && !slice.contains(&(b'\n' as u16)) {
                    self.find.find_text = String::from_utf16_lossy(slice);
                }
            }
        }
    }

    fn do_find_next(&mut self, notify_not_found: bool) -> bool {
        if self.find.find_text.is_empty() {
            self.find.open(self.hinstance, false, self.dark_mode);
            return false;
        }
        let haystack = self.get_edit_utf16();
        let needle: Vec<u16> = self.find.find_text.encode_utf16().collect();
        let mut sel_start: u32 = 0;
        let mut sel_end: u32 = 0;
        unsafe {
            SendMessageW(
                self.edit,
                EM_GETSEL,
                &mut sel_start as *mut u32 as WPARAM,
                &mut sel_end as *mut u32 as LPARAM,
            );
        }
        let found = find_next_utf16(&haystack, &needle, sel_end as usize, self.find.match_case);
        drop(haystack);

        if let Some((start, end)) = found {
            unsafe {
                SendMessageW(self.edit, EM_SETSEL, start as WPARAM, end as LPARAM);
                SendMessageW(self.edit, EM_SCROLLCARET, 0, 0);
            }
            self.update_status_bar();
            true
        } else {
            if notify_not_found {
                unsafe { MessageBeep(MB_ICONINFORMATION) };
            }
            false
        }
    }

    fn do_replace_one(&mut self) {
        if self.find.find_text.is_empty() {
            return;
        }
        let haystack = self.get_edit_utf16();
        let needle: Vec<u16> = self.find.find_text.encode_utf16().collect();
        let mut sel_start: u32 = 0;
        let mut sel_end: u32 = 0;
        unsafe {
            SendMessageW(
                self.edit,
                EM_GETSEL,
                &mut sel_start as *mut u32 as WPARAM,
                &mut sel_end as *mut u32 as LPARAM,
            );
        }
        let s = sel_start as usize;
        let e = sel_end as usize;
        let matches_sel = s < e
            && e <= haystack.len()
            && slice_eq_utf16(&haystack[s..e], &needle, self.find.match_case);
        drop(haystack);

        if matches_sel {
            let repl = to_wide(&self.find.replace_text);
            unsafe {
                SendMessageW(self.edit, EM_REPLACESEL, 1, repl.as_ptr() as LPARAM);
            }
            self.set_dirty(true);
        }
        self.do_find_next(true);
    }

    fn do_replace_all(&mut self) {
        if self.find.find_text.is_empty() {
            return;
        }
        let haystack = self.get_edit_utf16();
        let needle: Vec<u16> = self.find.find_text.encode_utf16().collect();
        let replacement: Vec<u16> = self.find.replace_text.encode_utf16().collect();
        let (new_wide, count) =
            replace_all_utf16(&haystack, &needle, &replacement, self.find.match_case);
        drop(haystack);

        if count > 0 {
            unsafe {
                SetWindowTextW(self.edit, new_wide.as_ptr());
                SendMessageW(self.edit, EM_SETSEL, 0, 0);
            }
            self.set_dirty(true);
            self.update_status_bar();
        } else {
            unsafe { MessageBeep(MB_ICONINFORMATION) };
        }
    }

    fn delete_prev_word(&mut self) {
        let mut sel_start: u32 = 0;
        let mut sel_end: u32 = 0;
        unsafe {
            SendMessageW(
                self.edit,
                EM_GETSEL,
                &mut sel_start as *mut u32 as WPARAM,
                &mut sel_end as *mut u32 as LPARAM,
            );
        }
        if sel_start != sel_end {
            unsafe {
                SendMessageW(self.edit, WM_CLEAR, 0, 0);
            }
            return;
        }
        let pos = sel_start as usize;
        if pos == 0 {
            return;
        }
        let text = self.get_edit_utf16();
        let pos = pos.min(text.len());
        let mut i = pos;

        // If right after CRLF, delete the line break
        if i >= 2 && text[i - 1] == b'\n' as u16 && text[i - 2] == b'\r' as u16 {
            i -= 2;
        } else {
            let is_space = |u: u16| u == b' ' as u16 || u == b'\t' as u16;
            let is_word = |u: u16| {
                char::from_u32(u as u32)
                    .map(|c| c.is_alphanumeric() || c == '_')
                    .unwrap_or(false)
            };
            let is_eol = |u: u16| u == b'\r' as u16 || u == b'\n' as u16;

            // Skip horizontal whitespace before caret
            while i > 0 && is_space(text[i - 1]) {
                i -= 1;
            }
            if i > 0 && !is_eol(text[i - 1]) {
                if is_word(text[i - 1]) {
                    while i > 0 && is_word(text[i - 1]) {
                        i -= 1;
                    }
                } else {
                    while i > 0 && !is_word(text[i - 1]) && !is_space(text[i - 1]) && !is_eol(text[i - 1]) {
                        i -= 1;
                    }
                }
            }
        }
        drop(text);

        if i < pos {
            let empty = [0u16];
            unsafe {
                SendMessageW(self.edit, EM_SETSEL, i as WPARAM, pos as LPARAM);
                SendMessageW(self.edit, EM_REPLACESEL, 1, empty.as_ptr() as LPARAM);
            }
        }
    }

    fn cleanup(&mut self) {
        self.find.close();
        self.find.cleanup_gdi();
        self.destroy_edit_control();
        unsafe {
            if !self.editor_font.is_null() {
                DeleteObject(self.editor_font);
                self.editor_font = ptr::null_mut();
            }
            if !self.status_font.is_null() {
                DeleteObject(self.status_font);
                self.status_font = ptr::null_mut();
            }
            if !self.dark_edit_bg.is_null() {
                DeleteObject(self.dark_edit_bg);
                self.dark_edit_bg = ptr::null_mut();
            }
            if !self.dark_status_bg.is_null() {
                DeleteObject(self.dark_status_bg);
                self.dark_status_bg = ptr::null_mut();
            }
            if !self.light_status_bg.is_null() {
                DeleteObject(self.light_status_bg);
                self.light_status_bg = ptr::null_mut();
            }
        }
    }
}

unsafe extern "system" fn edit_subclass_proc(
    hwnd: HWND,
    msg: UINT,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    let app_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;
    if app_ptr.is_null() {
        return DefWindowProcW(hwnd, msg, w_param, l_param);
    }
    let app = &mut *app_ptr;
    let orig = match app.orig_edit_proc {
        Some(f) => f,
        None => return DefWindowProcW(hwnd, msg, w_param, l_param),
    };

    match msg {
        WM_KEYDOWN => {
            if w_param == VK_BACK && (GetKeyState(VK_CONTROL) as u16 & 0x8000) != 0 {
                app.delete_prev_word();
                app.update_status_bar();
                return 0;
            }
        }
        WM_CHAR => {
            // Swallow the stray 0x7F (DEL) character generated by Ctrl+Backspace in Win32 EDIT
            if w_param == 0x7F {
                return 0;
            }
        }
        WM_MOUSEWHEEL => {
            if (loword(w_param) as usize & MK_CONTROL) != 0 {
                let delta = hiword(w_param) as i16;
                if delta > 0 {
                    app.adjust_zoom(10);
                } else if delta < 0 {
                    app.adjust_zoom(-10);
                }
                return 0;
            }
        }
        _ => {}
    }

    let res = CallWindowProcW(orig, hwnd, msg, w_param, l_param);

    if matches!(msg, WM_KEYUP | WM_LBUTTONUP | WM_CHAR) {
        app.update_status_bar();
    }
    res
}

fn build_menu() -> HMENU {
    unsafe {
        let menu = CreateMenu();

        let file = CreatePopupMenu();
        AppendMenuW(file, MF_STRING, IDM_FILE_NEW as usize, to_wide("&New\tCtrl+N").as_ptr());
        AppendMenuW(file, MF_STRING, IDM_FILE_OPEN as usize, to_wide("&Open...\tCtrl+O").as_ptr());
        AppendMenuW(file, MF_STRING, IDM_FILE_SAVE as usize, to_wide("&Save\tCtrl+S").as_ptr());
        AppendMenuW(
            file,
            MF_STRING,
            IDM_FILE_SAVE_AS as usize,
            to_wide("Save &As...\tCtrl+Shift+S").as_ptr(),
        );
        AppendMenuW(file, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(file, MF_STRING, IDM_FILE_EXIT as usize, to_wide("E&xit\tAlt+F4").as_ptr());
        AppendMenuW(menu, MF_POPUP, file as usize, to_wide("&File").as_ptr());

        let edit = CreatePopupMenu();
        AppendMenuW(edit, MF_STRING, IDM_EDIT_UNDO as usize, to_wide("&Undo\tCtrl+Z").as_ptr());
        AppendMenuW(edit, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(edit, MF_STRING, IDM_EDIT_CUT as usize, to_wide("Cu&t\tCtrl+X").as_ptr());
        AppendMenuW(edit, MF_STRING, IDM_EDIT_COPY as usize, to_wide("&Copy\tCtrl+C").as_ptr());
        AppendMenuW(edit, MF_STRING, IDM_EDIT_PASTE as usize, to_wide("&Paste\tCtrl+V").as_ptr());
        AppendMenuW(edit, MF_STRING, IDM_EDIT_DELETE as usize, to_wide("De&lete\tDel").as_ptr());
        AppendMenuW(edit, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(edit, MF_STRING, IDM_EDIT_FIND as usize, to_wide("&Find...\tCtrl+F").as_ptr());
        AppendMenuW(
            edit,
            MF_STRING,
            IDM_EDIT_FIND_NEXT as usize,
            to_wide("Find &Next\tF3").as_ptr(),
        );
        AppendMenuW(
            edit,
            MF_STRING,
            IDM_EDIT_REPLACE as usize,
            to_wide("&Replace...\tCtrl+H").as_ptr(),
        );
        AppendMenuW(edit, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(
            edit,
            MF_STRING,
            IDM_EDIT_SELECT_ALL as usize,
            to_wide("Select &All\tCtrl+A").as_ptr(),
        );
        AppendMenuW(menu, MF_POPUP, edit as usize, to_wide("&Edit").as_ptr());

        let view = CreatePopupMenu();
        AppendMenuW(
            view,
            MF_STRING,
            IDM_VIEW_WRAP as usize,
            to_wide("&Word Wrap\tAlt+Z").as_ptr(),
        );
        AppendMenuW(view, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(
            view,
            MF_STRING,
            IDM_VIEW_ZOOM_IN as usize,
            to_wide("Zoom &In\tCtrl++").as_ptr(),
        );
        AppendMenuW(
            view,
            MF_STRING,
            IDM_VIEW_ZOOM_OUT as usize,
            to_wide("Zoom &Out\tCtrl+-").as_ptr(),
        );
        AppendMenuW(
            view,
            MF_STRING,
            IDM_VIEW_ZOOM_RESET as usize,
            to_wide("&Reset Zoom\tCtrl+0").as_ptr(),
        );
        AppendMenuW(view, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(
            view,
            MF_STRING,
            IDM_VIEW_STATUS as usize,
            to_wide("&Status Bar").as_ptr(),
        );
        AppendMenuW(
            view,
            MF_STRING,
            IDM_VIEW_DARK as usize,
            to_wide("&Dark Mode").as_ptr(),
        );
        AppendMenuW(menu, MF_POPUP, view as usize, to_wide("&View").as_ptr());

        menu
    }
}

fn build_accelerators() -> HACCEL {
    let table = [
        ACCEL { f_virt: FVIRTKEY | FCONTROL, key: b'N' as u16, cmd: IDM_FILE_NEW },
        ACCEL { f_virt: FVIRTKEY | FCONTROL, key: b'O' as u16, cmd: IDM_FILE_OPEN },
        ACCEL { f_virt: FVIRTKEY | FCONTROL, key: b'S' as u16, cmd: IDM_FILE_SAVE },
        ACCEL { f_virt: FVIRTKEY | FCONTROL | FSHIFT, key: b'S' as u16, cmd: IDM_FILE_SAVE_AS },
        ACCEL { f_virt: FVIRTKEY | FCONTROL, key: b'Q' as u16, cmd: IDM_FILE_EXIT },
        ACCEL { f_virt: FVIRTKEY | FCONTROL, key: b'F' as u16, cmd: IDM_EDIT_FIND },
        ACCEL { f_virt: FVIRTKEY, key: VK_F3, cmd: IDM_EDIT_FIND_NEXT },
        ACCEL { f_virt: FVIRTKEY | FCONTROL, key: b'H' as u16, cmd: IDM_EDIT_REPLACE },
        ACCEL { f_virt: FVIRTKEY | FCONTROL, key: b'A' as u16, cmd: IDM_EDIT_SELECT_ALL },
        ACCEL { f_virt: FVIRTKEY | FALT, key: b'Z' as u16, cmd: IDM_VIEW_WRAP },
        ACCEL { f_virt: FVIRTKEY | FCONTROL, key: VK_OEM_PLUS, cmd: IDM_VIEW_ZOOM_IN },
        ACCEL { f_virt: FVIRTKEY | FCONTROL, key: VK_ADD, cmd: IDM_VIEW_ZOOM_IN },
        ACCEL { f_virt: FVIRTKEY | FCONTROL, key: VK_OEM_MINUS, cmd: IDM_VIEW_ZOOM_OUT },
        ACCEL { f_virt: FVIRTKEY | FCONTROL, key: VK_SUBTRACT, cmd: IDM_VIEW_ZOOM_OUT },
        ACCEL { f_virt: FVIRTKEY | FCONTROL, key: b'0' as u16, cmd: IDM_VIEW_ZOOM_RESET },
        ACCEL { f_virt: FVIRTKEY | FCONTROL, key: VK_NUMPAD0, cmd: IDM_VIEW_ZOOM_RESET },
    ];
    unsafe { CreateAcceleratorTableW(table.as_ptr(), table.len() as INT) }
}

unsafe extern "system" fn main_wnd_proc(
    hwnd: HWND,
    msg: UINT,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    let app_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;

    match msg {
        WM_SIZE => {
            if !app_ptr.is_null() {
                (*app_ptr).layout();
            }
            return 0;
        }
        WM_SETFOCUS => {
            if !app_ptr.is_null() && !(*app_ptr).edit.is_null() {
                SetFocus((*app_ptr).edit);
            }
            return 0;
        }
        WM_DPICHANGED => {
            if !app_ptr.is_null() {
                let app = &mut *app_ptr;
                let new_dpi = hiword(w_param) as i32;
                if new_dpi > 0 {
                    app.dpi = new_dpi;
                    app.rebuild_fonts();
                }
                let rc = &*(l_param as *const RECT);
                MoveWindow(
                    hwnd,
                    rc.left,
                    rc.top,
                    rc.right - rc.left,
                    rc.bottom - rc.top,
                    1,
                );
                app.layout();
            }
            return 0;
        }
        WM_CTLCOLOREDIT => {
            if !app_ptr.is_null() {
                let app = &*app_ptr;
                if app.dark_mode {
                    let hdc = w_param as HDC;
                    SetTextColor(hdc, rgb(232, 232, 232));
                    SetBkColor(hdc, rgb(28, 28, 28));
                    return app.dark_edit_bg as LRESULT;
                }
            }
        }
        WM_CTLCOLORSTATIC => {
            if !app_ptr.is_null() {
                let app = &*app_ptr;
                let hdc = w_param as HDC;
                if app.dark_mode {
                    SetTextColor(hdc, rgb(185, 185, 185));
                    SetBkColor(hdc, rgb(38, 38, 38));
                    return app.dark_status_bg as LRESULT;
                } else {
                    SetTextColor(hdc, rgb(70, 70, 70));
                    SetBkColor(hdc, rgb(243, 243, 243));
                    return app.light_status_bg as LRESULT;
                }
            }
        }
        WM_APP_FIND_ACTION => {
            if !app_ptr.is_null() {
                let app = &mut *app_ptr;
                match w_param {
                    FIND_ACT_NEXT => {
                        app.do_find_next(true);
                    }
                    FIND_ACT_REPLACE => {
                        app.do_replace_one();
                    }
                    FIND_ACT_REPLACE_ALL => {
                        app.do_replace_all();
                    }
                    FIND_ACT_CLOSED => {
                        if !app.edit.is_null() {
                            SetFocus(app.edit);
                        }
                    }
                    _ => {}
                }
            }
            return 0;
        }
        WM_COMMAND => {
            if !app_ptr.is_null() {
                let app = &mut *app_ptr;
                let id = loword(w_param);
                let code = hiword(w_param);

                if id as usize == EDIT_CTRL_ID {
                    if code == EN_CHANGE {
                        let modified = SendMessageW(app.edit, EM_GETMODIFY, 0, 0) != 0;
                        if app.dirty != modified {
                            app.dirty = modified;
                            app.update_title();
                        }
                        app.update_status_bar();
                    }
                    return 0;
                }

                match id {
                    IDM_FILE_NEW => app.cmd_new(),
                    IDM_FILE_OPEN => app.cmd_open(),
                    IDM_FILE_SAVE => {
                        app.cmd_save();
                    }
                    IDM_FILE_SAVE_AS => {
                        app.cmd_save_as();
                    }
                    IDM_FILE_EXIT => {
                        PostMessageW(hwnd, WM_CLOSE, 0, 0);
                    }
                    IDM_EDIT_UNDO => {
                        SendMessageW(app.edit, EM_UNDO, 0, 0);
                    }
                    IDM_EDIT_CUT => {
                        SendMessageW(app.edit, WM_CUT, 0, 0);
                    }
                    IDM_EDIT_COPY => {
                        SendMessageW(app.edit, WM_COPY, 0, 0);
                    }
                    IDM_EDIT_PASTE => {
                        SendMessageW(app.edit, WM_PASTE, 0, 0);
                    }
                    IDM_EDIT_DELETE => {
                        SendMessageW(app.edit, WM_CLEAR, 0, 0);
                    }
                    IDM_EDIT_FIND => {
                        app.prefill_find_from_selection();
                        app.find.open(app.hinstance, false, app.dark_mode);
                    }
                    IDM_EDIT_FIND_NEXT => {
                        app.do_find_next(true);
                    }
                    IDM_EDIT_REPLACE => {
                        app.prefill_find_from_selection();
                        app.find.open(app.hinstance, true, app.dark_mode);
                    }
                    IDM_EDIT_SELECT_ALL => {
                        SendMessageW(app.edit, EM_SETSEL, 0, -1);
                    }
                    IDM_VIEW_WRAP => app.toggle_word_wrap(),
                    IDM_VIEW_ZOOM_IN => app.adjust_zoom(10),
                    IDM_VIEW_ZOOM_OUT => app.adjust_zoom(-10),
                    IDM_VIEW_ZOOM_RESET => app.adjust_zoom(0),
                    IDM_VIEW_STATUS => app.toggle_status_bar(),
                    IDM_VIEW_DARK => app.toggle_dark_mode(),
                    _ => {}
                }
                return 0;
            }
        }
        WM_CLOSE => {
            if !app_ptr.is_null() && !(*app_ptr).confirm_discard_changes() {
                return 0;
            }
            DestroyWindow(hwnd);
            return 0;
        }
        WM_DESTROY => {
            if !app_ptr.is_null() {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                let mut app = Box::from_raw(app_ptr);
                app.cleanup();
            }
            PostQuitMessage(0);
            return 0;
        }
        _ => {}
    }

    DefWindowProcW(hwnd, msg, w_param, l_param)
}

fn main() {
    enable_dpi_awareness();

    unsafe {
        let hinstance = GetModuleHandleW(ptr::null());
        let cls = to_wide(MAIN_CLASS_NAME);
        let wc = WNDCLASSEXW {
            cb_size: std::mem::size_of::<WNDCLASSEXW>() as UINT,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfn_wnd_proc: Some(main_wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinstance,
            h_icon: ptr::null_mut(),
            h_cursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
            hbr_background: (COLOR_WINDOW + 1) as HBRUSH,
            lpsz_menu_name: ptr::null(),
            lpsz_class_name: cls.as_ptr(),
            h_icon_sm: ptr::null_mut(),
        };
        if RegisterClassExW(&wc) == 0 {
            return;
        }

        let menu = build_menu();
        let title = to_wide("Untitled - Note Pad");
        let hwnd = CreateWindowExW(
            0,
            cls.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            900,
            620,
            ptr::null_mut(),
            menu,
            hinstance,
            ptr::null_mut(),
        );
        if hwnd.is_null() {
            return;
        }

        let mut app = AppState::new(hinstance, hwnd, menu);

        // Open file passed on command line (supports Windows "Open With" and drag-onto-exe)
        if let Some(arg) = std::env::args_os().nth(1) {
            let path = PathBuf::from(arg);
            if path.exists() {
                app.open_path(&path);
            } else {
                app.path = Some(path);
                app.update_title();
            }
        }

        let app_ptr = Box::into_raw(app);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, app_ptr as isize);

        (*app_ptr).layout();
        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);
        SetFocus((*app_ptr).edit);

        // Trim startup working set once initial window layout finishes
        trim_working_set();

        let accel = build_accelerators();
        let mut msg = MSG::default();

        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            let current_app = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;
            let find_hwnd = if !current_app.is_null() {
                (*current_app).find.hwnd
            } else {
                ptr::null_mut()
            };

            if !find_hwnd.is_null() && IsDialogMessageW(find_hwnd, &mut msg) != 0 {
                continue;
            }
            let active_is_find = !find_hwnd.is_null() && GetActiveWindow() == find_hwnd;
            if !active_is_find && !accel.is_null() && TranslateAcceleratorW(hwnd, accel, &mut msg) != 0 {
                continue;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        if !accel.is_null() {
            DestroyAcceleratorTable(accel);
        }
    }
}
