#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code, clippy::upper_case_acronyms)]

use std::ffi::c_void;

// Basic handle aliases
pub type HWND = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type HMODULE = *mut c_void;
pub type HANDLE = *mut c_void;
pub type HKEY = *mut c_void;
pub type HDC = *mut c_void;
pub type HICON = *mut c_void;
pub type HCURSOR = *mut c_void;
pub type HBRUSH = *mut c_void;
pub type HMENU = *mut c_void;
pub type BOOL = i32;
pub type LRESULT = isize;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type NTSTATUS = i32;
pub type PDH_HQUERY = *mut c_void;
pub type PDH_HCOUNTER = *mut c_void;
pub type PDH_STATUS = i32;

// GDI+ opaque handles
pub type GpGraphics = c_void;
pub type GpBitmap = c_void;
pub type GpImage = c_void;
pub type GpBrush = c_void;
pub type GpSolidFill = c_void;
pub type GpLineGradient = c_void;
pub type GpPathGradient = c_void;
pub type GpPen = c_void;
pub type GpPath = c_void;
pub type GpFontFamily = c_void;
pub type GpFont = c_void;
pub type GpStringFormat = c_void;
pub type GpStatus = i32;
pub type ARGB = u32;

pub type WndProc = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;
pub type EnumWindowsProc = unsafe extern "system" fn(HWND, LPARAM) -> BOOL;

// Common constants
pub const INVALID_HANDLE_VALUE: HANDLE = (-1isize) as HANDLE;
pub const HWND_BROADCAST: HWND = 0xFFFFusize as HWND;
pub const HWND_TOPMOST: HWND = (-1isize) as HWND;
pub const HWND_NOTOPMOST: HWND = (-2isize) as HWND;

pub const ERROR_ACCESS_DENIED: u32 = 5;
pub const ERROR_ALREADY_EXISTS: u32 = 183;

// Registry
pub const HKEY_CURRENT_USER: HKEY = 0x8000_0001usize as HKEY;
pub const KEY_READ: u32 = 0x20019;
pub const KEY_WRITE: u32 = 0x20006;
pub const REG_SZ: u32 = 1;

// Process access & toolhelp
pub const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
pub const PROCESS_SUSPEND_RESUME: u32 = 0x0800;
pub const SYNCHRONIZE: u32 = 0x0010_0000;
pub const TH32CS_SNAPTHREAD: u32 = 0x0000_0004;
pub const SYSTEM_PROCESS_INFORMATION: u32 = 5;
pub const STATUS_INFO_LENGTH_MISMATCH: NTSTATUS = 0xC000_0004u32 as NTSTATUS;


// Token / privileges
pub const TOKEN_ADJUST_PRIVILEGES: u32 = 0x0020;
pub const TOKEN_QUERY: u32 = 0x0008;
pub const SE_PRIVILEGE_ENABLED: u32 = 0x0000_0002;
pub const TokenElevation: u32 = 20;

// Window styles & messages
pub const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
pub const WS_MAXIMIZEBOX: u32 = 0x0001_0000;
pub const WS_CLIPCHILDREN: u32 = 0x0200_0000;
pub const WS_CLIPSIBLINGS: u32 = 0x0400_0000;
pub const CW_USEDEFAULT: i32 = -2147483648;
pub const CS_HREDRAW: u32 = 0x0002;
pub const CS_VREDRAW: u32 = 0x0001;
pub const CS_DBLCLKS: u32 = 0x0008;

pub const WM_CREATE: u32 = 0x0001;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_SIZE: u32 = 0x0005;
pub const WM_ACTIVATE: u32 = 0x0006;
pub const WM_PAINT: u32 = 0x000F;
pub const WM_CLOSE: u32 = 0x0010;
pub const WM_QUERYENDSESSION: u32 = 0x0011;
pub const WM_ERASEBKGND: u32 = 0x0014;
pub const WM_ENDSESSION: u32 = 0x0016;
pub const WM_GETMINMAXINFO: u32 = 0x0024;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_SYSKEYDOWN: u32 = 0x0104;
pub const WM_COMMAND: u32 = 0x0111;
pub const WM_TIMER: u32 = 0x0113;
pub const WM_MOUSEMOVE: u32 = 0x0200;
pub const WM_LBUTTONDOWN: u32 = 0x0201;
pub const WM_LBUTTONUP: u32 = 0x0202;
pub const WM_LBUTTONDBLCLK: u32 = 0x0203;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_MOUSELEAVE: u32 = 0x02A3;
pub const WM_CAPTURECHANGED: u32 = 0x0215;
pub const WM_HOTKEY: u32 = 0x0312;
pub const WM_APP: u32 = 0x8000;
pub const WM_TRAYICON: u32 = WM_APP + 1;
pub const WM_SAMPLE_DONE: u32 = WM_APP + 2;

pub const WA_INACTIVE: usize = 0;

pub const SIZE_MINIMIZED: usize = 1;

// ShowWindow commands
pub const SW_HIDE: i32 = 0;
pub const SW_SHOWNORMAL: i32 = 1;
pub const SW_SHOWMINIMIZED: i32 = 2;
pub const SW_RESTORE: i32 = 9;

// SetWindowPos flags
pub const SWP_NOSIZE: u32 = 0x0001;
pub const SWP_NOMOVE: u32 = 0x0002;
pub const SWP_NOACTIVATE: u32 = 0x0010;

// System metrics / params
pub const SM_CXSCREEN: i32 = 0;
pub const SM_CYSCREEN: i32 = 1;
pub const SPI_GETWORKAREA: u32 = 0x0030;
pub const SPI_GETCLIENTAREAANIMATION: u32 = 0x1042;

// Cursors & Icons
pub const IDC_ARROW: *const u16 = 32512usize as *const u16;
pub const IDC_HAND: *const u16 = 32649usize as *const u16;
pub const IDI_SHIELD: *const u16 = 32518usize as *const u16;

// TrackMouseEvent
pub const TME_LEAVE: u32 = 0x0000_0002;

// Hotkeys & Virtual Keys
pub const MOD_ALT: u32 = 0x0001;
pub const MOD_CONTROL: u32 = 0x0002;
pub const MOD_SHIFT: u32 = 0x0004;
pub const MOD_NOREPEAT: u32 = 0x4000;

pub const VK_TAB: u32 = 0x09;
pub const VK_RETURN: u32 = 0x0D;
pub const VK_SHIFT: u32 = 0x10;
pub const VK_CONTROL: u32 = 0x11;
pub const VK_MENU: u32 = 0x12;
pub const VK_ESCAPE: u32 = 0x1B;
pub const VK_SPACE: u32 = 0x20;
pub const VK_LWIN: u32 = 0x5B;
pub const VK_RWIN: u32 = 0x5C;
pub const VK_F11: u32 = 0x7A;
pub const VK_LSHIFT: u32 = 0xA0;
pub const VK_RSHIFT: u32 = 0xA1;
pub const VK_LCONTROL: u32 = 0xA2;
pub const VK_RCONTROL: u32 = 0xA3;
pub const VK_LMENU: u32 = 0xA4;
pub const VK_RMENU: u32 = 0xA5;

pub const KEYEVENTF_KEYUP: u32 = 0x0002;

// Tray icon
pub const NIM_ADD: u32 = 0x0000_0000;
pub const NIM_MODIFY: u32 = 0x0000_0001;
pub const NIM_DELETE: u32 = 0x0000_0002;
pub const NIF_MESSAGE: u32 = 0x0000_0001;
pub const NIF_ICON: u32 = 0x0000_0002;
pub const NIF_TIP: u32 = 0x0000_0004;
pub const NIF_INFO: u32 = 0x0000_0010;
pub const NIIF_INFO: u32 = 0x0000_0001;
pub const NIN_BALLOONUSERCLICK: u32 = 0x0405;

// Icon resource loading
pub const IMAGE_ICON: u32 = 1;
pub const LR_DEFAULTSIZE: u32 = 0x0000_0040;

// Context menu
pub const MF_STRING: u32 = 0x0000_0000;
pub const MF_CHECKED: u32 = 0x0000_0008;
pub const MF_SEPARATOR: u32 = 0x0000_0800;
pub const TPM_RIGHTBUTTON: u32 = 0x0002;
pub const TPM_BOTTOMALIGN: u32 = 0x0020;

// PDH
pub const PDH_FMT_DOUBLE: u32 = 0x0000_0200;
pub const PDH_MORE_DATA: i32 = 0x8000_07D2u32 as i32;

// GDI+ constants
pub const PixelFormat32bppARGB: i32 = 0x0026_200A;
pub const SmoothingModeAntiAlias: i32 = 4;
pub const PixelOffsetModeHighQuality: i32 = 2;
pub const TextRenderingHintClearTypeGridFit: i32 = 5;
pub const LinearGradientModeVertical: i32 = 1;
pub const LinearGradientModeHorizontal: i32 = 0;
pub const WrapModeTileFlipXY: i32 = 3;
pub const UnitPixel: i32 = 2;
pub const FontStyleRegular: i32 = 0;
pub const FontStyleBold: i32 = 1;
pub const StringAlignmentNear: i32 = 0;
pub const StringAlignmentCenter: i32 = 1;
pub const StringAlignmentFar: i32 = 2;
pub const StringTrimmingEllipsisCharacter: i32 = 3;
pub const StringFormatFlagsNoWrap: i32 = 0x0000_1000;
pub const FillModeAlternate: i32 = 0;
pub const PenAlignmentCenter: i32 = 0;

// Structs
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct PointF {
    pub x: f32,
    pub y: f32,
}

#[repr(C)]
pub struct WNDCLASSEXW {
    pub cb_size: u32,
    pub style: u32,
    pub lpfn_wnd_proc: Option<WndProc>,
    pub cb_cls_extra: i32,
    pub cb_wnd_extra: i32,
    pub h_instance: HINSTANCE,
    pub h_icon: HICON,
    pub h_cursor: HCURSOR,
    pub hbr_background: HBRUSH,
    pub lpsz_menu_name: *const u16,
    pub lpsz_class_name: *const u16,
    pub h_icon_sm: HICON,
}

#[repr(C)]
#[derive(Default)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: u32,
    pub w_param: WPARAM,
    pub l_param: LPARAM,
    pub time: u32,
    pub pt: POINT,
}

#[repr(C)]
pub struct PAINTSTRUCT {
    pub hdc: HDC,
    pub f_erase: BOOL,
    pub rc_paint: RECT,
    pub f_restore: BOOL,
    pub f_inc_update: BOOL,
    pub rgb_reserved: [u8; 32],
}

#[repr(C)]
pub struct MINMAXINFO {
    pub pt_reserved: POINT,
    pub pt_max_size: POINT,
    pub pt_max_position: POINT,
    pub pt_min_track_size: POINT,
    pub pt_max_track_size: POINT,
}

#[repr(C)]
pub struct TRACKMOUSEEVENT {
    pub cb_size: u32,
    pub dw_flags: u32,
    pub hwnd_track: HWND,
    pub dw_hover_time: u32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GUID {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

#[repr(C)]
pub struct NOTIFYICONDATAW {
    pub cb_size: u32,
    pub hwnd: HWND,
    pub u_id: u32,
    pub u_flags: u32,
    pub u_callback_message: u32,
    pub h_icon: HICON,
    pub sz_tip: [u16; 128],
    pub dw_state: u32,
    pub dw_state_mask: u32,
    pub sz_info: [u16; 256],
    pub u_timeout_or_version: u32,
    pub sz_info_title: [u16; 64],
    pub dw_info_flags: u32,
    pub guid_item: GUID,
    pub h_balloon_icon: HICON,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FILETIME {
    pub dw_low_date_time: u32,
    pub dw_high_date_time: u32,
}

impl FILETIME {
    pub fn to_u64(self) -> u64 {
        ((self.dw_high_date_time as u64) << 32) | (self.dw_low_date_time as u64)
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct UNICODE_STRING {
    pub length: u16,
    pub maximum_length: u16,
    pub _pad: u32,
    pub buffer: *const u16,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct SystemProcessInfoHead {
    pub next_entry_offset: u32,        // 0x00
    pub number_of_threads: u32,        // 0x04
    pub working_set_private_size: i64, // 0x08
    pub hard_fault_count: u32,         // 0x10
    pub threads_high_watermark: u32,   // 0x14
    pub cycle_time: u64,               // 0x18
    pub create_time: i64,              // 0x20
    pub user_time: i64,                // 0x28
    pub kernel_time: i64,              // 0x30
    pub image_name: UNICODE_STRING,    // 0x38
    pub base_priority: i32,            // 0x48
    pub _pad: u32,                     // 0x4C
    pub unique_process_id: usize,      // 0x50
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct THREADENTRY32 {
    pub dw_size: u32,
    pub cnt_usage: u32,
    pub th32_thread_id: u32,
    pub th32_owner_process_id: u32,
    pub tp_base_pri: i32,
    pub tp_delta_pri: i32,
    pub dw_flags: u32,
}

#[repr(C)]
pub struct PROCESSENTRY32W {
    pub dw_size: u32,
    pub cnt_usage: u32,
    pub th32_process_id: u32,
    pub th32_default_heap_id: usize,
    pub th32_module_id: u32,
    pub cnt_threads: u32,
    pub th32_parent_process_id: u32,
    pub pc_pri_class_base: i32,
    pub dw_flags: u32,
    pub sz_exe_file: [u16; 260],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct LUID {
    pub low_part: u32,
    pub high_part: i32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TOKEN_PRIVILEGES {
    pub privilege_count: u32,
    pub luid: LUID,
    pub attributes: u32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TOKEN_ELEVATION {
    pub token_is_elevated: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct PDH_FMT_COUNTERVALUE {
    pub c_status: u32,
    pub _pad: u32,
    pub double_value: f64,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct PDH_FMT_COUNTERVALUE_ITEM_W {
    pub sz_name: *mut u16,
    pub fmt_value: PDH_FMT_COUNTERVALUE,
}

#[repr(C)]
pub struct GdiplusStartupInput {
    pub gdiplus_version: u32,
    pub debug_event_callback: usize,
    pub suppress_background_thread: BOOL,
    pub suppress_external_codecs: BOOL,
}

// Foreign function declarations
#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(lpModuleName: *const u16) -> HMODULE;
    pub fn GetCurrentProcess() -> HANDLE;
    pub fn GetCurrentProcessId() -> u32;
    pub fn OpenProcess(dwDesiredAccess: u32, bInheritHandle: BOOL, dwProcessId: u32) -> HANDLE;
    pub fn CloseHandle(hObject: HANDLE) -> BOOL;
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: u32) -> u32;
    pub fn CreateMutexW(lpMutexAttributes: *const c_void, bInitialOwner: BOOL, lpName: *const u16) -> HANDLE;
    pub fn GetLastError() -> u32;
    pub fn CreateToolhelp32Snapshot(dwFlags: u32, th32ProcessID: u32) -> HANDLE;
    pub fn Process32FirstW(hSnapshot: HANDLE, lppe: *mut PROCESSENTRY32W) -> BOOL;
    pub fn Process32NextW(hSnapshot: HANDLE, lppe: *mut PROCESSENTRY32W) -> BOOL;
    pub fn Thread32First(hSnapshot: HANDLE, lpte: *mut THREADENTRY32) -> BOOL;
    pub fn Thread32Next(hSnapshot: HANDLE, lpte: *mut THREADENTRY32) -> BOOL;
    pub fn GetProcessTimes(
        hProcess: HANDLE,
        lpCreationTime: *mut FILETIME,
        lpExitTime: *mut FILETIME,
        lpKernelTime: *mut FILETIME,
        lpUserTime: *mut FILETIME,
    ) -> BOOL;
    pub fn SetProcessWorkingSetSize(
        hProcess: HANDLE,
        dwMinimumWorkingSetSize: usize,
        dwMaximumWorkingSetSize: usize,
    ) -> BOOL;
    pub fn K32EmptyWorkingSet(hProcess: HANDLE) -> BOOL;
}

#[link(name = "ntdll")]
extern "system" {
    pub fn NtSuspendProcess(processHandle: HANDLE) -> NTSTATUS;
    pub fn NtResumeProcess(processHandle: HANDLE) -> NTSTATUS;
    pub fn NtQuerySystemInformation(
        systemInformationClass: u32,
        systemInformation: *mut c_void,
        systemInformationLength: u32,
        returnLength: *mut u32,
    ) -> NTSTATUS;
}

#[link(name = "advapi32")]
extern "system" {
    pub fn OpenProcessToken(ProcessHandle: HANDLE, DesiredAccess: u32, TokenHandle: *mut HANDLE) -> BOOL;
    pub fn GetTokenInformation(
        TokenHandle: HANDLE,
        TokenInformationClass: u32,
        TokenInformation: *mut c_void,
        TokenInformationLength: u32,
        ReturnLength: *mut u32,
    ) -> BOOL;
    pub fn LookupPrivilegeValueW(lpSystemName: *const u16, lpName: *const u16, lpLuid: *mut LUID) -> BOOL;
    pub fn AdjustTokenPrivileges(
        TokenHandle: HANDLE,
        DisableAllPrivileges: BOOL,
        NewState: *const TOKEN_PRIVILEGES,
        BufferLength: u32,
        PreviousState: *mut TOKEN_PRIVILEGES,
        ReturnLength: *mut u32,
    ) -> BOOL;
    pub fn RegOpenKeyExW(hKey: HKEY, lpSubKey: *const u16, ulOptions: u32, samDesired: u32, phkResult: *mut HKEY) -> i32;
    pub fn RegCreateKeyExW(
        hKey: HKEY,
        lpSubKey: *const u16,
        Reserved: u32,
        lpClass: *const u16,
        dwOptions: u32,
        samDesired: u32,
        lpSecurityAttributes: *const c_void,
        phkResult: *mut HKEY,
        lpdwDisposition: *mut u32,
    ) -> i32;
    pub fn RegQueryValueExW(
        hKey: HKEY,
        lpValueName: *const u16,
        lpReserved: *mut u32,
        lpType: *mut u32,
        lpData: *mut u8,
        lpcbData: *mut u32,
    ) -> i32;
    pub fn RegSetValueExW(
        hKey: HKEY,
        lpValueName: *const u16,
        Reserved: u32,
        dwType: u32,
        lpData: *const u8,
        cbData: u32,
    ) -> i32;
    pub fn RegDeleteValueW(hKey: HKEY, lpValueName: *const u16) -> i32;
    pub fn RegCloseKey(hKey: HKEY) -> i32;
}

#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassExW(lpwcx: *const WNDCLASSEXW) -> u16;
    pub fn CreateWindowExW(
        dwExStyle: u32,
        lpClassName: *const u16,
        lpWindowName: *const u16,
        dwStyle: u32,
        X: i32,
        Y: i32,
        nWidth: i32,
        nHeight: i32,
        hWndParent: HWND,
        hMenu: HMENU,
        hInstance: HINSTANCE,
        lpParam: *mut c_void,
    ) -> HWND;
    pub fn DefWindowProcW(hWnd: HWND, Msg: u32, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn ShowWindow(hWnd: HWND, nCmdShow: i32) -> BOOL;
    pub fn ShowWindowAsync(hWnd: HWND, nCmdShow: i32) -> BOOL;
    pub fn UpdateWindow(hWnd: HWND) -> BOOL;
    pub fn SetForegroundWindow(hWnd: HWND) -> BOOL;
    pub fn DestroyWindow(hWnd: HWND) -> BOOL;
    pub fn PostQuitMessage(nExitCode: i32);
    pub fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: u32, wMsgFilterMax: u32) -> BOOL;
    pub fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    pub fn PostMessageW(hWnd: HWND, Msg: u32, wParam: WPARAM, lParam: LPARAM) -> BOOL;
    pub fn RegisterWindowMessageW(lpString: *const u16) -> u32;
    pub fn BeginPaint(hWnd: HWND, lpPaint: *mut PAINTSTRUCT) -> HDC;
    pub fn EndPaint(hWnd: HWND, lpPaint: *const PAINTSTRUCT) -> BOOL;
    pub fn InvalidateRect(hWnd: HWND, lpRect: *const RECT, bErase: BOOL) -> BOOL;
    pub fn GetClientRect(hWnd: HWND, lpRect: *mut RECT) -> BOOL;
    pub fn SetWindowPos(hWnd: HWND, hWndInsertAfter: HWND, X: i32, Y: i32, cx: i32, cy: i32, uFlags: u32) -> BOOL;
    pub fn SetTimer(hWnd: HWND, nIDEvent: usize, uElapse: u32, lpTimerFunc: usize) -> usize;
    pub fn KillTimer(hWnd: HWND, uIDEvent: usize) -> BOOL;
    pub fn TrackMouseEvent(lpEventTrack: *mut TRACKMOUSEEVENT) -> BOOL;
    pub fn LoadCursorW(hInstance: HINSTANCE, lpCursorName: *const u16) -> HCURSOR;
    pub fn LoadIconW(hInstance: HINSTANCE, lpIconName: *const u16) -> HICON;
    pub fn LoadImageW(hInst: HINSTANCE, name: *const u16, type_: u32, cx: i32, cy: i32, fuLoad: u32) -> HANDLE;
    pub fn SetCursor(hCursor: HCURSOR) -> HCURSOR;
    pub fn DestroyIcon(hIcon: HICON) -> BOOL;
    pub fn GetCursorPos(lpPoint: *mut POINT) -> BOOL;
    pub fn GetKeyState(nVirtKey: i32) -> i16;
    pub fn SystemParametersInfoW(uiAction: u32, uiParam: u32, pvParam: *mut c_void, fWinIni: u32) -> BOOL;
    pub fn GetSystemMetrics(nIndex: i32) -> i32;
    pub fn RegisterHotKey(hWnd: HWND, id: i32, fsModifiers: u32, vk: u32) -> BOOL;
    pub fn UnregisterHotKey(hWnd: HWND, id: i32) -> BOOL;
    pub fn keybd_event(bVk: u8, bScan: u8, dwFlags: u32, dwExtraInfo: usize);
    pub fn CreatePopupMenu() -> HMENU;
    pub fn AppendMenuW(hMenu: HMENU, uFlags: u32, uIDNewItem: usize, lpNewItem: *const u16) -> BOOL;
    pub fn TrackPopupMenu(hMenu: HMENU, uFlags: u32, x: i32, y: i32, nReserved: i32, hWnd: HWND, prcRect: *const RECT) -> BOOL;
    pub fn DestroyMenu(hMenu: HMENU) -> BOOL;
    pub fn EnumWindows(lpEnumFunc: EnumWindowsProc, lParam: LPARAM) -> BOOL;
    pub fn EnumThreadWindows(dwThreadId: u32, lpfn: EnumWindowsProc, lParam: LPARAM) -> BOOL;
    pub fn SetCapture(hWnd: HWND) -> HWND;
    pub fn ReleaseCapture() -> BOOL;
    pub fn IsWindowVisible(hWnd: HWND) -> BOOL;
    pub fn GetWindowThreadProcessId(hWnd: HWND, lpdwProcessId: *mut u32) -> u32;
    pub fn GetWindowTextW(hWnd: HWND, lpString: *mut u16, nMaxCount: i32) -> i32;
    pub fn GetWindowTextLengthW(hWnd: HWND) -> i32;
    pub fn GetWindowLongPtrW(hWnd: HWND, nIndex: i32) -> isize;
    pub fn SetWindowLongPtrW(hWnd: HWND, nIndex: i32, dwNewLong: isize) -> isize;
    pub fn IsIconic(hWnd: HWND) -> BOOL;
}

pub const GWLP_USERDATA: i32 = -21;

#[link(name = "shell32")]
extern "system" {
    pub fn Shell_NotifyIconW(dwMessage: u32, lpData: *const NOTIFYICONDATAW) -> BOOL;
    pub fn ExtractIconExW(lpszFile: *const u16, nIconIndex: i32, phiconLarge: *mut HICON, phiconSmall: *mut HICON, nIcons: u32) -> u32;
    pub fn ShellExecuteW(
        hwnd: HWND,
        lpOperation: *const u16,
        lpFile: *const u16,
        lpParameters: *const u16,
        lpDirectory: *const u16,
        nShowCmd: i32,
    ) -> HINSTANCE;
}

#[link(name = "pdh")]
extern "system" {
    pub fn PdhOpenQueryW(szDataSource: *const u16, dwUserData: usize, phQuery: *mut PDH_HQUERY) -> PDH_STATUS;
    pub fn PdhCloseQuery(hQuery: PDH_HQUERY) -> PDH_STATUS;
    pub fn PdhAddEnglishCounterW(
        hQuery: PDH_HQUERY,
        szFullCounterPath: *const u16,
        dwUserData: usize,
        phCounter: *mut PDH_HCOUNTER,
    ) -> PDH_STATUS;
    pub fn PdhCollectQueryData(hQuery: PDH_HQUERY) -> PDH_STATUS;
    pub fn PdhGetFormattedCounterArrayW(
        hCounter: PDH_HCOUNTER,
        dwFormat: u32,
        lpdwBufferSize: *mut u32,
        lpdwItemCount: *mut u32,
        ItemBuffer: *mut PDH_FMT_COUNTERVALUE_ITEM_W,
    ) -> PDH_STATUS;
}

#[link(name = "gdiplus")]
extern "system" {
    pub fn GdiplusStartup(token: *mut usize, input: *const GdiplusStartupInput, output: *mut c_void) -> GpStatus;
    pub fn GdiplusShutdown(token: usize);

    pub fn GdipCreateFromHDC(hdc: HDC, graphics: *mut *mut GpGraphics) -> GpStatus;
    pub fn GdipGetImageGraphicsContext(image: *mut GpImage, graphics: *mut *mut GpGraphics) -> GpStatus;
    pub fn GdipDeleteGraphics(graphics: *mut GpGraphics) -> GpStatus;
    pub fn GdipSetSmoothingMode(graphics: *mut GpGraphics, smoothingMode: i32) -> GpStatus;
    pub fn GdipSetPixelOffsetMode(graphics: *mut GpGraphics, pixelOffsetMode: i32) -> GpStatus;
    pub fn GdipSetTextRenderingHint(graphics: *mut GpGraphics, mode: i32) -> GpStatus;
    pub fn GdipTranslateWorldTransform(graphics: *mut GpGraphics, dx: f32, dy: f32, order: i32) -> GpStatus;
    pub fn GdipScaleWorldTransform(graphics: *mut GpGraphics, sx: f32, sy: f32, order: i32) -> GpStatus;
    pub fn GdipResetWorldTransform(graphics: *mut GpGraphics) -> GpStatus;
    pub fn GdipDrawImageI(graphics: *mut GpGraphics, image: *mut GpImage, x: i32, y: i32) -> GpStatus;
    pub fn GdipDrawImageRectI(graphics: *mut GpGraphics, image: *mut GpImage, x: i32, y: i32, width: i32, height: i32) -> GpStatus;

    pub fn GdipCreateBitmapFromScan0(
        width: i32,
        height: i32,
        stride: i32,
        format: i32,
        scan0: *mut u8,
        bitmap: *mut *mut GpBitmap,
    ) -> GpStatus;
    pub fn GdipDisposeImage(image: *mut GpImage) -> GpStatus;

    pub fn GdipCreatePath(brushMode: i32, path: *mut *mut GpPath) -> GpStatus;
    pub fn GdipDeletePath(path: *mut GpPath) -> GpStatus;
    pub fn GdipAddPathArc(path: *mut GpPath, x: f32, y: f32, width: f32, height: f32, startAngle: f32, sweepAngle: f32) -> GpStatus;
    pub fn GdipAddPathEllipse(path: *mut GpPath, x: f32, y: f32, width: f32, height: f32) -> GpStatus;
    pub fn GdipAddPathRectangle(path: *mut GpPath, x: f32, y: f32, width: f32, height: f32) -> GpStatus;
    pub fn GdipClosePathFigure(path: *mut GpPath) -> GpStatus;

    pub fn GdipCreateSolidFill(color: ARGB, brush: *mut *mut GpSolidFill) -> GpStatus;
    pub fn GdipCreateLineBrushFromRect(
        rect: *const RectF,
        color1: ARGB,
        color2: ARGB,
        mode: i32,
        wrapMode: i32,
        lineGradient: *mut *mut GpLineGradient,
    ) -> GpStatus;
    pub fn GdipCreatePathGradientFromPath(path: *const GpPath, polyGradient: *mut *mut GpPathGradient) -> GpStatus;
    pub fn GdipSetPathGradientCenterColor(brush: *mut GpPathGradient, colors: ARGB) -> GpStatus;
    pub fn GdipSetPathGradientSurroundColorsWithCount(brush: *mut GpPathGradient, color: *const ARGB, count: *mut i32) -> GpStatus;
    pub fn GdipSetPathGradientCenterPoint(brush: *mut GpPathGradient, points: *const PointF) -> GpStatus;
    pub fn GdipDeleteBrush(brush: *mut GpBrush) -> GpStatus;

    pub fn GdipCreatePen1(color: ARGB, width: f32, unit: i32, pen: *mut *mut GpPen) -> GpStatus;
    pub fn GdipCreatePen2(brush: *mut GpBrush, width: f32, unit: i32, pen: *mut *mut GpPen) -> GpStatus;
    pub fn GdipSetPenMode(pen: *mut GpPen, penMode: i32) -> GpStatus;
    pub fn GdipDeletePen(pen: *mut GpPen) -> GpStatus;

    pub fn GdipFillPath(graphics: *mut GpGraphics, brush: *mut GpBrush, path: *mut GpPath) -> GpStatus;
    pub fn GdipDrawPath(graphics: *mut GpGraphics, pen: *mut GpPen, path: *mut GpPath) -> GpStatus;
    pub fn GdipFillRectangle(graphics: *mut GpGraphics, brush: *mut GpBrush, x: f32, y: f32, width: f32, height: f32) -> GpStatus;
    pub fn GdipFillEllipse(graphics: *mut GpGraphics, brush: *mut GpBrush, x: f32, y: f32, width: f32, height: f32) -> GpStatus;
    pub fn GdipDrawLine(graphics: *mut GpGraphics, pen: *mut GpPen, x1: f32, y1: f32, x2: f32, y2: f32) -> GpStatus;

    pub fn GdipCreateFontFamilyFromName(name: *const u16, fontCollection: *const c_void, fontFamily: *mut *mut GpFontFamily) -> GpStatus;
    pub fn GdipDeleteFontFamily(fontFamily: *mut GpFontFamily) -> GpStatus;
    pub fn GdipCreateFont(fontFamily: *const GpFontFamily, emSize: f32, style: i32, unit: i32, font: *mut *mut GpFont) -> GpStatus;
    pub fn GdipDeleteFont(font: *mut GpFont) -> GpStatus;

    pub fn GdipCreateStringFormat(formatAttributes: i32, language: u16, format: *mut *mut GpStringFormat) -> GpStatus;
    pub fn GdipDeleteStringFormat(format: *mut GpStringFormat) -> GpStatus;
    pub fn GdipSetStringFormatAlign(format: *mut GpStringFormat, align: i32) -> GpStatus;
    pub fn GdipSetStringFormatLineAlign(format: *mut GpStringFormat, align: i32) -> GpStatus;
    pub fn GdipSetStringFormatTrimming(format: *mut GpStringFormat, trimming: i32) -> GpStatus;
    pub fn GdipSetStringFormatFlags(format: *mut GpStringFormat, flags: i32) -> GpStatus;

    pub fn GdipDrawString(
        graphics: *mut GpGraphics,
        string: *const u16,
        length: i32,
        font: *const GpFont,
        layoutRect: *const RectF,
        stringFormat: *const GpStringFormat,
        brush: *const GpBrush,
    ) -> GpStatus;
}

// Helper utilities
pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn copy_to_wide_buf(buf: &mut [u16], s: &str) {
    buf.fill(0);
    let max_len = buf.len().saturating_sub(1);
    for (dst, src) in buf.iter_mut().take(max_len).zip(s.encode_utf16()) {
        *dst = src;
    }
}

pub fn from_wide_slice(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

pub fn from_wide_ptr(ptr: *const u16) -> String {
    if ptr.is_null() {
        return String::new();
    }
    unsafe {
        let mut len = 0usize;
        while *ptr.add(len) != 0 {
            len += 1;
        }
        let slice = std::slice::from_raw_parts(ptr, len);
        String::from_utf16_lossy(slice)
    }
}

pub fn loword_i16(lp: isize) -> i32 {
    (lp & 0xFFFF) as i16 as i32
}

pub fn hiword_i16(lp: isize) -> i32 {
    ((lp >> 16) & 0xFFFF) as i16 as i32
}

pub fn is_run_as_admin() -> bool {
    unsafe {
        let mut h_token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut h_token) == 0 {
            return false;
        }
        let mut elevation = TOKEN_ELEVATION::default();
        let mut ret_len: u32 = 0;
        let ok = GetTokenInformation(
            h_token,
            TokenElevation,
            &mut elevation as *mut _ as *mut c_void,
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut ret_len,
        );
        CloseHandle(h_token);
        ok != 0 && elevation.token_is_elevated != 0
    }
}

pub fn enable_debug_privilege() {
    unsafe {
        let mut h_token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(
            GetCurrentProcess(),
            TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY,
            &mut h_token,
        ) == 0
        {
            return;
        }
        let priv_name = to_wide("SeDebugPrivilege");
        let mut luid = LUID::default();
        if LookupPrivilegeValueW(std::ptr::null(), priv_name.as_ptr(), &mut luid) != 0 {
            let tp = TOKEN_PRIVILEGES {
                privilege_count: 1,
                luid,
                attributes: SE_PRIVILEGE_ENABLED,
            };
            AdjustTokenPrivileges(h_token, 0, &tp, 0, std::ptr::null_mut(), std::ptr::null_mut());
        }
        CloseHandle(h_token);
    }
}

pub fn load_shell32_icon(icon_index: i32) -> HICON {
    unsafe {
        let sys_shell = to_wide("shell32.dll");
        let mut large: HICON = std::ptr::null_mut();
        let mut small: HICON = std::ptr::null_mut();
        let count = ExtractIconExW(sys_shell.as_ptr(), icon_index, &mut large, &mut small, 1);
        if count > 0 && !large.is_null() {
            if !small.is_null() {
                DestroyIcon(small);
            }
            return large;
        }
        if !small.is_null() {
            return small;
        }
        LoadIconW(std::ptr::null_mut(), IDI_SHIELD)
    }
}

/// 优先加载 exe 内嵌的图标资源（app.rc 中编号 1 的 ROG_ProcessFreezer-v3.ico），失败才回退 shell32 图标 27。
/// 返回的 HICON 由调用方负责 DestroyIcon。
pub fn load_app_icon() -> HICON {
    unsafe {
        let h_inst = GetModuleHandleW(std::ptr::null());
        let h = LoadImageW(
            h_inst,
            1usize as *const u16,
            IMAGE_ICON,
            0,
            0,
            LR_DEFAULTSIZE,
        );
        if !h.is_null() {
            return h as HICON;
        }
        load_shell32_icon(27)
    }
}

pub fn open_url(url: &str) {
    unsafe {
        let op = to_wide("open");
        let u = to_wide(url);
        ShellExecuteW(
            std::ptr::null_mut(),
            op.as_ptr(),
            u.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        );
    }
}

// WinINet：走系统代理/证书链，用于从 GitHub Releases 检查与下载更新
pub const INTERNET_OPEN_TYPE_PRECONFIG: u32 = 0;
pub const INTERNET_FLAG_RELOAD: u32 = 0x8000_0000;
pub const INTERNET_FLAG_NO_CACHE_WRITE: u32 = 0x0400_0000;
pub const INTERNET_FLAG_SECURE: u32 = 0x0080_0000;
pub const INTERNET_OPTION_CONNECT_TIMEOUT: u32 = 2;
pub const INTERNET_OPTION_SEND_TIMEOUT: u32 = 3;
pub const INTERNET_OPTION_RECEIVE_TIMEOUT: u32 = 4;
pub const INTERNET_OPTION_URL: u32 = 34;
pub const HTTP_QUERY_STATUS_CODE: u32 = 19;
pub const HTTP_QUERY_RAW_HEADERS_CRLF: u32 = 22;
pub const HTTP_QUERY_FLAG_NUMBER: u32 = 0x2000_0000;

#[link(name = "wininet")]
extern "system" {
    pub fn InternetOpenW(
        lpszAgent: *const u16,
        dwAccessType: u32,
        lpszProxy: *const u16,
        lpszProxyBypass: *const u16,
        dwFlags: u32,
    ) -> HANDLE;
    pub fn InternetOpenUrlW(
        hInternet: HANDLE,
        lpszUrl: *const u16,
        lpszHeaders: *const u16,
        dwHeadersLength: u32,
        dwFlags: u32,
        dwContext: usize,
    ) -> HANDLE;
    pub fn InternetReadFile(
        hFile: HANDLE,
        lpBuffer: *mut c_void,
        dwNumberOfBytesToRead: u32,
        lpdwNumberOfBytesRead: *mut u32,
    ) -> BOOL;
    pub fn InternetCloseHandle(hInternet: HANDLE) -> BOOL;
    pub fn InternetSetOptionW(
        hInternet: HANDLE,
        dwOption: u32,
        lpBuffer: *const c_void,
        dwBufferLength: u32,
    ) -> BOOL;
    pub fn InternetQueryOptionW(
        hInternet: HANDLE,
        dwOption: u32,
        lpBuffer: *mut c_void,
        lpdwBufferLength: *mut u32,
    ) -> BOOL;
    pub fn HttpQueryInfoW(
        hRequest: HANDLE,
        dwInfoLevel: u32,
        lpBuffer: *mut c_void,
        lpdwBufferLength: *mut u32,
        lpdwIndex: *mut u32,
    ) -> BOOL;
}

pub struct HttpResponse {
    pub status: u32,
    pub final_url: String,
    pub body: String,
    pub rate_limit_reset: Option<u64>,
    pub retry_after: Option<u64>,
}

fn query_u32_option(handle: HANDLE, option: u32) -> Option<u32> {
    unsafe {
        let mut value: u32 = 0;
        let mut len = std::mem::size_of::<u32>() as u32;
        if InternetQueryOptionW(
            handle,
            option,
            &mut value as *mut u32 as *mut c_void,
            &mut len,
        ) != 0
        {
            Some(value)
        } else {
            None
        }
    }
}

/// HTTPS 请求并返回状态码、最终 URL、响应头中的限流信息与响应体（限制 8MB）
pub fn http_get_response(
    url: &str,
    user_agent: &str,
    accept: &str,
    timeout_ms: i32,
) -> Result<HttpResponse, String> {
    unsafe {
        let agent = to_wide(user_agent);
        let session = InternetOpenW(
            agent.as_ptr(),
            INTERNET_OPEN_TYPE_PRECONFIG,
            std::ptr::null(),
            std::ptr::null(),
            0,
        );
        if session.is_null() {
            return Err("初始化网络失败".to_string());
        }
        let timeout = timeout_ms.max(1000);
        for opt in [
            INTERNET_OPTION_CONNECT_TIMEOUT,
            INTERNET_OPTION_SEND_TIMEOUT,
            INTERNET_OPTION_RECEIVE_TIMEOUT,
        ] {
            InternetSetOptionW(
                session,
                opt,
                &timeout as *const i32 as *const c_void,
                std::mem::size_of::<i32>() as u32,
            );
        }
        let wurl = to_wide(url);
        let headers = to_wide(&format!("Accept: {}\r\n", accept));
        let req = InternetOpenUrlW(
            session,
            wurl.as_ptr(),
            headers.as_ptr(),
            (headers.len().saturating_sub(1)) as u32,
            INTERNET_FLAG_RELOAD | INTERNET_FLAG_NO_CACHE_WRITE | INTERNET_FLAG_SECURE,
            0,
        );
        if req.is_null() {
            InternetCloseHandle(session);
            return Err("网络请求失败".to_string());
        }

        // 状态码
        let mut status: u32 = 0;
        {
            let mut len = std::mem::size_of::<u32>() as u32;
            let mut index: u32 = 0;
            HttpQueryInfoW(
                req,
                HTTP_QUERY_STATUS_CODE | HTTP_QUERY_FLAG_NUMBER,
                &mut status as *mut u32 as *mut c_void,
                &mut len,
                &mut index,
            );
        }
        // 原始响应头（用于解析限流头）
        let mut rate_limit_reset: Option<u64> = None;
        let mut retry_after: Option<u64> = None;
        {
            let mut buf = vec![0u16; 8192];
            let mut len = (buf.len() * 2) as u32;
            let mut index: u32 = 0;
            if HttpQueryInfoW(
                req,
                HTTP_QUERY_RAW_HEADERS_CRLF,
                buf.as_mut_ptr() as *mut c_void,
                &mut len,
                &mut index,
            ) != 0
            {
                let chars = ((len as usize) / 2).min(buf.len());
                let raw = String::from_utf16_lossy(&buf[..chars]);
                for line in raw.lines() {
                    let lower = line.to_ascii_lowercase();
                    if let Some(v) = lower.strip_prefix("x-ratelimit-reset:") {
                        rate_limit_reset = v.trim().parse::<u64>().ok();
                    } else if let Some(v) = lower.strip_prefix("retry-after:") {
                        retry_after = v.trim().parse::<u64>().ok();
                    }
                }
            }
        }
        // 跟随重定向后的最终 URL
        let mut final_url = url.to_string();
        if let Some(url_len) = query_u32_option(req, INTERNET_OPTION_URL) {
            let mut buf = vec![0u16; (url_len as usize / 2 + 2).max(260)];
            let mut len = (buf.len() * 2) as u32;
            if InternetQueryOptionW(
                req,
                INTERNET_OPTION_URL,
                buf.as_mut_ptr() as *mut c_void,
                &mut len,
            ) != 0
            {
                let chars = ((len as usize) / 2).min(buf.len());
                let s = String::from_utf16_lossy(&buf[..chars]);
                if !s.is_empty() {
                    final_url = s;
                }
            }
        }

        let mut out: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let mut read: u32 = 0;
            let ok = InternetReadFile(
                req,
                buf.as_mut_ptr() as *mut c_void,
                buf.len() as u32,
                &mut read,
            );
            if ok == 0 {
                InternetCloseHandle(req);
                InternetCloseHandle(session);
                return Err("读取响应失败".to_string());
            }
            if read == 0 {
                break;
            }
            if out.len() + read as usize > 8 * 1024 * 1024 {
                break;
            }
            out.extend_from_slice(&buf[..read as usize]);
        }
        InternetCloseHandle(req);
        InternetCloseHandle(session);
        let body = String::from_utf8(out).map_err(|_| "响应不是有效的 UTF-8".to_string())?;
        Ok(HttpResponse {
            status,
            final_url,
            body,
            rate_limit_reset,
            retry_after,
        })
    }
}

/// 简单 HTTPS GET（保持旧接口：状态码 2xx 时返回响应体）
pub fn http_get(url: &str, user_agent: &str, accept: &str, timeout_ms: i32) -> Result<String, String> {
    let resp = http_get_response(url, user_agent, accept, timeout_ms)?;
    if resp.status >= 200 && resp.status < 300 {
        Ok(resp.body)
    } else {
        Err(format!("HTTP {}", resp.status))
    }
}

/// HTTPS 下载到本地文件（应用内自更新）：
/// 64KB 缓冲流式写入；progress 回调返回 false 时中止下载；超过 max_bytes 立即中止
pub fn http_download(
    url: &str,
    user_agent: &str,
    dest_path: &str,
    timeout_ms: i32,
    max_bytes: usize,
    mut on_progress: impl FnMut(u64) -> bool,
) -> Result<u64, String> {
    use std::io::Write;
    unsafe {
        let agent = to_wide(user_agent);
        let session = InternetOpenW(
            agent.as_ptr(),
            INTERNET_OPEN_TYPE_PRECONFIG,
            std::ptr::null(),
            std::ptr::null(),
            0,
        );
        if session.is_null() {
            return Err("初始化网络失败".to_string());
        }
        let timeout = timeout_ms.max(1000);
        for opt in [
            INTERNET_OPTION_CONNECT_TIMEOUT,
            INTERNET_OPTION_SEND_TIMEOUT,
            INTERNET_OPTION_RECEIVE_TIMEOUT,
        ] {
            InternetSetOptionW(
                session,
                opt,
                &timeout as *const i32 as *const c_void,
                std::mem::size_of::<i32>() as u32,
            );
        }
        let wurl = to_wide(url);
        let headers = to_wide("Accept: application/octet-stream\r\n");
        let req = InternetOpenUrlW(
            session,
            wurl.as_ptr(),
            headers.as_ptr(),
            (headers.len().saturating_sub(1)) as u32,
            INTERNET_FLAG_RELOAD | INTERNET_FLAG_NO_CACHE_WRITE | INTERNET_FLAG_SECURE,
            0,
        );
        if req.is_null() {
            InternetCloseHandle(session);
            return Err("无法连接下载服务器".to_string());
        }
        let mut status: u32 = 0;
        {
            let mut len = std::mem::size_of::<u32>() as u32;
            let mut index: u32 = 0;
            HttpQueryInfoW(
                req,
                HTTP_QUERY_STATUS_CODE | HTTP_QUERY_FLAG_NUMBER,
                &mut status as *mut u32 as *mut c_void,
                &mut len,
                &mut index,
            );
        }
        if status != 0 && (status < 200 || status >= 300) {
            InternetCloseHandle(req);
            InternetCloseHandle(session);
            return Err(format!("下载失败（HTTP {}）", status));
        }
        let mut file = match std::fs::File::create(dest_path) {
            Ok(f) => f,
            Err(_) => {
                InternetCloseHandle(req);
                InternetCloseHandle(session);
                return Err("无法创建临时更新文件".to_string());
            }
        };
        let mut total: u64 = 0;
        let mut buf = vec![0u8; 64 * 1024];
        let result: Result<u64, String> = loop {
            let mut read: u32 = 0;
            let ok = InternetReadFile(
                req,
                buf.as_mut_ptr() as *mut c_void,
                buf.len() as u32,
                &mut read,
            );
            if ok == 0 {
                break Err("下载中断".to_string());
            }
            if read == 0 {
                break Ok(total);
            }
            if total as usize + read as usize > max_bytes {
                break Err("更新包体积超出限制".to_string());
            }
            if file.write_all(&buf[..read as usize]).is_err() {
                break Err("写入更新文件失败".to_string());
            }
            total += read as u64;
            if !on_progress(total) {
                break Err("已取消下载".to_string());
            }
        };
        drop(file);
        InternetCloseHandle(req);
        InternetCloseHandle(session);
        if result.is_err() {
            let _ = std::fs::remove_file(dest_path);
        }
        result
    }
}

pub fn animations_enabled() -> bool {
    unsafe {
        let mut enabled: BOOL = 1;
        if SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            &mut enabled as *mut _ as *mut c_void,
            0,
        ) != 0
        {
            return enabled != 0;
        }
        true
    }
}

pub fn trim_working_set() {
    unsafe {
        let h = GetCurrentProcess();
        let _ = SetProcessWorkingSetSize(h, usize::MAX, usize::MAX);
        let _ = K32EmptyWorkingSet(h);
    }
}

pub fn open_task_view() {
    unsafe {
        keybd_event(VK_LWIN as u8, 0, 0, 0);
        keybd_event(VK_TAB as u8, 0, 0, 0);
        keybd_event(VK_TAB as u8, 0, KEYEVENTF_KEYUP, 0);
        keybd_event(VK_LWIN as u8, 0, KEYEVENTF_KEYUP, 0);
    }
}
