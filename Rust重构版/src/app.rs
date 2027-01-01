use crate::config::{self, HotkeyConfig};
use crate::process::{
    self, ProcItem, ProcessMonitor, SortColumn, MAX_DISPLAY_ROWS,
};
use crate::theme::{self, CapsuleStyle, UiTheme};
use crate::win32::{
    self, GpBrush, GpFont, GpFontFamily, GpGraphics, GpImage, GpPen, GpSolidFill,
    GdiplusStartupInput, HICON, HWND, LPARAM, LRESULT, MINMAXINFO, MSG, NOTIFYICONDATAW,
    PAINTSTRUCT, POINT, RECT, RectF, TRACKMOUSEEVENT, WNDCLASSEXW, WPARAM,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

const HOTKEY_ID: i32 = 0x5247;
const TIMER_REFRESH_ID: usize = 1;
const TIMER_ANIM_ID: usize = 2;

const MENU_SHOW: usize = 1001;
const MENU_AUTOSTART: usize = 1002;
const MENU_RESUME_ALL: usize = 1003;
const MENU_EXIT: usize = 1004;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum HitId {
    TaskView,
    ResumeAll,
    Hotkey,
    TopMost,
    HeaderName,
    HeaderGpu,
    HeaderCpu,
    Row(usize),
}

struct HitRect {
    id: HitId,
    rect: RectF,
    enabled: bool,
}

#[derive(Copy, Clone)]
struct PressAnim {
    current: f32,
    target: f32,
}

impl Default for PressAnim {
    fn default() -> Self {
        Self {
            current: 1.0,
            target: 1.0,
        }
    }
}

impl PressAnim {
    fn press(&mut self, pressed_scale: f32, enabled: bool) {
        if !enabled {
            self.current = pressed_scale;
            self.target = pressed_scale;
        } else {
            self.target = pressed_scale;
        }
    }

    fn release(&mut self, enabled: bool) {
        if !enabled {
            self.current = 1.0;
            self.target = 1.0;
        } else if self.current <= 0.995 {
            self.target = 1.03;
        } else {
            self.current = 1.0;
            self.target = 1.0;
        }
    }

    fn step(&mut self) -> bool {
        if (self.current - self.target).abs() < 0.001 && self.target <= 1.0 {
            self.current = 1.0;
            self.target = 1.0;
            return false;
        }
        let next = self.current + (self.target - self.current) * 0.4;
        if (self.target - next).abs() < 0.004 {
            self.current = self.target;
            if self.target > 1.0 {
                self.target = 1.0;
                return true;
            }
            return false;
        }
        self.current = next;
        true
    }

    fn is_active(&self) -> bool {
        (self.current - self.target).abs() >= 0.001 || self.target > 1.0
    }
}

enum WorkerEvent {
    Sampled {
        suspended: Vec<ProcItem>,
        active: Vec<ProcItem>,
        for_hotkey: bool,
    },
}

struct SharedState {
    suspended: HashMap<u32, ProcItem>,
}

struct Fonts {
    family: *mut GpFontFamily,
    btn: *mut GpFont,
    btn_sm: *mut GpFont,
    toggle: *mut GpFont,
    row_name: *mut GpFont,
    row_sub: *mut GpFont,
    row_metric: *mut GpFont,
    row_metric_sub: *mut GpFont,
    fmt_center_center: *mut win32::GpStringFormat,
    fmt_center_near: *mut win32::GpStringFormat,
    fmt_center_far: *mut win32::GpStringFormat,
    fmt_near_center: *mut win32::GpStringFormat,
    fmt_near_near: *mut win32::GpStringFormat,
    fmt_near_far: *mut win32::GpStringFormat,
}

impl Fonts {
    unsafe fn make_fmt(h_align: i32, v_align: i32) -> *mut win32::GpStringFormat {
        let mut fmt: *mut win32::GpStringFormat = std::ptr::null_mut();
        win32::GdipCreateStringFormat(0, 0, &mut fmt);
        if !fmt.is_null() {
            win32::GdipSetStringFormatAlign(fmt, h_align);
            win32::GdipSetStringFormatLineAlign(fmt, v_align);
            win32::GdipSetStringFormatTrimming(fmt, win32::StringTrimmingEllipsisCharacter);
            win32::GdipSetStringFormatFlags(fmt, win32::StringFormatFlagsNoWrap);
        }
        fmt
    }

    fn fmt_for(&self, h_align: i32, v_align: i32) -> *mut win32::GpStringFormat {
        match (h_align, v_align) {
            (win32::StringAlignmentNear, win32::StringAlignmentNear) => self.fmt_near_near,
            (win32::StringAlignmentNear, win32::StringAlignmentFar) => self.fmt_near_far,
            (win32::StringAlignmentNear, _) => self.fmt_near_center,
            (_, win32::StringAlignmentNear) => self.fmt_center_near,
            (_, win32::StringAlignmentFar) => self.fmt_center_far,
            _ => self.fmt_center_center,
        }
    }

    unsafe fn create() -> Self {
        let mut family: *mut GpFontFamily = std::ptr::null_mut();
        let name = win32::to_wide("Microsoft YaHei UI");
        win32::GdipCreateFontFamilyFromName(name.as_ptr(), std::ptr::null(), &mut family);
        if family.is_null() {
            let fallback = win32::to_wide("Segoe UI");
            win32::GdipCreateFontFamilyFromName(fallback.as_ptr(), std::ptr::null(), &mut family);
        }

        let make = |size_px: f32, style: i32| -> *mut GpFont {
            let mut f: *mut GpFont = std::ptr::null_mut();
            if !family.is_null() {
                win32::GdipCreateFont(family, size_px, style, win32::UnitPixel, &mut f);
            }
            f
        };

        // 1pt ≈ 1.333px at 96 DPI
        Self {
            family,
            btn: make(14.0, win32::FontStyleBold),
            btn_sm: make(13.3, win32::FontStyleBold),
            toggle: make(12.7, win32::FontStyleBold),
            row_name: make(18.7, win32::FontStyleBold),
            row_sub: make(14.0, win32::FontStyleRegular),
            row_metric: make(20.7, win32::FontStyleBold),
            row_metric_sub: make(13.3, win32::FontStyleBold),
            fmt_center_center: Self::make_fmt(win32::StringAlignmentCenter, win32::StringAlignmentCenter),
            fmt_center_near: Self::make_fmt(win32::StringAlignmentCenter, win32::StringAlignmentNear),
            fmt_center_far: Self::make_fmt(win32::StringAlignmentCenter, win32::StringAlignmentFar),
            fmt_near_center: Self::make_fmt(win32::StringAlignmentNear, win32::StringAlignmentCenter),
            fmt_near_near: Self::make_fmt(win32::StringAlignmentNear, win32::StringAlignmentNear),
            fmt_near_far: Self::make_fmt(win32::StringAlignmentNear, win32::StringAlignmentFar),
        }
    }
}

impl Drop for Fonts {
    fn drop(&mut self) {
        unsafe {
            for f in [
                self.btn,
                self.btn_sm,
                self.toggle,
                self.row_name,
                self.row_sub,
                self.row_metric,
                self.row_metric_sub,
            ] {
                if !f.is_null() {
                    win32::GdipDeleteFont(f);
                }
            }
            for fmt in [
                self.fmt_center_center,
                self.fmt_center_near,
                self.fmt_center_far,
                self.fmt_near_center,
                self.fmt_near_near,
                self.fmt_near_far,
            ] {
                if !fmt.is_null() {
                    win32::GdipDeleteStringFormat(fmt);
                }
            }
            if !self.family.is_null() {
                win32::GdipDeleteFontFamily(self.family);
            }
        }
    }
}

struct AppState {
    hwnd: HWND,
    icon: HICON,
    wm_show_self: u32,
    self_pid: u32,
    start_minimized: bool,
    is_real_exit: bool,
    is_hidden: bool,
    top_most: bool,
    is_hotkey_registered: bool,
    is_recording_hotkey: bool,
    is_hotkey_processing: bool,
    is_sampling: bool,
    tracking_mouse: bool,
    sort_col: SortColumn,
    sort_desc: bool,
    hotkey: HotkeyConfig,
    hotkey_cfg_path: PathBuf,
    display_list: Vec<ProcItem>,
    last_sample_time: Option<Instant>,
    shared: Arc<Mutex<SharedState>>,
    tx_events: mpsc::Sender<WorkerEvent>,
    rx_events: mpsc::Receiver<WorkerEvent>,
    monitor: Arc<Mutex<ProcessMonitor>>,
    hovered: Option<HitId>,
    pressed: Option<HitId>,
    focused: Option<HitId>,
    was_minimized: bool,
    hotkey_cooldown_until: Option<Instant>,
    hit_rects: Vec<HitRect>,
    anims: HashMap<u8, PressAnim>,
    backdrop: *mut GpImage,
    backdrop_w: i32,
    backdrop_h: i32,
    frame: *mut GpImage,
    frame_w: i32,
    frame_h: i32,
    fonts: Fonts,
    hand_cursor: win32::HCURSOR,
    arrow_cursor: win32::HCURSOR,
}

fn hit_key(id: HitId) -> u8 {
    match id {
        HitId::TaskView => 0,
        HitId::ResumeAll => 1,
        HitId::Hotkey => 2,
        HitId::TopMost => 3,
        HitId::HeaderName => 4,
        HitId::HeaderGpu => 5,
        HitId::HeaderCpu => 6,
        HitId::Row(i) => 10 + (i as u8),
    }
}

impl AppState {
    fn new(start_minimized: bool, wm_show_self: u32) -> Self {
        let self_pid = unsafe { win32::GetCurrentProcessId() };
        let hotkey_cfg_path = config::hotkey_config_path();
        let hotkey = config::load_hotkey_config(&hotkey_cfg_path);
        let (tx_events, rx_events) = mpsc::channel();
        let shared = Arc::new(Mutex::new(SharedState {
            suspended: HashMap::new(),
        }));
        let monitor = Arc::new(Mutex::new(ProcessMonitor::new(self_pid)));
        let fonts = unsafe { Fonts::create() };
        let icon = win32::load_shell32_icon(27);
        let hand_cursor = unsafe { win32::LoadCursorW(std::ptr::null_mut(), win32::IDC_HAND) };
        let arrow_cursor = unsafe { win32::LoadCursorW(std::ptr::null_mut(), win32::IDC_ARROW) };

        Self {
            hwnd: std::ptr::null_mut(),
            icon,
            wm_show_self,
            self_pid,
            start_minimized,
            is_real_exit: false,
            is_hidden: false,
            top_most: false,
            is_hotkey_registered: false,
            is_recording_hotkey: false,
            is_hotkey_processing: false,
            is_sampling: false,
            tracking_mouse: false,
            sort_col: SortColumn::Gpu,
            sort_desc: true,
            hotkey,
            hotkey_cfg_path,
            display_list: Vec::new(),
            last_sample_time: None,
            shared,
            tx_events,
            rx_events,
            monitor,
            hovered: None,
            pressed: None,
            focused: None,
            was_minimized: false,
            hotkey_cooldown_until: None,
            hit_rects: Vec::with_capacity(12),
            anims: HashMap::new(),
            backdrop: std::ptr::null_mut(),
            backdrop_w: 0,
            backdrop_h: 0,
            frame: std::ptr::null_mut(),
            frame_w: 0,
            frame_h: 0,
            fonts,
            hand_cursor,
            arrow_cursor,
        }
    }

    fn invalidate(&self) {
        if !self.hwnd.is_null() {
            unsafe {
                win32::InvalidateRect(self.hwnd, std::ptr::null(), 0);
            }
        }
    }

    fn register_hotkey(&mut self) -> bool {
        self.unregister_hotkey();
        if self.hwnd.is_null() {
            return false;
        }
        let ok = unsafe {
            win32::RegisterHotKey(
                self.hwnd,
                HOTKEY_ID,
                self.hotkey.mods | win32::MOD_NOREPEAT,
                self.hotkey.vk,
            ) != 0
        };
        self.is_hotkey_registered = ok;
        ok
    }

    fn unregister_hotkey(&mut self) {
        if self.is_hotkey_registered && !self.hwnd.is_null() {
            unsafe {
                win32::UnregisterHotKey(self.hwnd, HOTKEY_ID);
            }
        }
        self.is_hotkey_registered = false;
    }

    fn add_tray_icon(&self) {
        unsafe {
            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cb_size = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hwnd = self.hwnd;
            nid.u_id = 1;
            nid.u_flags = win32::NIF_MESSAGE | win32::NIF_ICON | win32::NIF_TIP;
            nid.u_callback_message = win32::WM_TRAYICON;
            nid.h_icon = self.icon;
            win32::copy_to_wide_buf(&mut nid.sz_tip, "ROG 进程冻结助手 (后台休眠 · 热键待命)");
            win32::Shell_NotifyIconW(win32::NIM_ADD, &nid);
        }
    }

    fn remove_tray_icon(&self) {
        unsafe {
            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cb_size = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hwnd = self.hwnd;
            nid.u_id = 1;
            win32::Shell_NotifyIconW(win32::NIM_DELETE, &nid);
        }
    }

    fn release_render_caches(&mut self) {
        unsafe {
            if !self.frame.is_null() {
                win32::GdipDisposeImage(self.frame);
                self.frame = std::ptr::null_mut();
                self.frame_w = 0;
                self.frame_h = 0;
            }
            if !self.backdrop.is_null() {
                win32::GdipDisposeImage(self.backdrop);
                self.backdrop = std::ptr::null_mut();
                self.backdrop_w = 0;
                self.backdrop_h = 0;
            }
        }
    }

    fn enter_sleep_mode(&mut self) {
        unsafe {
            win32::KillTimer(self.hwnd, TIMER_REFRESH_ID);
            win32::KillTimer(self.hwnd, TIMER_ANIM_ID);
            win32::ShowWindow(self.hwnd, win32::SW_HIDE);
        }
        self.is_hidden = true;
        self.anims.clear();
        self.anims.shrink_to_fit();
        self.hit_rects.clear();
        self.hit_rects.shrink_to_fit();
        self.display_list.clear();
        self.display_list.shrink_to_fit();
        self.release_render_caches();
        if let Ok(mut m) = self.monitor.try_lock() {
            m.release_idle_memory();
        }
        win32::trim_working_set();
    }

    fn restore_from_tray(&mut self) {
        unsafe {
            win32::ShowWindow(self.hwnd, win32::SW_SHOWNORMAL);
            win32::ShowWindow(self.hwnd, win32::SW_RESTORE);
            win32::SetForegroundWindow(self.hwnd);
            win32::SetTimer(self.hwnd, TIMER_REFRESH_ID, 2500, 0);
        }
        self.is_hidden = false;
        self.request_sample(false, false);
        self.invalidate();
    }

    fn request_sample(&mut self, force_fresh_cpu: bool, for_hotkey: bool) {
        if self.is_sampling && !for_hotkey {
            return;
        }
        self.is_sampling = true;
        let monitor = Arc::clone(&self.monitor);
        let shared = Arc::clone(&self.shared);
        let tx = self.tx_events.clone();
        let hwnd_val = self.hwnd as usize;
        std::thread::spawn(move || {
            let res = {
                let mut m = monitor.lock().unwrap();
                let mut s = shared.lock().unwrap();
                m.sample(&mut s.suspended, force_fresh_cpu)
            };
            let _ = tx.send(WorkerEvent::Sampled {
                suspended: res.suspended_list,
                active: res.active_list,
                for_hotkey,
            });
            unsafe {
                win32::PostMessageW(hwnd_val as HWND, win32::WM_SAMPLE_DONE, 0, 0);
            }
        });
    }

    fn apply_sort_and_refresh_ui(&mut self) {
        if self.display_list.is_empty() {
            return;
        }
        let mut suspended: Vec<ProcItem> = Vec::new();
        let mut active: Vec<ProcItem> = Vec::new();
        for item in self.display_list.drain(..) {
            if item.is_suspended {
                suspended.push(item);
            } else {
                active.push(item);
            }
        }
        suspended.sort_by_key(|x| x.suspended_at);
        process::sort_active(&mut active, self.sort_col, self.sort_desc);
        suspended.extend(active);
        suspended.truncate(MAX_DISPLAY_ROWS);
        self.display_list = suspended;
        self.invalidate();
    }

    fn handle_hotkey_freeze(&mut self) {
        if self.is_recording_hotkey || self.is_hotkey_processing {
            return;
        }
        if let Some(until) = self.hotkey_cooldown_until {
            if Instant::now() < until {
                return;
            }
        }
        self.is_hotkey_processing = true;

        let need_fresh = self.is_hidden
            || unsafe { win32::IsIconic(self.hwnd) != 0 }
            || self
                .last_sample_time
                .map(|t| t.elapsed() > Duration::from_millis(2500))
                .unwrap_or(true);

        if need_fresh {
            self.request_sample(true, true);
            return;
        }

        let target = {
            let s = self.shared.lock().unwrap();
            let active: Vec<ProcItem> = self
                .display_list
                .iter()
                .filter(|x| !x.is_suspended && !s.suspended.contains_key(&x.pid) && x.pid != self.self_pid)
                .cloned()
                .collect();
            process::pick_top_active_target(&active, self.sort_col)
        };

        if let Some(mut item) = target {
            self.do_suspend_item(&mut item);
            self.request_sample(false, false);
        } else {
            self.request_sample(true, true);
        }
        self.hotkey_cooldown_until = Some(Instant::now() + Duration::from_millis(250));
        self.is_hotkey_processing = false;
    }

    fn do_suspend_item(&mut self, item: &mut ProcItem) -> bool {
        {
            let s = self.shared.lock().unwrap();
            if s.suspended.contains_key(&item.pid) {
                return false;
            }
        }
        if process::suspend_process(item, self.self_pid) {
            {
                let mut s = self.shared.lock().unwrap();
                s.suspended.insert(item.pid, item.clone());
            }
            if let Some(slot) = self.display_list.iter_mut().find(|x| x.pid == item.pid) {
                *slot = item.clone();
            }
            self.apply_sort_and_refresh_ui();
            true
        } else {
            false
        }
    }

    fn do_resume_item(&mut self, pid: u32) {
        let mut opt = {
            let mut s = self.shared.lock().unwrap();
            s.suspended.remove(&pid)
        };
        if opt.is_none() {
            opt = self.display_list.iter().find(|x| x.pid == pid).cloned();
        }
        if let Some(mut item) = opt {
            process::resume_process(&mut item, true);
            if let Some(slot) = self.display_list.iter_mut().find(|x| x.pid == pid) {
                *slot = item;
            }
            self.apply_sort_and_refresh_ui();
        }
    }

    fn resume_all_manual(&mut self) {
        {
            let mut s = self.shared.lock().unwrap();
            process::resume_all_processes_sync(&mut s.suspended, true);
        }
        self.request_sample(false, false);
        self.invalidate();
    }

    fn resume_all_sync(&mut self) {
        let mut s = self.shared.lock().unwrap();
        process::resume_all_processes_sync(&mut s.suspended, false);
    }

    fn on_worker_events(&mut self) {
        while let Ok(ev) = self.rx_events.try_recv() {
            match ev {
                WorkerEvent::Sampled {
                    suspended,
                    active,
                    for_hotkey,
                } => {
                    self.is_sampling = false;
                    self.last_sample_time = Some(Instant::now());
                    if for_hotkey {
                        let mut active_filtered = active;
                        if let Some(mut target) = process::pick_top_active_target(&active_filtered, self.sort_col) {
                            let target_pid = target.pid;
                            if self.do_suspend_item(&mut target) {
                                active_filtered.retain(|x| x.pid != target_pid);
                            }
                        }
                        self.display_list = process::build_display_list(
                            {
                                let s = self.shared.lock().unwrap();
                                s.suspended.values().cloned().collect()
                            },
                            active_filtered,
                            self.sort_col,
                            self.sort_desc,
                        );
                        self.hotkey_cooldown_until = Some(Instant::now() + Duration::from_millis(250));
                        self.is_hotkey_processing = false;
                        self.invalidate();
                        self.request_sample(false, false);
                    } else {
                        self.display_list = process::build_display_list(
                            suspended,
                            active,
                            self.sort_col,
                            self.sort_desc,
                        );
                        self.invalidate();
                    }
                }
            }
        }
    }

    fn handle_click(&mut self, id: HitId) {
        match id {
            HitId::TaskView => win32::open_task_view(),
            HitId::ResumeAll => self.resume_all_manual(),
            HitId::Hotkey => {
                if self.is_recording_hotkey {
                    self.cancel_hotkey_recording();
                } else {
                    self.is_recording_hotkey = true;
                    self.unregister_hotkey();
                    self.invalidate();
                }
            }
            HitId::TopMost => {
                self.top_most = !self.top_most;
                unsafe {
                    win32::SetWindowPos(
                        self.hwnd,
                        if self.top_most {
                            win32::HWND_TOPMOST
                        } else {
                            win32::HWND_NOTOPMOST
                        },
                        0,
                        0,
                        0,
                        0,
                        win32::SWP_NOMOVE | win32::SWP_NOSIZE | win32::SWP_NOACTIVATE,
                    );
                }
                self.invalidate();
            }
            HitId::HeaderName => self.on_header_click(SortColumn::Name),
            HitId::HeaderGpu => self.on_header_click(SortColumn::Gpu),
            HitId::HeaderCpu => self.on_header_click(SortColumn::Cpu),
            HitId::Row(i) => {
                if let Some(item) = self.display_list.get(i).cloned() {
                    if item.is_suspended {
                        self.do_resume_item(item.pid);
                    } else {
                        let mut target = item;
                        self.do_suspend_item(&mut target);
                    }
                    self.request_sample(false, false);
                }
            }
        }
    }

    fn on_header_click(&mut self, col: SortColumn) {
        if self.sort_col == col {
            self.sort_desc = !self.sort_desc;
        } else {
            self.sort_col = col;
            self.sort_desc = col != SortColumn::Name;
        }
        self.apply_sort_and_refresh_ui();
    }

    fn cancel_hotkey_recording(&mut self) {
        if !self.is_recording_hotkey {
            return;
        }
        self.is_recording_hotkey = false;
        self.register_hotkey();
        self.invalidate();
    }

    fn handle_hotkey_key(&mut self, vk: u32) -> bool {
        if !self.is_recording_hotkey {
            return false;
        }
        if matches!(
            vk,
            win32::VK_CONTROL
                | win32::VK_SHIFT
                | win32::VK_MENU
                | win32::VK_LWIN
                | win32::VK_RWIN
                | win32::VK_LCONTROL
                | win32::VK_RCONTROL
                | win32::VK_LSHIFT
                | win32::VK_RSHIFT
                | win32::VK_LMENU
                | win32::VK_RMENU
        ) {
            return true;
        }
        if vk == win32::VK_ESCAPE {
            self.cancel_hotkey_recording();
            return true;
        }

        let mut mods = 0u32;
        unsafe {
            if win32::GetKeyState(win32::VK_CONTROL as i32) < 0 {
                mods |= win32::MOD_CONTROL;
            }
            if win32::GetKeyState(win32::VK_SHIFT as i32) < 0 {
                mods |= win32::MOD_SHIFT;
            }
            if win32::GetKeyState(win32::VK_MENU as i32) < 0 {
                mods |= win32::MOD_ALT;
            }
        }

        let old = self.hotkey.clone();
        self.hotkey = HotkeyConfig {
            mods,
            vk,
            text: config::format_hotkey_text(mods, vk),
        };
        self.is_recording_hotkey = false;

        if self.register_hotkey() {
            config::save_hotkey_config(&self.hotkey_cfg_path, &self.hotkey);
        } else {
            self.hotkey = old;
            self.register_hotkey();
        }
        self.invalidate();
        true
    }

    fn show_tray_menu(&mut self) {
        unsafe {
            let menu = win32::CreatePopupMenu();
            if menu.is_null() {
                return;
            }
            let s_show = win32::to_wide("显示主窗口");
            let s_auto = win32::to_wide("开机自启动");
            let s_resume = win32::to_wide("全部恢复运行（手动）");
            let s_exit = win32::to_wide("彻底退出程序");

            let auto_flags = if config::is_auto_start_enabled() {
                win32::MF_STRING | win32::MF_CHECKED
            } else {
                win32::MF_STRING
            };

            win32::AppendMenuW(menu, win32::MF_STRING, MENU_SHOW, s_show.as_ptr());
            win32::AppendMenuW(menu, auto_flags, MENU_AUTOSTART, s_auto.as_ptr());
            win32::AppendMenuW(menu, win32::MF_STRING, MENU_RESUME_ALL, s_resume.as_ptr());
            win32::AppendMenuW(menu, win32::MF_SEPARATOR, 0, std::ptr::null());
            win32::AppendMenuW(menu, win32::MF_STRING, MENU_EXIT, s_exit.as_ptr());

            let mut pt = POINT::default();
            win32::GetCursorPos(&mut pt);
            win32::SetForegroundWindow(self.hwnd);
            win32::TrackPopupMenu(
                menu,
                win32::TPM_RIGHTBUTTON | win32::TPM_BOTTOMALIGN,
                pt.x,
                pt.y,
                0,
                self.hwnd,
                std::ptr::null(),
            );
            win32::DestroyMenu(menu);
        }
    }

    fn ensure_backdrop(&mut self, w: i32, h: i32) {
        let w = w.max(1);
        let h = h.max(1);
        if !self.backdrop.is_null() && self.backdrop_w == w && self.backdrop_h == h {
            return;
        }
        unsafe {
            if !self.backdrop.is_null() {
                win32::GdipDisposeImage(self.backdrop);
                self.backdrop = std::ptr::null_mut();
            }
            let mut bmp: *mut win32::GpBitmap = std::ptr::null_mut();
            win32::GdipCreateBitmapFromScan0(
                w,
                h,
                0,
                win32::PixelFormat32bppARGB,
                std::ptr::null_mut(),
                &mut bmp,
            );
            if !bmp.is_null() {
                let mut g: *mut GpGraphics = std::ptr::null_mut();
                win32::GdipGetImageGraphicsContext(bmp as *mut GpImage, &mut g);
                if !g.is_null() {
                    win32::GdipSetSmoothingMode(g, win32::SmoothingModeAntiAlias);
                    theme::draw_backdrop(g, w as f32, h as f32);
                    win32::GdipDeleteGraphics(g);
                }
                self.backdrop = bmp as *mut GpImage;
                self.backdrop_w = w;
                self.backdrop_h = h;
            }
        }
    }

    fn scale_of(&self, id: HitId) -> f32 {
        self.anims
            .get(&hit_key(id))
            .map(|a| a.current)
            .unwrap_or(1.0)
    }

    fn set_anim_press(&mut self, id: HitId) {
        let enabled = win32::animations_enabled();
        let pressed_scale = match id {
            HitId::Row(_) => 0.96,
            _ => 0.95,
        };
        let entry = self.anims.entry(hit_key(id)).or_default();
        entry.press(pressed_scale, enabled);
        if enabled {
            unsafe {
                win32::SetTimer(self.hwnd, TIMER_ANIM_ID, 15, 0);
            }
        }
    }

    fn set_anim_release(&mut self, id: HitId) {
        let enabled = win32::animations_enabled();
        let entry = self.anims.entry(hit_key(id)).or_default();
        entry.release(enabled);
        if enabled && entry.is_active() {
            unsafe {
                win32::SetTimer(self.hwnd, TIMER_ANIM_ID, 15, 0);
            }
        }
    }

    fn step_anims(&mut self) {
        let mut any_active = false;
        for anim in self.anims.values_mut() {
            if anim.step() {
                any_active = true;
            }
        }
        if !any_active {
            unsafe {
                win32::KillTimer(self.hwnd, TIMER_ANIM_ID);
            }
        }
        self.invalidate();
    }

    fn compute_layout(&mut self, w: f32, h: f32) {
        self.hit_rects.clear();

        // Top panel: height 60, padding (12, 11, 12, 11)
        let top_h = 60.0f32;
        let top_pad_x = 12.0f32;
        let top_inner_w = (w - top_pad_x * 2.0).max(100.0);
        let top_y = 11.0f32;
        let btn_h = top_h - 22.0;

        let c0 = top_inner_w * 0.30;
        let c1 = top_inner_w * 0.30;
        let c2 = top_inner_w * 0.02;
        let c3 = top_inner_w * 0.26;
        let c4 = top_inner_w - c0 - c1 - c2 - c3;

        let mut x = top_pad_x;
        self.hit_rects.push(HitRect {
            id: HitId::TaskView,
            rect: RectF { x: x + 4.0, y: top_y, width: (c0 - 8.0).max(10.0), height: btn_h },
            enabled: true,
        });
        x += c0;
        self.hit_rects.push(HitRect {
            id: HitId::ResumeAll,
            rect: RectF { x: x + 4.0, y: top_y, width: (c1 - 8.0).max(10.0), height: btn_h },
            enabled: true,
        });
        x += c1 + c2;
        self.hit_rects.push(HitRect {
            id: HitId::Hotkey,
            rect: RectF { x: x + 4.0, y: top_y, width: (c3 - 8.0).max(10.0), height: btn_h },
            enabled: true,
        });
        x += c3;
        self.hit_rects.push(HitRect {
            id: HitId::TopMost,
            rect: RectF { x: x + 6.0, y: top_y, width: (c4 - 6.0).max(10.0), height: btn_h },
            enabled: true,
        });

        // Header grid: height 50, padding (12, 4, 12, 8)
        let hdr_y = top_h + 4.0;
        let hdr_h = 38.0f32;
        let hdr_w = (w - 24.0).max(100.0);
        let h0 = hdr_w * 0.62;
        let h1 = hdr_w * 0.19;
        let h2 = hdr_w - h0 - h1;

        self.hit_rects.push(HitRect {
            id: HitId::HeaderName,
            rect: RectF { x: 15.0, y: hdr_y, width: (h0 - 6.0).max(10.0), height: hdr_h },
            enabled: true,
        });
        self.hit_rects.push(HitRect {
            id: HitId::HeaderGpu,
            rect: RectF { x: 12.0 + h0 + 3.0, y: hdr_y, width: (h1 - 6.0).max(10.0), height: hdr_h },
            enabled: true,
        });
        self.hit_rects.push(HitRect {
            id: HitId::HeaderCpu,
            rect: RectF { x: 12.0 + h0 + h1 + 3.0, y: hdr_y, width: (h2 - 6.0).max(10.0), height: hdr_h },
            enabled: true,
        });

        // 5 process rows
        let grid_y = top_h + 50.0 + 4.0;
        let grid_h = (h - grid_y - 12.0).max(100.0);
        let slot_h = grid_h / (MAX_DISPLAY_ROWS as f32);
        for i in 0..MAX_DISPLAY_ROWS {
            let enabled = i < self.display_list.len();
            self.hit_rects.push(HitRect {
                id: HitId::Row(i),
                rect: RectF {
                    x: 12.0,
                    y: grid_y + (i as f32) * slot_h + 5.0,
                    width: hdr_w,
                    height: (slot_h - 10.0).max(20.0),
                },
                enabled,
            });
        }
    }

    fn hit_test(&self, px: f32, py: f32) -> Option<HitId> {
        for hr in &self.hit_rects {
            if hr.enabled
                && px >= hr.rect.x
                && px <= hr.rect.x + hr.rect.width
                && py >= hr.rect.y
                && py <= hr.rect.y + hr.rect.height
            {
                return Some(hr.id);
            }
        }
        None
    }

    fn paint(&mut self, hdc: win32::HDC) {
        let mut rc = RECT::default();
        unsafe {
            win32::GetClientRect(self.hwnd, &mut rc);
        }
        let w = (rc.right - rc.left).max(1);
        let h = (rc.bottom - rc.top).max(1);

        self.ensure_backdrop(w, h);
        self.compute_layout(w as f32, h as f32);

        unsafe {
            // 复用离屏帧缓冲，避免每帧分配/销毁约 2.4MB 的 ARGB32 位图
            if self.frame.is_null() || self.frame_w != w || self.frame_h != h {
                if !self.frame.is_null() {
                    win32::GdipDisposeImage(self.frame);
                    self.frame = std::ptr::null_mut();
                }
                let mut bmp: *mut win32::GpBitmap = std::ptr::null_mut();
                win32::GdipCreateBitmapFromScan0(
                    w,
                    h,
                    0,
                    win32::PixelFormat32bppARGB,
                    std::ptr::null_mut(),
                    &mut bmp,
                );
                if bmp.is_null() {
                    return;
                }
                self.frame = bmp as *mut GpImage;
                self.frame_w = w;
                self.frame_h = h;
            }
            let frame = self.frame;
            let mut g: *mut GpGraphics = std::ptr::null_mut();
            win32::GdipGetImageGraphicsContext(frame, &mut g);
            if !g.is_null() {
                win32::GdipSetSmoothingMode(g, win32::SmoothingModeAntiAlias);
                win32::GdipSetPixelOffsetMode(g, win32::PixelOffsetModeHighQuality);
                win32::GdipSetTextRenderingHint(g, win32::TextRenderingHintClearTypeGridFit);

                if !self.backdrop.is_null() {
                    win32::GdipDrawImageI(g, self.backdrop, 0, 0);
                }

                // Draw all controls
                let rects: Vec<(HitId, RectF)> = self.hit_rects.iter().map(|r| (r.id, r.rect)).collect();
                for (id, rect) in rects {
                    let hovered = self.hovered == Some(id);
                    let pressed = self.pressed == Some(id);
                    let scale = self.scale_of(id);
                    self.paint_control(g, id, rect, hovered, pressed, scale);
                    if self.focused == Some(id) {
                        let fr = RectF {
                            x: rect.x - 2.0,
                            y: rect.y - 2.0,
                            width: rect.width + 4.0,
                            height: rect.height + 4.0,
                        };
                        let r = match id {
                            HitId::Row(_) => 20.0,
                            _ => 999.0,
                        };
                        let fpath = theme::create_rounded_path(fr, r);
                        if !fpath.is_null() {
                            let mut fpen: *mut GpPen = std::ptr::null_mut();
                            win32::GdipCreatePen1(
                                theme::argb(145, 255, 255, 255),
                                1.25,
                                win32::UnitPixel,
                                &mut fpen,
                            );
                            if !fpen.is_null() {
                                win32::GdipDrawPath(g, fpen, fpath);
                                win32::GdipDeletePen(fpen);
                            }
                            win32::GdipDeletePath(fpath);
                        }
                    }
                }

                win32::GdipDeleteGraphics(g);
            }

            let mut screen_g: *mut GpGraphics = std::ptr::null_mut();
            win32::GdipCreateFromHDC(hdc, &mut screen_g);
            if !screen_g.is_null() {
                win32::GdipDrawImageRectI(screen_g, frame, 0, 0, w, h);
                win32::GdipDeleteGraphics(screen_g);
            }
        }
    }

    unsafe fn with_scale<F: FnOnce(&mut *mut GpGraphics)>(&self, g: *mut GpGraphics, rect: RectF, scale: f32, f: F) {
        if (scale - 1.0).abs() > 0.001 {
            let cx = rect.x + rect.width / 2.0;
            let cy = rect.y + rect.height / 2.0;
            win32::GdipTranslateWorldTransform(g, cx, cy, 0);
            win32::GdipScaleWorldTransform(g, scale, scale, 0);
            win32::GdipTranslateWorldTransform(g, -cx, -cy, 0);
            let mut g_mut = g;
            f(&mut g_mut);
            win32::GdipResetWorldTransform(g);
        } else {
            let mut g_mut = g;
            f(&mut g_mut);
        }
    }

    unsafe fn paint_control(
        &self,
        g: *mut GpGraphics,
        id: HitId,
        rect: RectF,
        hovered: bool,
        pressed: bool,
        scale: f32,
    ) {
        match id {
            HitId::TaskView => {
                self.with_scale(g, rect, scale, |gg| {
                    let (ft, fb, et, eb) = CapsuleStyle::glass().resolve(hovered, pressed);
                    theme::draw_rounded_card(*gg, rect, 999.0, ft, fb, et, eb, true);
                    theme::draw_text_fmt(*gg, "任务视图", self.fonts.btn, self.fonts.fmt_for(win32::StringAlignmentCenter, win32::StringAlignmentCenter), rect, UiTheme::TEXT_PRIMARY, false);
                });
            }
            HitId::ResumeAll => {
                self.with_scale(g, rect, scale, |gg| {
                    let (ft, fb, et, eb) = CapsuleStyle::primary().resolve(hovered, pressed);
                    theme::draw_rounded_card(*gg, rect, 999.0, ft, fb, et, eb, true);
                    theme::draw_text_fmt(*gg, "全部恢复", self.fonts.btn, self.fonts.fmt_for(win32::StringAlignmentCenter, win32::StringAlignmentCenter), rect, UiTheme::WHITE, true);
                });
            }
            HitId::Hotkey => {
                self.with_scale(g, rect, scale, |gg| {
                    let style = if self.is_recording_hotkey {
                        CapsuleStyle::warm()
                    } else {
                        CapsuleStyle::glass()
                    };
                    let (ft, fb, et, eb) = style.resolve(hovered, pressed);
                    theme::draw_rounded_card(*gg, rect, 999.0, ft, fb, et, eb, true);
                    let label = if self.is_recording_hotkey {
                        "请按下组合键..."
                    } else {
                        &self.hotkey.text
                    };
                    let color = if self.is_recording_hotkey {
                        UiTheme::WHITE
                    } else {
                        UiTheme::TEXT_PRIMARY
                    };
                    theme::draw_text_fmt(*gg, label, self.fonts.btn_sm, self.fonts.fmt_for(win32::StringAlignmentCenter, win32::StringAlignmentCenter), rect, color, self.is_recording_hotkey);
                });
            }
            HitId::TopMost => {
                self.with_scale(g, rect, scale, |gg| {
                    let (ft, fb, et, eb) = CapsuleStyle::glass().resolve(hovered, pressed);
                    theme::draw_rounded_card(*gg, rect, 999.0, ft, fb, et, eb, true);

                    let pad_x = 8.0;
                    let track_w = 24.0;
                    let track_h = 14.0;
                    let track_rect = RectF {
                        x: rect.x + rect.width - pad_x - track_w,
                        y: rect.y + (rect.height - track_h) / 2.0,
                        width: track_w,
                        height: track_h,
                    };
                    let track_path = theme::create_rounded_path(track_rect, 999.0);
                    if !track_path.is_null() {
                        if self.top_most {
                            let mut tb: *mut win32::GpLineGradient = std::ptr::null_mut();
                            win32::GdipCreateLineBrushFromRect(
                                &track_rect,
                                UiTheme::FRESH_TOP,
                                UiTheme::FRESH_BOTTOM,
                                win32::LinearGradientModeHorizontal,
                                win32::WrapModeTileFlipXY,
                                &mut tb,
                            );
                            if !tb.is_null() {
                                win32::GdipFillPath(*gg, tb as *mut GpBrush, track_path);
                                win32::GdipDeleteBrush(tb as *mut GpBrush);
                            }
                        } else {
                            let mut tb: *mut GpSolidFill = std::ptr::null_mut();
                            win32::GdipCreateSolidFill(UiTheme::TOGGLE_TRACK_OFF, &mut tb);
                            if !tb.is_null() {
                                win32::GdipFillPath(*gg, tb as *mut GpBrush, track_path);
                                win32::GdipDeleteBrush(tb as *mut GpBrush);
                            }
                        }
                        win32::GdipDeletePath(track_path);
                    }

                    let knob_size = track_h - 4.0;
                    let knob_x = if self.top_most {
                        track_rect.x + track_rect.width - knob_size - 2.0
                    } else {
                        track_rect.x + 2.0
                    };
                    let mut kb: *mut GpSolidFill = std::ptr::null_mut();
                    win32::GdipCreateSolidFill(
                        if self.top_most {
                            UiTheme::WHITE
                        } else {
                            UiTheme::TOGGLE_KNOB_OFF
                        },
                        &mut kb,
                    );
                    if !kb.is_null() {
                        win32::GdipFillEllipse(
                            *gg,
                            kb as *mut GpBrush,
                            knob_x,
                            track_rect.y + 2.0,
                            knob_size,
                            knob_size,
                        );
                        win32::GdipDeleteBrush(kb as *mut GpBrush);
                    }

                    let text_rect = RectF {
                        x: rect.x + pad_x,
                        y: rect.y,
                        width: (track_rect.x - rect.x - pad_x - 4.0).max(10.0),
                        height: rect.height,
                    };
                    theme::draw_text_fmt(*gg, "置顶", self.fonts.toggle, self.fonts.fmt_for(win32::StringAlignmentNear, win32::StringAlignmentCenter), text_rect, UiTheme::TEXT_PRIMARY, false);
                });
            }
            HitId::HeaderName | HitId::HeaderGpu | HitId::HeaderCpu => {
                let (col, base_text, align, pad_left) = match id {
                    HitId::HeaderName => (SortColumn::Name, "进程名字", win32::StringAlignmentNear, 18.0),
                    HitId::HeaderGpu => (SortColumn::Gpu, "GPU", win32::StringAlignmentCenter, 0.0),
                    HitId::HeaderCpu => (SortColumn::Cpu, "CPU", win32::StringAlignmentCenter, 0.0),
                    _ => unreachable!(),
                };
                let active = self.sort_col == col;
                let arrow = if active {
                    if self.sort_desc { " ▼" } else { " ▲" }
                } else {
                    ""
                };
                let label = format!("{}{}", base_text, arrow);
                self.with_scale(g, rect, scale, |gg| {
                    let style = if active {
                        CapsuleStyle::active_tab()
                    } else {
                        CapsuleStyle::idle_tab()
                    };
                    let (ft, fb, et, eb) = style.resolve(hovered, pressed);
                    theme::draw_rounded_card(*gg, rect, 999.0, ft, fb, et, eb, true);
                    let tr = RectF {
                        x: rect.x + pad_left,
                        y: rect.y,
                        width: (rect.width - pad_left).max(10.0),
                        height: rect.height,
                    };
                    theme::draw_text_fmt(*gg, &label, self.fonts.btn, self.fonts.fmt_for(align, win32::StringAlignmentCenter), tr, if active {
                            UiTheme::WHITE
                        } else {
                            UiTheme::TEXT_INACTIVE_TAB
                        }, false);
                });
            }
            HitId::Row(i) => {
                let item = self.display_list.get(i);
                self.with_scale(g, rect, scale, |gg| {
                    if item.is_none() {
                        theme::draw_rounded_card(
                            *gg,
                            rect,
                            18.0,
                            UiTheme::EMPTY_CARD_TOP,
                            UiTheme::EMPTY_CARD_BOTTOM,
                            UiTheme::EMPTY_EDGE,
                            UiTheme::EMPTY_EDGE,
                            false,
                        );
                        theme::draw_text_fmt(*gg, "—", self.fonts.row_name, self.fonts.fmt_for(win32::StringAlignmentCenter, win32::StringAlignmentCenter), rect, UiTheme::EMPTY_TEXT, false);
                        return;
                    }
                    let it = item.unwrap();
                    let (ft, fb, et, eb, name_c, sub_c, gpu_c, cpu_c) = if it.is_suspended {
                        let ft = if pressed {
                            UiTheme::FROZEN_TOP_PRESSED
                        } else if hovered {
                            UiTheme::FROZEN_TOP_HOVER
                        } else {
                            UiTheme::FROZEN_TOP
                        };
                        let fb = if pressed {
                            UiTheme::FROZEN_BOTTOM_PRESSED
                        } else if hovered {
                            UiTheme::FROZEN_BOTTOM_HOVER
                        } else {
                            UiTheme::FROZEN_BOTTOM
                        };
                        (
                            ft,
                            fb,
                            UiTheme::FROZEN_EDGE_TOP,
                            UiTheme::FROZEN_EDGE_BOTTOM,
                            UiTheme::WHITE,
                            UiTheme::FROZEN_SUB_TEXT,
                            UiTheme::FROZEN_GPU_TEXT,
                            UiTheme::FROZEN_CPU_TEXT,
                        )
                    } else {
                        let ft = if pressed {
                            UiTheme::CARD_TOP_PRESSED
                        } else if hovered {
                            UiTheme::CARD_TOP_HOVER
                        } else {
                            UiTheme::CARD_TOP
                        };
                        let fb = if pressed {
                            UiTheme::CARD_BOTTOM_PRESSED
                        } else if hovered {
                            UiTheme::CARD_BOTTOM_HOVER
                        } else {
                            UiTheme::CARD_BOTTOM
                        };
                        let et = if hovered {
                            UiTheme::CARD_EDGE_TOP_HOVER
                        } else {
                            UiTheme::CARD_EDGE_TOP
                        };
                        let eb = if hovered {
                            UiTheme::CARD_EDGE_BOTTOM_HOVER
                        } else {
                            UiTheme::CARD_EDGE_BOTTOM
                        };
                        (
                            ft,
                            fb,
                            et,
                            eb,
                            UiTheme::TEXT_PRIMARY,
                            UiTheme::TEXT_SECONDARY,
                            UiTheme::GPU_TEXT,
                            UiTheme::CPU_TEXT,
                        )
                    };

                    theme::draw_rounded_card(*gg, rect, 18.0, ft, fb, et, eb, true);

                    let w = rect.width;
                    let h = rect.height;
                    let half_h = h / 2.0;
                    let col1_w = w * 0.62;
                    let col2_w = w * 0.19;
                    let col3_w = w - col1_w - col2_w;

                    let mut sep_pen: *mut GpPen = std::ptr::null_mut();
                    win32::GdipCreatePen1(UiTheme::SEPARATOR, 1.0, win32::UnitPixel, &mut sep_pen);
                    if !sep_pen.is_null() {
                        win32::GdipDrawLine(
                            *gg,
                            sep_pen,
                            rect.x + col1_w,
                            rect.y + 16.0,
                            rect.x + col1_w,
                            rect.y + h - 16.0,
                        );
                        win32::GdipDrawLine(
                            *gg,
                            sep_pen,
                            rect.x + col1_w + col2_w,
                            rect.y + 16.0,
                            rect.x + col1_w + col2_w,
                            rect.y + h - 16.0,
                        );
                        win32::GdipDeletePen(sep_pen);
                    }

                    let raw_title = it.title.trim();
                    let main_text = if it.is_suspended {
                        format!("⏸ [已暂停] {}", it.name)
                    } else {
                        format!("▶ [{:02}] {}", i + 1, it.name)
                    };
                    let sub_text = if it.is_suspended {
                        if raw_title.is_empty() {
                            format!("点击恢复运行 · PID: {}", it.pid)
                        } else {
                            format!("点击恢复 · {} (PID: {})", raw_title, it.pid)
                        }
                    } else {
                        raw_title.to_string()
                    };

                    let pad_left = 22.0;
                    let text_w = (col1_w - pad_left - 14.0).max(40.0);
                    if !sub_text.is_empty() {
                        let r_main = RectF {
                            x: rect.x + pad_left,
                            y: rect.y + 6.0,
                            width: text_w,
                            height: (half_h - 8.0).max(20.0),
                        };
                        let r_sub = RectF {
                            x: rect.x + pad_left + 24.0,
                            y: rect.y + half_h + 4.0,
                            width: (text_w - 24.0).max(40.0),
                            height: (half_h - 12.0).max(18.0),
                        };
                        theme::draw_text_fmt(*gg, &main_text, self.fonts.row_name, self.fonts.fmt_for(win32::StringAlignmentNear, win32::StringAlignmentFar), r_main, name_c, false);
                        theme::draw_text_fmt(*gg, &sub_text, self.fonts.row_sub, self.fonts.fmt_for(win32::StringAlignmentNear, win32::StringAlignmentNear), r_sub, sub_c, false);
                    } else {
                        let r_main = RectF {
                            x: rect.x + pad_left,
                            y: rect.y,
                            width: text_w,
                            height: h,
                        };
                        theme::draw_text_fmt(*gg, &main_text, self.fonts.row_name, self.fonts.fmt_for(win32::StringAlignmentNear, win32::StringAlignmentCenter), r_main, name_c, false);
                    }

                    let r_gpu = RectF {
                        x: rect.x + col1_w + 2.0,
                        y: rect.y,
                        width: (col2_w - 4.0).max(10.0),
                        height: h,
                    };
                    let r_cpu = RectF {
                        x: rect.x + col1_w + col2_w + 2.0,
                        y: rect.y,
                        width: (col3_w - 4.0).max(10.0),
                        height: h,
                    };

                    if it.is_suspended {
                        let gpu_top = RectF { y: rect.y + 4.0, height: (half_h - 6.0).max(20.0), ..r_gpu };
                        let gpu_bot = RectF { y: rect.y + half_h + 2.0, height: (half_h - 10.0).max(18.0), ..r_gpu };
                        let cpu_top = RectF { y: rect.y + 4.0, height: (half_h - 6.0).max(20.0), ..r_cpu };
                        let cpu_bot = RectF { y: rect.y + half_h + 2.0, height: (half_h - 10.0).max(18.0), ..r_cpu };
                        theme::draw_text_fmt(*gg, "0.0%", self.fonts.row_metric, self.fonts.fmt_for(win32::StringAlignmentCenter, win32::StringAlignmentFar), gpu_top, gpu_c, false);
                        theme::draw_text_fmt(*gg, "已冻结", self.fonts.row_metric_sub, self.fonts.fmt_for(win32::StringAlignmentCenter, win32::StringAlignmentNear), gpu_bot, sub_c, false);
                        theme::draw_text_fmt(*gg, "0.0%", self.fonts.row_metric, self.fonts.fmt_for(win32::StringAlignmentCenter, win32::StringAlignmentFar), cpu_top, cpu_c, false);
                        theme::draw_text_fmt(*gg, "已冻结", self.fonts.row_metric_sub, self.fonts.fmt_for(win32::StringAlignmentCenter, win32::StringAlignmentNear), cpu_bot, sub_c, false);
                    } else {
                        let gpu_str = format!("{:.1}%", it.gpu);
                        let cpu_str = format!("{:.1}%", it.cpu);
                        theme::draw_text_fmt(*gg, &gpu_str, self.fonts.row_metric, self.fonts.fmt_for(win32::StringAlignmentCenter, win32::StringAlignmentCenter), r_gpu, gpu_c, false);
                        theme::draw_text_fmt(*gg, &cpu_str, self.fonts.row_metric, self.fonts.fmt_for(win32::StringAlignmentCenter, win32::StringAlignmentCenter), r_cpu, cpu_c, false);
                    }
                });
            }
        }
    }
}

impl Drop for AppState {
    fn drop(&mut self) {
        self.unregister_hotkey();
        self.remove_tray_icon();
        self.release_render_caches();
        unsafe {
            if !self.icon.is_null() {
                win32::DestroyIcon(self.icon);
            }
        }
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let ptr = win32::GetWindowLongPtrW(hwnd, win32::GWLP_USERDATA) as *mut AppState;
    if msg == win32::WM_CREATE {
        return 0;
    }
    if ptr.is_null() {
        return win32::DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let state = &mut *ptr;

    if state.wm_show_self != 0 && msg == state.wm_show_self {
        state.restore_from_tray();
        return 0;
    }

    match msg {
        win32::WM_ERASEBKGND => 1,
        win32::WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = win32::BeginPaint(hwnd, &mut ps);
            state.paint(hdc);
            win32::EndPaint(hwnd, &ps);
            0
        }
        win32::WM_GETMINMAXINFO => {
            let mmi = &mut *(lparam as *mut MINMAXINFO);
            mmi.pt_min_track_size.x = 640;
            mmi.pt_min_track_size.y = 520;
            0
        }
        win32::WM_SIZE => {
            if wparam == win32::SIZE_MINIMIZED {
                state.was_minimized = true;
                win32::KillTimer(hwnd, TIMER_REFRESH_ID);
            } else if !state.is_hidden {
                let just_restored = state.was_minimized;
                state.was_minimized = false;
                win32::SetTimer(hwnd, TIMER_REFRESH_ID, 2500, 0);
                if just_restored {
                    state.request_sample(false, false);
                }
                state.invalidate();
            }
            0
        }
        win32::WM_ACTIVATE => {
            if (wparam & 0xFFFF) == win32::WA_INACTIVE && state.is_recording_hotkey {
                state.cancel_hotkey_recording();
            }
            0
        }
        win32::WM_TIMER => {
            if wparam == TIMER_REFRESH_ID {
                if !state.is_hidden && win32::IsIconic(hwnd) == 0 && !state.is_hotkey_processing {
                    state.request_sample(false, false);
                }
            } else if wparam == TIMER_ANIM_ID {
                state.step_anims();
            }
            0
        }
        win32::WM_SAMPLE_DONE => {
            state.on_worker_events();
            0
        }
        win32::WM_HOTKEY => {
            if (wparam as i32) == HOTKEY_ID {
                state.handle_hotkey_freeze();
            }
            0
        }
        win32::WM_KEYDOWN | win32::WM_SYSKEYDOWN => {
            let vk = wparam as u32;
            if state.handle_hotkey_key(vk) {
                return 0;
            }
            if msg == win32::WM_KEYDOWN && !state.is_recording_hotkey {
                if vk == win32::VK_TAB {
                    let shift = win32::GetKeyState(win32::VK_SHIFT as i32) < 0;
                    let enabled_ids: Vec<HitId> = state
                        .hit_rects
                        .iter()
                        .filter(|hr| hr.enabled)
                        .map(|hr| hr.id)
                        .collect();
                    if !enabled_ids.is_empty() {
                        let next_idx = match state.focused.and_then(|f| enabled_ids.iter().position(|&id| id == f)) {
                            Some(idx) if shift => (idx + enabled_ids.len() - 1) % enabled_ids.len(),
                            Some(idx) => (idx + 1) % enabled_ids.len(),
                            None if shift => enabled_ids.len() - 1,
                            None => 0,
                        };
                        state.focused = Some(enabled_ids[next_idx]);
                        state.invalidate();
                    }
                    return 0;
                }
                if vk == win32::VK_SPACE || vk == win32::VK_RETURN {
                    if let Some(f) = state.focused {
                        state.handle_click(f);
                        return 0;
                    }
                }
            }
            win32::DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        win32::WM_MOUSEMOVE => {
            if !state.tracking_mouse {
                let mut tme = TRACKMOUSEEVENT {
                    cb_size: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dw_flags: win32::TME_LEAVE,
                    hwnd_track: hwnd,
                    dw_hover_time: 0,
                };
                win32::TrackMouseEvent(&mut tme);
                state.tracking_mouse = true;
            }
            let x = win32::loword_i16(lparam) as f32;
            let y = win32::hiword_i16(lparam) as f32;
            let hit = state.hit_test(x, y);
            if hit != state.hovered {
                state.hovered = hit;
                state.invalidate();
            }
            win32::SetCursor(if hit.is_some() {
                state.hand_cursor
            } else {
                state.arrow_cursor
            });
            0
        }
        win32::WM_MOUSELEAVE => {
            state.tracking_mouse = false;
            if let Some(p) = state.pressed.take() {
                state.set_anim_release(p);
            }
            if state.hovered.take().is_some() {
                state.invalidate();
            }
            0
        }
        win32::WM_LBUTTONDOWN => {
            let x = win32::loword_i16(lparam) as f32;
            let y = win32::hiword_i16(lparam) as f32;
            if let Some(hit) = state.hit_test(x, y) {
                state.focused = Some(hit);
                state.pressed = Some(hit);
                state.set_anim_press(hit);
                win32::SetCapture(hwnd);
                state.invalidate();
            } else if state.focused.take().is_some() {
                state.invalidate();
            }
            0
        }
        win32::WM_LBUTTONUP => {
            let x = win32::loword_i16(lparam) as f32;
            let y = win32::hiword_i16(lparam) as f32;
            let hit = state.hit_test(x, y);
            if let Some(p) = state.pressed.take() {
                win32::ReleaseCapture();
                state.set_anim_release(p);
                if hit == Some(p) {
                    state.handle_click(p);
                }
                state.invalidate();
            }
            0
        }
        win32::WM_CAPTURECHANGED => {
            if let Some(p) = state.pressed.take() {
                state.set_anim_release(p);
                state.invalidate();
            }
            0
        }
        win32::WM_TRAYICON => {
            let ev = (lparam & 0xFFFF) as u32;
            if ev == win32::WM_LBUTTONUP || ev == win32::WM_LBUTTONDBLCLK {
                state.restore_from_tray();
            } else if ev == win32::WM_RBUTTONUP {
                state.show_tray_menu();
            }
            0
        }
        win32::WM_COMMAND => {
            let id = wparam & 0xFFFF;
            match id {
                MENU_SHOW => state.restore_from_tray(),
                MENU_AUTOSTART => {
                    let enabled = config::is_auto_start_enabled();
                    let _ = config::set_auto_start(!enabled);
                }
                MENU_RESUME_ALL => state.resume_all_manual(),
                MENU_EXIT => {
                    state.is_real_exit = true;
                    win32::DestroyWindow(hwnd);
                }
                _ => {}
            }
            0
        }
        win32::WM_CLOSE => {
            if !state.is_real_exit {
                state.enter_sleep_mode();
                return 0;
            }
            state.resume_all_sync();
            win32::DestroyWindow(hwnd);
            0
        }
        win32::WM_QUERYENDSESSION => 1,
        win32::WM_ENDSESSION => {
            if wparam != 0 {
                state.resume_all_sync();
            }
            0
        }
        win32::WM_DESTROY => {
            state.resume_all_sync();
            state.unregister_hotkey();
            state.remove_tray_icon();
            win32::PostQuitMessage(0);
            0
        }
        _ => win32::DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub fn run(start_minimized: bool, wm_show_self: u32) {
    unsafe {
        let mut gdiplus_token: usize = 0;
        let startup_input = GdiplusStartupInput {
            gdiplus_version: 1,
            debug_event_callback: 0,
            suppress_background_thread: 0,
            suppress_external_codecs: 0,
        };
        win32::GdiplusStartup(&mut gdiplus_token, &startup_input, std::ptr::null_mut());

        let h_inst = win32::GetModuleHandleW(std::ptr::null());
        let class_name = win32::to_wide("ROGProcessFreezerRustWnd");
        let title = win32::to_wide("ROG 掌机进程冻结助手");
        let app_icon = win32::load_shell32_icon(27);

        let wc = WNDCLASSEXW {
            cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: win32::CS_HREDRAW | win32::CS_VREDRAW | win32::CS_DBLCLKS,
            lpfn_wnd_proc: Some(wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: h_inst,
            h_icon: app_icon,
            h_cursor: win32::LoadCursorW(std::ptr::null_mut(), win32::IDC_ARROW),
            hbr_background: std::ptr::null_mut(),
            lpsz_menu_name: std::ptr::null(),
            lpsz_class_name: class_name.as_ptr(),
            h_icon_sm: app_icon,
        };
        win32::RegisterClassExW(&wc);

        let mut work = RECT::default();
        win32::SystemParametersInfoW(
            win32::SPI_GETWORKAREA,
            0,
            &mut work as *mut _ as *mut std::ffi::c_void,
            0,
        );
        let max_h = if work.bottom > work.top {
            (work.bottom - work.top - 40).max(560)
        } else {
            780
        };
        let win_w = 760;
        let win_h = 780.min(max_h);
        let screen_w = win32::GetSystemMetrics(win32::SM_CXSCREEN);
        let screen_h = win32::GetSystemMetrics(win32::SM_CYSCREEN);
        let pos_x = ((screen_w - win_w) / 2).max(0);
        let pos_y = ((screen_h - win_h) / 2).max(0);

        let style = (win32::WS_OVERLAPPEDWINDOW & !win32::WS_MAXIMIZEBOX)
            | win32::WS_CLIPCHILDREN
            | win32::WS_CLIPSIBLINGS;

        let hwnd = win32::CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            style,
            pos_x,
            pos_y,
            win_w,
            win_h,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            h_inst,
            std::ptr::null_mut(),
        );
        if hwnd.is_null() {
            win32::GdiplusShutdown(gdiplus_token);
            return;
        }

        let mut state = Box::new(AppState::new(start_minimized, wm_show_self));
        state.hwnd = hwnd;
        let state_ptr = Box::into_raw(state);
        win32::SetWindowLongPtrW(hwnd, win32::GWLP_USERDATA, state_ptr as isize);

        {
            let st = &mut *state_ptr;
            st.add_tray_icon();
            st.register_hotkey();
            if st.start_minimized {
                st.enter_sleep_mode();
            } else {
                win32::ShowWindow(hwnd, win32::SW_SHOWNORMAL);
                win32::UpdateWindow(hwnd);
                win32::SetTimer(hwnd, TIMER_REFRESH_ID, 2500, 0);
                st.request_sample(false, false);
            }
        }

        let mut msg = MSG::default();
        while win32::GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            win32::TranslateMessage(&msg);
            win32::DispatchMessageW(&msg);
        }

        win32::SetWindowLongPtrW(hwnd, win32::GWLP_USERDATA, 0);
        drop(Box::from_raw(state_ptr));
        win32::GdiplusShutdown(gdiplus_token);
    }
}
