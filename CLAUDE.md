# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

> 变更记录 (Changelog)
> - 2026-06-07 13:50 — 全面重写：反映 Tauri + Rust 迁移后的真实架构（init-architect）
> - 2026-06-06 21:01 — 首次生成代码图谱（init-architect）

## 项目愿景

梦幻西游（mhxy）桌面辅助工具箱，为玩家提供抓鬼坐标定位、打坐计时、技能冷却监控等实用功能。

- **抓鬼定位**：截图 → OCR 识别坐标与地图名 → 计算真坐标搜索范围 → 推荐搜索象限 → Canvas 地图可视化标注
- **打坐计时**：内置 3 分钟倒计时器，F8 全局热键触发（Win32 WH_KEYBOARD_LL 钩子）
- **区域截图**：Win32 GDI 截取游戏窗口，裁剪右面板后 OCR 识别
- **双主题 UI**：暗色（墨夜金丝）/ 亮色（宣纸洒金），系统托盘常驻

## 技术栈

| 层次 | 技术 |
|------|------|
| 桌面框架 | **Tauri v2**（Rust 后端 + WebView2 前端） |
| 后端语言 | Rust 2021 edition |
| OCR 引擎 | 百度云 OCR（优先）→ 腾讯云 OCR → 本地 WinRT OCR（三级降级） |
| 截图 | Win32 GDI（`BitBlt`、`GetDIBits`）+ 剪贴板 `CF_DIB` |
| 热键 | Win32 `WH_KEYBOARD_LL` 低级键盘钩子（管理员权限） |
| 系统托盘 | Tauri 内置 `tray-icon` feature |
| 前端 | HTML/CSS/JS（原生，无框架），Canvas 地图绘制 |
| 前后端通信 | Tauri `invoke` + Tauri Events |
| 构建 | `cargo` / `cargo tauri dev` / `cargo tauri build` |
| 数据格式 | JSON（serde/serde_json） |

## 架构总览

```
┌──────────────────────────────────────────────────────────────────┐
│  前端 (ui/)                                                      │
│  index.html ← app.js (主逻辑/计时器/主题)                        │
│             ← ghost.js (抓鬼地图 Canvas)                          │
│             ← api-bridge.js (Tauri/pywebview 双环境适配)          │
│             ← theme.css (CSS 变量双主题)                          │
└────────────────────────┬─────────────────────────────────────────┘
                         │ Tauri invoke / Event
┌────────────────────────▼─────────────────────────────────────────┐
│  commands.rs — 13 个 Tauri Command 处理器                        │
│  get_maps | calculate_range | take_screenshot | ocr_from_*       │
│  crop_and_ocr | set_theme | set_always_on_top | ...              │
└───┬──────────┬──────────┬──────────┬──────────┬─────────────────┘
    │          │          │          │          │
 ghost.rs   ocr.rs   screenshot  config   hotkey.rs
 (算法)     (本地OCR)   .rs       .rs      (F8钩子)
    │          │        (GDI截图)  (JSON配置) (Win32 Hook)
    │     ┌────┴────┐
    │  baidu_ocr  tencent_ocr
    │  .rs        .rs
    │  (百度云)    (腾讯云)
    ▼
 data/maps.json + data/maps/*.jpg
```

## 运行与开发

```bash
# 开发模式（热重载前端）
cd src-tauri && cargo tauri dev

# 构建发布版
cd src-tauri && cargo tauri build

# 运行测试（Rust 内联测试）
cd src-tauri && cargo test

# 运行旧 Python 测试（legacy，测试已迁移的算法逻辑）
uv run pytest tests/ -v
```

> **注意**：应用启动时需要**管理员权限**（用于全局热键钩子）。`main.rs` 会自动检测并以 UAC 提权重启。

## 核心数据流

### 截图 + OCR 流水线（`take_screenshot` command）

1. `screenshot::capture_game_window()` — 枚举窗口找到"梦幻西游 ONLINE"，GDI 截图
2. 裁剪右侧 1/4 面板（抓鬼任务文字所在区域）
3. OCR 引擎降级链：**百度云 OCR** → **腾讯云 OCR** → **本地 WinRT OCR**
4. 每个引擎调用 `ocr::extract_coords_from_text()` 解析坐标（先校验抓鬼关键词）
5. 返回 `{ x, y, map_id, ghost_index }` 给前端

### F8 热键流

1. `hotkey.rs` Win32 钩子检测 F8 → 发射 Tauri Event `"hotkey-f8"`
2. `api-bridge.js` 监听事件 → 调用 `app.js::toggleTimer()`

### 前端 Canvas 绘制（`ghost.js::drawMap`）

多层绘制：地图背景 → 网格 → 搜索范围红框 → 推荐区域黄虚线 → 高概率白点 → 假坐标金点 → 坐标标签。Y 轴翻转适配游戏坐标系。

## 模块详解

### `src-tauri/src/ghost.rs` — 抓鬼算法（纯逻辑，无 I/O）

核心函数：
- `small_ghost_true_range(fx, fy, map_id)` → [fx±50, fy±50]
- `big_ghost_true_range(fx, fy, map_id)` → [fx-50, fy-50] ~ [fx, fy]（大鬼假坐标 ≥ 真坐标）
- `recommend_quadrant(map_id, fx, fy)` — 规则引擎：五庄/普陀或坐标≤50→左下，≥150→右上，x>y→右下，x<y→左上
- `calculate_range(map_id, fx, fy, ghost_type)` — 主入口
- `load_maps()` — `LazyLock` + `include_str!` 编译时嵌入 `data/maps.json`

### `src-tauri/src/ocr.rs` — 本地 OCR + 文本解析

- `ocr_image_bytes(data)` — WinRT `OcrEngine` 系统级 OCR
- `ocr_image_full(img)` — 完整流水线：缩放 → 原图 OCR → 预处理(灰度+对比度+二值化) → 重试
- `extract_coords_from_text(text)` — 7 种正则模式匹配坐标（括号/逗号/点分隔等）
- `is_ghost_task_text(text)` — 校验抓鬼关键词
- `extract_map_id_from_text(text)` — 精确匹配 → 模糊匹配（≥70% 字符命中率）
- `MAP_NAME_TABLE` — 中文地图名/简称 → ID 映射表

### `src-tauri/src/baidu_ocr.rs` / `tencent_ocr.rs` — 云 OCR

- 百度：OAuth2 client_credentials + 高精度版 OCR API
- 腾讯：TC3-HMAC-SHA256 签名链 + GeneralBasicOCR API
- 两者都复用 `ocr::extract_coords_from_text()` 和 `extract_map_id_from_text()` 做文本解析

### `src-tauri/src/screenshot.rs` — Win32 截图

- `capture_fullscreen()` / `capture_region()` — GDI `BitBlt` + BGRA→RGBA 转换
- `read_clipboard_image()` — Win32 剪贴板 `CF_DIB` 解析
- `find_game_window()` — `EnumWindows` 回调查找"梦幻西游 ONLINE"窗口
- `capture_game_window()` — 指定 HWND 截图

### `src-tauri/src/commands.rs` — Tauri Command 层

13 个命令处理器，是前后端的唯一接口。关键命令：
- `take_screenshot` (async) — 最复杂：找游戏窗口 → 截图 → 裁剪 → OCR 降级链
- `crop_and_ocr(x1,y1,x2,y2)` — 区域截图 + OCR
- `get_map_image(app, map_id)` — 多路径搜索地图图片（exe 目录 → 开发模式 → cwd → Tauri resource）

### `src-tauri/src/hotkey.rs` — 全局热键

独立线程 + 消息循环 + `SetWindowsHookExW(WH_KEYBOARD_LL)`。F8 按下时发射 Tauri event。

### `src-tauri/src/tray.rs` — 系统托盘

"显示"和"退出"菜单项，左键点击恢复窗口。

### `src-tauri/src/config.rs` — 配置持久化

`AppConfig` 结构体（theme/window_pos/always_on_top），兼容旧 Python 版 `config.json` 格式。

### `src-tauri/src/main.rs` — 入口

管理员权限检测 + UAC `ShellExecuteW("runas")` 自动提权 → 调用 `mhxy_toolbox_lib::run()`。

## 前端模块

### `ui/js/api-bridge.js` — 双环境适配

检测 `window.__TAURI__` 决定走 Tauri invoke 还是 pywebview.api（已废弃但保留兼容）。所有返回值 `JSON.stringify()` 包装以兼容旧解析逻辑。监听 `"hotkey-f8"` 事件。

### `ui/js/app.js` — 主界面逻辑

页面切换（6 个 tab：日常/夜叉/跑环/封妖/抓鬼/账号，仅抓鬼已实现）、打坐计时器、在线时长、置顶、主题切换。

### `ui/js/ghost.js` — 抓鬼页面（~778 行）

动态注入 HTML/CSS → Canvas 多层绘制 → 截图/粘贴/调试按钮 → OCR 结果自动填充坐标并定位。`Ctrl+V` 粘贴剪贴板图片自动 OCR。

### `ui/css/theme.css` — 双主题

`:root` 暗色 / `.light` 亮色，~30 个 CSS 变量。

## 数据

`data/maps.json`：小鬼 11 张 + 大鬼 9 张地图元数据（id/name/maxX/maxY/file）。编译时通过 `include_str!` 嵌入 Rust 二进制。`data/maps/*.jpg`：20 张地图图片，运行时通过 Tauri resources 加载。

## 测试

- **Rust 内联测试**：`ghost.rs`（7 个）和 `ocr.rs`（3 个）内有 `#[cfg(test)]` 模块
- **Legacy Python 测试**：`tests/test_ghost.py`（11 个）和 `tests/test_ocr.py`（9 个），测试已迁移的算法逻辑

## 编码约定

- Rust 后端：模块化组织，每个 `.rs` 文件一个职责域
- 懒加载：`LazyLock` 用于地图数据和百度 OCR token 缓存
- 前端原生 JS：无框架，DOM 操作，CSS 变量主题
- `api-bridge.js` 是前后端契约的唯一维护点——新增后端命令必须同步更新 bridge

## AI 使用指引

- **修改抓鬼算法**：编辑 `src-tauri/src/ghost.rs`，核心函数 `calculate_range` / `recommend_quadrant` / `small_ghost_true_range` / `big_ghost_true_range`
- **修改 OCR 逻辑**：编辑 `src-tauri/src/ocr.rs`（本地 OCR + 文本解析）、`baidu_ocr.rs`（百度云）、`tencent_ocr.rs`（腾讯云）
- **修改 UI**：`ui/index.html`（结构）、`ui/css/theme.css`（主题）、`ui/js/app.js`（主逻辑）、`ui/js/ghost.js`（抓鬼地图）
- **添加新地图**：在 `data/maps.json` 中添加条目，图片放入 `data/maps/`
- **新增后端命令**：在 `commands.rs` 添加 `#[tauri::command]` 函数，在 `lib.rs` 的 `invoke_handler` 宏中注册，在 `api-bridge.js` 的 `bridge` 对象中添加对应方法
- **新增功能页面**：在 `ui/index.html` 的 `.sidebar` 和 `.content` 中添加条目，在 `app.js` 的 `switchPage()` 中处理切换
- **云 OCR 密钥**：百度 API Key/Secret 在 `baidu_ocr.rs`，腾讯 SecretId/SecretKey 在 `tencent_ocr.rs`
