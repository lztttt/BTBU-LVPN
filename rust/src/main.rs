#![windows_subsystem = "windows"]

mod vpn;
mod winapi;

use std::ptr::{null, null_mut};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use vpn::*;
use winapi::*;

static SHIELD_BGRA: &[u8] = include_bytes!("../assets/shield16.bgra");
static GH_LIGHT_BGRA: &[u8] = include_bytes!("../assets/gh_light14.bgra");
static GH_DARK_BGRA: &[u8] = include_bytes!("../assets/gh_dark14.bgra");

const SINGLE_MUTEX: &str = "Local\\BTBU_LVPN_SingleInstance";
const WIN_CLASS: &str = "BTBU_LVPN_MAIN_WND";

const ID_BTN_MIN: i32 = 101;
const ID_BTN_CLOSE: i32 = 102;
const ID_BTN_MAIN: i32 = 103;
const ID_EDIT_OTP: i32 = 104;
const ID_BTN_OTP_OK: i32 = 105;
const ID_BTN_OTP_CANCEL: i32 = 106;
const ID_BTN_SETTINGS: i32 = 107;
const ID_BTN_SELF: i32 = 108;
const ID_BTN_GITHUB: i32 = 109;
const ID_EDIT_SERVER: i32 = 110;
const ID_EDIT_USER: i32 = 111;
const ID_EDIT_PASS: i32 = 112;
const ID_CHK_AUTO: i32 = 113;
const ID_CHK_START: i32 = 114;
const ID_BTN_SAVE: i32 = 115;

const CMD_TRAY_SHOW: usize = 1001;
const CMD_TRAY_TOGGLE: usize = 1002;
const CMD_TRAY_SELF: usize = 1003;
const CMD_TRAY_EXIT: usize = 1004;

const TIMER_TICK: usize = 1;
static mut MUTEX_HANDLE: HANDLE = 0;
static mut ORIG_BTN_PROC: isize = 0;
static mut ORIG_EDIT_PROC: isize = 0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ConnState {
    Checking,
    Disconnected,
    Triggering,
    WaitingOtp,
    Verifying,
    Connected,
    Disconnecting,
    Error,
}

enum BgEvent {
    InitialStatus(Option<f64>),
    FirstDialDone { ok: bool, immediate: bool, err: String },
    SecondDialDone { ok: bool, err: String },
    DisconnectDone { ok: bool, err: String },
    StillAlive(bool),
}

static BG_QUEUE: OnceLock<Mutex<Vec<BgEvent>>> = OnceLock::new();

fn push_event(hwnd: HWND, ev: BgEvent) {
    let q = BG_QUEUE.get_or_init(|| Mutex::new(Vec::new()));
    if let Ok(mut guard) = q.lock() {
        guard.push(ev);
    }
    unsafe {
        PostMessageW(hwnd, WM_APP_UPDATE, 0, 0);
    }
}

struct Palette {
    bg: DWORD,
    panel: DWORD,
    border: DWORD,
    text: DWORD,
    muted: DWORD,
    accent: DWORD,
    accent_hover: DWORD,
    danger: DWORD,
    danger_hover: DWORD,
    success: DWORD,
    warn: DWORD,
    input_bg: DWORD,
    btn_ghost_hover: DWORD,
}

fn current_palette(dark: bool) -> Palette {
    if dark {
        Palette {
            bg: rgb(28, 28, 30),
            panel: rgb(38, 38, 42),
            border: rgb(62, 62, 68),
            text: rgb(242, 245, 248),
            muted: rgb(154, 160, 168),
            accent: rgb(31, 106, 165),
            accent_hover: rgb(42, 125, 192),
            danger: rgb(211, 47, 47),
            danger_hover: rgb(229, 57, 53),
            success: rgb(46, 160, 67),
            warn: rgb(245, 158, 11),
            input_bg: rgb(46, 46, 51),
            btn_ghost_hover: rgb(54, 54, 60),
        }
    } else {
        Palette {
            bg: rgb(245, 247, 250),
            panel: rgb(255, 255, 255),
            border: rgb(214, 220, 226),
            text: rgb(31, 35, 40),
            muted: rgb(101, 109, 118),
            accent: rgb(31, 106, 165),
            accent_hover: rgb(24, 90, 142),
            danger: rgb(211, 47, 47),
            danger_hover: rgb(183, 28, 28),
            success: rgb(46, 125, 50),
            warn: rgb(237, 108, 2),
            input_bg: rgb(255, 255, 255),
            btn_ghost_hover: rgb(230, 235, 240),
        }
    }
}

struct AppState {
    hwnd: HWND,
    hinst: HINSTANCE,
    dpi: i32,
    dark: bool,
    pal: Palette,
    cfg: Config,
    autostart_checked: bool,
    state: ConnState,
    status_text: String,
    hint_text: String,
    hint_is_error: bool,
    connected_at: Option<Instant>,
    settings_open: bool,
    awaiting_otp: bool,
    busy: bool,
    hover_id: i32,
    tick_count: u32,
    last_tip: String,
    tray_added: bool,

    font_title: HFONT,
    font_bold: HFONT,
    font_regular: HFONT,
    font_small: HFONT,
    font_mono: HFONT,
    brush_bg: HBRUSH,
    brush_panel: HBRUSH,
    brush_input: HBRUSH,
}

impl AppState {
    fn sc(&self, v: i32) -> i32 {
        (v * self.dpi + 48) / 96
    }

    fn rebuild_theme(&mut self) {
        self.dark = is_dark_mode();
        self.pal = current_palette(self.dark);
        unsafe {
            if self.brush_bg != 0 { DeleteObject(self.brush_bg); }
            if self.brush_panel != 0 { DeleteObject(self.brush_panel); }
            if self.brush_input != 0 { DeleteObject(self.brush_input); }
            self.brush_bg = CreateSolidBrush(self.pal.bg);
            self.brush_panel = CreateSolidBrush(self.pal.panel);
            self.brush_input = CreateSolidBrush(self.pal.input_bg);
        }
    }

    fn rebuild_fonts(&mut self) {
        unsafe {
            for f in [self.font_title, self.font_bold, self.font_regular, self.font_small, self.font_mono] {
                if f != 0 { DeleteObject(f); }
            }
            let yahei = to_wide("Microsoft YaHei UI");
            let consolas = to_wide("Consolas");
            self.font_title = CreateFontW(-self.sc(12), 0, 0, 0, 600, 0, 0, 0, 1, 0, 0, 5, 0, yahei.as_ptr());
            self.font_bold = CreateFontW(-self.sc(14), 0, 0, 0, 600, 0, 0, 0, 1, 0, 0, 5, 0, yahei.as_ptr());
            self.font_regular = CreateFontW(-self.sc(13), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, yahei.as_ptr());
            self.font_small = CreateFontW(-self.sc(11), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, yahei.as_ptr());
            self.font_mono = CreateFontW(-self.sc(14), 0, 0, 0, 500, 0, 0, 0, 1, 0, 0, 5, 0, consolas.as_ptr());
        }
    }

    fn card_height(&self) -> i32 {
        let mut h = 154;
        if !self.hint_text.is_empty() {
            h += if self.hint_text.chars().count() > 22 { 34 } else { 20 };
        }
        if self.settings_open {
            h += 202;
        }
        h
    }

    fn layout_controls(&self, center: bool) {
        let w = self.sc(320);
        let h = self.sc(self.card_height());
        unsafe {
            if center {
                let sw = GetSystemMetrics(0);
                let sh = GetSystemMetrics(1);
                SetWindowPos(self.hwnd, 0, (sw - w) / 2, (sh - h) / 2, w, h, SWP_NOZORDER);
            } else {
                SetWindowPos(self.hwnd, 0, 0, 0, w, h, SWP_NOMOVE | SWP_NOZORDER);
            }

            if windows_build_number() < 22000 {
                let r = self.sc(16);
                let rgn = CreateRoundRectRgn(0, 0, w + 1, h + 1, r, r);
                SetWindowRgn(self.hwnd, rgn, 1);
            }

            SetWindowPos(GetDlgItem(self.hwnd, ID_BTN_CLOSE), 0, self.sc(280), self.sc(6), self.sc(28), self.sc(24), SWP_NOZORDER);
            SetWindowPos(GetDlgItem(self.hwnd, ID_BTN_MIN), 0, self.sc(250), self.sc(6), self.sc(28), self.sc(24), SWP_NOZORDER);

            let btn_main = GetDlgItem(self.hwnd, ID_BTN_MAIN);
            let ent_otp = GetDlgItem(self.hwnd, ID_EDIT_OTP);
            let btn_ok = GetDlgItem(self.hwnd, ID_BTN_OTP_OK);
            let btn_cancel = GetDlgItem(self.hwnd, ID_BTN_OTP_CANCEL);

            if self.awaiting_otp {
                ShowWindow(btn_main, SW_HIDE);
                SetWindowPos(ent_otp, 0, self.sc(24), self.sc(77), self.sc(168), self.sc(20), SWP_NOZORDER);
                SetWindowPos(btn_ok, 0, self.sc(206), self.sc(68), self.sc(58), self.sc(38), SWP_NOZORDER);
                SetWindowPos(btn_cancel, 0, self.sc(270), self.sc(68), self.sc(34), self.sc(38), SWP_NOZORDER);
                ShowWindow(ent_otp, SW_SHOW);
                ShowWindow(btn_ok, SW_SHOW);
                ShowWindow(btn_cancel, SW_SHOW);
            } else {
                ShowWindow(ent_otp, SW_HIDE);
                ShowWindow(btn_ok, SW_HIDE);
                ShowWindow(btn_cancel, SW_HIDE);
                SetWindowPos(btn_main, 0, self.sc(16), self.sc(68), self.sc(288), self.sc(38), SWP_NOZORDER);
                ShowWindow(btn_main, SW_SHOW);
            }

            let mut y = 114;
            if !self.hint_text.is_empty() {
                y += if self.hint_text.chars().count() > 22 { 34 } else { 20 };
            }

            SetWindowPos(GetDlgItem(self.hwnd, ID_BTN_SETTINGS), 0, self.sc(16), self.sc(y), self.sc(50), self.sc(24), SWP_NOZORDER);
            SetWindowPos(GetDlgItem(self.hwnd, ID_BTN_SELF), 0, self.sc(70), self.sc(y), self.sc(68), self.sc(24), SWP_NOZORDER);
            SetWindowPos(GetDlgItem(self.hwnd, ID_BTN_GITHUB), 0, self.sc(178), self.sc(y), self.sc(126), self.sc(24), SWP_NOZORDER);

            let sy = y + 34;
            let show_s = if self.settings_open { SW_SHOW } else { SW_HIDE };
            for id in [ID_EDIT_SERVER, ID_EDIT_USER, ID_EDIT_PASS, ID_CHK_AUTO, ID_CHK_START, ID_BTN_SAVE] {
                ShowWindow(GetDlgItem(self.hwnd, id), show_s);
            }
            if self.settings_open {
                // Inner edits centered vertically inside 30px rounded boxes
                SetWindowPos(GetDlgItem(self.hwnd, ID_EDIT_SERVER), 0, self.sc(34), self.sc(sy + 18), self.sc(252), self.sc(18), SWP_NOZORDER);
                SetWindowPos(GetDlgItem(self.hwnd, ID_EDIT_USER), 0, self.sc(34), self.sc(sy + 54), self.sc(252), self.sc(18), SWP_NOZORDER);
                SetWindowPos(GetDlgItem(self.hwnd, ID_EDIT_PASS), 0, self.sc(34), self.sc(sy + 90), self.sc(252), self.sc(18), SWP_NOZORDER);
                SetWindowPos(GetDlgItem(self.hwnd, ID_CHK_AUTO), 0, self.sc(26), self.sc(sy + 120), self.sc(90), self.sc(22), SWP_NOZORDER);
                SetWindowPos(GetDlgItem(self.hwnd, ID_CHK_START), 0, self.sc(204), self.sc(sy + 120), self.sc(90), self.sc(22), SWP_NOZORDER);
                SetWindowPos(GetDlgItem(self.hwnd, ID_BTN_SAVE), 0, self.sc(26), self.sc(sy + 148), self.sc(268), self.sc(30), SWP_NOZORDER);
            }

            InvalidateRect(self.hwnd, null(), 1);
        }
    }

    fn update_tray_tip(&mut self, text: &str) {
        if !self.tray_added || text == self.last_tip {
            return;
        }
        self.last_tip = text.to_string();
        unsafe {
            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as DWORD;
            nid.hWnd = self.hwnd;
            nid.uID = 1;
            nid.uFlags = NIF_TIP;
            let wide = to_wide(text);
            let n = wide.len().min(127);
            nid.szTip[..n].copy_from_slice(&wide[..n]);
            Shell_NotifyIconW(NIM_MODIFY, &nid);
        }
    }

    fn duration_string(&self) -> String {
        if self.state == ConnState::Connected {
            if let Some(t0) = self.connected_at {
                let sec = t0.elapsed().as_secs();
                return format!("{:02}:{:02}:{:02}", sec / 3600, (sec % 3600) / 60, sec % 60);
            }
        }
        "00:00:00".to_string()
    }

    fn set_state(&mut self, st: ConnState, text: &str) {
        self.state = st;
        self.status_text = text.to_string();
        if st == ConnState::Connected {
            if self.connected_at.is_none() {
                self.connected_at = Some(Instant::now());
            }
        } else if st == ConnState::Disconnected || st == ConnState::Error {
            self.connected_at = None;
            self.update_tray_tip(&format!("BTBU LVPN - {text}"));
        }
        unsafe {
            InvalidateRect(self.hwnd, null(), 0);
            InvalidateRect(GetDlgItem(self.hwnd, ID_BTN_MAIN), null(), 0);
        }
    }

    fn set_hint(&mut self, msg: &str, is_err: bool) {
        let had = !self.hint_text.is_empty();
        self.hint_text = msg.to_string();
        self.hint_is_error = is_err;
        if had != !self.hint_text.is_empty() || !self.hint_text.is_empty() {
            self.layout_controls(false);
        } else {
            unsafe { InvalidateRect(self.hwnd, null(), 0); }
        }
    }

    fn toggle_settings(&mut self, force: Option<bool>, center: bool) {
        let target = force.unwrap_or(!self.settings_open);
        if target == self.settings_open {
            return;
        }
        self.settings_open = target;
        self.layout_controls(center);
    }

    fn read_edit(&self, id: i32) -> String {
        unsafe {
            let h = GetDlgItem(self.hwnd, id);
            let mut buf = [0u16; 256];
            let len = GetWindowTextW(h, buf.as_mut_ptr(), 256);
            if len <= 0 { String::new() } else { String::from_utf16_lossy(&buf[..len as usize]) }
        }
    }

    fn write_edit(&self, id: i32, text: &str) {
        unsafe {
            let w = to_wide(text);
            SetWindowTextW(GetDlgItem(self.hwnd, id), w.as_ptr());
        }
    }

    fn show_window(&self) {
        unsafe {
            ShowWindow(self.hwnd, SW_SHOW);
            ShowWindow(self.hwnd, SW_RESTORE);
            SetForegroundWindow(self.hwnd);
        }
    }

    fn hide_to_tray(&mut self) {
        self.hover_id = 0;
        unsafe { ShowWindow(self.hwnd, SW_HIDE); }
    }

    fn save_settings_from_ui(&mut self) {
        let srv = self.read_edit(ID_EDIT_SERVER);
        let usr = self.read_edit(ID_EDIT_USER).trim().to_string();
        let pwd = self.read_edit(ID_EDIT_PASS);
        if usr.is_empty() || pwd.is_empty() {
            self.set_hint("请输入学号和密码", true);
            return;
        }
        self.cfg.server = if srv.trim().is_empty() { DEFAULT_SERVER.to_string() } else { srv.trim().to_string() };
        self.cfg.username = usr;
        self.cfg.password = pwd;
        let _ = save_config(&self.cfg);
        self.write_edit(ID_EDIT_SERVER, &self.cfg.server);
        self.set_hint("凭据已加密保存", false);
        self.toggle_settings(Some(false), false);
    }

    fn start_primary_action(&mut self) {
        if self.busy { return; }
        if self.state == ConnState::Connected {
            self.busy = true;
            self.set_hint("", false);
            self.set_state(ConnState::Disconnecting, "正在断开...");
            let hwnd = self.hwnd;
            std::thread::spawn(move || {
                let (ok, err) = disconnect_vpn();
                write_log(&format!("disconnect: ok={ok}, err={err}"));
                push_event(hwnd, BgEvent::DisconnectDone { ok, err });
            });
            return;
        }

        let server = {
            let s = self.read_edit(ID_EDIT_SERVER);
            if s.trim().is_empty() { DEFAULT_SERVER.to_string() } else { s.trim().to_string() }
        };
        let user = self.read_edit(ID_EDIT_USER).trim().to_string();
        let pass = self.read_edit(ID_EDIT_PASS);
        if user.is_empty() || pass.is_empty() {
            self.show_window();
            self.toggle_settings(Some(true), false);
            self.set_hint("请先填写并保存学号与密码", true);
            return;
        }

        self.cfg.username = user.clone();
        self.cfg.password = pass.clone();
        self.cfg.server = server.clone();
        let _ = save_config(&self.cfg);
        write_log(&format!("on_primary_click: server={server}, user={user}"));

        self.busy = true;
        self.set_hint("", false);
        self.set_state(ConnState::Triggering, "触发短信中...");
        let hwnd = self.hwnd;
        std::thread::spawn(move || {
            if let Err(e) = ensure_vpn_profile(&server) {
                write_log(&format!("ensure_vpn_profile failed: {e}"));
                push_event(hwnd, BgEvent::FirstDialDone { ok: false, immediate: false, err: short_ras_error(&e) });
                return;
            }
            let (code, out) = run_cmd("rasdial", &[VPN_NAME, &user, &pass]);
            write_log(&format!("first_dial code={code}, out={out}"));
            if code == 0 {
                push_event(hwnd, BgEvent::FirstDialDone { ok: true, immediate: true, err: String::new() });
            } else if code == -1 || out.contains("868") || out.contains("800") || out.contains("678") || out.contains("809") || out.contains("789") {
                push_event(hwnd, BgEvent::FirstDialDone { ok: false, immediate: false, err: short_ras_error(&out) });
            } else {
                push_event(hwnd, BgEvent::FirstDialDone { ok: true, immediate: false, err: String::new() });
            }
        });
    }

    fn submit_otp(&mut self) {
        if self.busy { return; }
        let otp = self.read_edit(ID_EDIT_OTP).trim().to_string();
        if otp.is_empty() {
            self.set_hint("请输入短信验证码", true);
            return;
        }
        let user = self.cfg.username.clone();
        self.busy = true;
        self.set_hint("", false);
        self.set_state(ConnState::Verifying, "正在验证...");
        let hwnd = self.hwnd;
        std::thread::spawn(move || {
            let (code, out) = run_cmd("rasdial", &[VPN_NAME, &user, &otp]);
            write_log(&format!("second_dial code={code}, out={out}"));
            if code == 0 {
                push_event(hwnd, BgEvent::SecondDialDone { ok: true, err: String::new() });
            } else {
                push_event(hwnd, BgEvent::SecondDialDone { ok: false, err: short_ras_error(&out) });
            }
        });
    }
}

unsafe extern "system" fn btn_sub_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    extern "system" {
        fn GetParent(hWnd: HWND) -> HWND;
        fn GetDlgCtrlID(hWnd: HWND) -> i32;
    }
    if msg == WM_ERASEBKGND {
        return 1;
    }
    if msg == 0x0007 || msg == 0x0008 {
        // WM_SETFOCUS / WM_KILLFOCUS: prevent ComCtl32 default focus paint
        InvalidateRect(hwnd, null(), 0);
        return 0;
    }
    let parent = GetParent(hwnd);
    let ptr = winapi_get_user_data(parent);
    if !ptr.is_null() {
        let st = &mut *ptr;
        let id = GetDlgCtrlID(hwnd);
        if msg == WM_MOUSEMOVE {
            SetCursor(LoadCursorW(0, 32649 as *const u16)); // IDC_HAND
            if st.hover_id != id {
                st.hover_id = id;
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as DWORD,
                    dwFlags: 0x0000_0002, // TME_LEAVE
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                TrackMouseEvent(&mut tme);
                InvalidateRect(hwnd, null(), 0);
            }
            return 0;
        } else if msg == WM_MOUSELEAVE {
            if st.hover_id == id {
                st.hover_id = 0;
                InvalidateRect(hwnd, null(), 0);
            }
            return 0;
        }
    }
    CallWindowProcW(ORIG_BTN_PROC, hwnd, msg, wparam, lparam)
}

unsafe extern "system" fn edit_sub_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    extern "system" {
        fn GetParent(hWnd: HWND) -> HWND;
        fn GetDlgCtrlID(hWnd: HWND) -> i32;
    }
    if msg == WM_KEYDOWN && wparam == VK_RETURN {
        let parent = GetParent(hwnd);
        let ptr = winapi_get_user_data(parent);
        if !ptr.is_null() {
            let st = &mut *ptr;
            let id = GetDlgCtrlID(hwnd);
            if id == ID_EDIT_OTP {
                st.submit_otp();
                return 0;
            } else if id == ID_EDIT_PASS || id == ID_EDIT_USER || id == ID_EDIT_SERVER {
                st.save_settings_from_ui();
                return 0;
            }
        }
    }
    CallWindowProcW(ORIG_EDIT_PROC, hwnd, msg, wparam, lparam)
}

unsafe fn create_ctl(hwnd: HWND, hinst: HINSTANCE, cls: &str, text: &str, style: DWORD, id: i32, font: HFONT) -> HWND {
    let c = to_wide(cls);
    let t = to_wide(text);
    let h = CreateWindowExW(0, c.as_ptr(), t.as_ptr(), WS_CHILD | style, 0, 0, 10, 10, hwnd, id as HMENU, hinst, null_mut());
    SendMessageW(h, WM_SETFONT, font as WPARAM, 1);
    if cls == "BUTTON" {
        let old = set_wnd_proc(h, btn_sub_proc as *const () as isize);
        if ORIG_BTN_PROC == 0 { ORIG_BTN_PROC = old; }
    } else if cls == "EDIT" {
        let old = set_wnd_proc(h, edit_sub_proc as *const () as isize);
        if ORIG_EDIT_PROC == 0 { ORIG_EDIT_PROC = old; }
    }
    h
}

unsafe fn set_cue(hwnd: HWND, id: i32, cue: &str) {
    let w = to_wide(cue);
    SendMessageW(GetDlgItem(hwnd, id), EM_SETCUEBANNER, 0, w.as_ptr() as LPARAM);
}

unsafe fn add_tray(hwnd: HWND, hinst: HINSTANCE) -> bool {
    let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as DWORD;
    nid.hWnd = hwnd;
    nid.uID = 1;
    nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    nid.uCallbackMessage = WM_TRAYICON;
    nid.hIcon = LoadIconW(hinst, 1 as *const u16);
    let tip = to_wide("BTBU LVPN - 未连接");
    nid.szTip[..tip.len()].copy_from_slice(&tip);
    Shell_NotifyIconW(NIM_ADD, &nid) != 0
}

unsafe fn remove_tray(hwnd: HWND) {
    let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as DWORD;
    nid.hWnd = hwnd;
    nid.uID = 1;
    Shell_NotifyIconW(NIM_DELETE, &nid);
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let ptr = winapi_get_user_data(hwnd);
    if msg == WM_CREATE {
        let cs_ptr = *(lparam as *const *mut AppState);
        winapi_set_user_data(hwnd, cs_ptr);
        let cs = &mut *cs_ptr;
        cs.hwnd = hwnd;
        cs.dpi = GetDpiForWindow(hwnd).max(96) as i32;
        cs.rebuild_theme();
        cs.rebuild_fonts();

        let hinst = cs.hinst;
        let hicon = LoadIconW(hinst, 1 as *const u16);
        SendMessageW(hwnd, WM_SETICON, 0, hicon);
        SendMessageW(hwnd, WM_SETICON, 1, hicon);

        if windows_build_number() >= 22000 {
            let val: DWORD = 2;
            DwmSetWindowAttribute(hwnd, 33, &val as *const DWORD as *const core::ffi::c_void, 4);
        }

        create_ctl(hwnd, hinst, "BUTTON", "—", BS_OWNERDRAW | WS_VISIBLE, ID_BTN_MIN, cs.font_title);
        create_ctl(hwnd, hinst, "BUTTON", "✕", BS_OWNERDRAW | WS_VISIBLE, ID_BTN_CLOSE, cs.font_title);
        create_ctl(hwnd, hinst, "BUTTON", "连接 VPN", BS_OWNERDRAW | WS_VISIBLE, ID_BTN_MAIN, cs.font_bold);

        let edit_st = WS_TABSTOP | ES_AUTOHSCROLL;
        create_ctl(hwnd, hinst, "EDIT", "", edit_st | ES_CENTER, ID_EDIT_OTP, cs.font_mono);
        set_cue(hwnd, ID_EDIT_OTP, "输入 6 位短信验证码");
        create_ctl(hwnd, hinst, "BUTTON", "确认", BS_OWNERDRAW, ID_BTN_OTP_OK, cs.font_regular);
        create_ctl(hwnd, hinst, "BUTTON", "✕", BS_OWNERDRAW, ID_BTN_OTP_CANCEL, cs.font_regular);

        create_ctl(hwnd, hinst, "BUTTON", "设置", BS_OWNERDRAW | WS_VISIBLE, ID_BTN_SETTINGS, cs.font_small);
        create_ctl(hwnd, hinst, "BUTTON", "校园网服务", BS_OWNERDRAW | WS_VISIBLE, ID_BTN_SELF, cs.font_small);
        create_ctl(hwnd, hinst, "BUTTON", "lztttt/BTBU-LVPN", BS_OWNERDRAW | WS_VISIBLE, ID_BTN_GITHUB, cs.font_small);

        create_ctl(hwnd, hinst, "EDIT", &cs.cfg.server, edit_st, ID_EDIT_SERVER, cs.font_regular);
        set_cue(hwnd, ID_EDIT_SERVER, "服务器 (lvpn.btbu.edu.cn)");
        create_ctl(hwnd, hinst, "EDIT", &cs.cfg.username, edit_st, ID_EDIT_USER, cs.font_regular);
        set_cue(hwnd, ID_EDIT_USER, "学号 / 工号");
        let hpass = create_ctl(hwnd, hinst, "EDIT", &cs.cfg.password, edit_st | ES_PASSWORD, ID_EDIT_PASS, cs.font_regular);
        set_cue(hwnd, ID_EDIT_PASS, "统一身份认证密码");
        if cs.cfg.password.is_empty() {
            SendMessageW(hpass, EM_SETPASSWORDCHAR, 0, 0);
        }

        create_ctl(hwnd, hinst, "BUTTON", "自动连接", BS_OWNERDRAW | WS_TABSTOP, ID_CHK_AUTO, cs.font_small);
        create_ctl(hwnd, hinst, "BUTTON", "开机自启", BS_OWNERDRAW | WS_TABSTOP, ID_CHK_START, cs.font_small);
        create_ctl(hwnd, hinst, "BUTTON", "保存设置", BS_OWNERDRAW, ID_BTN_SAVE, cs.font_small);

        let open_init = cs.cfg.username.is_empty() || cs.cfg.password.is_empty();
        cs.settings_open = open_init;
        cs.layout_controls(true);
        cs.tray_added = add_tray(hwnd, hinst);
        SetTimer(hwnd, TIMER_TICK, 1000, null());

        std::thread::spawn(move || {
            let dur = get_vpn_connect_duration_sec();
            let result = if dur.is_some() { dur } else if is_connected() { Some(0.0) } else { None };
            push_event(hwnd, BgEvent::InitialStatus(result));
        });
        return 0;
    }

    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let st = &mut *ptr;

    match msg {
        WM_NCHITTEST => {
            let hit = DefWindowProcW(hwnd, msg, wparam, lparam);
            if hit == 1 {
                let mut rc = RECT::default();
                GetWindowRect(hwnd, &mut rc);
                let y = ((lparam >> 16) as i16) as i32 - rc.top;
                if y < st.sc(34) {
                    return HTCAPTION;
                }
            }
            return hit;
        }
        WM_ERASEBKGND => return 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut rc = RECT::default();
            GetClientRect(hwnd, &mut rc);
            FillRect(hdc, &rc, st.brush_bg);

            SetBkMode(hdc, TRANSPARENT);
            draw_premul_bgra(hdc, SHIELD_BGRA, 16, 16, st.sc(16), st.sc(10), st.sc(16), st.sc(16));
            SelectObject(hdc, st.font_title);
            SetTextColor(hdc, st.pal.muted);
            let title_w = to_wide("BTBU LVPN");
            let mut trc = RECT { left: st.sc(38), top: st.sc(9), right: st.sc(200), bottom: st.sc(28) };
            DrawTextW(hdc, title_w.as_ptr(), -1, &mut trc, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

            // Smooth anti-aliased status dot
            let dot_color = match st.state {
                ConnState::Connected => st.pal.success,
                ConnState::Triggering | ConnState::Verifying => st.pal.accent,
                ConnState::WaitingOtp | ConnState::Disconnecting => st.pal.warn,
                ConnState::Error => st.pal.danger,
                _ => st.pal.muted,
            };
            gdiplus_circle(hdc, st.sc(16) as f32, st.sc(43) as f32, st.sc(10) as f32, dot_color);

            SelectObject(hdc, st.font_bold);
            SetTextColor(hdc, st.pal.text);
            let st_w = to_wide(&st.status_text);
            let mut src = RECT { left: st.sc(32), top: st.sc(38), right: st.sc(210), bottom: st.sc(58) };
            DrawTextW(hdc, st_w.as_ptr(), -1, &mut src, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

            SelectObject(hdc, st.font_mono);
            SetTextColor(hdc, if st.state == ConnState::Connected { st.pal.text } else { st.pal.muted });
            let dur_w = to_wide(&st.duration_string());
            let mut drc = RECT { left: st.sc(210), top: st.sc(38), right: st.sc(304), bottom: st.sc(58) };
            DrawTextW(hdc, dur_w.as_ptr(), -1, &mut drc, 0x0002 | DT_VCENTER | DT_SINGLELINE);

            // OTP rounded border
            if st.awaiting_otp {
                gdiplus_round_rect(
                    hdc,
                    st.sc(16) as f32,
                    st.sc(68) as f32,
                    st.sc(184) as f32,
                    st.sc(38) as f32,
                    st.sc(8) as f32,
                    Some(st.pal.input_bg),
                    Some((st.pal.border, 1.0)),
                );
            }

            let mut y = 114;
            if !st.hint_text.is_empty() {
                let hh = if st.hint_text.chars().count() > 22 { 32 } else { 18 };
                SelectObject(hdc, st.font_small);
                SetTextColor(hdc, if st.hint_is_error { st.pal.danger } else { st.pal.success });
                let hw = to_wide(&st.hint_text);
                let mut hrc = RECT { left: st.sc(16), top: st.sc(y), right: st.sc(304), bottom: st.sc(y + hh) };
                DrawTextW(hdc, hw.as_ptr(), -1, &mut hrc, DT_LEFT | DT_WORDBREAK);
                y += hh + 2;
            }

            if st.settings_open {
                let sy = y + 34;
                gdiplus_round_rect(
                    hdc,
                    st.sc(16) as f32,
                    st.sc(sy) as f32,
                    st.sc(288) as f32,
                    st.sc(190) as f32,
                    st.sc(10) as f32,
                    Some(st.pal.panel),
                    Some((st.pal.border, 1.0)),
                );
                for dy in [12, 48, 84] {
                    gdiplus_round_rect(
                        hdc,
                        st.sc(26) as f32,
                        st.sc(sy + dy) as f32,
                        st.sc(268) as f32,
                        st.sc(30) as f32,
                        st.sc(6) as f32,
                        Some(st.pal.input_bg),
                        Some((st.pal.border, 1.0)),
                    );
                }
            }

            EndPaint(hwnd, &ps);
            return 0;
        }
        WM_DRAWITEM => {
            let dis = &*(lparam as *const DRAWITEMSTRUCT);
            let id = dis.CtlID as i32;
            let dst_dc = dis.hDC;
            let rc_orig = dis.rcItem;
            let w = rc_orig.right - rc_orig.left;
            let h = rc_orig.bottom - rc_orig.top;
            if w <= 0 || h <= 0 {
                return 1;
            }
            let mem_dc = CreateCompatibleDC(dst_dc);
            let mem_bmp = CreateCompatibleBitmap(dst_dc, w, h);
            let old_bmp = SelectObject(mem_dc, mem_bmp);
            let hdc = mem_dc;
            let mut rc = RECT { left: 0, top: 0, right: w, bottom: h };
            let pressed = (dis.itemState & 1) != 0;
            let hovered = st.hover_id == id;

            // Owner-drawn checkboxes inside settings panel
            if id == ID_CHK_AUTO || id == ID_CHK_START {
                FillRect(hdc, &rc, st.brush_panel);
                let checked = if id == ID_CHK_AUTO { st.cfg.auto_connect } else { st.autostart_checked };
                let box_sz = st.sc(15) as f32;
                let by = ((rc.bottom - rc.top) as f32 - box_sz) / 2.0;
                if checked {
                    gdiplus_round_rect(hdc, 1.0, by, box_sz, box_sz, st.sc(4) as f32, Some(st.pal.accent), None);
                    SetBkMode(hdc, TRANSPARENT);
                    SetTextColor(hdc, rgb(255, 255, 255));
                    SelectObject(hdc, st.font_small);
                    let ck = to_wide("✓");
                    let mut crc = RECT { left: 1, top: by as i32, right: 1 + box_sz as i32, bottom: (by + box_sz) as i32 };
                    DrawTextW(hdc, ck.as_ptr(), -1, &mut crc, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                } else {
                    gdiplus_round_rect(
                        hdc,
                        1.0,
                        by,
                        box_sz,
                        box_sz,
                        st.sc(4) as f32,
                        Some(st.pal.input_bg),
                        Some((if hovered { st.pal.accent } else { st.pal.border }, 1.2)),
                    );
                }
                SetBkMode(hdc, TRANSPARENT);
                SetTextColor(hdc, st.pal.text);
                SelectObject(hdc, st.font_small);
                rc.left += st.sc(21);
                let txt = to_wide(if id == ID_CHK_AUTO { "自动连接" } else { "开机自启" });
                DrawTextW(hdc, txt.as_ptr(), -1, &mut rc, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
                BitBlt(dst_dc, rc_orig.left, rc_orig.top, w, h, mem_dc, 0, 0, 0x00CC_0020);
                SelectObject(mem_dc, old_bmp);
                DeleteObject(mem_bmp);
                DeleteDC(mem_dc);
                return 1;
            }

            let mut bg = st.pal.bg;
            let mut fg = st.pal.muted;
            let mut round = false;
            let mut border = false;

            if id == ID_BTN_MAIN {
                round = true;
                fg = rgb(255, 255, 255);
                bg = if st.state == ConnState::Connected {
                    if pressed || hovered { st.pal.danger_hover } else { st.pal.danger }
                } else {
                    if pressed || hovered { st.pal.accent_hover } else { st.pal.accent }
                };
            } else if id == ID_BTN_OTP_OK || id == ID_BTN_SAVE {
                round = true;
                fg = rgb(255, 255, 255);
                bg = if pressed || hovered { st.pal.accent_hover } else { st.pal.accent };
            } else if id == ID_BTN_OTP_CANCEL {
                round = true;
                border = true;
                bg = if pressed || hovered { st.pal.btn_ghost_hover } else { st.pal.bg };
                fg = st.pal.text;
            } else if id == ID_BTN_CLOSE && (pressed || hovered) {
                round = true;
                bg = st.pal.danger;
                fg = rgb(255, 255, 255);
            } else if pressed || hovered {
                round = true;
                bg = st.pal.btn_ghost_hover;
                fg = st.pal.text;
            }

            FillRect(hdc, &rc, if id == ID_BTN_SAVE { st.brush_panel } else { st.brush_bg });
            if round {
                let is_large = id == ID_BTN_MAIN || id == ID_BTN_OTP_OK || id == ID_BTN_OTP_CANCEL || id == ID_BTN_SAVE;
                let rad = st.sc(if is_large { 8 } else { 6 }) as f32;
                let inset = if border { 0.5 } else { 0.0 };
                gdiplus_round_rect(
                    hdc,
                    rc.left as f32 + inset,
                    rc.top as f32 + inset,
                    (rc.right - rc.left) as f32 - inset * 2.0,
                    (rc.bottom - rc.top) as f32 - inset * 2.0,
                    rad,
                    Some(bg),
                    if border { Some((st.pal.border, 1.0)) } else { None },
                );
            }

            let font = match id {
                ID_BTN_MIN | ID_BTN_CLOSE => st.font_title,
                ID_BTN_MAIN => st.font_bold,
                ID_BTN_OTP_OK | ID_BTN_OTP_CANCEL => st.font_regular,
                _ => st.font_small,
            };
            SelectObject(hdc, font);
            SetBkMode(hdc, TRANSPARENT);
            SetTextColor(hdc, fg);
            let mut label = match id {
                ID_BTN_MAIN => if st.state == ConnState::Connected { "断开连接".into() } else { "连接 VPN".into() },
                ID_BTN_SETTINGS => if st.settings_open { "设置 ▴".into() } else { "设置 ▾".into() },
                _ => st.read_edit(id),
            };
            if id == ID_BTN_GITHUB {
                let gh_bgra = if st.dark { GH_DARK_BGRA } else { GH_LIGHT_BGRA };
                let iy = (rc.bottom - rc.top - st.sc(14)) / 2;
                draw_premul_bgra(hdc, gh_bgra, 14, 14, st.sc(8), iy, st.sc(14), st.sc(14));
                rc.left += st.sc(26);
                label = "lztttt/BTBU-LVPN".to_string();
                let w_txt = to_wide(&label);
                DrawTextW(hdc, w_txt.as_ptr(), -1, &mut rc, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
            } else {
                let w_txt = to_wide(&label);
                DrawTextW(hdc, w_txt.as_ptr(), -1, &mut rc, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            }
            BitBlt(dst_dc, rc_orig.left, rc_orig.top, w, h, mem_dc, 0, 0, 0x00CC_0020);
            SelectObject(mem_dc, old_bmp);
            DeleteObject(mem_bmp);
            DeleteDC(mem_dc);
            return 1;
        }
        WM_CTLCOLORBTN => {
            let cid = extern_get_dlg_ctrl_id(lparam as HWND);
            if cid == ID_CHK_AUTO || cid == ID_CHK_START || cid == ID_BTN_SAVE {
                return st.brush_panel;
            }
            return st.brush_bg;
        }
        WM_CTLCOLOREDIT => {
            let hdc = wparam as HDC;
            SetBkColor(hdc, st.pal.input_bg);
            SetTextColor(hdc, st.pal.text);
            return st.brush_input;
        }
        WM_COMMAND => {
            let id = (wparam & 0xFFFF) as i32;
            let code = ((wparam >> 16) & 0xFFFF) as u32;
            if id == ID_EDIT_PASS && code == 0x0100 {
                SendMessageW(lparam as HWND, EM_SETPASSWORDCHAR, '•' as WPARAM, 0);
            } else if id == ID_EDIT_PASS && code == 0x0200 {
                if st.read_edit(ID_EDIT_PASS).is_empty() {
                    SendMessageW(lparam as HWND, EM_SETPASSWORDCHAR, 0, 0);
                }
            } else if code == 0 {
                match id {
                    ID_BTN_MIN | ID_BTN_CLOSE => st.hide_to_tray(),
                    ID_BTN_MAIN => st.start_primary_action(),
                    ID_BTN_OTP_OK => st.submit_otp(),
                    ID_BTN_OTP_CANCEL => {
                        if !st.busy {
                            st.awaiting_otp = false;
                            st.set_hint("", false);
                            st.set_state(ConnState::Disconnected, "未连接");
                            st.layout_controls(false);
                        }
                    }
                    ID_BTN_SETTINGS => st.toggle_settings(None, false),
                    ID_BTN_SELF => open_url(SELF_SERVICE_URL),
                    ID_BTN_GITHUB => open_url(GITHUB_URL),
                    ID_CHK_AUTO => {
                        st.cfg.auto_connect = !st.cfg.auto_connect;
                        if !st.cfg.username.is_empty() && !st.cfg.password.is_empty() {
                            let _ = save_config(&st.cfg);
                        }
                        InvalidateRect(GetDlgItem(hwnd, ID_CHK_AUTO), null(), 0);
                    }
                    ID_CHK_START => {
                        let next = !st.autostart_checked;
                        match set_autostart(next) {
                            Ok(()) => {
                                st.autostart_checked = next;
                                st.set_hint(if next { "已开启开机自启" } else { "已取消开机自启" }, false);
                            }
                            Err(e) => st.set_hint(&format!("设置失败: {e}"), true),
                        }
                        InvalidateRect(GetDlgItem(hwnd, ID_CHK_START), null(), 0);
                    }
                    ID_BTN_SAVE => st.save_settings_from_ui(),
                    _ => {}
                }
            }
            return 0;
        }
        WM_TIMER => {
            if st.state == ConnState::Connected {
                st.tick_count += 1;
                if st.tick_count % 10 == 0 {
                    std::thread::spawn(move || {
                        let alive = is_connected();
                        push_event(hwnd, BgEvent::StillAlive(alive));
                    });
                }
                let dur = st.duration_string();
                st.update_tray_tip(&format!("BTBU LVPN - 已连接 ({dur})"));
                let r = RECT { left: st.sc(200), top: st.sc(36), right: st.sc(308), bottom: st.sc(60) };
                InvalidateRect(hwnd, &r, 0);
            }
            return 0;
        }
        WM_APP_UPDATE => {
            let mut events = Vec::new();
            if let Some(q) = BG_QUEUE.get() {
                if let Ok(mut g) = q.lock() {
                    events.append(&mut *g);
                }
            }
            for ev in events {
                match ev {
                    BgEvent::InitialStatus(Some(sec)) => {
                        st.connected_at = Some(Instant::now() - Duration::from_secs_f64(sec));
                        st.set_state(ConnState::Connected, "已连接");
                    }
                    BgEvent::InitialStatus(None) => {
                        st.set_state(ConnState::Disconnected, "未连接");
                        if st.cfg.auto_connect && !st.cfg.username.is_empty() && !st.cfg.password.is_empty() {
                            st.start_primary_action();
                        }
                    }
                    BgEvent::FirstDialDone { ok: true, immediate: true, .. } => {
                        st.busy = false;
                        st.awaiting_otp = false;
                        st.set_hint("", false);
                        st.set_state(ConnState::Connected, "已连接");
                        st.layout_controls(false);
                    }
                    BgEvent::FirstDialDone { ok: true, immediate: false, .. } => {
                        st.busy = false;
                        st.awaiting_otp = true;
                        st.set_state(ConnState::WaitingOtp, "等待验证码");
                        st.set_hint("已发送短信，请输入 6 位验证码", false);
                        st.write_edit(ID_EDIT_OTP, "");
                        st.show_window();
                        st.layout_controls(false);
                        SetFocus(GetDlgItem(hwnd, ID_EDIT_OTP));
                    }
                    BgEvent::FirstDialDone { ok: false, err, .. } => {
                        st.busy = false;
                        st.awaiting_otp = false;
                        st.set_state(ConnState::Error, "连接失败");
                        st.set_hint(&err, true);
                        st.layout_controls(false);
                    }
                    BgEvent::SecondDialDone { ok: true, .. } => {
                        st.busy = false;
                        st.awaiting_otp = false;
                        st.set_hint("", false);
                        st.set_state(ConnState::Connected, "已连接");
                        st.layout_controls(false);
                    }
                    BgEvent::SecondDialDone { ok: false, err } => {
                        st.busy = false;
                        st.set_state(ConnState::Error, "验证失败");
                        st.set_hint(&err, true);
                        SetFocus(GetDlgItem(hwnd, ID_EDIT_OTP));
                    }
                    BgEvent::DisconnectDone { ok, err } => {
                        st.busy = false;
                        if ok || !is_connected() {
                            st.set_state(ConnState::Disconnected, "未连接");
                        } else {
                            st.set_state(ConnState::Connected, "已连接");
                            st.set_hint(&short_ras_error(&err), true);
                        }
                    }
                    BgEvent::StillAlive(alive) => {
                        if !alive && st.state == ConnState::Connected {
                            st.set_state(ConnState::Disconnected, "未连接");
                        }
                    }
                }
            }
            return 0;
        }
        WM_TRAYICON => {
            let ev = lparam as UINT;
            if ev == WM_LBUTTONUP || ev == WM_LBUTTONDBLCLK {
                st.show_window();
            } else if ev == WM_RBUTTONUP {
                let menu = CreatePopupMenu();
                let show_t = to_wide("显示窗口");
                let tog_t = to_wide(if st.state == ConnState::Connected { "断开连接" } else { "连接 VPN" });
                let self_t = to_wide("校园网服务");
                let exit_t = to_wide("退出");
                AppendMenuW(menu, MF_STRING, CMD_TRAY_SHOW, show_t.as_ptr());
                AppendMenuW(menu, MF_STRING, CMD_TRAY_TOGGLE, tog_t.as_ptr());
                AppendMenuW(menu, MF_STRING, CMD_TRAY_SELF, self_t.as_ptr());
                AppendMenuW(menu, MF_SEPARATOR, 0, null());
                AppendMenuW(menu, MF_STRING, CMD_TRAY_EXIT, exit_t.as_ptr());

                let mut pt = POINT::default();
                GetCursorPos(&mut pt);
                SetForegroundWindow(hwnd);
                let cmd = TrackPopupMenu(menu, TPM_RIGHTALIGN | TPM_BOTTOMALIGN | TPM_RETURNCMD, pt.x, pt.y, 0, hwnd, null()) as usize;
                DestroyMenu(menu);
                match cmd {
                    CMD_TRAY_SHOW => st.show_window(),
                    CMD_TRAY_TOGGLE => st.start_primary_action(),
                    CMD_TRAY_SELF => open_url(SELF_SERVICE_URL),
                    CMD_TRAY_EXIT => {
                        remove_tray(hwnd);
                        DestroyWindow(hwnd);
                    }
                    _ => {}
                }
            }
            return 0;
        }
        WM_SHOW_INSTANCE => {
            st.show_window();
            return 0;
        }
        WM_SETTINGCHANGE => {
            st.rebuild_theme();
            InvalidateRect(hwnd, null(), 1);
            return 0;
        }
        WM_DPICHANGED => {
            let new_dpi = ((wparam >> 16) & 0xFFFF) as i32;
            if new_dpi >= 96 {
                st.dpi = new_dpi;
                st.rebuild_fonts();
                let font_map = [
                    (ID_BTN_MIN, st.font_title),
                    (ID_BTN_CLOSE, st.font_title),
                    (ID_BTN_MAIN, st.font_bold),
                    (ID_EDIT_OTP, st.font_mono),
                    (ID_BTN_OTP_OK, st.font_regular),
                    (ID_BTN_OTP_CANCEL, st.font_regular),
                    (ID_BTN_SETTINGS, st.font_small),
                    (ID_BTN_SELF, st.font_small),
                    (ID_BTN_GITHUB, st.font_small),
                    (ID_EDIT_SERVER, st.font_regular),
                    (ID_EDIT_USER, st.font_regular),
                    (ID_EDIT_PASS, st.font_regular),
                    (ID_CHK_AUTO, st.font_small),
                    (ID_CHK_START, st.font_small),
                    (ID_BTN_SAVE, st.font_small),
                ];
                for (id, f) in font_map {
                    let h = GetDlgItem(hwnd, id);
                    if h != 0 {
                        SendMessageW(h, WM_SETFONT, f as WPARAM, 1);
                    }
                }
                let suggested = &*(lparam as *const RECT);
                let w = st.sc(320);
                let h = st.sc(st.card_height());
                SetWindowPos(hwnd, 0, suggested.left, suggested.top, w, h, SWP_NOZORDER);
                st.layout_controls(false);
            }
            return 0;
        }
        WM_CLOSE => {
            st.hide_to_tray();
            return 0;
        }
        WM_DESTROY => {
            KillTimer(hwnd, TIMER_TICK);
            remove_tray(hwnd);
            PostQuitMessage(0);
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe fn winapi_get_user_data(hwnd: HWND) -> *mut AppState {
    extern "system" { fn GetWindowLongPtrW(hWnd: HWND, nIndex: i32) -> isize; }
    GetWindowLongPtrW(hwnd, -21) as *mut AppState
}

unsafe fn winapi_set_user_data(hwnd: HWND, ptr: *mut AppState) {
    extern "system" { fn SetWindowLongPtrW(hWnd: HWND, nIndex: i32, dwNewLong: isize) -> isize; }
    SetWindowLongPtrW(hwnd, -21, ptr as isize);
}

unsafe fn set_wnd_proc(hwnd: HWND, proc_addr: isize) -> isize {
    extern "system" { fn SetWindowLongPtrW(hWnd: HWND, nIndex: i32, dwNewLong: isize) -> isize; }
    SetWindowLongPtrW(hwnd, -4, proc_addr)
}

unsafe fn extern_get_dlg_ctrl_id(hwnd: HWND) -> i32 {
    extern "system" { fn GetDlgCtrlID(hWnd: HWND) -> i32; }
    GetDlgCtrlID(hwnd)
}

fn ensure_single_instance() -> bool {
    unsafe {
        let name = to_wide(SINGLE_MUTEX);
        MUTEX_HANDLE = CreateMutexW(null(), 0, name.as_ptr());
        if GetLastError() == 183 {
            let cls = to_wide(WIN_CLASS);
            let h = FindWindowW(cls.as_ptr(), null());
            if h != 0 {
                PostMessageW(h, WM_SHOW_INSTANCE, 0, 0);
            }
            return false;
        }
        true
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "-d" || a == "--disconnect") {
        let _ = disconnect_vpn();
        return;
    }
    if args.iter().any(|a| a == "-s" || a == "--status") {
        let _ = is_connected();
        return;
    }
    let start_in_tray = args.iter().any(|a| a == "--tray");

    if !ensure_single_instance() {
        return;
    }
    write_log("app_start (rust)");

    unsafe {
        let mut gp_token: usize = 0;
        let gp_in = GdiplusStartupInput {
            GdiplusVersion: 1,
            DebugEventCallback: 0,
            SuppressBackgroundThread: 0,
            SuppressExternalCodecs: 0,
        };
        GdiplusStartup(&mut gp_token, &gp_in, null_mut());

        let hinst = GetModuleHandleW(null());
        let cls_w = to_wide(WIN_CLASS);
        let title_w = to_wide("BTBU LVPN");
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as UINT,
            style: 0x0002 | 0x0001,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: LoadIconW(hinst, 1 as *const u16),
            hCursor: LoadCursorW(0, 32512 as *const u16),
            hbrBackground: 0,
            lpszMenuName: null(),
            lpszClassName: cls_w.as_ptr(),
            hIconSm: LoadIconW(hinst, 1 as *const u16),
        };
        RegisterClassExW(&wc);

        let state = Box::into_raw(Box::new(AppState {
            hwnd: 0,
            hinst,
            dpi: 96,
            dark: false,
            pal: current_palette(false),
            cfg: load_config(),
            autostart_checked: is_autostart_enabled(),
            state: ConnState::Checking,
            status_text: "检测中...".to_string(),
            hint_text: String::new(),
            hint_is_error: false,
            connected_at: None,
            settings_open: false,
            awaiting_otp: false,
            busy: false,
            hover_id: 0,
            tick_count: 0,
            last_tip: String::new(),
            tray_added: false,
            font_title: 0,
            font_bold: 0,
            font_regular: 0,
            font_small: 0,
            font_mono: 0,
            brush_bg: 0,
            brush_panel: 0,
            brush_input: 0,
        }));

        let style = WS_POPUP | 0x0200_0000 | if start_in_tray { 0 } else { WS_VISIBLE }; // WS_CLIPCHILDREN
        let hwnd = CreateWindowExW(
            WS_EX_CONTROLPARENT,
            cls_w.as_ptr(),
            title_w.as_ptr(),
            style,
            100,
            100,
            320,
            160,
            0,
            0,
            hinst,
            state as *mut core::ffi::c_void,
        );

        if hwnd != 0 {
            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, 0, 0, 0) > 0 {
                if IsDialogMessageW(hwnd, &msg) == 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        }
        if gp_token != 0 {
            GdiplusShutdown(gp_token);
        }
    }
}
