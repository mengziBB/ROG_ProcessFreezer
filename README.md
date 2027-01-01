# ROG 掌机进程冻结工具（ROG Process Freezer）

一款面向 **ROG 掌机 / Windows 掌机** 的轻量后台进程冻结小工具：一键挂起占 GPU / CPU 的进程，把性能让给正在玩的游戏；随时点击或按热键恢复，不丢数据、不杀进程。

基于系统自带 .NET Framework 4.x 编译，**单文件绿色运行**，无需安装任何运行库。

![界面截图](docs/screenshot.png)

---

## 它解决什么问题

掌机性能有限，后台常驻的启动器、浏览器、更新器等进程会悄悄占用 GPU / CPU。
本工具把选定进程**挂起（Suspend）**而不是结束，释放资源的同时保留现场，游戏结束后一条命令即可全部恢复。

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
- **点击卡片 = 冻结该进程**：其窗口会被最小化，进程被挂起，卡片变成橙红暖色并显示 `⏸ [已暂停]`、GPU/CPU 归零。
- **再次点击已冻结的卡片 = 恢复运行**，窗口还原到前台。
- 空槽位显示为淡色 “—”，不可点击。

### 全局热键（默认 `Ctrl + Shift + F11`）

- 在任何界面（包括窗口隐藏到托盘时）按下热键，会自动挑选当前 **占用最高的活动进程** 并冻结：
  - 排序为 GPU（默认）或进程名字时，按 GPU 占用选；
  - 排序为 CPU 时，按 CPU 占用选。
- **连续按 = 连续冻结**下一个最高占用进程；热键只冻结、绝不自动解冻。
- 热键保存于程序同目录的 `hotkey.cfg`（UTF-8 纯文本，可手动编辑或删除以恢复默认）。

### 托盘与退出

| 操作 | 行为 |
| --- | --- |
| 点击窗口右上角 **X** | 仅隐藏到系统托盘，**不会解冻**任何已冻结进程，热键继续待命。 |
| **左键点击托盘图标** | 重新显示主窗口并立即刷新进程列表。 |
| **右键托盘图标** | 菜单：显示主窗口 / **开机自启动（勾选开关）** / 全部恢复运行（手动） / 彻底退出程序。 |
| **开机自启动** | 勾选后在 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` 写入启动项，登录 Windows 后自动以 `--minimized` 静默启动到托盘；取消勾选即移除。菜单勾选状态与实际注册表状态一致。 |
| **彻底退出程序** | 先**同步恢复所有已冻结进程**，再注销热键、释放托盘图标并退出。 |
| 系统关机 / 注销 / 任务管理器结束 | 同样会先自动恢复所有已冻结进程，避免进程“僵死”。 |

> 提示：关闭窗口只是休眠到托盘，想完全退出请使用托盘右键菜单里的 **彻底退出程序**。

---

## 安全与注意事项

- 程序启动时会请求管理员权限（UAC 提权），否则无法挂起部分受保护进程；若拒绝提权请重新以管理员身份运行。
- 程序内置白名单，**不会冻结** 系统关键进程（`System`、`csrss`、`lsass`、`services`、`explorer`、`dwm`、`svchost` 等）以及自身。
- 冻结只是挂起，不会结束进程、不会丢失未保存数据；被冻结的进程不响应键鼠属于正常现象，点击卡片或“全部恢复”即可解冻。
- 请勿冻结正在使用的前台程序或游戏本身；如果误冻结了某个程序，在列表顶部找到它并点击恢复即可。
- 仅支持 **Windows 10 / 11 x64**（依赖 `ntdll` 的 `NtSuspendProcess` / `NtResumeProcess`）。

---

## 直接使用

1. 下载 `ROG_ProcessFreezer-v3.exe`（或从 Releases 下载压缩包）。
2. 双击运行，同意管理员权限提示。
3. 选择要冻结的进程卡片，或直接按 `Ctrl + Shift + F11`。

首次以管理员身份运行后若弹出 UAC，属正常现象。

---

## 从源码编译

项目使用 .NET Framework 4.x 自带的 C# 5 编译器，无需 Visual Studio：

```bat
"%SystemRoot%\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /codepage:65001 /target:winexe /optimize+ /win32icon:"ROG_ProcessFreezer-v3.ico" /out:"ROG_ProcessFreezer-v3.exe" "ROG_ProcessFreezer-v3.cs"
```

也可以直接双击 `Build_ROG_Freezer-v3.bat` 一键编译并启动。

PowerShell 7：

```pwsh
& "$env:SystemRoot\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /codepage:65001 /target:winexe /optimize+ /win32icon:.\ROG_ProcessFreezer-v3.ico /out:.\ROG_ProcessFreezer-v3.exe .\ROG_ProcessFreezer-v3.cs
```

---

## 目录结构

```
ROG_ProcessFreezer-v3.cs      完整源码（C# 5 / WinForms，UTF-8 无 BOM）
ROG_ProcessFreezer-v3.ico     应用图标（取自系统 shell32.dll）
ROG_ProcessFreezer-v3.exe     编译好的可执行文件
Build_ROG_Freezer-v3.bat      一键编译脚本
docs/screenshot.png           界面截图
```

---

## Rust 重构版（`Rust重构版/`）

同一套界面的 **零外部依赖 Rust 重写版**（纯 Win32 + GDI+ + PDH FFI，不依赖 .NET），功能与 C# v3 对齐，并包含以下改进：

- **更完整的窗口枚举**：除顶层可见窗口外，按线程枚举进程的弹窗/工具窗口，冻结前统一最小化、恢复时统一还原。
- **热键防抖**：250ms 冷却 + 冻结成功后从候选列表移除目标，连续按不会重复命中同一进程。
- **键盘可访问**：`Tab / Shift+Tab` 切换焦点（带白色焦点环），`Space / Enter` 触发当前控件。
- **鼠标捕获**：按下后移出窗口不会卡在按下态，捕获丢失自动回弹。
- **最小化恢复立即刷新**：恢复窗口时立刻重新采样，不再等待 2.5s 定时器。
- **关机/注销回收更准确**：`WM_QUERYENDSESSION` 不误解冻，仅在 `WM_ENDSESSION` 确认结束时同步恢复全部已冻结进程。
- **统一图标**：`app.rc` + `build.rs` 用 Windows SDK 的 `rc.exe` 将 `ROG_ProcessFreezer-v3.ico` 嵌入 exe；窗口与托盘图标也使用同一图标。

构建（需 Rust MSVC 工具链 + PowerShell 7）：

```pwsh
cd .\Rust重构版
.\build.ps1
```

产物为 `Rust重构版\ROG_ProcessFreezer-rs.exe`，详细说明见 [`Rust重构版/README.md`](Rust重构版/README.md)。

---

## 技术说明

- 挂起 / 恢复：`ntdll.dll` 的 `NtSuspendProcess` / `NtResumeProcess`，需 `PROCESS_SUSPEND_RESUME` 权限。
- GPU 占用：性能计数器 `GPU Engine` → `Utilization Percentage`（取 3D 与 Compute 引擎）。
- CPU 占用：`Process.TotalProcessorTime` 差值按核心数归一化。
- 全局热键：`RegisterHotKey`（带 `MOD_NOREPEAT`）。
- 单实例：命名互斥量；重复启动会唤起已有窗口。
- 界面：完全自绘的毛玻璃胶囊风格（GDI+），包含按压回弹、悬停提亮与透明的深空渐变背景。

---

## 许可证

[MIT](LICENSE)
