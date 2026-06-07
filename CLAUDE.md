# 梦幻西游工具箱（mhxy）

> 变更记录 (Changelog)
> - 2026-06-06 21:01:45 — 首次生成代码图谱（init-architect）

## 项目愿景

梦幻西游（mhxy）桌面辅助工具箱，为玩家提供抓鬼坐标定位、打坐计时、技能冷却监控等实用功能。核心特性包括：

- **抓鬼定位**：通过 OCR 自动识别游戏截图中的坐标与地图名，计算真坐标搜索范围并推荐搜索象限，在地图上可视化标注。
- **打坐计时**：内置 3 分钟倒计时器，支持 F8 全局热键触发。
- **多按键冷却计时器**（`timer.py`）：独立应用，可配置多个热键各自独立的悬浮倒计时窗口。
- **区域截图**：全屏半透明遮罩 + 拖拽选区，截图后自动 OCR 识别坐标。
- **双主题 UI**：暗色（墨夜金丝）/ 亮色（宣纸洒金），系统托盘常驻。

## 技术栈

| 层次 | 技术 |
|------|------|
| 语言 | Python 3.13+ |
| 桌面框架 | pywebview（WebView2 后端） |
| OCR | winocr（Windows 系统OCR，零CPU） + RapidOCR（备选） |
| 截图 | Pillow ImageGrab + Tkinter 区域选择 |
| 热键 | keyboard 库 + Windows WH_KEYBOARD_LL 低级钩子 |
| 系统托盘 | pystray |
| UI | HTML/CSS/JS（原生，无框架），Canvas 地图绘制 |
| 构建打包 | PyInstaller |
| 包管理 | uv（pyproject.toml） |
| 测试 | pytest |
| 规划中 | Tauri + Rust 迁移（.worktrees/tauri-migration） |

## 架构总览

```mermaid
graph TD
    A["mhxy-toolbox (根)"] --> B["Python 后端"]
    A --> C["UI 前端 (ui/)"]
    A --> D["数据 (data/)"]
    A --> E["测试 (tests/)"]
    A --> F["脚本 (scripts/)"]
    A --> G["文档 (docs/)"]

    B --> B1["main.py 入口"]
    B --> B2["api.py JS API 层"]
    B --> B3["ghost.py 抓鬼算法"]
    B --> B4["ocr.py OCR 识别"]
    B --> B5["screenshot.py 截图"]
    B --> B6["hotkey.py 底层热键"]
    B --> B7["config.py 配置管理"]
    B --> B8["timer.py 冷却计时器(独立应用)"]

    C --> C1["index.html 主界面"]
    C --> C2["ghost.js 抓鬼交互"]
    C --> C3["app.js 主逻辑"]
    C --> C4["api-bridge.js Tauri/pywebview 适配"]
    C --> C5["theme.css 双主题"]

    D --> D1["maps.json 地图元数据"]
    D --> D2["maps/ 地图图片 (20张)"]

    click C "./ui/CLAUDE.md" "查看 UI 模块文档"
    click D "./data/CLAUDE.md" "查看 data 模块文档"
    click E "./tests/CLAUDE.md" "查看 tests 模块文档"
```

## 模块索引

| 模块 | 路径 | 职责 | 入口文件 |
|------|------|------|---------|
| **UI 前端** | `ui/` | HTML/CSS/JS 主界面，抓鬼地图 Canvas 绘制，打坐计时器，主题切换 | `ui/index.html` |
| **抓鬼算法** | `ghost.py` | 小鬼/大鬼坐标偏差计算，象限推荐，地图元数据懒加载 | `ghost.py` |
| **OCR 识别** | `ocr.py` | 双引擎 OCR（winocr + RapidOCR），坐标/地图名/鬼序号提取 | `ocr.py` |
| **截图** | `screenshot.py` | 区域截图（Tkinter 遮罩 + 拖拽选区），剪贴板图片读取 | `screenshot.py` |
| **API 暴露层** | `api.py` | pywebview JS API，桥接前端与后端各模块 | `api.py` |
| **热键** | `hotkey.py` | Windows WH_KEYBOARD_LL 低级键盘钩子（管理员权限） | `hotkey.py` |
| **配置** | `config.py` | JSON 配置文件读写（主题、窗口位置） | `config.py` |
| **冷却计时器** | `timer.py` | 独立应用：多按键冷却倒计时悬浮窗，config.ini 配置 | `timer.py` |
| **数据** | `data/` | 地图元数据 JSON + 20 张地图图片 | `data/maps.json` |
| **测试** | `tests/` | pytest 测试：抓鬼算法 + OCR 解析 | `tests/test_ghost.py` |
| **脚本** | `scripts/` | 辅助脚本（地图图片下载） | `scripts/download_maps.py` |
| **文档** | `docs/` | 设计文档、迁移计划 | `docs/superpowers/` |

## 项目结构概览

```
mhxy/
├── main.py              # 工具箱主入口（pywebview 窗口 + 系统托盘）
├── api.py               # pywebview JS API 暴露层（ToolboxApi 类）
├── ghost.py             # 抓鬼算法（坐标计算、象限推荐、地图加载）
├── ocr.py               # OCR 识别（winocr/RapidOCR 双引擎）
├── screenshot.py        # 区域截图 + 剪贴板读取
├── hotkey.py            # Windows 低级键盘钩子
├── config.py            # JSON 配置管理
├── timer.py             # 独立冷却计时器应用（多窗口）
├── pyproject.toml       # 项目依赖（uv 管理）
├── theme.json           # 当前主题设置
├── icon.ico             # 应用图标
│
├── ui/                  # 前端界面
│   ├── index.html       # 主界面（顶栏 + 侧栏 + 内容区）
│   ├── preview.html     # 配色方案预览页
│   ├── settings.html    # 冷却计时器热键配置页
│   ├── timer_old.html   # 旧版计时器页面
│   ├── css/
│   │   └── theme.css    # 双主题 CSS 变量（暗色/亮色）
│   └── js/
│       ├── app.js       # 主界面逻辑（页面切换、计时器、主题）
│       ├── ghost.js     # 抓鬼页面（Canvas 地图绘制、坐标交互）
│       └── api-bridge.js # Tauri/pywebview API 适配层
│
├── data/
│   ├── maps.json        # 地图元数据（小鬼11张 + 大鬼9张）
│   └── maps/            # 地图图片（20 张 JPG/PNG）
│
├── tests/
│   ├── __init__.py
│   ├── test_ghost.py    # 抓鬼算法测试（11 个用例）
│   └── test_ocr.py      # OCR 解析测试（9 个用例）
│
├── scripts/
│   └── download_maps.py # 叶子猪 CDN 地图下载脚本
│
├── docs/
│   └── superpowers/     # 设计文档、迁移计划
│
└── .worktrees/          # Git worktree（tauri-migration 分支）
```

## 运行与开发

### 环境准备

```bash
# 使用 uv 安装依赖
uv sync

# 运行工具箱（需要管理员权限）
uv run python main.py

# 运行独立冷却计时器
uv run python timer.py
```

### 构建打包

```bash
# 使用 PyInstaller 打包
uv run pyinstaller main.py --name mhxy-toolbox --noconsole --onefile
```

### 测试

```bash
uv run pytest tests/ -v
```

## 测试策略

- **单元测试**：`tests/test_ghost.py`（11 个用例，覆盖坐标计算、边界裁剪、象限推荐）、`tests/test_ocr.py`（9 个用例，覆盖坐标提取、中文逗号、预处理等）
- **测试框架**：pytest + unittest.mock
- **测试覆盖**：抓鬼算法和 OCR 文本解析覆盖较好，截图/热键/UI 层暂无自动化测试

## 编码规范

- Python 代码使用类型注解（`from __future__ import annotations`）
- 文件顶部有模块级 docstring
- 函数有 docstring 说明参数和返回值
- 懒加载模式用于重量级依赖（OCR 引擎、地图数据）
- UI 使用 CSS 变量实现主题切换，JS 不使用框架，原生 DOM 操作
- 前端已预留 Tauri 适配层（`api-bridge.js`），通过 `window.__TAURI__` 检测运行环境

## AI 使用指引

- **修改抓鬼算法**：编辑 `ghost.py`，核心函数 `calculate_range()`、`recommend_quadrant()`、`small_ghost_true_range()`、`big_ghost_true_range()`
- **修改 OCR 逻辑**：编辑 `ocr.py`，双引擎切换在 `ocr_image_full()` 中，文本解析在 `extract_coords_from_text()`、`extract_map_id_from_text()`、`extract_ghost_index()`
- **修改 UI 界面**：编辑 `ui/index.html`（结构）、`ui/css/theme.css`（主题变量）、`ui/js/app.js`（主逻辑）、`ui/js/ghost.js`（抓鬼地图）
- **添加新地图**：在 `data/maps.json` 中添加条目，将地图图片放入 `data/maps/`
- **新增功能页面**：在 `ui/index.html` 的 `.sidebar` 和 `.content` 中添加对应条目，在 `ui/js/app.js` 的 `switchPage()` 中处理切换
- **修改 API 接口**：Python 端编辑 `api.py`（`ToolboxApi` 类），前端在 `ui/index.html` 的 `pywebview.api` 对象和 `ui/js/api-bridge.js` 中同步添加
