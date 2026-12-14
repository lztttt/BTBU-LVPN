#![allow(non_snake_case, non_camel_case_types, dead_code)]

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr::{null, null_mut};

pub type HWND = isize;
pub type HINSTANCE = isize;
pub type HICON = isize;
pub type HBRUSH = isize;
pub type HFONT = isize;
pub type HBITMAP = isize;
pub type HMENU = isize;
pub type HDC = isize;
pub type HANDLE = isize;
pub type HKEY = isize;
pub type HRGN = isize;
pub type HGDIOBJ = isize;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type BOOL = i32;
pub type DWORD = u32;
pub type WORD = u16;
pub type UINT = u32;
pub type BYTE = u8;

pub const WS_POPUP: DWORD = 0x8000_0000;
pub const WS_VISIBLE: DWORD = 0x1000_0000;
pub const WS_CHILD: DWORD = 0x4000_0000;
pub const WS_TABSTOP: DWORD = 0x0001_0000;
pub const WS_EX_CONTROLPARENT: DWORD = 0x0001_0000;
pub const WM_KEYDOWN: UINT = 0x0100;
pub const VK_RETURN: WPARAM = 0x0D;

pub const BS_OWNERDRAW: DWORD = 0x0000_000B;
pub const BS_AUTOCHECKBOX: DWORD = 0x0000_0003;
pub const ES_PASSWORD: DWORD = 0x0020;
pub const ES_AUTOHSCROLL: DWORD = 0x0080;
pub const ES_CENTER: DWORD = 0x0001;
pub const EM_SETPASSWORDCHAR: UINT = 0x00CC;
pub const EM_SETCUEBANNER: UINT = 0x1501;
pub const BM_GETCHECK: UINT = 0x00F0;
pub const BM_SETCHECK: UINT = 0x00F1;
pub const BST_CHECKED: usize = 1;
pub const BST_UNCHECKED: usize = 0;

pub const WM_CREATE: UINT = 0x0001;
pub const WM_DESTROY: UINT = 0x0002;
pub const WM_SIZE: UINT = 0x0005;
pub const WM_PAINT: UINT = 0x000F;
pub const WM_CLOSE: UINT = 0x0010;
pub const WM_ERASEBKGND: UINT = 0x0014;
pub const WM_SETFONT: UINT = 0x0030;
pub const WM_SETICON: UINT = 0x0080;
pub const WM_NCHITTEST: UINT = 0x0084;
pub const WM_COMMAND: UINT = 0x0111;
pub const WM_TIMER: UINT = 0x0113;
pub const WM_CTLCOLORSTATIC: UINT = 0x0138;
pub const WM_CTLCOLOREDIT: UINT = 0x0133;
pub const WM_CTLCOLORBTN: UINT = 0x0135;
pub const WM_DRAWITEM: UINT = 0x002B;
pub const WM_LBUTTONUP: UINT = 0x0202;
pub const WM_LBUTTONDBLCLK: UINT = 0x0203;
pub const WM_RBUTTONUP: UINT = 0x0205;
pub const WM_MOUSEMOVE: UINT = 0x0200;
pub const WM_MOUSELEAVE: UINT = 0x02A3;
pub const WM_SETTINGCHANGE: UINT = 0x001A;
pub const WM_DPICHANGED: UINT = 0x02E0;
pub const WM_USER: UINT = 0x0400;
pub const WM_TRAYICON: UINT = WM_USER + 20;
pub const WM_SHOW_INSTANCE: UINT = WM_USER + 21;
pub const WM_APP_UPDATE: UINT = WM_USER + 22;

pub const HTCAPTION: LRESULT = 2;
pub const SW_HIDE: i32 = 0;
pub const SW_SHOW: i32 = 5;
pub const SW_RESTORE: i32 = 9;
pub const SWP_NOMOVE: UINT = 0x0002;
pub const SWP_NOZORDER: UINT = 0x0004;

pub const NIM_ADD: DWORD = 0;
pub const NIM_MODIFY: DWORD = 1;
pub const NIM_DELETE: DWORD = 2;
pub const NIF_MESSAGE: UINT = 1;
pub const NIF_ICON: UINT = 2;
pub const NIF_TIP: UINT = 4;

pub const MF_STRING: UINT = 0x0000;
pub const MF_SEPARATOR: UINT = 0x0800;
pub const TPM_RIGHTALIGN: UINT = 0x0008;
pub const TPM_BOTTOMALIGN: UINT = 0x0020;
pub const TPM_RETURNCMD: UINT = 0x0100;

pub const HKEY_CURRENT_USER: HKEY = -2147483647isize;
pub const KEY_READ: DWORD = 0x20019;
pub const KEY_SET_VALUE: DWORD = 0x0002;
pub const REG_SZ: DWORD = 1;
pub const REG_DWORD: DWORD = 4;

pub const DT_CENTER: UINT = 0x0001;
pub const DT_VCENTER: UINT = 0x0004;
pub const DT_SINGLELINE: UINT = 0x0020;
pub const DT_LEFT: UINT = 0x0000;
pub const DT_WORDBREAK: UINT = 0x0010;
pub const TRANSPARENT: i32 = 1;
pub const PS_SOLID: i32 = 0;
pub const NULL_PEN: i32 = 8;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: UINT,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: DWORD,
    pub pt: POINT,
}

#[repr(C)]
pub struct WNDCLASSEXW {
    pub cbSize: UINT,
    pub style: UINT,
    pub lpfnWndProc: Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: HANDLE,
    pub hbrBackground: HBRUSH,
    pub lpszMenuName: *const u16,
    pub lpszClassName: *const u16,
    pub hIconSm: HICON,
}

#[repr(C)]
pub struct PAINTSTRUCT {
    pub hdc: HDC,
    pub fErase: BOOL,
    pub rcPaint: RECT,
    pub fRestore: BOOL,
    pub fIncUpdate: BOOL,
    pub rgbReserved: [BYTE; 32],
}

#[repr(C)]
pub struct DRAWITEMSTRUCT {
    pub CtlType: UINT,
    pub CtlID: UINT,
    pub itemID: UINT,
    pub itemAction: UINT,
    pub itemState: UINT,
    pub hwndItem: HWND,
    pub hDC: HDC,
    pub rcItem: RECT,
    pub itemData: usize,
}

#[repr(C)]
pub struct NOTIFYICONDATAW {
    pub cbSize: DWORD,
    pub hWnd: HWND,
    pub uID: UINT,
    pub uFlags: UINT,
    pub uCallbackMessage: UINT,
    pub hIcon: HICON,
    pub szTip: [u16; 128],
}

#[repr(C)]
pub struct CRYPT_INTEGER_BLOB {
    pub cbData: DWORD,
    pub pbData: *mut BYTE,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct GUID {
    pub Data1: DWORD,
    pub Data2: WORD,
    pub Data3: WORD,
    pub Data4: [BYTE; 8],
}

#[repr(C, packed(4))]
pub struct RASCONNW {
    pub dwSize: DWORD,
    pub hrasconn: HANDLE,
    pub szEntryName: [u16; 257],
    pub szDeviceType: [u16; 17],
    pub szDeviceName: [u16; 129],
    pub szPhonebook: [u16; 260],
    pub dwSubEntry: DWORD,
    pub guidEntry: GUID,
    pub dwFlags: DWORD,
    pub luid: u64,
    pub guidCorrelationId: GUID,
}

#[repr(C, packed(4))]
pub struct RAS_STATS {
    pub dwSize: DWORD,
    pub dwBytesXmited: DWORD,
    pub dwBytesRcved: DWORD,
    pub dwFramesXmited: DWORD,
    pub dwFramesRcved: DWORD,
    pub dwCrcErr: DWORD,
    pub dwTimeoutErr: DWORD,
    pub dwAlignmentErr: DWORD,
    pub dwHardwareOverrunErr: DWORD,
    pub dwFramingErr: DWORD,
    pub dwBufferOverrunErr: DWORD,
    pub dwCompressionRatioIn: DWORD,
    pub dwCompressionRatioOut: DWORD,
    pub dwBps: DWORD,
    pub dwConnectDuration: DWORD,
}

#[repr(C)]
pub struct BITMAPINFOHEADER {
    pub biSize: DWORD,
    pub biWidth: i32,
    pub biHeight: i32,
    pub biPlanes: WORD,
    pub biBitCount: WORD,
    pub biCompression: DWORD,
    pub biSizeImage: DWORD,
    pub biXPelsPerMeter: i32,
    pub biYPelsPerMeter: i32,
    pub biClrUsed: DWORD,
    pub biClrImportant: DWORD,
}

#[repr(C)]
pub struct BITMAPINFO {
    pub bmiHeader: BITMAPINFOHEADER,
    pub bmiColors: [DWORD; 1],
}

#[repr(C)]
pub struct BLENDFUNCTION {
    pub BlendOp: BYTE,
    pub BlendFlags: BYTE,
    pub SourceConstantAlpha: BYTE,
    pub AlphaFormat: BYTE,
}

#[repr(C)]
pub struct OSVERSIONINFOW {
    pub dwOSVersionInfoSize: DWORD,
    pub dwMajorVersion: DWORD,
    pub dwMinorVersion: DWORD,
    pub dwBuildNumber: DWORD,
    pub dwPlatformId: DWORD,
    pub szCSDVersion: [u16; 128],
}

#[repr(C)]
pub struct GdiplusStartupInput {
    pub GdiplusVersion: DWORD,
    pub DebugEventCallback: usize,
    pub SuppressBackgroundThread: BOOL,
    pub SuppressExternalCodecs: BOOL,
}

#[repr(C)]
pub struct TRACKMOUSEEVENT {
    pub cbSize: DWORD,
    pub dwFlags: DWORD,
    pub hwndTrack: HWND,
    pub dwHoverTime: DWORD,
}

extern "system" {
    pub fn GetModuleHandleW(lpModuleName: *const u16) -> HINSTANCE;
    pub fn RegisterClassExW(lpwcx: *const WNDCLASSEXW) -> WORD;
    pub fn CreateWindowExW(
        dwExStyle: DWORD,
        lpClassName: *const u16,
        lpWindowName: *const u16,
        dwStyle: DWORD,
        X: i32,
        Y: i32,
        nWidth: i32,
        nHeight: i32,
        hWndParent: HWND,
        hMenu: HMENU,
        hInstance: HINSTANCE,
        lpParam: *mut core::ffi::c_void,
    ) -> HWND;
    pub fn DefWindowProcW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: UINT, wMsgFilterMax: UINT) -> BOOL;
    pub fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    pub fn IsDialogMessageW(hDlg: HWND, lpMsg: *const MSG) -> BOOL;
    pub fn CallWindowProcW(lpPrevWndFunc: isize, hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn TrackMouseEvent(lpEventTrack: *mut TRACKMOUSEEVENT) -> BOOL;
    pub fn SetCursor(hCursor: HANDLE) -> HANDLE;
    pub fn PostQuitMessage(nExitCode: i32);
    pub fn PostMessageW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> BOOL;
    pub fn SendMessageW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn ShowWindow(hWnd: HWND, nCmdShow: i32) -> BOOL;
    pub fn SetForegroundWindow(hWnd: HWND) -> BOOL;
    pub fn FindWindowW(lpClassName: *const u16, lpWindowName: *const u16) -> HWND;
    pub fn SetWindowPos(hWnd: HWND, hWndInsertAfter: HWND, X: i32, Y: i32, cx: i32, cy: i32, uFlags: UINT) -> BOOL;
    pub fn GetSystemMetrics(nIndex: i32) -> i32;
    pub fn GetDpiForWindow(hwnd: HWND) -> UINT;
    pub fn LoadCursorW(hInstance: HINSTANCE, lpCursorName: *const u16) -> HANDLE;
    pub fn LoadIconW(hInstance: HINSTANCE, lpIconName: *const u16) -> HICON;
    pub fn SetTimer(hWnd: HWND, nIDEvent: usize, uElapse: UINT, lpTimerFunc: *const core::ffi::c_void) -> usize;
    pub fn KillTimer(hWnd: HWND, uIDEvent: usize) -> BOOL;
    pub fn InvalidateRect(hWnd: HWND, lpRect: *const RECT, bErase: BOOL) -> BOOL;
    pub fn GetClientRect(hWnd: HWND, lpRect: *mut RECT) -> BOOL;
    pub fn GetWindowRect(hWnd: HWND, lpRect: *mut RECT) -> BOOL;
    pub fn BeginPaint(hWnd: HWND, lpPaint: *mut PAINTSTRUCT) -> HDC;
    pub fn EndPaint(hWnd: HWND, lpPaint: *const PAINTSTRUCT) -> BOOL;
    pub fn GetWindowTextW(hWnd: HWND, lpString: *mut u16, nMaxCount: i32) -> i32;
    pub fn SetWindowTextW(hWnd: HWND, lpString: *const u16) -> BOOL;
    pub fn SetFocus(hWnd: HWND) -> HWND;
    pub fn DestroyWindow(hWnd: HWND) -> BOOL;
    pub fn GetCursorPos(lpPoint: *mut POINT) -> BOOL;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn AppendMenuW(hMenu: HMENU, uFlags: UINT, uIDNewItem: usize, lpNewItem: *const u16) -> BOOL;
    pub fn TrackPopupMenu(hMenu: HMENU, uFlags: UINT, x: i32, y: i32, nReserved: i32, hWnd: HWND, prcRect: *const RECT) -> BOOL;
    pub fn DestroyMenu(hMenu: HMENU) -> BOOL;
    pub fn SetWindowRgn(hWnd: HWND, hRgn: HRGN, bRedraw: BOOL) -> i32;
    pub fn GetDlgItem(hDlg: HWND, nIDDlgItem: i32) -> HWND;

    pub fn CreateSolidBrush(color: DWORD) -> HBRUSH;
    pub fn CreatePen(iStyle: i32, cWidth: i32, color: DWORD) -> HANDLE;
    pub fn GetStockObject(i: i32) -> HGDIOBJ;
    pub fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
    pub fn DeleteObject(ho: HGDIOBJ) -> BOOL;
    pub fn FillRect(hDC: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32;
    pub fn RoundRect(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32, width: i32, height: i32) -> BOOL;
    pub fn Ellipse(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32) -> BOOL;
    pub fn CreateRoundRectRgn(x1: i32, y1: i32, x2: i32, y2: i32, w: i32, h: i32) -> HRGN;
    pub fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    pub fn SetBkColor(hdc: HDC, color: DWORD) -> DWORD;
    pub fn SetTextColor(hdc: HDC, color: DWORD) -> DWORD;
    pub fn DrawTextW(hdc: HDC, lpchText: *const u16, cchText: i32, lprc: *mut RECT, format: UINT) -> i32;
    pub fn CreateFontW(
        cHeight: i32, cWidth: i32, cEscapement: i32, cOrientation: i32, cWeight: i32,
        bItalic: DWORD, bUnderline: DWORD, bStrikeOut: DWORD, iCharSet: DWORD,
        iOutPrecision: DWORD, iClipPrecision: DWORD, iQuality: DWORD, iPitchAndFamily: DWORD,
        pszFaceName: *const u16,
    ) -> HFONT;
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC;
    pub fn CreateCompatibleBitmap(hdc: HDC, cx: i32, cy: i32) -> HBITMAP;
    pub fn BitBlt(hdc: HDC, x: i32, y: i32, cx: i32, cy: i32, hdcSrc: HDC, x1: i32, y1: i32, rop: DWORD) -> BOOL;
    pub fn DeleteDC(hdc: HDC) -> BOOL;
    pub fn CreateDIBSection(
        hdc: HDC, pbmi: *const BITMAPINFO, usage: UINT, ppvBits: *mut *mut core::ffi::c_void, hSection: HANDLE, offset: DWORD,
    ) -> HBITMAP;
    pub fn AlphaBlend(
        hdcDest: HDC, xoriginDest: i32, yoriginDest: i32, wDest: i32, hDest: i32,
        hdcSrc: HDC, xoriginSrc: i32, yoriginSrc: i32, wSrc: i32, hSrc: i32, ftn: BLENDFUNCTION,
    ) -> BOOL;

    pub fn Shell_NotifyIconW(dwMessage: DWORD, lpData: *const NOTIFYICONDATAW) -> BOOL;
    pub fn ShellExecuteW(hwnd: HWND, lpOperation: *const u16, lpFile: *const u16, lpParameters: *const u16, lpDirectory: *const u16, nShowCmd: i32) -> HINSTANCE;

    pub fn DwmSetWindowAttribute(hwnd: HWND, dwAttribute: DWORD, pvAttribute: *const core::ffi::c_void, cbAttribute: DWORD) -> i32;

    pub fn CreateMutexW(lpMutexAttributes: *const core::ffi::c_void, bInitialOwner: BOOL, lpName: *const u16) -> HANDLE;
    pub fn GetLastError() -> DWORD;
    pub fn LocalFree(hMem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;

    pub fn CryptProtectData(
        pDataIn: *const CRYPT_INTEGER_BLOB, szDataDescr: *const u16, pOptionalEntropy: *const CRYPT_INTEGER_BLOB,
        pvReserved: *mut core::ffi::c_void, pPromptStruct: *mut core::ffi::c_void, dwFlags: DWORD, pDataOut: *mut CRYPT_INTEGER_BLOB,
    ) -> BOOL;
    pub fn CryptUnprotectData(
        pDataIn: *const CRYPT_INTEGER_BLOB, ppszDataDescr: *mut *mut u16, pOptionalEntropy: *const CRYPT_INTEGER_BLOB,
        pvReserved: *mut core::ffi::c_void, pPromptStruct: *mut core::ffi::c_void, dwFlags: DWORD, pDataOut: *mut CRYPT_INTEGER_BLOB,
    ) -> BOOL;

    pub fn RegOpenKeyExW(hKey: HKEY, lpSubKey: *const u16, ulOptions: DWORD, samDesired: DWORD, phkResult: *mut HKEY) -> i32;
    pub fn RegQueryValueExW(hKey: HKEY, lpValueName: *const u16, lpReserved: *mut DWORD, lpType: *mut DWORD, lpData: *mut BYTE, lpcbData: *mut DWORD) -> i32;
    pub fn RegSetValueExW(hKey: HKEY, lpValueName: *const u16, Reserved: DWORD, dwType: DWORD, lpData: *const BYTE, cbData: DWORD) -> i32;
    pub fn RegDeleteValueW(hKey: HKEY, lpValueName: *const u16) -> i32;
    pub fn RegCloseKey(hKey: HKEY) -> i32;

    pub fn RasEnumConnectionsW(lprasconn: *mut RASCONNW, lpcb: *mut DWORD, lpcConnections: *mut DWORD) -> DWORD;
    pub fn RasGetConnectionStatistics(hRasConn: HANDLE, lpStatistics: *mut RAS_STATS) -> DWORD;

    pub fn RtlGetVersion(lpVersionInformation: *mut OSVERSIONINFOW) -> i32;
    pub fn MultiByteToWideChar(CodePage: UINT, dwFlags: DWORD, lpMultiByteStr: *const u8, cbMultiByte: i32, lpWideCharStr: *mut u16, cchWideChar: i32) -> i32;

    pub fn GdiplusStartup(token: *mut usize, input: *const GdiplusStartupInput, output: *mut core::ffi::c_void) -> i32;
    pub fn GdiplusShutdown(token: usize);
    pub fn GdipCreateFromHDC(hdc: HDC, graphics: *mut usize) -> i32;
    pub fn GdipDeleteGraphics(graphics: usize) -> i32;
    pub fn GdipSetSmoothingMode(graphics: usize, smoothingMode: i32) -> i32;
    pub fn GdipCreateSolidFill(color: DWORD, brush: *mut usize) -> i32;
    pub fn GdipDeleteBrush(brush: usize) -> i32;
    pub fn GdipCreatePen1(color: DWORD, width: f32, unit: i32, pen: *mut usize) -> i32;
    pub fn GdipDeletePen(pen: usize) -> i32;
    pub fn GdipCreatePath(brushMode: i32, path: *mut usize) -> i32;
    pub fn GdipDeletePath(path: usize) -> i32;
    pub fn GdipAddPathArc(path: usize, x: f32, y: f32, width: f32, height: f32, startAngle: f32, sweepAngle: f32) -> i32;
    pub fn GdipClosePathFigure(path: usize) -> i32;
    pub fn GdipFillPath(graphics: usize, brush: usize, path: usize) -> i32;
    pub fn GdipDrawPath(graphics: usize, pen: usize, path: usize) -> i32;
    pub fn GdipFillEllipse(graphics: usize, brush: usize, x: f32, y: f32, width: f32, height: f32) -> i32;
}

pub fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

pub fn from_wide_buf(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len])
}

pub fn rgb(r: u8, g: u8, b: u8) -> DWORD {
    (r as DWORD) | ((g as DWORD) << 8) | ((b as DWORD) << 16)
}

pub fn argb_from_rgb(color: DWORD, alpha: u8) -> DWORD {
    let r = color & 0xFF;
    let g = (color >> 8) & 0xFF;
    let b = (color >> 16) & 0xFF;
    ((alpha as DWORD) << 24) | (r << 16) | (g << 8) | b
}

pub fn acp_to_string(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return String::new();
    }
    if let Ok(s) = std::str::from_utf8(bytes) {
        return s.to_string();
    }
    unsafe {
        let len = MultiByteToWideChar(0, 0, bytes.as_ptr(), bytes.len() as i32, null_mut(), 0);
        if len <= 0 {
            return String::from_utf8_lossy(bytes).into_owned();
        }
        let mut wbuf = vec![0u16; len as usize];
        MultiByteToWideChar(0, 0, bytes.as_ptr(), bytes.len() as i32, wbuf.as_mut_ptr(), len);
        String::from_utf16_lossy(&wbuf)
    }
}

pub fn gdiplus_round_rect(hdc: HDC, x: f32, y: f32, w: f32, h: f32, r: f32, fill: Option<DWORD>, stroke: Option<(DWORD, f32)>) {
    unsafe {
        let mut g: usize = 0;
        if GdipCreateFromHDC(hdc, &mut g) != 0 || g == 0 {
            return;
        }
        GdipSetSmoothingMode(g, 4); // SmoothingModeAntiAlias
        let mut path: usize = 0;
        if GdipCreatePath(0, &mut path) == 0 && path != 0 {
            let d = (r * 2.0).min(w).min(h);
            if d > 0.5 {
                GdipAddPathArc(path, x, y, d, d, 180.0, 90.0);
                GdipAddPathArc(path, x + w - d, y, d, d, 270.0, 90.0);
                GdipAddPathArc(path, x + w - d, y + h - d, d, d, 0.0, 90.0);
                GdipAddPathArc(path, x, y + h - d, d, d, 90.0, 90.0);
                GdipClosePathFigure(path);
            }
            if let Some(c) = fill {
                let mut br: usize = 0;
                if GdipCreateSolidFill(argb_from_rgb(c, 255), &mut br) == 0 && br != 0 {
                    GdipFillPath(g, br, path);
                    GdipDeleteBrush(br);
                }
            }
            if let Some((c, sw)) = stroke {
                let mut pen: usize = 0;
                if GdipCreatePen1(argb_from_rgb(c, 255), sw, 2, &mut pen) == 0 && pen != 0 {
                    GdipDrawPath(g, pen, path);
                    GdipDeletePen(pen);
                }
            }
            GdipDeletePath(path);
        }
        GdipDeleteGraphics(g);
    }
}

pub fn gdiplus_circle(hdc: HDC, x: f32, y: f32, d: f32, color: DWORD) {
    unsafe {
        let mut g: usize = 0;
        if GdipCreateFromHDC(hdc, &mut g) != 0 || g == 0 {
            return;
        }
        GdipSetSmoothingMode(g, 4);
        let mut br: usize = 0;
        if GdipCreateSolidFill(argb_from_rgb(color, 255), &mut br) == 0 && br != 0 {
            GdipFillEllipse(g, br, x, y, d, d);
            GdipDeleteBrush(br);
        }
        GdipDeleteGraphics(g);
    }
}

pub fn windows_build_number() -> DWORD {
    unsafe {
        let mut info: OSVERSIONINFOW = std::mem::zeroed();
        info.dwOSVersionInfoSize = std::mem::size_of::<OSVERSIONINFOW>() as DWORD;
        if RtlGetVersion(&mut info) == 0 {
            info.dwBuildNumber
        } else {
            22000
        }
    }
}

pub fn is_dark_mode() -> bool {
    unsafe {
        let sub = to_wide(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
        let val_name = to_wide("AppsUseLightTheme");
        let mut hkey: HKEY = 0;
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_READ, &mut hkey) == 0 {
            let mut val: DWORD = 1;
            let mut sz: DWORD = 4;
            let mut ty: DWORD = 0;
            let rc = RegQueryValueExW(
                hkey,
                val_name.as_ptr(),
                null_mut(),
                &mut ty,
                &mut val as *mut DWORD as *mut BYTE,
                &mut sz,
            );
            RegCloseKey(hkey);
            if rc == 0 && ty == REG_DWORD {
                return val == 0;
            }
        }
    }
    false
}

pub fn dpapi_protect(plaintext: &str) -> Result<String, String> {
    let bytes = plaintext.as_bytes();
    let in_blob = CRYPT_INTEGER_BLOB {
        cbData: bytes.len() as DWORD,
        pbData: bytes.as_ptr() as *mut BYTE,
    };
    let mut out_blob = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: null_mut(),
    };
    unsafe {
        if CryptProtectData(&in_blob, null(), null(), null_mut(), null_mut(), 0, &mut out_blob) == 0 {
            return Err("CryptProtectData failed".into());
        }
        let slice = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize);
        let b64 = base64_encode(slice);
        LocalFree(out_blob.pbData as *mut core::ffi::c_void);
        Ok(b64)
    }
}

pub fn dpapi_unprotect(cipher_b64: &str) -> Result<String, String> {
    let raw = base64_decode(cipher_b64).ok_or_else(|| "invalid base64".to_string())?;
    let in_blob = CRYPT_INTEGER_BLOB {
        cbData: raw.len() as DWORD,
        pbData: raw.as_ptr() as *mut BYTE,
    };
    let mut out_blob = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: null_mut(),
    };
    unsafe {
        if CryptUnprotectData(&in_blob, null_mut(), null(), null_mut(), null_mut(), 0, &mut out_blob) == 0 {
            return Err("CryptUnprotectData failed".into());
        }
        let slice = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize);
        let s = String::from_utf8(slice.to_vec()).map_err(|_| "utf8 error".to_string());
        LocalFree(out_blob.pbData as *mut core::ffi::c_void);
        s
    }
}

pub fn base64_encode(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { T[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[(n & 63) as usize] as char } else { '=' });
    }
    out
}

pub fn base64_decode(s: &str) -> Option<Vec<u8>> {
    fn val(c: u8) -> Option<u32> {
        match c {
            b'A'..=b'Z' => Some((c - b'A') as u32),
            b'a'..=b'z' => Some((c - b'a' + 26) as u32),
            b'0'..=b'9' => Some((c - b'0' + 52) as u32),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let bytes: Vec<u8> = s.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if bytes.len() % 4 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(bytes.len() / 4 * 3);
    for chunk in bytes.chunks(4) {
        let a = val(chunk[0])?;
        let b = val(chunk[1])?;
        let c = if chunk[2] == b'=' { 0 } else { val(chunk[2])? };
        let d = if chunk[3] == b'=' { 0 } else { val(chunk[3])? };
        let n = (a << 18) | (b << 12) | (c << 6) | d;
        out.push(((n >> 16) & 0xFF) as u8);
        if chunk[2] != b'=' {
            out.push(((n >> 8) & 0xFF) as u8);
        }
        if chunk[3] != b'=' {
            out.push((n & 0xFF) as u8);
        }
    }
    Some(out)
}

pub fn open_url(url: &str) {
    let op = to_wide("open");
    let target = to_wide(url);
    unsafe {
        ShellExecuteW(0, op.as_ptr(), target.as_ptr(), null(), null(), SW_SHOW);
    }
}

pub fn draw_premul_bgra(hdc: HDC, bgra: &[u8], w: i32, h: i32, dx: i32, dy: i32, dw: i32, dh: i32) {
    unsafe {
        let mem_dc = CreateCompatibleDC(hdc);
        if mem_dc == 0 {
            return;
        }
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as DWORD,
                biWidth: w,
                biHeight: -h, // top-down
                biPlanes: 1,
                biBitCount: 32,
                biCompression: 0,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            },
            bmiColors: [0],
        };
        let mut bits: *mut core::ffi::c_void = null_mut();
        let bmp = CreateDIBSection(mem_dc, &bmi, 0, &mut bits, 0, 0);
        if bmp != 0 && !bits.is_null() {
            std::ptr::copy_nonoverlapping(bgra.as_ptr(), bits as *mut u8, (w * h * 4) as usize);
            let old = SelectObject(mem_dc, bmp);
            let bf = BLENDFUNCTION {
                BlendOp: 0, // AC_SRC_OVER
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: 1, // AC_SRC_ALPHA
            };
            AlphaBlend(hdc, dx, dy, dw, dh, mem_dc, 0, 0, w, h, bf);
            SelectObject(mem_dc, old);
            DeleteObject(bmp);
        }
        DeleteDC(mem_dc);
    }
}
