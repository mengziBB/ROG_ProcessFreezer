# ROG 掌机进程冻结工具（ROG Process Freezer）

面向 **ROG 掌机 / Windows 掌机** 的轻量后台进程冻结工具：一键挂起占 GPU / CPU 的进程，把性能让给正在玩的游戏；随时点击或按热键恢复，不丢数据、不杀进程。

> **当前主版本已由 Rust 完全重构**：零外部 Crate 依赖，纯 Win32 + GDI+ + PDH 原生实现，单文件绿色运行，无需 .NET、无需安装任何运行库。界面与交互保持「青春毛玻璃胶囊」风格。
> 旧版 C#（.NET Framework 4.x WinForms）实现仍保留在仓库中作为历史版本，见文末说明。

![界面截图](docs/screenshot.png)

---

## 它解决什么问题

掌机性能有限，后台常驻的启动器、浏览器、更新器等进程会悄悄占用 GPU / CPU。
本工具把选定进程**挂起（Suspend）**而不是结束，释放资源的同时保留现场，游戏结束后一键即可全部恢复。

---

## 下载与运行

1. 打开 [Releases](https://github.com/mengziBB/ROG_ProcessFreezer/releases/latest)，下载最新版 `ROG_ProcessFreezer-rs-*.zip` 并解压。
2. 运行其中的 `ROG_ProcessFreezer-rs.exe`（也可直接使用仓库内 `Rust重构版/ROG_ProcessFreezer-rs.exe`）。
3. 首次启动会弹出 UAC 管理员提权提示（挂起受保护进程需要管理员权限），点击“是”即可。
4. 选择要冻结的进程卡片，或直接按 `Ctrl + Shift + F11`。

系统要求：Windows 10 / 11 x64。

---

## 操作说明

### 顶部胶囊按钮

| 按钮 | 作用 |
| --- | --- |
| **任务视图** | 打开 Windows 任务视图（等同 `Win + Tab`），方便快速切换窗口。 |
| **全部恢复** | 一键恢复当前所有已冻结的进程并还原它们的窗口。这是唯一的“主操作”按钮。 |
| **快捷键按钮**（默认 `Ctrl+Shift+F11`） | 点击后进入录制状态（按钮变为橙红渐变并显示“请按下组合键…”），按下新的组合键即保存到同目录 `hotkey.cfg`；按 `Esc` 取消。若新热键已被其它程序占用会自动还原旧热键。 |
| **置顶** 开关 | 打开后窗口始终保持在最前，方便在游戏画面上方操作。 |

### 排序表头

- 点击 **进程名字 / GPU / CPU** 胶囊可切换排序依据，再次点击切换升序 / 降序（箭头 ▼ ▲ 提示）。
- 选中的排序列以蓝紫渐变描边高亮；已冻结的进程始终排在最上方。
- 默认按 **GPU 占用降序** 排列。

### 进程卡片

- 列表固定显示 5 个最大占用（或已冻结）的进程，每 2.5 秒自动刷新一次。
- **点击卡片 = 冻结该进程**：它的所有可见窗口（含该进程的弹窗 / 工具窗）会被最小化，进程被挂起，卡片变成橙红暖色并显示 `⏸ [已暂停]`、GPU/CPU 归零。
- **再次点击已冻结的卡片 = 恢复运行**，窗口还原到前台。
- 空槽位显示为淡色 “—”，不可点击。

### 键盘操作

- `Tab` / `Shift + Tab`：在所有可用按钮、表头、进程卡片之间循环切换焦点（带白色焦点环）。
- `Space` / `Enter`：触发当前焦点控件（冻结 / 恢复 / 切换排序等）。
- 录制热键时 `Tab` 不参与焦点切换，避免误操作。

### 全局热键（默认 `Ctrl + Shift + F11`）

- 在任何界面（包括窗口隐藏到托盘时）按下热键，会自动挑选当前 **占用最高的活动进程** 并冻结：
  - 排序为 GPU（默认）或进程名字时，按 GPU 占用选；
  - 排序为 CPU 时，按 CPU 占用选。
- **连续按 = 连续冻结**下一个最高占用进程；热键只冻结、绝不自动解冻。
- 内置 250ms 防抖冷却，并会在冻结成功后把该进程从候选列表移除，快速连按不会重复命中同一进程。
- 热键保存于程序同目录的 `hotkey.cfg`（UTF-8 纯文本，可手动编辑或删除以恢复默认）。

### 托盘与退出

| 操作 | 行为 |
| --- | --- |
| 点击窗口右上角 **X** | 仅隐藏到系统托盘，**不会解冻**任何已冻结进程，热键继续待命。 |
| **左键点击托盘图标** | 重新显示主窗口并立即刷新进程列表。 |
| **右键托盘图标** | 菜单：显示主窗口 / **开机自启动（勾选开关）** / 全部恢复运行（手动） / 彻底退出程序。 |
| **开机自启动** | 勾选后在 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` 写入启动项（值名 `ROG_ProcessFreezer-rs`），登录 Windows 后自动以 `--minimized` 静默启动到托盘；取消勾选即移除。菜单勾选状态与实际注册表状态一致。 |
| **彻底退出程序** | 先**同步恢复所有已冻结进程**，再注销热键、释放托盘图标并退出。 |
| 系统关机 / 注销 | 在 `WM_QUERYENDSESSION` 询问阶段不误解冻；仅当 `WM_ENDSESSION` 确认会话结束时同步恢复所有已冻结进程，避免进程“僵死”。 |

> 提示：关闭窗口只是休眠到托盘，想完全退出请使用托盘右键菜单里的 **彻底退出程序**。

---

## Rust 重构版特性

- **零外部依赖**：不使用任何第三方或系统包装 Crate，只用标准库 `extern "system"` 直接调用 Win32 / ntdll / GDI+ / PDH / Advapi32 / Shell32，`cargo build --release` 即可离线编译。
- **不与游戏争抢 GPU**：无 Direct3D / OpenGL / Vulkan 渲染，纯 GDI+ 位图绘制。
- **原生 PDH 批量查询**：使用 `\GPU Engine(*)\Utilization Percentage` 一次查询所有实例，比逐实例查询开销更低。
- **极低静态占用**：`opt-level = "z"`、`lto = true`、`strip = true`，exe 约 400 KB；CPU 占用采样使用 `NtQuerySystemInformation(5)` 系统调用批量获取，GPU 实例名在 UTF-16 缓冲区内直接匹配；2.5 秒刷新靠 `sleep` 调度，后台时停止界面重绘并关闭 PDH 查询句柄。
- **统一图标**：`app.rc` + `build.rs` 在构建时调用 Windows SDK 的 `rc.exe` 把 `ROG_ProcessFreezer-v3.ico` 嵌入 exe；窗口与托盘图标也使用同一图标。
- **更完整的窗口管理**：冻结前同时枚举顶层窗口与线程窗口，恢复时统一还原。
- **交互细节**：热键防抖、键盘焦点环、鼠标捕获回弹、最小化恢复立即刷新、精准的关机/注销恢复时机。
- **检查更新**：启动时及每 6 小时按 24h 冷却策略从 GitHub Releases 检查新版本（API 遇到 403/429 记录限流冷却并自动降级解析 release 页面 / Atom / expanded_assets，不消耗 API 配额）；弹窗展示更新说明，支持“立即更新 / 跳过此版本 / 浏览器打开 / 稍后再说”；下载强制 HTTPS + SHA-256 校验，显示进度条并可取消，完成后“立即安装”一键替换旧版并重启，无需手动下载解压；窗口藏在托盘时则推送托盘通知。
- **与旧版 C# 数据兼容**：热键配置 `hotkey.cfg` 格式一致，可平滑迁移。

---

## 安全与注意事项

- 程序启动时会请求管理员权限（UAC 提权），否则无法挂起部分受保护进程；若拒绝提权请重新以管理员身份运行。
- 程序内置白名单，**不会冻结** 系统关键进程（`System`、`csrss`、`lsass`、`services`、`explorer`、`dwm`、`svchost` 等）以及自身。
- 冻结只是挂起，不会结束进程、不会丢失未保存数据；被冻结的进程不响应键鼠属于正常现象，点击卡片或“全部恢复”即可解冻。
- 请勿冻结正在使用的前台程序或游戏本身；如果误冻结了某个程序，在列表顶部找到它并点击恢复即可。

---

## 从源码编译（Rust，当前版本）

需要 Rust 工具链（MSVC 目标 `x86_64-pc-windows-msvc`）；嵌入图标需要 Windows SDK 的 `rc.exe`（`build.rs` 会自动在 Windows Kits 目录中查找）。

在 **PowerShell 7+** 中：

```pwsh
cd .\Rust重构版
.\build.ps1
```

或直接使用 Cargo：

```pwsh
cd .\Rust重构版
cargo build --release
.\target\release\rog-process-freezer.exe
```

`build.ps1` 成功后会生成 `Rust重构版\ROG_ProcessFreezer-rs.exe`（约 390 KB）。

详细说明见 [`Rust重构版/README.md`](Rust重构版/README.md)。

---

## 目录结构

```
Rust重构版/                    Rust 重构版（当前主版本）
  ├─ src/app.rs               主窗口、自绘控件、消息循环、托盘、全局热键
  ├─ src/process.rs           CPU/GPU 采样、进程枚举、冻结/恢复
  ├─ src/theme.rs             青春毛玻璃胶囊配色与 GDI+ 绘制原语
  ├─ src/win32.rs             Win32 / ntdll / GDI+ / PDH / Advapi32 原生 FFI
  ├─ src/config.rs            热键配置、HKCU 开机自启动、提权辅助
  ├─ src/main.rs              入口：UAC 提权、单实例、唤起已有窗口
  ├─ src/update.rs            更新检查：GitHub Release 获取、版本比较
  ├─ app.rc / build.rs        图标资源与嵌入脚本
  ├─ build.ps1                一键构建脚本（输出 ROG_ProcessFreezer-rs.exe）
  ├─ ROG_ProcessFreezer-rs.exe 编译好的 Rust 可执行文件
  └─ ROG_ProcessFreezer-v3.ico 统一应用图标
docs/screenshot.png           界面截图
ROG_ProcessFreezer-v3.cs      旧版 C# 源码（历史版本，保留）
ROG_ProcessFreezer-v3.exe     旧版 C# 编译产物
ROG_ProcessFreezer-v3.ico     统一应用图标
Build_ROG_Freezer-v3.bat      旧版 C# 一键编译脚本
```

---

## 旧版（C# WinForms，保留）

仓库根目录的 `ROG_ProcessFreezer-v3.cs` 是重构前的 .NET Framework 4.x WinForms 实现，功能与 Rust 版基本一致（不含键盘焦点环、热键 250ms 防抖等后续改进），可通过 `Build_ROG_Freezer-v3.bat` 或以下命令编译：

```bat
"%SystemRoot%\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /codepage:65001 /target:winexe /optimize+ /win32icon:"ROG_ProcessFreezer-v3.ico" /out:"ROG_ProcessFreezer-v3.exe" "ROG_ProcessFreezer-v3.cs"
```

历史版本安装包可在 Releases 中的 v3.1.0 及更早标签查看。

---

## 技术说明（Rust 版）

- 挂起 / 恢复：`ntdll.dll` 的 `NtSuspendProcess` / `NtResumeProcess`，需 `PROCESS_SUSPEND_RESUME` 权限。
- 窗口枚举：顶层 `EnumWindows` + Toolhelp 线程快照配合 `EnumThreadWindows`，覆盖进程的弹层与工具窗口。
- GPU 占用：PDH `\GPU Engine(*)\Utilization Percentage`（3D 与 Compute 引擎）。
- CPU 占用：`GetProcessTimes` 内核态 + 用户态时间差，按核心数归一化；进程清单来自 `NtQuerySystemInformation(SystemProcessInformation)`。
- 全局热键：`RegisterHotKey`（带 `MOD_NOREPEAT`）。
- 单实例：命名互斥量 `ROG_ProcessFreezer_SingleInstance_Mutex`；重复启动通过广播 `ROG_ProcessFreezer_ShowExistingInstance` 唤起已有窗口。
- 提权：`ShellExecuteW(..., "runas", ...)` 以管理员身份重启并保留工作目录与 `--minimized` 参数。
- 界面：GDI+ 自绘毛玻璃胶囊，包含按压缩放回弹、悬停提亮、键盘焦点环与缓存的深空渐变柔光背景。

---

## 许可证

[MIT](LICENSE)
