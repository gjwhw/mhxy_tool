# Tauri v2 Rust 后端迁移设计

**日期**: 2026-06-04
**状态**: 待实施
**版本**: 0.1.0

## Context

梦幻工具箱当前基于 Python + pywebview，PyInstaller 打包后 238MB（zip 后 106MB）。启动慢、内存占用高、OCR 依赖链重。目标是用 Tauri v2 (Rust 后端) 替换 Python 后端，保留现有 HTML/JS 前端，Python 版本在仓库中共存维护。

预期收益：打包体积从 106MB 降到 3-8MB，启动从秒级降到毫秒级，内存占用大幅降低。

## 方案：Tauri v2 + 复用现有前端

### 项目结构

```
mhxy/                            # 同仓库共存
├── main.py, api.py, ocr.py ...  # Python 版（保持不动）
├── ui/                          # 前端（两版共享）
├── data/                        # 地图数据（两版共享）
├── icon.ico                     # 图标（共享）
├── src-tauri/                   # Tauri/Rust 后端
│   ├── Cargo.toml               # Rust 依赖
│   ├── tauri.conf.json          # Tauri 窗口/权限配置
│   ├── build.rs                 # 构建脚本（嵌入 manifest）
│   ├── capabilities/            # Tauri v2 权限声明
│   │   └── default.json
│   ├── icons/                   # Tauri 图标（从 icon.ico 生成）
│   └── src/
│       ├── main.rs              # 入口：窗口创建、托盘、热键注册
│       ├── lib.rs               # 模块声明
│       ├── commands.rs          # Tauri commands（替换 api.py）
│       ├── ghost.rs             # 抓鬼算法（移植 ghost.py，纯逻辑）
│       ├── ocr.rs               # OCR（Windows WinRT OCR API）
│       ├── screenshot.rs        # 区域截图（Win32 GDI API）
│       └── config.rs            # 配置管理（JSON 文件读写）
├── pyproject.toml               # Python 项目（不变）
└── ...
```

### 模块映射

| Python | Rust | 说明 |
|---|---|---|
| `api.py` → `ToolboxApi` class | `commands.rs` → `#[tauri::command]` 函数 | 前后端桥接 |
| `ghost.py` | `ghost.rs` | 纯算法逻辑，无外部依赖 |
| `ocr.py` | `ocr.rs` | `windows` crate 调用 WinRT `Windows.Media.Ocr` |
| `screenshot.py` | `screenshot.rs` | Win32 GDI 截图 + Tauri 窗口做选区覆盖 |
| `hotkey.py` | Tauri 插件 | `tauri-plugin-global-shortcut` |
| `main.py` (托盘) | `main.rs` | Tauri 内置系统托盘 |
| `main.py` (提权) | `main.rs` | Windows manifest `requireAdministrator` |
| `config.py` | `config.rs` | JSON 配置文件读写，兼容 Python 版格式 |

### Tauri Commands（替换 api.py 所有方法）

| Command | 功能 | 返回类型 |
|---|---|---|
| `get_maps(ghost_type)` | 返回地图列表 | `Vec<MapEntry>` |
| `calculate_range(map_id, x, y, ghost_type)` | 计算搜索范围 | `RangeResult` |
| `ocr_from_clipboard()` | 剪贴板 OCR | `Option<OcrResult>` |
| `ocr_from_base64(b64_data)` | base64 图片 OCR | `Option<OcrResult>` |
| `take_screenshot()` | 区域截图+OCR | 事件驱动 |
| `get_map_image(map_id)` | 返回地图图片 | `String` (data URL) |
| `set_always_on_top(top)` | 窗口置顶 | `()` |
| `set_theme(theme)` / `get_theme()` | 主题管理 | `String` / `()` |
| `close_window()` | 关闭窗口 | `()` |
| `minimize_to_tray()` | 最小化到托盘 | `()` |

### OCR 实现细节

- 使用 `windows` crate 调用 `Windows.Media.Ocr::OcrEngine`
- 语言: `zh-CN`（和 Python 版 winocr 底层是同一个 API）
- 图片预处理（灰度、对比度增强、二值化）用 Rust 实现
- 文本解析（坐标提取、地图名匹配、鬼序号提取）直接移植 Python 正则逻辑
- 不需要 RapidOCR 备选——WinRT API 足够可靠

### 截图实现细节

- 区域截图：Win32 `BitBlt` + `CreateCompatibleBitmap` 实现全屏截图
- 选区交互：创建一个无边框全屏 Tauri 窗口做半透明遮罩，用户拖拽选区
- 剪贴板：Win32 clipboard API 读取图片

### 前端适配

前端代码需要最小改动：
- `api.py` 的 `ToolboxApi` 方法 → Tauri 的 `invoke("command_name", {args})`
- Python 版用 `window.api.method()` 调用，Tauri 版用 `__TAURI__.invoke()` 调用
- 需要一个适配层检测运行环境，自动选择调用方式

### 配置文件兼容

- Tauri 版读写同一个 `config.json`，格式完全兼容
- `data/maps.json` 和 `data/maps/*.jpg` 共享

### Rust 依赖 (Cargo.toml)

```toml
[dependencies]
tauri = { version = "2", features = ["tray-icon"] }
tauri-plugin-global-shortcut = "2"
tauri-plugin-clipboard-manager = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
windows = { version = "0.58", features = [
    "Media_Ocr",
    "Graphics_Imaging",
    "Storage_Streams",
    "Win32_Graphics_Gdi",
    "Win32_System_DataExchange",  # clipboard
    "Win32_UI_WindowsAndMessaging",
    "Foundation",
] }
base64 = "0.22"
regex = "1"
image = "0.25"  # 图片预处理
```

### 打包与分发

- `cargo tauri build` 生成 NSIS 安装包或 MSI
- 预估体积: 3-8 MB（含 WebView2 runtime 仅首次安装时下载）
- Windows 10/11 已内置 WebView2，大多数用户无需额外安装
- 绿色版：直接分发 `target/release/mhxy-toolbox.exe`（单个文件，约 5MB）

### Python 版共存

- Python 版代码保持原样，`uv run python main.py` 正常运行
- 两个版本共享 `ui/`、`data/`、`icon.ico`
- 通过不同入口区分：Python 版 `main.py`，Rust 版 `src-tauri/`
- git 分支策略：在 master 上并行开发，或用 feature 分支

## 验证方式

1. `cargo tauri dev` 启动开发模式，验证所有 Tauri commands 正常响应
2. 测试 OCR：截图 → 识别坐标/地图/鬼序号，对比 Python 版结果
3. 测试热键：F8 在游戏中触发打坐计时器
4. 测试托盘：最小化/恢复/退出
5. `cargo tauri build` 构建安装包，在干净环境测试安装运行
6. Python 版 `uv run python main.py` 确认不受影响
