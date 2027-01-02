use crate::win32::{
    self, BOOL, HWND, LPARAM, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_HCOUNTER,
    PDH_HQUERY, PDH_MORE_DATA, PROCESS_SUSPEND_RESUME, STATUS_INFO_LENGTH_MISMATCH, SW_RESTORE,
    SW_SHOWMINIMIZED, SYSTEM_PROCESS_INFORMATION, SystemProcessInfoHead,
};
use std::collections::HashMap;
use std::time::{Duration, Instant};

pub const MAX_DISPLAY_ROWS: usize = 5;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SortColumn {
    Name,
    Gpu,
    Cpu,
}

#[derive(Clone, Debug)]
pub struct ProcItem {
    pub pid: u32,
    pub create_time: i64,
    pub name: String,
    pub title: String,
    pub cpu: f64,
    pub gpu: f64,
    pub is_suspended: bool,
    pub suspended_at: Option<Instant>,
    pub saved_window_handles: Vec<isize>,
}

const WHITELIST: &[&str] = &[
    "idle",
    "system",
    "registry",
    "smss",
    "csrss",
    "wininit",
    "services",
    "lsass",
    "svchost",
    "fontdrvhost",
    "winlogon",
    "dwm",
    "explorer",
    "taskmgr",
    "rog_processfreezer",
    "rog_processfreezer-v2",
    "rog_processfreezer-v3",
    "rog-process-freezer",
    "rog_processfreezer-rs",
    "searchhost",
    "startmenuexperiencehost",
    "shellexperiencehost",
    "textinputhost",
    "armourycrate",
    "armourycrate.usersessionhelper",
    "armourycrate.service",
    "acpowernotification",
];

// UTF-16 ASCII 常量，用于在 PDH 实例名上零分配匹配
const UTF16_PID_PREFIX: &[u16] = &[b'p' as u16, b'i' as u16, b'd' as u16, b'_' as u16];
const UTF16_ENGTYPE_3D: &[u16] = &[
    b'e' as u16, b'n' as u16, b'g' as u16, b't' as u16, b'y' as u16, b'p' as u16, b'e' as u16,
    b'_' as u16, b'3' as u16, b'D' as u16,
];
const UTF16_ENGTYPE_COMPUTE: &[u16] = &[
    b'e' as u16, b'n' as u16, b'g' as u16, b't' as u16, b'y' as u16, b'p' as u16, b'e' as u16,
    b'_' as u16, b'C' as u16, b'o' as u16, b'm' as u16, b'p' as u16, b'u' as u16, b't' as u16,
    b'e' as u16,
];

#[inline]
fn utf16_contains(hay: &[u16], needle: &[u16]) -> bool {
    if needle.is_empty() || hay.len() < needle.len() {
        return false;
    }
    hay.windows(needle.len()).any(|w| w == needle)
}

#[inline]
unsafe fn utf16_cstr_slice(ptr: *const u16) -> &'static [u16] {
    if ptr.is_null() {
        return &[];
    }
    let mut len = 0usize;
    while *ptr.add(len) != 0 {
        len += 1;
    }
    std::slice::from_raw_parts(ptr, len)
}

#[inline]
fn parse_pdh_pid(name: &[u16]) -> Option<u32> {
    if !name.starts_with(UTF16_PID_PREFIX) {
        return None;
    }
    let rest = &name[UTF16_PID_PREFIX.len()..];
    let mut pid: u32 = 0;
    let mut digits = 0usize;
    for &ch in rest {
        if ch == b'_' as u16 {
            return if digits > 0 { Some(pid) } else { None };
        }
        if ch >= b'0' as u16 && ch <= b'9' as u16 {
            pid = pid.checked_mul(10)?.checked_add((ch - b'0' as u16) as u32)?;
            digits += 1;
        } else {
            return None;
        }
    }
    None
}

pub fn is_whitelisted(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    WHITELIST.iter().any(|&w| w == lower)
}

#[inline]
fn strip_exe_suffix(name: &str) -> String {
    // 先按字节判断 ASCII 后缀，确认命中后 len-4 必然是字符边界，避免非 ASCII 名称切片 panic
    let bytes = name.as_bytes();
    if bytes.len() >= 4 && bytes[bytes.len() - 4..].eq_ignore_ascii_case(b".exe") {
        name[..name.len() - 4].to_string()
    } else {
        name.to_string()
    }
}

pub struct SampleResult {
    pub suspended_list: Vec<ProcItem>,
    pub active_list: Vec<ProcItem>,
}

pub struct PdhGpuSampler {
    query: PDH_HQUERY,
    counter: PDH_HCOUNTER,
    primed: bool,
    raw_buf: Vec<u64>,
}

unsafe impl Send for PdhGpuSampler {}

impl PdhGpuSampler {
    pub fn new() -> Self {
        Self {
            query: std::ptr::null_mut(),
            counter: std::ptr::null_mut(),
            primed: false,
            raw_buf: Vec::new(),
        }
    }

    fn ensure_open(&mut self) -> bool {
        if !self.query.is_null() && !self.counter.is_null() {
            return true;
        }
        unsafe {
            let mut query: PDH_HQUERY = std::ptr::null_mut();
            let mut counter: PDH_HCOUNTER = std::ptr::null_mut();
            if win32::PdhOpenQueryW(std::ptr::null(), 0, &mut query) == 0 && !query.is_null() {
                let path = win32::to_wide(r"\GPU Engine(*)\Utilization Percentage");
                if win32::PdhAddEnglishCounterW(query, path.as_ptr(), 0, &mut counter) == 0 {
                    let primed = win32::PdhCollectQueryData(query) == 0;
                    self.query = query;
                    self.counter = counter;
                    self.primed = primed;
                    return true;
                }
                win32::PdhCloseQuery(query);
            }
        }
        false
    }

    pub fn release_resources(&mut self) {
        if !self.query.is_null() {
            unsafe {
                win32::PdhCloseQuery(self.query);
            }
            self.query = std::ptr::null_mut();
            self.counter = std::ptr::null_mut();
        }
        self.primed = false;
        self.raw_buf = Vec::new();
    }

    /// 零分配解析 PDH GPU 计数器并写入复用的 `out` Map。
    /// 当已经 primed 且无需强制重新预热时，不执行 sleep，刷新耗时从 ~185ms 降至 ~3ms。
    pub fn sample_into(&mut self, self_pid: u32, sleep_ms_if_cold: u64, out: &mut HashMap<u32, f64>) {
        out.clear();
        if !self.ensure_open() {
            if sleep_ms_if_cold > 0 {
                std::thread::sleep(Duration::from_millis(sleep_ms_if_cold));
            }
            return;
        }

        unsafe {
            if !self.primed {
                let _ = win32::PdhCollectQueryData(self.query);
                self.primed = true;
                if sleep_ms_if_cold > 0 {
                    std::thread::sleep(Duration::from_millis(sleep_ms_if_cold));
                }
            } else if sleep_ms_if_cold > 0 {
                // 仅在刚唤醒/冷启动需要短基线时 sleep
                std::thread::sleep(Duration::from_millis(sleep_ms_if_cold));
            }

            if win32::PdhCollectQueryData(self.query) != 0 {
                return;
            }

            let mut buf_size: u32 = 0;
            let mut item_count: u32 = 0;
            let status = win32::PdhGetFormattedCounterArrayW(
                self.counter,
                PDH_FMT_DOUBLE,
                &mut buf_size,
                &mut item_count,
                std::ptr::null_mut(),
            );
            if status != PDH_MORE_DATA || buf_size == 0 || item_count == 0 {
                return;
            }

            let u64_len = (buf_size as usize + 7) / 8;
            if self.raw_buf.len() < u64_len {
                self.raw_buf.resize(u64_len, 0);
            }
            let status2 = win32::PdhGetFormattedCounterArrayW(
                self.counter,
                PDH_FMT_DOUBLE,
                &mut buf_size,
                &mut item_count,
                self.raw_buf.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W,
            );
            if status2 != 0 {
                return;
            }

            let items = std::slice::from_raw_parts(
                self.raw_buf.as_ptr() as *const PDH_FMT_COUNTERVALUE_ITEM_W,
                item_count as usize,
            );
            for item in items {
                if item.fmt_value.c_status != 0 {
                    continue;
                }
                let val = item.fmt_value.double_value;
                if val <= 0.0 || !val.is_finite() {
                    continue;
                }
                // 直接在 UTF-16 切片上匹配，零堆分配
                let name = utf16_cstr_slice(item.sz_name);
                if let Some(pid) = parse_pdh_pid(name) {
                    if pid > 4
                        && pid != self_pid
                        && (utf16_contains(name, UTF16_ENGTYPE_3D)
                            || utf16_contains(name, UTF16_ENGTYPE_COMPUTE))
                    {
                        *out.entry(pid).or_insert(0.0) += val;
                    }
                }
            }
        }
    }
}

impl Drop for PdhGpuSampler {
    fn drop(&mut self) {
        self.release_resources();
    }
}

struct EnumCtx {
    windows: HashMap<u32, Vec<(isize, String)>>,
    scratch: Vec<u16>,
}

unsafe extern "system" fn enum_windows_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    if win32::IsWindowVisible(hwnd) == 0 {
        return 1;
    }
    let mut pid: u32 = 0;
    win32::GetWindowThreadProcessId(hwnd, &mut pid);
    if pid <= 4 {
        return 1;
    }
    let ctx = &mut *(lparam as *mut EnumCtx);
    let len = win32::GetWindowTextLengthW(hwnd);
    let title = if len > 0 {
        let needed = (len as usize) + 1;
        if ctx.scratch.len() < needed {
            ctx.scratch.resize(needed, 0);
        }
        let copied = win32::GetWindowTextW(hwnd, ctx.scratch.as_mut_ptr(), needed as i32);
        if copied > 0 {
            win32::from_wide_slice(&ctx.scratch[..copied as usize])
        } else {
            String::new()
        }
    } else {
        String::new()
    };
    ctx.windows.entry(pid).or_default().push((hwnd as isize, title));
    1
}

pub fn collect_visible_windows() -> HashMap<u32, Vec<(isize, String)>> {
    let mut ctx = EnumCtx {
        windows: HashMap::new(),
        scratch: Vec::with_capacity(256),
    };
    unsafe {
        win32::EnumWindows(enum_windows_cb, &mut ctx as *mut _ as LPARAM);
    }
    ctx.windows
}

struct RawProcSnapshot {
    pid: u32,
    create_time: i64,
    name: String,
    cpu_100ns: u64,
}

pub struct ProcessMonitor {
    self_pid: u32,
    core_count: f64,
    sys_info_buf: Vec<u64>,
    last_cpu_times: HashMap<u32, u64>,
    cur_cpu_buf: HashMap<u32, u64>,
    alive_create_buf: HashMap<u32, i64>,
    gpu_buf: HashMap<u32, f64>,
    last_sample_time: Option<Instant>,
    gpu_sampler: PdhGpuSampler,
}

impl ProcessMonitor {
    pub fn new(self_pid: u32) -> Self {
        let core_count = std::thread::available_parallelism()
            .map(|n| n.get() as f64)
            .unwrap_or(1.0)
            .max(1.0);
        Self {
            self_pid,
            core_count,
            sys_info_buf: Vec::new(),
            last_cpu_times: HashMap::new(),
            cur_cpu_buf: HashMap::new(),
            alive_create_buf: HashMap::new(),
            gpu_buf: HashMap::new(),
            last_sample_time: None,
            gpu_sampler: PdhGpuSampler::new(),
        }
    }

    pub fn release_idle_memory(&mut self) {
        self.gpu_sampler.release_resources();
        self.sys_info_buf = Vec::new();
        self.last_cpu_times = HashMap::new();
        self.cur_cpu_buf = HashMap::new();
        self.alive_create_buf = HashMap::new();
        self.gpu_buf = HashMap::new();
        self.last_sample_time = None;
    }

    /// 单次 `NtQuerySystemInformation(SystemProcessInformation)` 系统调用，
    /// 一次性拿到全部进程的 PID、进程名与 KernelTime+UserTime。
    /// 替代原先 200+ 次 `OpenProcess` + `GetProcessTimes` + `CloseHandle` 系统调用风暴。
    fn query_all_processes(&mut self) -> Vec<RawProcSnapshot> {
        let mut out = Vec::with_capacity(256);
        if self.sys_info_buf.is_empty() {
            // 初始 256KB (8字节对齐)
            self.sys_info_buf.resize(32 * 1024, 0);
        }

        unsafe {
            loop {
                let byte_len = (self.sys_info_buf.len() * 8) as u32;
                let mut ret_len: u32 = 0;
                let status = win32::NtQuerySystemInformation(
                    SYSTEM_PROCESS_INFORMATION,
                    self.sys_info_buf.as_mut_ptr() as *mut std::ffi::c_void,
                    byte_len,
                    &mut ret_len,
                );
                if status == 0 {
                    break;
                }
                if status == STATUS_INFO_LENGTH_MISMATCH {
                    let target_bytes = (ret_len as usize).max(byte_len as usize * 2) + 65_536;
                    if target_bytes > 16 * 1024 * 1024 {
                        return out;
                    }
                    let u64_len = (target_bytes + 7) / 8;
                    self.sys_info_buf.resize(u64_len, 0);
                } else {
                    return out;
                }
            }

            let base = self.sys_info_buf.as_ptr() as *const u8;
            let base_addr = base as usize;
            let mut offset: usize = 0;
            let head_size = std::mem::size_of::<SystemProcessInfoHead>();
            let total_bytes = self.sys_info_buf.len() * 8;
            while offset + head_size <= total_bytes {
                let head = &*(base.add(offset) as *const SystemProcessInfoHead);
                let pid = head.unique_process_id as u32;
                let cpu_100ns = (head.kernel_time.max(0) as u64)
                    .saturating_add(head.user_time.max(0) as u64);
                let name = read_image_name(head, base_addr, total_bytes);
                out.push(RawProcSnapshot {
                    pid,
                    create_time: head.create_time,
                    name,
                    cpu_100ns,
                });

                if head.next_entry_offset == 0 {
                    break;
                }
                let step = head.next_entry_offset as usize;
                // 防御异常内核数据：步长必须至少覆盖节点头且不得越界或回退
                if step < head_size {
                    break;
                }
                match offset.checked_add(step) {
                    Some(next) if next <= total_bytes => offset = next,
                    _ => break,
                }
            }
        }
        out
    }

    pub fn sample(
        &mut self,
        suspended_map: &mut HashMap<u32, ProcItem>,
        force_fresh_cpu_baseline: bool,
    ) -> SampleResult {
        let now = Instant::now();
        let has_valid_prev = !force_fresh_cpu_baseline
            && self
                .last_sample_time
                .map(|t| {
                    let ms = now.saturating_duration_since(t).as_secs_f64() * 1000.0;
                    ms > 150.0 && ms < 15_000.0
                })
                .unwrap_or(false);

        let all_procs = if !has_valid_prev {
            let baseline = self.query_all_processes();
            let baseline_time = Instant::now();
            self.last_cpu_times.clear();
            for p in &baseline {
                if p.pid > 4 && p.pid != self.self_pid && !is_whitelisted(&p.name) {
                    self.last_cpu_times.insert(p.pid, p.cpu_100ns);
                }
            }
            self.last_sample_time = Some(baseline_time);
            // 冷启动或强制基线时短睡 180ms 同时预热 PDH GPU 计数器
            self.gpu_sampler.sample_into(self.self_pid, 180, &mut self.gpu_buf);
            self.query_all_processes()
        } else {
            // 稳态 2.5s 刷新：零 sleep！直接复用上一次 PDH 与 CPU 时间戳
            self.gpu_sampler.sample_into(self.self_pid, 0, &mut self.gpu_buf);
            self.query_all_processes()
        };

        let sample_end = Instant::now();
        let ref_time = self.last_sample_time.unwrap_or(sample_end);
        let elapsed_100ns =
            sample_end.saturating_duration_since(ref_time).as_secs_f64() * 10_000_000.0;
        let can_calc_cpu = elapsed_100ns > 500_000.0; // > 50ms

        let win_map = collect_visible_windows();
        self.cur_cpu_buf.clear();
        self.alive_create_buf.clear();
        let mut active_list: Vec<ProcItem> = Vec::with_capacity(all_procs.len() / 2);

        for p in all_procs {
            self.alive_create_buf.insert(p.pid, p.create_time);
            if p.pid <= 4
                || p.pid == self.self_pid
                || p.name.is_empty()
                || is_whitelisted(&p.name)
                || suspended_map.contains_key(&p.pid)
            {
                continue;
            }
            self.cur_cpu_buf.insert(p.pid, p.cpu_100ns);

            let cpu_pct = if can_calc_cpu {
                if let Some(&prev_ct) = self.last_cpu_times.get(&p.pid) {
                    let delta = p.cpu_100ns.saturating_sub(prev_ct) as f64;
                    ((delta / (elapsed_100ns * self.core_count)) * 100.0).clamp(0.0, 100.0)
                } else {
                    0.0
                }
            } else {
                0.0
            };

            let gpu_pct = self.gpu_buf.get(&p.pid).copied().unwrap_or(0.0).clamp(0.0, 100.0);

            let (title, handles) = match win_map.get(&p.pid) {
                Some(wins) => {
                    let first_title = wins
                        .iter()
                        .find(|(_, t)| !t.trim().is_empty())
                        .map(|(_, t)| t.trim().to_string())
                        .unwrap_or_default();
                    let hs: Vec<isize> = wins.iter().map(|(h, _)| *h).collect();
                    (first_title, hs)
                }
                None => (String::new(), Vec::new()),
            };

            active_list.push(ProcItem {
                pid: p.pid,
                create_time: p.create_time,
                name: p.name,
                title,
                cpu: (cpu_pct * 10.0).round() / 10.0,
                gpu: (gpu_pct * 10.0).round() / 10.0,
                is_suspended: false,
                suspended_at: None,
                saved_window_handles: handles,
            });
        }

        std::mem::swap(&mut self.last_cpu_times, &mut self.cur_cpu_buf);
        self.last_sample_time = Some(sample_end);

        // 已冻结进程必须仍存活且创建时间一致（防止 PID 被系统复用后误操作新进程）
        let alive_create = &self.alive_create_buf;
        suspended_map.retain(|pid, item| {
            alive_create
                .get(pid)
                .map(|&ct| ct == item.create_time)
                .unwrap_or(false)
        });
        let suspended_list: Vec<ProcItem> = suspended_map.values().cloned().collect();

        SampleResult {
            suspended_list,
            active_list,
        }
    }
}

pub fn sort_active(list: &mut [ProcItem], col: SortColumn, descending: bool) {
    list.sort_by(|a, b| match col {
        SortColumn::Name => {
            let name_ord = a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase());
            let name_ord = if descending { name_ord.reverse() } else { name_ord };
            name_ord
                .then_with(|| b.gpu.partial_cmp(&a.gpu).unwrap_or(std::cmp::Ordering::Equal))
                .then_with(|| b.cpu.partial_cmp(&a.cpu).unwrap_or(std::cmp::Ordering::Equal))
        }
        SortColumn::Gpu => {
            let g = a.gpu.partial_cmp(&b.gpu).unwrap_or(std::cmp::Ordering::Equal);
            let g = if descending { g.reverse() } else { g };
            g.then_with(|| b.cpu.partial_cmp(&a.cpu).unwrap_or(std::cmp::Ordering::Equal))
        }
        SortColumn::Cpu => {
            let c = a.cpu.partial_cmp(&b.cpu).unwrap_or(std::cmp::Ordering::Equal);
            let c = if descending { c.reverse() } else { c };
            c.then_with(|| b.gpu.partial_cmp(&a.gpu).unwrap_or(std::cmp::Ordering::Equal))
        }
    });
}

pub fn build_display_list(
    mut suspended: Vec<ProcItem>,
    mut active: Vec<ProcItem>,
    col: SortColumn,
    descending: bool,
) -> Vec<ProcItem> {
    suspended.sort_by_key(|x| x.suspended_at);
    let mut result: Vec<ProcItem> = suspended.into_iter().take(MAX_DISPLAY_ROWS).collect();
    let slots_left = MAX_DISPLAY_ROWS.saturating_sub(result.len());
    if slots_left > 0 {
        active.sort_by(|a, b| {
            if col == SortColumn::Cpu {
                b.cpu
                    .partial_cmp(&a.cpu)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| b.gpu.partial_cmp(&a.gpu).unwrap_or(std::cmp::Ordering::Equal))
            } else {
                b.gpu
                    .partial_cmp(&a.gpu)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| b.cpu.partial_cmp(&a.cpu).unwrap_or(std::cmp::Ordering::Equal))
            }
        });
        let mut top_active: Vec<ProcItem> = active.into_iter().take(slots_left).collect();
        sort_active(&mut top_active, col, descending);
        result.extend(top_active);
    }
    result
}

pub fn pick_top_active_target(active: &[ProcItem], col: SortColumn) -> Option<ProcItem> {
    active
        .iter()
        .max_by(|a, b| {
            if col == SortColumn::Cpu {
                a.cpu
                    .partial_cmp(&b.cpu)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| a.gpu.partial_cmp(&b.gpu).unwrap_or(std::cmp::Ordering::Equal))
            } else {
                a.gpu
                    .partial_cmp(&b.gpu)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| a.cpu.partial_cmp(&b.cpu).unwrap_or(std::cmp::Ordering::Equal))
            }
        })
        .cloned()
}


struct ThreadWinCtx {
    windows: Vec<isize>,
}

unsafe extern "system" fn enum_thread_win_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    if win32::IsWindowVisible(hwnd) != 0 {
        let ctx = &mut *(lparam as *mut ThreadWinCtx);
        let h = hwnd as isize;
        if !ctx.windows.contains(&h) {
            ctx.windows.push(h);
        }
    }
    1
}

/// 枚举指定进程所有线程的可见窗口（补全仅靠顶层 EnumWindows 可能漏掉的弹窗/子窗口）
pub fn get_process_windows(pid: u32) -> Vec<isize> {
    let mut ctx = ThreadWinCtx {
        windows: Vec::new(),
    };
    let top_map = collect_visible_windows();
    if let Some(wins) = top_map.get(&pid) {
        for &(h, _) in wins {
            if !ctx.windows.contains(&h) {
                ctx.windows.push(h);
            }
        }
    }
    unsafe {
        let snap = win32::CreateToolhelp32Snapshot(win32::TH32CS_SNAPTHREAD, 0);
        if snap != win32::INVALID_HANDLE_VALUE && !snap.is_null() {
            let mut te: win32::THREADENTRY32 = std::mem::zeroed();
            te.dw_size = std::mem::size_of::<win32::THREADENTRY32>() as u32;
            if win32::Thread32First(snap, &mut te) != 0 {
                loop {
                    if te.th32_owner_process_id == pid {
                        win32::EnumThreadWindows(
                            te.th32_thread_id,
                            enum_thread_win_cb,
                            &mut ctx as *mut _ as LPARAM,
                        );
                    }
                    if win32::Thread32Next(snap, &mut te) == 0 {
                        break;
                    }
                }
            }
            win32::CloseHandle(snap);
        }
    }
    ctx.windows
}

/// 读取并校验 SystemProcessInformation 中的映像名，任何越界/非对齐字段均安全忽略
fn read_image_name(head: &SystemProcessInfoHead, base_addr: usize, total_bytes: usize) -> String {
    let byte_len = head.image_name.length as usize;
    if byte_len == 0 || byte_len % 2 != 0 {
        return String::new();
    }
    let buf_addr = head.image_name.buffer as usize;
    if buf_addr == 0 || buf_addr % 2 != 0 || buf_addr < base_addr {
        return String::new();
    }
    let end = match buf_addr.checked_add(byte_len) {
        Some(e) => e,
        None => return String::new(),
    };
    if end > base_addr.saturating_add(total_bytes) {
        return String::new();
    }
    let slice = unsafe { std::slice::from_raw_parts(buf_addr as *const u16, byte_len / 2) };
    strip_exe_suffix(&String::from_utf16_lossy(slice))
}

/// 重新查询指定 PID 当前的创建时间（与采样同源，口径一致）
fn query_process_create_time(pid: u32) -> Option<i64> {
    unsafe {
        let mut buf: Vec<u64> = vec![0; 32 * 1024];
        loop {
            let byte_len = (buf.len() * 8) as u32;
            let mut ret_len: u32 = 0;
            let status = win32::NtQuerySystemInformation(
                SYSTEM_PROCESS_INFORMATION,
                buf.as_mut_ptr() as *mut std::ffi::c_void,
                byte_len,
                &mut ret_len,
            );
            if status == 0 {
                break;
            }
            if status == STATUS_INFO_LENGTH_MISMATCH {
                let target = (ret_len as usize).max(byte_len as usize * 2) + 65_536;
                if target > 16 * 1024 * 1024 {
                    return None;
                }
                buf.resize((target + 7) / 8, 0);
            } else {
                return None;
            }
        }
        let base = buf.as_ptr() as *const u8;
        let total = buf.len() * 8;
        let head_size = std::mem::size_of::<SystemProcessInfoHead>();
        let mut offset: usize = 0;
        while offset + head_size <= total {
            let head = &*(base.add(offset) as *const SystemProcessInfoHead);
            if head.unique_process_id as u32 == pid {
                return Some(head.create_time);
            }
            if head.next_entry_offset == 0 {
                break;
            }
            let step = head.next_entry_offset as usize;
            if step < head_size {
                break;
            }
            match offset.checked_add(step) {
                Some(next) if next <= total => offset = next,
                _ => break,
            }
        }
        None
    }
}

/// 恢复前确认 PID 仍属于当初冻结的同一个进程（创建时间一致），避免误恢复复用了 PID 的新进程
fn same_process_alive(item: &ProcItem) -> bool {
    if item.create_time == 0 {
        return true;
    }
    match query_process_create_time(item.pid) {
        Some(ct) => ct == item.create_time,
        None => false,
    }
}

pub fn suspend_process(item: &mut ProcItem, self_pid: u32) -> bool {
    if item.pid == self_pid || item.pid <= 4 {
        return false;
    }
    unsafe {
        let h_proc = win32::OpenProcess(PROCESS_SUSPEND_RESUME, 0, item.pid);
        if h_proc.is_null() {
            return false;
        }

        let wins = get_process_windows(item.pid);
        let mut minimized: Vec<isize> = Vec::new();
        for hwnd in wins {
            win32::ShowWindowAsync(hwnd as HWND, SW_SHOWMINIMIZED);
            minimized.push(hwnd);
        }
        if !minimized.is_empty() {
            std::thread::sleep(Duration::from_millis(180));
        }

        let status = win32::NtSuspendProcess(h_proc);
        win32::CloseHandle(h_proc);

        if status != 0 {
            for hwnd in minimized {
                win32::ShowWindowAsync(hwnd as HWND, SW_RESTORE);
            }
            return false;
        }

        item.is_suspended = true;
        item.suspended_at = Some(Instant::now());
        item.cpu = 0.0;
        item.gpu = 0.0;
        item.saved_window_handles = minimized;
        true
    }
}

pub fn resume_process(item: &mut ProcItem, restore_foreground: bool) {
    if same_process_alive(item) {
        unsafe {
            let h_proc = win32::OpenProcess(PROCESS_SUSPEND_RESUME, 0, item.pid);
            if !h_proc.is_null() {
                let _ = win32::NtResumeProcess(h_proc);
                win32::CloseHandle(h_proc);
            }

            let mut to_restore = item.saved_window_handles.clone();
            if to_restore.is_empty() {
                to_restore = get_process_windows(item.pid);
            }
            for &hwnd in to_restore.iter().rev() {
                win32::ShowWindowAsync(hwnd as HWND, SW_RESTORE);
            }
            if restore_foreground {
                if let Some(&first) = to_restore.first() {
                    win32::SetForegroundWindow(first as HWND);
                }
            }
        }
    }
    item.is_suspended = false;
    item.suspended_at = None;
    item.saved_window_handles.clear();
}

pub fn resume_all_processes_sync(suspended: &mut HashMap<u32, ProcItem>, restore_windows: bool) {
    let items: Vec<ProcItem> = suspended.drain().map(|(_, v)| v).collect();
    for mut item in items {
        if same_process_alive(&item) {
            unsafe {
                let h_proc = win32::OpenProcess(PROCESS_SUSPEND_RESUME, 0, item.pid);
                if !h_proc.is_null() {
                    let _ = win32::NtResumeProcess(h_proc);
                    win32::CloseHandle(h_proc);
                }
                if restore_windows {
                    for &hwnd in &item.saved_window_handles {
                        win32::ShowWindowAsync(hwnd as HWND, SW_RESTORE);
                    }
                }
            }
        }
        item.is_suspended = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_exe_suffix_handles_non_ascii() {
        assert_eq!(strip_exe_suffix("你好"), "你好");
        assert_eq!(strip_exe_suffix("notepad.exe"), "notepad");
        assert_eq!(strip_exe_suffix("中文.exe"), "中文");
        assert_eq!(strip_exe_suffix("A.EXE"), "A");
        assert_eq!(strip_exe_suffix("abcd"), "abcd");
        assert_eq!(strip_exe_suffix(""), "");
    }
}
