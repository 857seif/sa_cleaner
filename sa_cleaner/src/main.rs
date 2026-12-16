#![windows_subsystem = "windows"]
use std::ffi::{c_char, c_int, c_uint, CStr, CString};
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

#[link(name = "sacleaner_cpp", kind = "static")]
extern "C" {
    fn sa_clean(mask: c_uint) -> c_int;
    fn sa_get_err(buf: *mut c_char, len: c_uint);
    fn sa_get_mem(total: *mut u64, used: *mut u64, free: *mut u64);
    fn sa_is_admin() -> c_int;
    fn sa_uac_restart();
    fn sa_estimate_clean(mask: c_uint) -> u64;
    fn sa_set_auto_threshold(percent: c_uint);
    fn sa_stop_auto_clean();
    fn sa_set_priority_low();
    fn sa_add_exclusion(name: *const c_char);
    fn sa_remove_exclusion(name: *const c_char);
    fn sa_get_exclusions(buf: *mut c_char, len: c_int);
}

extern "system" {
    fn MessageBoxA(hWnd: isize, lpText: *const u8, lpCaption: *const u8, uType: u32) -> i32;
    fn RegisterClassExW(lpwcx: *const WNDCLASSEXW) -> u16;
    fn CreateWindowExW(dwExStyle: u32, lpClassName: *const u16, lpWindowName: *const u16,
        dwStyle: u32, X: i32, Y: i32, nWidth: i32, nHeight: i32,
        hWndParent: isize, hMenu: isize, hInstance: isize, lpParam: *mut ()) -> isize;
    fn ShowWindow(hWnd: isize, nCmdShow: i32) -> i32;
    fn UpdateWindow(hWnd: isize) -> i32;
    fn GetMessageW(lpMsg: *mut MSG, hWnd: isize, wMsgFilterMin: u32, wMsgFilterMax: u32) -> i32;
    fn TranslateMessage(lpMsg: *const MSG) -> i32;
    fn DispatchMessageW(lpMsg: *const MSG) -> isize;
    fn PostQuitMessage(nExitCode: i32);
    fn DefWindowProcW(hWnd: isize, Msg: u32, wParam: usize, lParam: isize) -> isize;
    fn PostMessageW(hWnd: isize, Msg: u32, wParam: usize, lParam: isize) -> i32;
    fn SendMessageW(hWnd: isize, Msg: u32, wParam: usize, lParam: isize) -> isize;
    fn CheckDlgButton(hDlg: isize, nIDButton: i32, uCheck: u32);
    fn IsDlgButtonChecked(hDlg: isize, nIDButton: i32) -> u32;
    fn SetDlgItemTextW(hDlg: isize, nIDDlgItem: i32, lpString: *const u16);
    fn GetDlgItemTextW(hDlg: isize, nIDDlgItem: i32, lpString: *mut u16, nMaxCount: i32) -> i32;
    fn GetModuleHandleW(lpModuleName: *const u16) -> isize;
    fn CreateFontW(cHeight: i32, cWidth: i32, cEscapement: i32, cOrientation: i32,
        cWeight: i32, bItalic: u32, bUnderline: u32, bStrikeOut: u32,
        iCharSet: u32, iOutPrecision: u32, iClipPrecision: u32, iQuality: u32,
        iPitchAndFamily: u32, pszFaceName: *const u16) -> isize;
    fn GetDlgItem(hDlg: isize, nIDDlgItem: i32) -> isize;
    fn SetWindowPos(hWnd: isize, hWndInsertAfter: isize, X: i32, Y: i32, cx: i32, cy: i32, uFlags: u32) -> i32;
    fn SetWindowTextW(hWnd: isize, lpString: *const u16) -> i32;
    fn IsWindowVisible(hWnd: isize) -> i32;
    fn SetTimer(hWnd: isize, nIDEvent: usize, uElapse: u32, lpTimerFunc: usize) -> usize;
    fn KillTimer(hWnd: isize, uIDEvent: usize) -> i32;
    fn GetClientRect(hWnd: isize, lpRect: *mut RECT) -> i32;
    fn GetWindowRect(hWnd: isize, lpRect: *mut RECT) -> i32;
    fn MapWindowPoints(hWndFrom: isize, hWndTo: isize, lpPoints: *mut POINT, cPoints: u32) -> i32;
    fn InvalidateRect(hWnd: isize, lpRect: *const RECT, bErase: i32) -> i32;
    fn SetBkColor(hdc: isize, color: u32) -> u32;
    fn SetTextColor(hdc: isize, color: u32) -> u32;
    fn CreateSolidBrush(color: u32) -> isize;
    fn DeleteObject(hObject: isize) -> i32;
    fn FillRect(hDC: isize, lprc: *const RECT, hbr: isize) -> i32;
    fn GetDC(hWnd: isize) -> isize;
    fn ReleaseDC(hWnd: isize, hDC: isize) -> i32;
    fn SetWindowLongW(hWnd: isize, nIndex: i32, dwNewLong: i32) -> i32;
    fn GetWindowLongW(hWnd: isize, nIndex: i32) -> i32;
    fn GetWindow(hWnd: isize, uCmd: u32) -> isize;
    fn Shell_NotifyIconW(dwMessage: u32, lpData: *mut NOTIFYICONDATAW) -> i32;
    fn LoadIconW(hInstance: isize, lpIconName: *const u16) -> isize;
    fn CreatePopupMenu() -> isize;
    fn AppendMenuW(hMenu: isize, uFlags: u32, uIDNewItem: usize, lpNewItem: *const u16) -> i32;
    fn TrackPopupMenu(hMenu: isize, uFlags: u32, x: i32, y: i32, nReserved: i32, hwnd: isize, lprc: *const RECT) -> i32;
    fn DestroyMenu(hMenu: isize) -> i32;
    fn GetCursorPos(lpPoint: *mut POINT) -> i32;
    fn SetForegroundWindow(hWnd: isize) -> i32;
    fn DestroyWindow(hWnd: isize) -> i32;
}

const WM_CREATE: u32 = 0x0001;
const WM_COMMAND: u32 = 0x0111;
const WM_DESTROY: u32 = 0x0002;
const WM_CLOSE: u32 = 0x0010;
const WM_TIMER: u32 = 0x0113;
const WM_SIZE: u32 = 0x0005;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_CTLCOLORSTATIC: u32 = 0x0138;
const WM_CTLCOLORBTN: u32 = 0x0135;
const WM_CTLCOLOREDIT: u32 = 0x0133;
const WM_CTLCOLORLISTBOX: u32 = 0x0134;
const WM_USER: u32 = 0x0400;
const WM_TRAY: u32 = WM_USER + 20;
const WM_NULL: u32 = 0x0000;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_LBUTTONDBLCLK: u32 = 0x0203;
const TPM_RIGHTBUTTON: u32 = 0x0002;
const MF_STRING: u32 = 0x0000;
const MF_SEPARATOR: u32 = 0x0800;
const ID_TRAY_OPEN: i32 = 1001;
const ID_TRAY_CLEAN: i32 = 1002;
const ID_TRAY_EXIT: i32 = 1003;
const NIM_ADD: u32 = 0x00000000;
const NIM_DELETE: u32 = 0x00000002;
const NIF_MESSAGE: u32 = 0x00000001;
const NIF_ICON: u32 = 0x00000002;
const NIF_TIP: u32 = 0x00000004;
const IDI_APPLICATION: usize = 32512;
const SIZE_MINIMIZED: usize = 1;
const SW_RESTORE: i32 = 9;
const WM_CLEAN_DONE: u32 = WM_USER + 10;

const BS_AUTOCHECKBOX: u32 = 0x00000003;
const BS_PUSHBUTTON: u32 = 0x00000000;
const BS_GROUPBOX: u32 = 0x00000007;
const WS_CHILD: u32 = 0x40000000;
const WS_VISIBLE: u32 = 0x10000000;
const WS_TABSTOP: u32 = 0x00010000;
const WS_BORDER: u32 = 0x00800000;
const WS_VSCROLL: u32 = 0x00200000;
const ES_NUMBER: u32 = 0x2000;
const ES_AUTOHSCROLL: u32 = 0x0080;
const LBS_STANDARD: u32 = 0xA00003;
const LBS_NOTIFY: u32 = 0x0001;
const WS_OVERLAPPEDWINDOW: u32 = 0x00CF0000;
const WS_THICKFRAME: u32 = 0x00040000;
const WS_MAXIMIZEBOX: u32 = 0x00010000;
const WS_MINIMIZEBOX: u32 = 0x00020000;
const WS_CAPTION: u32 = 0x00C00000;
const WS_SYSMENU: u32 = 0x00080000;
const SW_SHOW: i32 = 5;
const SW_HIDE: i32 = 0;
const MB_OK: u32 = 0x00000000;
const MB_OKCANCEL: u32 = 0x00000001;
const MB_ICONINFORMATION: u32 = 0x00000040;
const MB_ICONWARNING: u32 = 0x00000030;
const MB_ICONERROR: u32 = 0x00000010;
const IDOK: i32 = 1;
const IDCANCEL: i32 = 2;
const BST_CHECKED: u32 = 1;
const BST_UNCHECKED: u32 = 0;
const COLOR_WINDOW: i32 = 5;
const FW_BOLD: i32 = 700;
const FW_NORMAL: i32 = 400;
const GWL_STYLE: i32 = -16;

const PBM_SETRANGE: u32 = WM_USER + 1;
const PBM_SETPOS: u32 = WM_USER + 2;
const PBM_SETSTEP: u32 = WM_USER + 4;
const PBS_SMOOTH: u32 = 0x01;

// Light colors
const CLR_L_BG: u32 = 0xFFFFFF;
const CLR_L_TEXT: u32 = 0x000000;
const CLR_L_PANEL: u32 = 0xF0F0F0;
const CLR_L_BAR: u32 = 0x00CC00;

// Dark colors
const CLR_D_BG: u32 = 0x00090705;       // near-black, subtle green cast
const CLR_D_TEXT: u32 = 0x00F0F5F1;     // soft white
const CLR_D_PANEL: u32 = 0x0017100B;   // deep charcoal green
const CLR_D_BAR: u32 = 0x0000D875;     // vivid green (COLORREF)
const CLR_D_GROUP: u32 = 0x001D160F;

const IDC_CHK_WS: i32 = 101;
const IDC_CHK_SC: i32 = 102;
const IDC_CHK_P0: i32 = 103;
const IDC_CHK_SB: i32 = 104;
const IDC_CHK_ML: i32 = 105;
const IDC_CHK_CB: i32 = 106;
const IDC_CHK_RG: i32 = 107;
const IDC_CHK_FV: i32 = 108;
const IDC_BTN_CLEAN: i32 = 201;
const IDC_BTN_CLEAN_SAFE: i32 = 202;
const IDC_BTN_SEL_ALL: i32 = 203;
const IDC_BTN_SEL_NONE: i32 = 204;
const IDC_BTN_ABOUT: i32 = 205;
const IDC_STATIC_MEM: i32 = 301;
const IDC_STATIC_EST: i32 = 302;
const IDC_RAM_BAR: i32 = 401;
const IDC_GRP_SAFE: i32 = 501;
const IDC_GRP_SYS: i32 = 502;
const IDC_GRP_AUTO: i32 = 503;
const IDC_GRP_EXCL: i32 = 504;
const IDC_GRP_OVERVIEW: i32 = 505;
const IDC_CHK_AUTO: i32 = 601;
const IDC_EDIT_THRESHOLD: i32 = 602;
const IDC_STATIC_THRESHOLD: i32 = 603;
const IDC_LST_EXCL: i32 = 701;
const IDC_EDIT_EXCL: i32 = 702;
const IDC_BTN_ADD_EXCL: i32 = 703;
const IDC_BTN_REM_EXCL: i32 = 704;
const IDC_STATIC_STATUS: i32 = 801;
const IDC_CHK_DARK: i32 = 901;

#[repr(C)]
struct RECT { left: i32, top: i32, right: i32, bottom: i32 }
#[repr(C)]
struct POINT { x: i32, y: i32 }
#[repr(C)]
struct WNDCLASSEXW { cbSize: u32, style: u32, lpfnWndProc: usize, cbClsExtra: i32,
    cbWndExtra: i32, hInstance: isize, hIcon: isize, hCursor: isize,
    hbrBackground: isize, lpszMenuName: *const u16, lpszClassName: *const u16, hIconSm: isize }
#[repr(C)]
struct MSG { hwnd: isize, message: u32, wParam: usize, lParam: isize, time: u32, pt_x: i32, pt_y: i32 }
#[repr(C)]
struct CREATESTRUCTW { lpCreateParams: *mut (), hInstance: isize, hMenu: isize,
    hwndParent: isize, cy: i32, cx: i32, y: i32, x: i32, style: i32,
    lpszName: *const u16, lpszClass: *const u16, dwExStyle: u32 }
#[repr(C)]
struct NOTIFYICONDATAW {
    cb_size: u32, hwnd: isize, id: u32, flags: u32, callback_message: u32,
    icon: isize, tip: [u16; 128], state: u32, state_mask: u32,
    info: [u16; 256], timeout_or_version: u32, info_title: [u16; 64],
    info_flags: u32, guid_item: [u8; 16], balloon_icon: isize,
}

static CLEANING: AtomicBool = AtomicBool::new(false);
static mut DARK_MODE: bool = true;
static mut G_HWND: isize = 0;
static mut LAST_FREE_BEFORE: u64 = 0;
static mut CHILD_LAYOUT: Vec<(isize, RECT)> = Vec::new();
static mut BASE_CLIENT_W: i32 = 704;
static mut BASE_CLIENT_H: i32 = 581;
static mut BRUSH_BG: isize = 0;
static mut BRUSH_PANEL: isize = 0;
static mut TRAY_ADDED: bool = false;

fn w(s: &str) -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }

fn msgbox(title: &str, text: &str, icon: u32) {
    let t = CString::new(title).unwrap();
    let m = CString::new(text).unwrap();
    unsafe { MessageBoxA(0, m.as_ptr() as *const u8, t.as_ptr() as *const u8, MB_OK | icon); }
}

fn msgbox_yn(title: &str, text: &str, icon: u32) -> i32 {
    let t = CString::new(title).unwrap();
    let m = CString::new(text).unwrap();
    unsafe { MessageBoxA(0, m.as_ptr() as *const u8, t.as_ptr() as *const u8, MB_OKCANCEL | icon) }
}

fn get_err() -> String {
    let mut buf = vec![0u8; 4096];
    unsafe { sa_get_err(buf.as_mut_ptr() as *mut c_char, 4096); }
    unsafe { CStr::from_ptr(buf.as_ptr() as *const c_char).to_string_lossy().into_owned() }
}

fn fmt_mem(b: u64) -> String {
    let u = ["B","KB","MB","GB","TB"];
    let mut s = b as f64; let mut i = 0;
    while s >= 1024.0 && i < u.len()-1 { s /= 1024.0; i += 1; }
    format!("{:.1} {}", s, u[i])
}

fn is_dark() -> bool {
    unsafe { DARK_MODE }
}

fn bg_color() -> u32 { if is_dark() { CLR_D_BG } else { CLR_L_BG } }
fn text_color() -> u32 { if is_dark() { CLR_D_TEXT } else { CLR_L_TEXT } }
fn panel_color() -> u32 { if is_dark() { CLR_D_PANEL } else { CLR_L_PANEL } }
fn bar_color() -> u32 { if is_dark() { CLR_D_BAR } else { CLR_L_BAR } }

fn update_mem(hwnd: isize) {
    let mut t: u64 = 0; let mut u: u64 = 0; let mut f: u64 = 0;
    unsafe { sa_get_mem(&mut t, &mut u, &mut f); }
    let pct = if t > 0 { (u * 100 / t) as u32 } else { 0 };
    let info = format!("RAM: {} used / {} total ({} free) | {}% used", fmt_mem(u), fmt_mem(t), fmt_mem(f), pct);
    unsafe { SetDlgItemTextW(hwnd, IDC_STATIC_MEM, w(&info).as_ptr()); }
    unsafe {
        SendMessageW(GetDlgItem(hwnd, IDC_RAM_BAR), PBM_SETPOS, pct as usize, 0);
    }
}

fn update_estimate(hwnd: isize) {
    let m = get_mask(hwnd);
    let selected = m.count_ones();
    let txt = format!("{} operation(s) selected | Actual RAM change is measured after cleaning", selected);
    unsafe { SetDlgItemTextW(hwnd, IDC_STATIC_EST, w(&txt).as_ptr()); }
}

fn update_status(hwnd: isize, text: &str) {
    unsafe { SetDlgItemTextW(hwnd, IDC_STATIC_STATUS, w(text).as_ptr()); }
}

fn get_mask(hwnd: isize) -> u32 {
    let mut m: u32 = 0;
    unsafe {
        if IsDlgButtonChecked(hwnd, IDC_CHK_WS) == BST_CHECKED { m |= 0x01; }
        if IsDlgButtonChecked(hwnd, IDC_CHK_SC) == BST_CHECKED { m |= 0x02; }
        if IsDlgButtonChecked(hwnd, IDC_CHK_P0) == BST_CHECKED { m |= 0x04; }
        if IsDlgButtonChecked(hwnd, IDC_CHK_SB) == BST_CHECKED { m |= 0x08; }
        if IsDlgButtonChecked(hwnd, IDC_CHK_ML) == BST_CHECKED { m |= 0x10; }
        if IsDlgButtonChecked(hwnd, IDC_CHK_CB) == BST_CHECKED { m |= 0x20; }
        if IsDlgButtonChecked(hwnd, IDC_CHK_RG) == BST_CHECKED { m |= 0x40; }
        if IsDlgButtonChecked(hwnd, IDC_CHK_FV) == BST_CHECKED { m |= 0x80; }
    }
    m
}

fn set_chk(hwnd: isize, id: i32, chk: bool) {
    unsafe { CheckDlgButton(hwnd, id, if chk { BST_CHECKED } else { BST_UNCHECKED }); }
}

fn sel_all(hwnd: isize, chk: bool) {
    for id in [IDC_CHK_WS, IDC_CHK_SC, IDC_CHK_P0, IDC_CHK_SB, IDC_CHK_ML, IDC_CHK_CB, IDC_CHK_RG, IDC_CHK_FV] {
        set_chk(hwnd, id, chk);
    }
    update_estimate(hwnd);
}

fn get_threshold(hwnd: isize) -> u32 {
    let mut buf = vec![0u16; 16];
    unsafe {
        let len = GetDlgItemTextW(hwnd, IDC_EDIT_THRESHOLD, buf.as_mut_ptr(), 16);
        if len > 0 {
            let s = String::from_utf16_lossy(&buf[..len as usize]);
            if let Ok(n) = s.parse::<u32>() {
                if n >= 10 && n <= 95 { return n; }
            }
        }
    }
    60
}

fn refresh_exclusion_list(hwnd: isize) {
    let mut buf = vec![0u8; 4096];
    unsafe { sa_get_exclusions(buf.as_mut_ptr() as *mut c_char, 4096); }
    let list = unsafe { CStr::from_ptr(buf.as_ptr() as *const c_char).to_string_lossy() };
    unsafe { SendMessageW(GetDlgItem(hwnd, IDC_LST_EXCL), 0x0184, 0, 0); }
    if !list.is_empty() {
        for item in list.split(", ") {
            let trimmed = item.trim();
            if !trimmed.is_empty() {
                unsafe { SendMessageW(GetDlgItem(hwnd, IDC_LST_EXCL), 0x0180, 0, w(trimmed).as_ptr() as isize); }
            }
        }
    }
}

fn do_clean_async(hwnd: isize, mask: u32) {
    if CLEANING.swap(true, Ordering::SeqCst) {
        msgbox("Busy", "Cleaning already in progress!", MB_ICONWARNING);
        return;
    }
    update_status(hwnd, "Cleaning in progress...");
    unsafe {
        let mut total = 0u64; let mut used = 0u64; let mut free = 0u64;
        sa_get_mem(&mut total, &mut used, &mut free);
        LAST_FREE_BEFORE = free;
    }
    thread::spawn(move || {
        let res = unsafe { sa_clean(mask) };
        // Read the per-thread engine result before this worker exits.
        let result_text = get_err();
        let payload = Box::into_raw(Box::new(result_text));
        let posted = unsafe { PostMessageW(hwnd, WM_CLEAN_DONE, res as usize, payload as isize) };
        if posted == 0 {
            unsafe { drop(Box::from_raw(payload)); }
            CLEANING.store(false, Ordering::SeqCst);
        }
    });
}

fn apply_dark_mode(hwnd: isize, dark: bool) {
    unsafe {
        DARK_MODE = dark;
        if BRUSH_BG != 0 { DeleteObject(BRUSH_BG); }
        if BRUSH_PANEL != 0 { DeleteObject(BRUSH_PANEL); }
        BRUSH_BG = CreateSolidBrush(bg_color());
        BRUSH_PANEL = CreateSolidBrush(panel_color());
        InvalidateRect(hwnd, ptr::null(), 1);
        // Force redraw all controls
        let mut child = GetWindow(hwnd, 5); // GW_CHILD
        while child != 0 {
            InvalidateRect(child, ptr::null(), 1);
            child = GetWindow(child, 2); // GW_HWNDNEXT
        }
    }
}

fn create_ui(hwnd: isize, hinst: isize) {
    let f = unsafe { CreateFontW(15,0,0,0,FW_NORMAL,0,0,0,0,0,0,0,0, w("Segoe UI").as_ptr()) };
    let fb = unsafe { CreateFontW(15,0,0,0,FW_BOLD,0,0,0,0,0,0,0,0, w("Segoe UI Semibold").as_ptr()) };
    let ftitle = unsafe { CreateFontW(27,0,0,0,FW_BOLD,0,0,0,0,0,0,0,0, w("Segoe UI").as_ptr()) };

    // Compact 800x600-class layout inspired by the approved neon-green concept.
    // Keep every control inside its panel; retain native controls for reliability/accessibility.
    unsafe {
        let h = CreateWindowExW(0, w("STATIC").as_ptr(), w("♛  SA CLEANER  V3").as_ptr(),
            WS_CHILD|WS_VISIBLE, 20,12,500,36, hwnd, 0, hinst, ptr::null_mut());
        SendMessageW(h, 0x0030, ftitle as usize, 0);
        let h = CreateWindowExW(0, w("STATIC").as_ptr(), w("MEMORY CONTROL CENTER     •     OPTIMIZE  /  CLEAN  /  BOOST").as_ptr(),
            WS_CHILD|WS_VISIBLE, 24,48,600,20, hwnd, 0, hinst, ptr::null_mut());
        SendMessageW(h, 0x0030, f as usize, 0);
        let h = CreateWindowExW(0, w("BUTTON").as_ptr(), w("Dark theme").as_ptr(),
            WS_CHILD|WS_VISIBLE|BS_AUTOCHECKBOX|WS_TABSTOP, 674,22,108,24, hwnd, IDC_CHK_DARK as isize, hinst, ptr::null_mut());
        SendMessageW(h, 0x0030, f as usize, 0);
        CheckDlgButton(hwnd, IDC_CHK_DARK, BST_CHECKED);

        // RAM hero card
        CreateWindowExW(0, w("BUTTON").as_ptr(), w("  MEMORY OVERVIEW").as_ptr(),
            WS_CHILD|WS_VISIBLE|BS_GROUPBOX, 18,76,766,94, hwnd, IDC_GRP_OVERVIEW as isize, hinst, ptr::null_mut());
        let h = CreateWindowExW(0, w("STATIC").as_ptr(), w("RAM metrics loading...").as_ptr(),
            WS_CHILD|WS_VISIBLE, 34,105,720,25, hwnd, IDC_STATIC_MEM as isize, hinst, ptr::null_mut());
        SendMessageW(h, 0x0030, fb as usize, 0);
        CreateWindowExW(0, w("msctls_progress32").as_ptr(), w("").as_ptr(),
            WS_CHILD|WS_VISIBLE|PBS_SMOOTH, 34,139,730,15, hwnd, IDC_RAM_BAR as isize, hinst, ptr::null_mut());
        SendMessageW(GetDlgItem(hwnd, IDC_RAM_BAR), PBM_SETRANGE, 0, 100);
        SendMessageW(GetDlgItem(hwnd, IDC_RAM_BAR), 0x0409, 0, bar_color() as isize);
        SendMessageW(GetDlgItem(hwnd, IDC_RAM_BAR), 0x0401, 0, panel_color() as isize);

        let h = CreateWindowExW(0, w("STATIC").as_ptr(), w("Choose operations. Actual memory change is measured after cleaning.").as_ptr(),
            WS_CHILD|WS_VISIBLE, 22,176,740,18, hwnd, IDC_STATIC_EST as isize, hinst, ptr::null_mut());
        SendMessageW(h, 0x0030, f as usize, 0);
        let h = CreateWindowExW(0, w("STATIC").as_ptr(), w("●  READY     /     Background monitor active").as_ptr(),
            WS_CHILD|WS_VISIBLE, 22,197,740,18, hwnd, IDC_STATIC_STATUS as isize, hinst, ptr::null_mut());
        SendMessageW(h, 0x0030, fb as usize, 0);

        // Core optimization
        CreateWindowExW(0, w("BUTTON").as_ptr(), w("  CORE OPTIMIZATION").as_ptr(),
            WS_CHILD|WS_VISIBLE|BS_GROUPBOX, 18,222,360,190, hwnd, IDC_GRP_SAFE as isize, hinst, ptr::null_mut());
        let safe = [
            (IDC_CHK_WS,"Working Set",250,true),
            (IDC_CHK_SC,"System Cache",276,true),
            (IDC_CHK_P0,"Standby Priority-0",302,true),
            (IDC_CHK_CB,"Memory Combine (optional)",328,false),
            (IDC_CHK_RG,"Registry Reclamation (disabled)",354,false),
            (IDC_CHK_FV,"Fixed Volume Flush (skipped)",380,false),
        ];
        for (id,label,y,checked) in safe {
            let h = CreateWindowExW(0, w("BUTTON").as_ptr(), w(label).as_ptr(),
                WS_CHILD|WS_VISIBLE|BS_AUTOCHECKBOX|WS_TABSTOP, 34,y,325,22, hwnd, id as isize, hinst, ptr::null_mut());
            SendMessageW(h, 0x0030, f as usize, 0);
            if checked { CheckDlgButton(hwnd,id,BST_CHECKED); }
        }

        // Advanced memory regions
        CreateWindowExW(0, w("BUTTON").as_ptr(), w("  ADVANCED MEMORY REGIONS").as_ptr(),
            WS_CHILD|WS_VISIBLE|BS_GROUPBOX, 392,222,392,82, hwnd, IDC_GRP_SYS as isize, hinst, ptr::null_mut());
        for (id,label,y) in [(IDC_CHK_SB,"Standby List",249),(IDC_CHK_ML,"Modified Page List",276)] {
            let h = CreateWindowExW(0, w("BUTTON").as_ptr(), w(label).as_ptr(),
                WS_CHILD|WS_VISIBLE|BS_AUTOCHECKBOX|WS_TABSTOP, 410,y,350,22, hwnd, id as isize, hinst, ptr::null_mut());
            SendMessageW(h,0x0030,f as usize,0);
            CheckDlgButton(hwnd,id,BST_UNCHECKED);
        }

        // Smart auto-clean
        CreateWindowExW(0, w("BUTTON").as_ptr(), w("  SMART AUTO-CLEAN").as_ptr(),
            WS_CHILD|WS_VISIBLE|BS_GROUPBOX, 392,314,392,98, hwnd, IDC_GRP_AUTO as isize, hinst, ptr::null_mut());
        let h = CreateWindowExW(0, w("BUTTON").as_ptr(), w("Enable automatic cleaning").as_ptr(),
            WS_CHILD|WS_VISIBLE|BS_AUTOCHECKBOX|WS_TABSTOP, 410,340,250,22, hwnd, IDC_CHK_AUTO as isize, hinst, ptr::null_mut());
        SendMessageW(h,0x0030,f as usize,0);
        let h = CreateWindowExW(0, w("STATIC").as_ptr(), w("Start at RAM usage:").as_ptr(),
            WS_CHILD|WS_VISIBLE, 410,373,145,21, hwnd, IDC_STATIC_THRESHOLD as isize, hinst, ptr::null_mut());
        SendMessageW(h,0x0030,f as usize,0);
        CreateWindowExW(0, w("EDIT").as_ptr(), w("60").as_ptr(),
            WS_CHILD|WS_VISIBLE|WS_BORDER|ES_NUMBER|ES_AUTOHSCROLL|WS_TABSTOP, 557,370,54,25, hwnd, IDC_EDIT_THRESHOLD as isize, hinst, ptr::null_mut());
        let h = CreateWindowExW(0, w("STATIC").as_ptr(), w("%   (10–95)").as_ptr(),
            WS_CHILD|WS_VISIBLE, 619,373,110,21, hwnd, 0, hinst, ptr::null_mut());
        SendMessageW(h,0x0030,f as usize,0);

        // Process exclusions - both action buttons fully inside the panel.
        CreateWindowExW(0, w("BUTTON").as_ptr(), w("  PROCESS EXCLUSIONS").as_ptr(),
            WS_CHILD|WS_VISIBLE|BS_GROUPBOX, 18,424,766,108, hwnd, IDC_GRP_EXCL as isize, hinst, ptr::null_mut());
        let h = CreateWindowExW(0, w("STATIC").as_ptr(), w("Add executable names to protect them from cleaning (e.g. game.exe).").as_ptr(),
            WS_CHILD|WS_VISIBLE, 34,445,720,18, hwnd, 0, hinst, ptr::null_mut());
        SendMessageW(h,0x0030,f as usize,0);
        CreateWindowExW(0, w("LISTBOX").as_ptr(), w("").as_ptr(),
            WS_CHILD|WS_VISIBLE|WS_BORDER|WS_VSCROLL|LBS_NOTIFY|LBS_STANDARD|WS_TABSTOP,
            34,468,300,48, hwnd, IDC_LST_EXCL as isize, hinst, ptr::null_mut());
        CreateWindowExW(0, w("EDIT").as_ptr(), w("").as_ptr(),
            WS_CHILD|WS_VISIBLE|WS_BORDER|ES_AUTOHSCROLL|WS_TABSTOP,
            348,468,260,25, hwnd, IDC_EDIT_EXCL as isize, hinst, ptr::null_mut());
        let h = CreateWindowExW(0, w("BUTTON").as_ptr(), w("Add").as_ptr(),
            WS_CHILD|WS_VISIBLE|BS_PUSHBUTTON|WS_TABSTOP, 618,466,72,29, hwnd, IDC_BTN_ADD_EXCL as isize, hinst, ptr::null_mut());
        SendMessageW(h,0x0030,fb as usize,0);
        let h = CreateWindowExW(0, w("BUTTON").as_ptr(), w("Remove").as_ptr(),
            WS_CHILD|WS_VISIBLE|BS_PUSHBUTTON|WS_TABSTOP, 698,466,72,29, hwnd, IDC_BTN_REM_EXCL as isize, hinst, ptr::null_mut());
        SendMessageW(h,0x0030,fb as usize,0);

        // Bottom action bar
        let buttons = [
            (IDC_BTN_CLEAN,"Clean Now",18,546,142),
            (IDC_BTN_CLEAN_SAFE,"Quick Safe Clean",170,546,150),
            (IDC_BTN_SEL_ALL,"Select all",330,546,100),
            (IDC_BTN_SEL_NONE,"Clear selection",440,546,128),
            (IDC_BTN_ABOUT,"About",578,546,92),
        ];
        for (id,label,x,y,width) in buttons {
            let h = CreateWindowExW(0, w("BUTTON").as_ptr(), w(label).as_ptr(),
                WS_CHILD|WS_VISIBLE|BS_PUSHBUTTON|WS_TABSTOP, x,y,width,34, hwnd, id as isize, hinst, ptr::null_mut());
            SendMessageW(h,0x0030,fb as usize,0);
        }
    }

    update_mem(hwnd);
    update_estimate(hwnd);
    refresh_exclusion_list(hwnd);

    unsafe {
        let mut client: RECT = std::mem::zeroed();
        GetClientRect(hwnd, &mut client);
        BASE_CLIENT_W = (client.right-client.left).max(1);
        BASE_CLIENT_H = (client.bottom-client.top).max(1);
        CHILD_LAYOUT.clear();
        let mut child = GetWindow(hwnd,5);
        while child != 0 {
            let mut rect: RECT = std::mem::zeroed();
            if GetWindowRect(child,&mut rect) != 0 {
                let points = &mut rect as *mut RECT as *mut POINT;
                MapWindowPoints(0,hwnd,points,2);
                CHILD_LAYOUT.push((child,rect));
            }
            child = GetWindow(child,2);
        }
    }
}

fn tray_data(hwnd: isize) -> NOTIFYICONDATAW {
    let mut data: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    data.cb_size = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    data.hwnd = hwnd;
    data.id = 1;
    data.flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    data.callback_message = WM_TRAY;
    data.icon = unsafe { LoadIconW(0, IDI_APPLICATION as *const u16) };
    let tip = w("SA Cleaner V3 - Running in background");
    let n = tip.len().min(data.tip.len());
    data.tip[..n].copy_from_slice(&tip[..n]);
    data
}

fn add_tray_icon(hwnd: isize) {
    unsafe {
        let mut data = tray_data(hwnd);
        TRAY_ADDED = Shell_NotifyIconW(NIM_ADD, &mut data) != 0;
    }
}

fn remove_tray_icon(hwnd: isize) {
    unsafe {
        if TRAY_ADDED {
            let mut data = tray_data(hwnd);
            Shell_NotifyIconW(NIM_DELETE, &mut data);
            TRAY_ADDED = false;
        }
    }
}

fn show_tray_menu(hwnd: isize) {
    unsafe {
        let menu = CreatePopupMenu();
        if menu == 0 { return; }
        AppendMenuW(menu, MF_STRING, ID_TRAY_OPEN as usize, w("Open SA Cleaner").as_ptr());
        AppendMenuW(menu, MF_STRING, ID_TRAY_CLEAN as usize, w("Quick safe clean").as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(menu, MF_STRING, ID_TRAY_EXIT as usize, w("Exit").as_ptr());
        let mut pt: POINT = std::mem::zeroed();
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        TrackPopupMenu(menu, TPM_RIGHTBUTTON, pt.x, pt.y, 0, hwnd, ptr::null());
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);
    }
}

fn restore_from_tray(hwnd: isize) {
    unsafe {
        ShowWindow(hwnd, SW_RESTORE);
        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);
    }
}

fn resize_children(hwnd: isize) {
    unsafe {
        let mut client: RECT = std::mem::zeroed();
        if GetClientRect(hwnd, &mut client) == 0 { return; }
        let w = (client.right - client.left).max(1);
        let h = (client.bottom - client.top).max(1);
        let sx = w as f64 / BASE_CLIENT_W.max(1) as f64;
        let sy = h as f64 / BASE_CLIENT_H.max(1) as f64;
        for (child, base) in CHILD_LAYOUT.iter() {
            let x = (base.left as f64 * sx).round() as i32;
            let y = (base.top as f64 * sy).round() as i32;
            let cw = ((base.right - base.left) as f64 * sx).round() as i32;
            let ch = ((base.bottom - base.top) as f64 * sy).round() as i32;
            SetWindowPos(*child, 0, x, y, cw.max(1), ch.max(1), 0x0004 | 0x0010);
        }
    }
}

extern "system" fn wndproc(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize {
    match msg {
        WM_CREATE => {
            let cs = lparam as *const CREATESTRUCTW;
            create_ui(hwnd, unsafe { (*cs).hInstance });
            unsafe {
                G_HWND = hwnd;
                SetTimer(hwnd, 1, 2000, 0);
            }
            add_tray_icon(hwnd);
            0
        }
        WM_COMMAND => {
            let id = (wparam & 0xFFFF) as i32;
            let notif = (wparam >> 16) as u32;
            if notif == 0 || notif == 1 || notif == 5 {
                match id {
                    ID_TRAY_OPEN => { restore_from_tray(hwnd); }
                    ID_TRAY_CLEAN => { do_clean_async(hwnd, 0x07); }
                    ID_TRAY_EXIT => { unsafe { DestroyWindow(hwnd); } }
                    IDC_BTN_CLEAN => {
                        let m = get_mask(hwnd);
                        if m == 0 { msgbox("SA Cleaner", "Select at least one region!", MB_ICONWARNING); }
                        else {
                            let sys = (m & 0x08) != 0 || (m & 0x10) != 0;
                            if sys {
                                let r = msgbox_yn("System Regions", 
                                    "Standby/Modified may pause 1-3s. Continue?", MB_ICONWARNING);
                                if r != IDOK { return 0; }
                            }
                            do_clean_async(hwnd, m);
                        }
                    }
                    IDC_BTN_CLEAN_SAFE => { do_clean_async(hwnd, 0x07); }
                    IDC_BTN_SEL_ALL => { sel_all(hwnd, true); }
                    IDC_BTN_SEL_NONE => { sel_all(hwnd, false); }
                    IDC_BTN_ABOUT => {
                        msgbox("About SA Cleaner", 
                            "SA Cleaner V3\nBy Seif Afandi\n\nWindows Memory Utility\nLive RAM Monitor | Accurate Operation Results", 
                            MB_ICONINFORMATION);
                    }
                    IDC_CHK_AUTO => {
                        let chk = unsafe { IsDlgButtonChecked(hwnd, IDC_CHK_AUTO) };
                        if chk == BST_CHECKED {
                            let thr = get_threshold(hwnd);
                            unsafe { sa_set_auto_threshold(thr); }
                            let msg = format!("Auto-clean enabled at {}% threshold.", thr);
                            msgbox("Auto-Clean", &msg, MB_ICONINFORMATION);
                        } else {
                            unsafe { sa_stop_auto_clean(); }
                            msgbox("Auto-Clean", "Auto-clean disabled.", MB_ICONINFORMATION);
                        }
                    }
                    IDC_CHK_DARK => {
                        let chk = unsafe { IsDlgButtonChecked(hwnd, IDC_CHK_DARK) };
                        apply_dark_mode(hwnd, chk == BST_CHECKED);
                    }
                    IDC_BTN_ADD_EXCL => {
                        let mut buf = vec![0u16; 128];
                        let len = unsafe { GetDlgItemTextW(hwnd, IDC_EDIT_EXCL, buf.as_mut_ptr(), 128) };
                        if len > 0 {
                            let s = String::from_utf16_lossy(&buf[..len as usize]);
                            let trimmed = s.trim();
                            if !trimmed.is_empty() {
                                let cname = CString::new(trimmed).unwrap();
                                unsafe { sa_add_exclusion(cname.as_ptr()); }
                                refresh_exclusion_list(hwnd);
                                unsafe { SetDlgItemTextW(hwnd, IDC_EDIT_EXCL, w("").as_ptr()); }
                            }
                        }
                    }
                    IDC_BTN_REM_EXCL => {
                        let idx = unsafe { SendMessageW(GetDlgItem(hwnd, IDC_LST_EXCL), 0x0188, 0, 0) };
                        if idx >= 0 {
                            let mut buf = vec![0u16; 128];
                            unsafe { SendMessageW(GetDlgItem(hwnd, IDC_LST_EXCL), 0x0189, idx as usize, buf.as_mut_ptr() as isize); }
                            let s = String::from_utf16_lossy(&buf);
                            let trimmed = s.trim_matches(|c: char| c.is_whitespace() || c == '\0');
                            if !trimmed.is_empty() {
                                let cname = CString::new(trimmed).unwrap();
                                unsafe { sa_remove_exclusion(cname.as_ptr()); }
                                refresh_exclusion_list(hwnd);
                            }
                        }
                    }
                    _ => { update_estimate(hwnd); }
                }
            }
            0
        }
        WM_TIMER => {
            update_mem(hwnd);
            0
        }
        WM_TRAY => {
            // Double-click or single left-click on the notification icon restores the window.
            let event = lparam as u32;
            if event == WM_LBUTTONDBLCLK || event == WM_LBUTTONUP {
                restore_from_tray(hwnd);
            } else if event == WM_RBUTTONUP || event == 0x007B {
                show_tray_menu(hwnd);
            }
            0
        }
        WM_CLOSE => {
            // Closing the window hides it; the app and its monitor keep running.
            unsafe { ShowWindow(hwnd, SW_HIDE); }
            0
        }
        WM_ERASEBKGND => {
            unsafe {
                let mut rc: RECT = std::mem::zeroed();
                GetClientRect(hwnd, &mut rc);
                let br = if BRUSH_BG != 0 { BRUSH_BG } else { CreateSolidBrush(bg_color()) };
                FillRect(wparam as isize, &rc, br);
                return 1;
            }
        }
        WM_CTLCOLORSTATIC => {
            unsafe {
                SetBkColor(wparam as isize, bg_color());
                SetTextColor(wparam as isize, text_color());
                return if BRUSH_BG != 0 { BRUSH_BG } else { CreateSolidBrush(bg_color()) };
            }
        }
        WM_CTLCOLORBTN => {
            unsafe {
                SetBkColor(wparam as isize, panel_color());
                SetTextColor(wparam as isize, text_color());
                return if BRUSH_PANEL != 0 { BRUSH_PANEL } else { CreateSolidBrush(panel_color()) };
            }
        }
        WM_CTLCOLOREDIT => {
            unsafe {
                SetBkColor(wparam as isize, panel_color());
                SetTextColor(wparam as isize, text_color());
                return if BRUSH_PANEL != 0 { BRUSH_PANEL } else { CreateSolidBrush(panel_color()) };
            }
        }
        WM_CTLCOLORLISTBOX => {
            unsafe {
                SetBkColor(wparam as isize, panel_color());
                SetTextColor(wparam as isize, text_color());
                return if BRUSH_PANEL != 0 { BRUSH_PANEL } else { CreateSolidBrush(panel_color()) };
            }
        }
        WM_CLEAN_DONE => {
            CLEANING.store(false, Ordering::SeqCst);
            let res = wparam as i32;
            let mut txt = if lparam != 0 {
                unsafe { *Box::from_raw(lparam as *mut String) }
            } else {
                get_err()
            };
            if res == -2 && txt.is_empty() {
                txt = "A cleaning operation is already in progress.".to_string();
            }
            let mut total_after = 0u64; let mut used_after = 0u64; let mut free_after = 0u64;
            unsafe { sa_get_mem(&mut total_after, &mut used_after, &mut free_after); }
            let before = unsafe { LAST_FREE_BEFORE };
            let delta = free_after as i128 - before as i128;
            let delta_text = if delta >= 0 {
                format!("Observed available RAM change: +{}", fmt_mem(delta as u64))
            } else {
                format!("Observed available RAM change: -{}", fmt_mem((-delta) as u64))
            };
            if res == -1 {
                msgbox("Admin Required", &txt, MB_ICONERROR);
            } else if res == -2 {
                msgbox("Busy", &txt, MB_ICONWARNING);
            } else if res == 0 {
                msgbox("Completed", &txt, MB_ICONINFORMATION);
            } else {
                msgbox("Results", &txt, MB_ICONWARNING);
            }
            let final_status = if res == -2 { txt.clone() } else { format!("{} | {}", txt, delta_text) };
            update_status(hwnd, &final_status);
            update_mem(hwnd);
            update_estimate(hwnd);
            0
        }
        WM_SIZE => {
            if wparam == SIZE_MINIMIZED {
                unsafe { ShowWindow(hwnd, SW_HIDE); }
            } else {
                resize_children(hwnd);
                unsafe { InvalidateRect(hwnd, ptr::null(), 1); }
            }
            0
        }
        WM_DESTROY => {
            remove_tray_icon(hwnd);
            unsafe {
                KillTimer(hwnd, 1);
                if BRUSH_BG != 0 { DeleteObject(BRUSH_BG); BRUSH_BG = 0; }
                if BRUSH_PANEL != 0 { DeleteObject(BRUSH_PANEL); BRUSH_PANEL = 0; }
                PostQuitMessage(0);
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
    }
}

fn ensure_admin() {
    let admin = unsafe { sa_is_admin() };
    if admin == 0 {
        let r = msgbox_yn("Administrator Required", 
            "SA Cleaner needs Administrator privileges.\n\nClick OK to restart as Admin.", 
            MB_ICONINFORMATION);
        if r == IDOK {
            unsafe { sa_uac_restart(); }
        }
        std::process::exit(0);
    }
}

fn main() {
    unsafe { sa_set_priority_low(); }
    ensure_admin();

    unsafe {
        BRUSH_BG = CreateSolidBrush(bg_color());
        BRUSH_PANEL = CreateSolidBrush(panel_color());
    }
    let hinst = unsafe { GetModuleHandleW(ptr::null()) };
    let cn = w("SACleanerResizable");
    let wc = WNDCLASSEXW { 
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32, 
        style: 0,
        lpfnWndProc: wndproc as usize, 
        cbClsExtra: 0, 
        cbWndExtra: 0, 
        hInstance: hinst,
        hIcon: 0, 
        hCursor: 0, 
        hbrBackground: (COLOR_WINDOW+1) as isize,
        lpszMenuName: ptr::null(), 
        lpszClassName: cn.as_ptr(), 
        hIconSm: 0 
    };
    unsafe {
        RegisterClassExW(&wc);
        // Resizable window: WS_OVERLAPPEDWINDOW includes thickframe, maximize, minimize
        let hwnd = CreateWindowExW(
            0,
            cn.as_ptr(), 
            w("SA Cleaner V3  |  Memory Control Center").as_ptr(),
            WS_OVERLAPPEDWINDOW,
            0x80000000u32 as i32, 
            0x80000000u32 as i32, 
            820, 650, 
            0, 0, hinst, ptr::null_mut()
        );
        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
