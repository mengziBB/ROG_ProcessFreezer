# ROG 掌机进程冻结工具（Rust 重构版）

[原项目 ROG_ProcessFreezer](https://github.com/mengziBB/ROG_ProcessFreezer) 的 **Rust 原生重构版**。

保持与 C# v3 **100% 功能一致** 与相同的 **青春毛玻璃胶囊 UI**（深空蓝紫底 + 柔光 + 1px 渐变高光边 + 按压缩放回弹），同时改用 **零外部 Crate 依赖** 的纯 Win32 + GDI+ Flat API + PDH 实现：

- **零外部运行库 / 零第三方 Crate**：无需 `crates.io` 下载依赖，离线即可用 `cargo build --release` 编译。
- **零 GPU 渲染开销**：不引入 D3D / OpenGL / WGPU，不会与掌机前台游戏争抢显卡资源。
- **原生 PDH 通配符采样**：使用 `\GPU Engine(*)\Utilization Percentage` 一次查询替代 `.NET PerformanceCounter` 逐实例枚举，采集更快、CPU 占用更低。
- **极小体积与极限低开销**：启用 `opt-level = "z"`、`lto = true`、`strip = true`；CPU 采样改用单次 `NtQuerySystemInformation(5)` 系统调用替代 200+ 次 `OpenProcess`；PDH GPU 实例名直接在 UTF-16 切片上零分配匹配；稳态 2.5s 刷新零 `sleep`；托盘休眠时销毁全部渲染位图并关闭 PDH 句柄、调用 `K32EmptyWorkingSet` 主动归还工作集。

---

## 功能特性

- **顶部悬浮胶囊栏**：
  - `任务视图`：发送 `Win + Tab` 快速切换窗口。
  - `全部恢复`：一键恢复所有已冻结进程并还原其窗口。
  - **全局热键按钮**（默认 `Ctrl+Shift+F11`）：点击进入录制状态（橙红渐变，按 `Esc` 取消），自动保存至同目录 `hotkey.cfg`（UTF-8 无 BOM）；占用冲突时自动回退旧热键。
  - `置顶` 开关：默认关闭，开启后窗口始终保持在最前。
- **排序表头**：点击 `进程名字` / `GPU` / `CPU` 切换排序依据与升降序（默认按 **GPU 降序**）。已冻结进程始终置顶。
- **进程卡片（固定 5 行，2.5 秒自动刷新）**：
  - 点击活动进程卡片：最小化其可见窗口并调用 `NtSuspendProcess` 挂起，卡片变为橙红暖色、GPU/CPU 归零。
  - 点击已冻结卡片：调用 `NtResumeProcess` 恢复并还原窗口到前台。
- **全局热键（只冻结、不自动解冻）**：任意界面按下热键，自动冻结当前占用最高的活动进程（按 CPU 排序时选 CPU 最高，否则选 GPU 最高）；连续按可连续冻结下一个。
- **托盘与开机自启动**：
  - 点击关闭按钮（`X`）仅隐藏到托盘，不解冻任何已冻结进程。
  - 左键点击托盘图标恢复主窗口并立即刷新。
  - 右键菜单：显示主窗口 / 开机自启动（`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`，项名 `ROG_ProcessFreezer-rs`，带 `--minimized` 静默启动）/ 全部恢复运行（手动）/ 彻底退出程序。
  - 彻底退出或系统关机/注销（`WM_QUERYENDSESSION` / `WM_ENDSESSION`）时同步恢复所有已冻结进程。
- **安全机制**：启动时自动申请管理员权限（UAC）再抢占单实例互斥锁；启用 `SeDebugPrivilege`；内置系统关键进程与自身白名单。

---

## 目录结构

```text
rog-process-freezer-rs/
├── Cargo.toml                # 零外部依赖 + release 体积优化配置
├── build.ps1                 # PowerShell 7+ 一键构建脚本
├── ROG_ProcessFreezer-v3.ico # 沿用原仓库图标
├── LICENSE                   # MIT 许可证
└── src/
    ├── main.rs               # 入口：UAC 提权、单实例互斥量 + WM_SHOW_SELF、启动主窗口
    ├── win32.rs              # Win32 / ntdll / PDH / GDI+ / Advapi32 / Shell32 原生 FFI
    ├── theme.rs              # 青春毛玻璃胶囊色板与 GDI+ 绘图原语
    ├── config.rs             # hotkey.cfg 持久化与 HKCU 开机自启动注册表
    ├── process.rs            # CPU/PDH-GPU 采样、窗口枚举、挂起/恢复、白名单
    └── app.rs                # 主窗口、自绘胶囊控件、动画、托盘菜单与全局热键
```

---

## 在 Windows 10 / 11 上编译

需要安装 Rust 工具链（MSVC 目标 `x86_64-pc-windows-msvc`）。

在 **PowerShell 7+** 中运行：

```pwsh
.\build.ps1
```

或直接使用 Cargo：

```pwsh
cargo build --release
.\target\release\rog-process-freezer.exe
```

---

## 与原版 C# v3 的差异

| 项目 | C# v3 (`ROG_ProcessFreezer-v3.cs`) | Rust 重构版 (`rog-process-freezer`) |
| --- | --- | --- |
| 依赖 | .NET Framework 4.x WinForms | 零外部 Crate，纯 Win32 + GDI+ |
| GPU 采样 | `PerformanceCounterCategory("GPU Engine")` 逐实例创建 | PDH `\GPU Engine(*)\Utilization Percentage` 通配符查询 |
| CPU 采样 | `Process.TotalProcessorTime` | `GetProcessTimes` 内核+用户时间差值 |
| 自启注册表项 | `ROG_ProcessFreezer-v3` | `ROG_ProcessFreezer-rs`（避免与原版冲突） |
| 配置文件 | 同目录 `hotkey.cfg`（完全兼容） | 同目录 `hotkey.cfg`（完全兼容） |

## 更新检查（v3.3.0 新增，v3.5.0 按 BB-fgplayer 方案重构）

沿用“GitHub Releases 作为发布与分发中心”的方案（Android 安装环节替换为 Windows exe 自替换重启）：

- **发布端规范**：`Cargo.toml` 的 `version` 使用语义化版本（如 `3.5.0`），Git tag 使用 `v3.5.0`；Release 上传独立 `ROG_ProcessFreezer-rs.exe`（应用内更新直接下载，按 `.exe` + 命名评分选择）与完整 zip；Release 说明中建议写一行 `SHA-256: <64位hex>`（客户端优先读取 GitHub API 附件 `digest`，缺失时再解析说明、网页附件或 Atom 里的 SHA-256）。
- **检查更新流程**：
  - 首选 GitHub Releases API（`Accept: application/vnd.github+json`、`User-Agent`、`X-GitHub-Api-Version`），解析 `tag_name`、`body` 更新说明（截断 4000 字）、`html_url`、`published_at` 与 `assets[]`（name / size / digest / browser_download_url）；版本号按段比较，缺失补 0。
  - **403/429 处理**：读取 `X-RateLimit-Reset` / `Retry-After` 写入 `update.cfg` 的 `api_blocked_until_ms`（无响应头默认冷却 30 分钟、至少 5 分钟），冷却期内跳过 API。
  - **自动降级到网页（不消耗 API 配额）**：请求 `releases/latest`（浏览器 UA，跟随重定向）从最终 URL 提取 tag；`releases.atom` 提取对应 `<entry>` 的更新说明 / 发布时间 / SHA-256；`releases/expanded_assets/<tag>` 解析附件直链、`&amp;` 还原、URL 解码文件名与附近片段里的 `sha256:<64hex>`；网页回退失败时合并展示 API 与网页错误。
  - **自动检查频率**：启动时检查 + 成功检查后写入 `last_check_ms`，24 小时内不重复请求；手动“检查更新”不受冷却限制；失败时把上次检查时间回拨到约 5 分钟后可重试。
  - **跳过此版本**：自动检查遇到用户点过“跳过此版本”的版本不再弹窗/推送（持久化在 `update.cfg` 的 `skipped_version`）；手动检查仍会显示。
- **更新弹窗状态机**：`Confirm`（立即更新 / 跳过此版本 / 浏览器打开 / 稍后再说，展示更新说明摘要）→ `Downloading`（显示已下载字节 / 总大小 / 百分比进度条，可“取消下载”）→ `Ready`（下载并校验完成，“立即安装” / “稍后再说”）或 `Error`（“重试” / “关闭”）。下载中或待安装状态不会重复检查或清理已下载文件。
- **下载与安全校验**：只允许 HTTPS 地址；大小上限 64MB；必须存在 64 位 SHA-256，缺失直接拒绝更新；64KB 缓冲流式写入 `%TEMP%\ROG_ProcessFreezer_updates\*.part`，约每 100ms 上报一次进度，取消/超限立即中止并删除 `.part`；下载完成后校验 MZ 头与 SHA-256（忽略大小写），通过后重命名为正式 `.exe` 进入 `Ready`。
  - 说明：Windows 版没有 Android 的 APK 签名体系与代码签名证书，因此用 HTTPS + 发布方 SHA-256（GitHub 附件 digest）替代签名一致性校验。
- **安装**：点击“立即安装”后启动临时目录里的更新引导程序并退出当前进程；引导程序等待旧进程退出 → 旧 exe 改名为 `.old` → 新版 exe 移动到原路径（跨卷则复制）→ 以 `--updated` 重启新版 → 清理备份；替换失败则重启旧版并提示“更新失败，已保留旧版本”。新版启动后窗口正中气泡显示“已更新到 vX.Y.Z”。
- 窗口藏在托盘时：后台检查发现新版本只发一次托盘气泡推送，托盘菜单顶部出现「发现新版本 vX.Y.Z · 立即更新」，点击后恢复窗口并弹出确认弹窗。
- **无新版本**：软件正中弹出大号胶囊气泡「当前已是最新版本 vX.Y.Z」，约 2.6 秒后自动消失。
- 版本号为 `Cargo.toml` 中的 `version`（当前 `3.5.0`），与 Git tag / Release 版本对应即可。

## 许可证

[MIT](LICENSE)
