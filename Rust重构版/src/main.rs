#![windows_subsystem = "windows"]

mod app;
mod config;
mod process;
mod theme;
mod update;
mod win32;

use std::env;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    // 更新引导模式：在提权/单实例/建窗之前执行，由它在旧进程退出后替换 exe 并启动新版
    if let Some(pos) = args.iter().position(|a| a == "--apply-update") {
        update::run_apply_update(&args[pos + 1..]);
        return;
    }
    let start_minimized = args.iter().any(|a| a.eq_ignore_ascii_case("--minimized"));
    let just_updated = args.iter().any(|a| a.eq_ignore_ascii_case("--updated"));
    let update_failed = args.iter().any(|a| a.eq_ignore_ascii_case("--update-failed"));

    // 先提权再抢占单实例互斥锁，避免 UIPI 拦截唤起消息和父子锁冲突
    if !win32::is_run_as_admin() {
        if let Ok(exe) = env::current_exe() {
            let verb = win32::to_wide("runas");
            let file = win32::to_wide(&exe.to_string_lossy());
            let mut forwarded: Vec<&str> = Vec::new();
            if start_minimized {
                forwarded.push("--minimized");
            }
            if just_updated {
                forwarded.push("--updated");
            }
            if update_failed {
                forwarded.push("--update-failed");
            }
            let params = win32::to_wide(&forwarded.join(" "));
            let cwd_wide = env::current_dir()
                .ok()
                .map(|d| win32::to_wide(&d.to_string_lossy()));
            let cwd_ptr = cwd_wide
                .as_ref()
                .map(|v| v.as_ptr())
                .unwrap_or(std::ptr::null());
            unsafe {
                let res = win32::ShellExecuteW(
                    std::ptr::null_mut(),
                    verb.as_ptr(),
                    file.as_ptr(),
                    params.as_ptr(),
                    cwd_ptr,
                    win32::SW_SHOWNORMAL,
                );
                if (res as isize) > 32 {
                    return;
                }
            }
        }
    }

    let show_msg_name = win32::to_wide("ROG_ProcessFreezer_ShowExistingInstance");
    let wm_show_self = unsafe { win32::RegisterWindowMessageW(show_msg_name.as_ptr()) };

    let mutex_name = win32::to_wide("ROG_ProcessFreezer_SingleInstance_Mutex");
    let mutex = unsafe { win32::CreateMutexW(std::ptr::null(), 1, mutex_name.as_ptr()) };
    let last_error = unsafe { win32::GetLastError() };
    // ERROR_ALREADY_EXISTS：同名互斥量已存在（同权限级）；
    // ERROR_ACCESS_DENIED 且句柄为空：对象已存在但由更高权限/其它完整性级别的实例创建，同样视为已有实例，
    // 不能当作“首个实例”继续启动，否则会绕过单实例保护产生第二个托盘图标。
    let already_exists = last_error == win32::ERROR_ALREADY_EXISTS
        || (mutex.is_null() && last_error == win32::ERROR_ACCESS_DENIED);

    if already_exists {
        if wm_show_self != 0 {
            unsafe {
                win32::PostMessageW(win32::HWND_BROADCAST, wm_show_self, 0, 0);
            }
        }
        if !mutex.is_null() {
            unsafe {
                win32::CloseHandle(mutex);
            }
        }
        return;
    }

    win32::enable_debug_privilege();
    app::run(start_minimized, wm_show_self, just_updated, update_failed);

    if !mutex.is_null() {
        unsafe {
            win32::CloseHandle(mutex);
        }
    }
}
