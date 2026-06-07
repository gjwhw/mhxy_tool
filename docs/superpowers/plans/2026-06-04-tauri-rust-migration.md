# Tauri v2 Rust 后端迁移实施计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 用 Tauri v2 (Rust 后端) 替换 Python 后端，复用现有 HTML/JS 前端，Python 版在仓库中共存。

**Architecture:** `src-tauri/` 目录存放 Rust 代码，通过 Tauri commands 替换 `api.py` 的所有方法。前端通过适配层自动检测运行环境，选择 `pywebview.api` 或 `__TAURI__.invoke()` 调用后端。两个版本共享 `ui/`、`data/`、`icon.ico`。

**Tech Stack:** Tauri v2, Rust, `windows` crate (WinRT OCR + Win32 GDI), `tauri-plugin-global-shortcut`, 现有 HTML/CSS/JS 前端

---

## 文件结构总览

```
src-tauri/
├── Cargo.toml                    # Rust 依赖声明
├── build.rs                      # 构建脚本（嵌入 admin manifest）
├── tauri.conf.json               # Tauri 窗口/应用配置
├── capabilities/
│   └── default.json              # Tauri v2 权限声明
├── icons/                        # Tauri 所需图标（从 icon.ico 生成）
└── src/
    ├── main.rs                   # 入口：创建 Tauri app、窗口、托盘、热键
    ├── lib.rs                    # 模块声明 + run() 函数
    ├── commands.rs               # 所有 #[tauri::command] 函数
    ├── ghost.rs                  # 抓鬼算法（移植 ghost.py）
    ├── ocr.rs                    # Windows WinRT OCR
    ├── screenshot.rs             # Win32 全屏截图 + 选区
    ├── config.rs                 # 配置文件读写
    └── tray.rs                   # 系统托盘逻辑

ui/
├── js/
│   ├── api-bridge.js             # 新增：API 适配层
│   ├── app.js                    # 修改：替换 pywebview.api 为 bridge
│   └── ghost.js                  # 修改：替换 pywebview.api 为 bridge
```

---

## Task 1: 初始化 Tauri v2 项目脚手架

**Files:**
- Create: `src-tauri/Cargo.toml`
- Create: `src-tauri/build.rs`
- Create: `src-tauri/tauri.conf.json`
- Create: `src-tauri/capabilities/default.json`
- Create: `src-tauri/src/main.rs`
- Create: `src-tauri/src/lib.rs`
- Create: `src-tauri/icons/` (从 icon.ico 生成)

- [ ] **Step 1: 用 tauri-cli 初始化项目**

```bash
cd d:/myself/temp/mhxy
cargo install tauri-cli
cargo tauri init
```

初始化时选择：
- App name: `mhxy-toolbox`
- Window title: `梦幻工具箱`
- Frontend: 使用现有 `ui/` 目录（不是 dev server）
- Dev server URL: 留空
- Frontend dist: `../ui`

- [ ] **Step 2: 配置 Cargo.toml 依赖**

编辑 `src-tauri/Cargo.toml`，添加所需依赖：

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
    "Win32_System_DataExchange",
    "Win32_UI_WindowsAndMessaging",
    "Foundation",
] }
base64 = "0.22"
regex = "1"
image = "0.25"
```

- [ ] **Step 3: 配置 tauri.conf.json**

关键配置项：

```json
{
  "app": {
    "title": "梦幻工具箱",
    "width": 420,
    "height": 700,
    "minWidth": 300,
    "minHeight": 300,
    "decorations": false,
    "alwaysOnTop": false,
    "transparent": false
  },
  "build": {
    "frontendDist": "../ui"
  },
  "bundle": {
    "active": true,
    "icon": ["icons/icon.ico"]
  }
}
```

- [ ] **Step 4: 配置 capabilities/default.json**

声明所需权限：

```json
{
  "identifier": "default",
  "description": "Default permissions",
  "windows": ["main"],
  "permissions": [
    "core:default",
    "core:window:allow-set-always-on-top",
    "core:window:allow-close",
    "core:window:allow-hide",
    "core:window:allow-show",
    "core:window:allow-set-focus",
    "global-shortcut:allow-register",
    "global-shortcut:allow-unregister",
    "clipboard-manager:allow-read-image"
  ]
}
```

- [ ] **Step 5: 生成 Tauri 图标**

```bash
cd d:/myself/temp/mhxy
cargo tauri icon icon.ico
```

这会在 `src-tauri/icons/` 下生成各种尺寸的图标。

- [ ] **Step 6: 写入最小 main.rs 和 lib.rs**

`src-tauri/src/main.rs`:

```rust
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    mhxy_toolbox_lib::run();
}
```

`src-tauri/src/lib.rs`:

```rust
mod ghost;
mod ocr;
mod screenshot;
mod config;
mod commands;
mod tray;

use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            // 注册全局热键 F8
            let app_handle = app.handle().clone();
            app_handle.plugin(tauri_plugin_global_shortcut::Builder::new().build())?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_maps,
            commands::calculate_range,
            commands::ocr_from_clipboard,
            commands::ocr_from_base64,
            commands::take_screenshot,
            commands::get_map_image,
            commands::set_always_on_top,
            commands::set_theme,
            commands::get_theme,
            commands::close_window,
            commands::minimize_to_tray,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

- [ ] **Step 7: 创建空模块占位**

每个模块先写一个空文件确保编译通过：

`src-tauri/src/ghost.rs`:
```rust
// TODO: Task 2 实现
```

`src-tauri/src/ocr.rs`:
```rust
// TODO: Task 3 实现
```

`src-tauri/src/screenshot.rs`:
```rust
// TODO: Task 4 实现
```

`src-tauri/src/config.rs`:
```rust
// TODO: Task 5 实现
```

`src-tauri/src/commands.rs`:
```rust
// TODO: Task 6 实现
```

`src-tauri/src/tray.rs`:
```rust
// TODO: Task 7 实现
```

- [ ] **Step 8: 验证编译**

```bash
cd d:/myself/temp/mhxy
cargo tauri build --debug
```

预期：编译成功，生成 debug 版可执行文件。

- [ ] **Step 9: 提交**

```bash
git add src-tauri/
git commit -m "feat(tauri): 初始化 Tauri v2 项目脚手架"
```

---

## Task 2: 移植抓鬼算法模块 (ghost.rs)

**Files:**
- Create: `src-tauri/src/ghost.rs`
- Test: `src-tauri/src/ghost.rs` (内联单元测试)

**说明：** 纯算法逻辑，移植 `ghost.py` 中的 `_load_maps`、`get_map_info`、`small_ghost_true_range`、`big_ghost_true_range`、`recommend_quadrant`、`calculate_range`、`_clamp`。

- [ ] **Step 1: 定义数据类型**

```rust
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapEntry {
    pub id: String,
    pub name: String,
    #[serde(rename = "maxX")]
    pub max_x: i32,
    #[serde(rename = "maxY")]
    pub max_y: i32,
    pub file: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct RangeResult {
    pub search: RangeRect,
    pub recommend: RangeRect,
    pub center: Point,
    pub map_info: MapEntry,
}

#[derive(Debug, Clone, Serialize)]
pub struct RangeRect {
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
}

#[derive(Debug, Clone, Serialize)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
```

- [ ] **Step 2: 实现地图数据加载**

```rust
static MAPS_DATA: LazyLock<HashMap<String, Vec<MapEntry>>> = LazyLock::new(|| {
    let json_str = include_str!("../../data/maps.json");
    let raw: HashMap<String, Vec<MapEntry>> = serde_json::from_str(json_str)
        .expect("Failed to parse maps.json");
    raw
});

pub fn load_maps() -> &'static HashMap<String, Vec<MapEntry>> {
    &MAPS_DATA
}

pub fn get_map_info(map_id: &str) -> Option<MapEntry> {
    for maps in MAPS_DATA.values() {
        for m in maps {
            if m.id == map_id {
                return Some(m.clone());
            }
        }
    }
    None
}

fn all_maps() -> HashMap<String, MapEntry> {
    let mut result = HashMap::new();
    for maps in MAPS_DATA.values() {
        for m in maps {
            result.insert(m.id.clone(), m.clone());
        }
    }
    result
}
```

- [ ] **Step 3: 实现坐标算法**

```rust
fn clamp(x1: i32, y1: i32, x2: i32, y2: i32, map_id: Option<&str>) -> (i32, i32, i32, i32) {
    let (mut x1, mut y1, mut x2, mut y2) = (x1.max(0), y1.max(0), x2.max(0), y2.max(0));
    if let Some(id) = map_id {
        if let Some(info) = get_map_info(id) {
            x1 = x1.min(info.max_x);
            x2 = x2.min(info.max_x);
            y1 = y1.min(info.max_y);
            y2 = y2.min(info.max_y);
        }
    }
    (x1, y1, x2, y2)
}

pub fn small_ghost_true_range(fake_x: i32, fake_y: i32, map_id: Option<&str>) -> (i32, i32, i32, i32) {
    clamp(fake_x - 50, fake_y - 50, fake_x + 50, fake_y + 50, map_id)
}

pub fn big_ghost_true_range(fake_x: i32, fake_y: i32, map_id: Option<&str>) -> (i32, i32, i32, i32) {
    clamp(fake_x - 50, fake_y - 50, fake_x, fake_y, map_id)
}

pub fn recommend_quadrant(map_id: &str, fake_x: i32, fake_y: i32) -> (i32, i32, i32, i32) {
    // 规则 C: 五庄观/普陀山 或 x<=50 且 y<=50 → 左下
    if map_id == "wuzhuangguan" || map_id == "putuoshan" || (fake_x <= 50 && fake_y <= 50) {
        return clamp(fake_x - 50, fake_y - 50, fake_x, fake_y, Some(map_id));
    }
    // 规则 B: x >= 150 且 y >= 150 → 右上
    if fake_x >= 150 && fake_y >= 150 {
        return clamp(fake_x, fake_y, fake_x + 50, fake_y + 50, Some(map_id));
    }
    // 规则 D: x > y，或 x >= 150 且 y <= 50 → 右下
    if fake_x > fake_y || (fake_x >= 150 && fake_y <= 50) {
        return clamp(fake_x, fake_y - 50, fake_x + 50, fake_y, Some(map_id));
    }
    // 规则 A: x < y 且 x > 50 且 y > 50 → 左上
    if fake_x < fake_y && fake_x > 50 && fake_y > 50 {
        return clamp(fake_x - 50, fake_y, fake_x, fake_y + 50, Some(map_id));
    }
    // 默认: 全范围
    small_ghost_true_range(fake_x, fake_y, Some(map_id))
}
```

- [ ] **Step 4: 实现统一入口 calculate_range**

```rust
pub fn calculate_range(map_id: &str, fake_x: i32, fake_y: i32, ghost_type: &str) -> Option<RangeResult> {
    let info = get_map_info(map_id)?;
    let (x1, y1, x2, y2) = if ghost_type == "big" {
        big_ghost_true_range(fake_x, fake_y, Some(map_id))
    } else {
        small_ghost_true_range(fake_x, fake_y, Some(map_id))
    };
    let (rx1, ry1, rx2, ry2) = recommend_quadrant(map_id, fake_x, fake_y);
    let rx1 = rx1.max(x1);
    let ry1 = ry1.max(y1);
    let rx2 = rx2.min(x2);
    let ry2 = ry2.min(y2);
    let cx = fake_x.clamp(0, info.max_x);
    let cy = fake_y.clamp(0, info.max_y);

    Some(RangeResult {
        search: RangeRect { x1, y1, x2, y2 },
        recommend: RangeRect { x1: rx1, y1: ry1, x2: rx2, y2: ry2 },
        center: Point { x: cx, y: cy },
        map_info: info,
    })
}
```

- [ ] **Step 5: 编写单元测试**

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_load_maps() {
        let maps = load_maps();
        assert!(maps.contains_key("small"));
        assert!(maps.contains_key("big"));
        assert!(maps["small"].len() > 0);
    }

    #[test]
    fn test_small_ghost_range() {
        let (x1, y1, x2, y2) = small_ghost_true_range(100, 100, None);
        assert_eq!((x1, y1, x2, y2), (50, 50, 150, 150));
    }

    #[test]
    fn test_small_ghost_range_clamp() {
        let (x1, y1, x2, y2) = small_ghost_true_range(10, 10, None);
        assert_eq!(x1, 0); // 下限裁剪到 0
    }

    #[test]
    fn test_big_ghost_range() {
        let (x1, y1, x2, y2) = big_ghost_true_range(100, 100, None);
        assert_eq!((x1, y1, x2, y2), (50, 50, 100, 100));
    }

    #[test]
    fn test_recommend_quadrant_a() {
        // x < y 且 x > 50 且 y > 50 → 左上
        let (x1, y1, x2, y2) = recommend_quadrant("jianye", 80, 100);
        assert_eq!(x1, 30);
        assert_eq!(y1, 100);
    }

    #[test]
    fn test_recommend_quadrant_b() {
        // x >= 150 且 y >= 150 → 右上
        let (x1, y1, x2, y2) = recommend_quadrant("jianye", 200, 200);
        assert_eq!(x1, 200);
        assert_eq!(y1, 200);
    }

    #[test]
    fn test_calculate_range() {
        let result = calculate_range("jianye", 100, 100, "small").unwrap();
        assert_eq!(result.center.x, 100);
        assert_eq!(result.center.y, 100);
        assert_eq!(result.map_info.id, "jianye");
    }
}
```

- [ ] **Step 6: 运行测试验证**

```bash
cd d:/myself/temp/mhxy/src-tauri
cargo test ghost
```

预期：所有测试通过。

- [ ] **Step 7: 提交**

```bash
git add src-tauri/src/ghost.rs
git commit -m "feat(tauri): 移植抓鬼算法模块 ghost.rs"
```

---

## Task 3: 移植配置管理模块 (config.rs)

**Files:**
- Create: `src-tauri/src/config.rs`

**说明：** 移植 `config.py`，读写同一个 `config.json` 文件，格式完全兼容 Python 版。

- [ ] **Step 1: 实现配置模块**

```rust
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub theme: String,
    pub window_x: i32,
    pub window_y: i32,
    pub window_width: i32,
    pub window_height: i32,
    #[serde(rename = "always_on_top")]
    pub always_on_top: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            window_x: 100,
            window_y: 100,
            window_width: 420,
            window_height: 700,
            always_on_top: false,
        }
    }
}

fn config_path() -> PathBuf {
    // 优先使用 exe 同目录下的 config.json，兼容绿色版
    if let Ok(exe) = std::env::current_exe() {
        let dir = exe.parent().unwrap();
        let p = dir.join("config.json");
        if p.exists() {
            return p;
        }
    }
    // 回退到项目根目录
    PathBuf::from("config.json")
}

pub fn load_config() -> AppConfig {
    let path = config_path();
    match fs::read_to_string(&path) {
        Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
        Err(_) => AppConfig::default(),
    }
}

pub fn save_config(config: &AppConfig) {
    let path = config_path();
    if let Ok(content) = serde_json::to_string_pretty(config) {
        let _ = fs::write(path, content);
    }
}

pub fn get_theme() -> String {
    load_config().theme
}

pub fn set_theme(theme: &str) {
    let mut config = load_config();
    config.theme = theme.to_string();
    save_config(&config);
}
```

- [ ] **Step 2: 运行测试验证**

```bash
cd d:/myself/temp/mhxy/src-tauri
cargo test config
```

- [ ] **Step 3: 提交**

```bash
git add src-tauri/src/config.rs
git commit -m "feat(tauri): 移植配置管理模块 config.rs"
```

---

## Task 4: 移植 OCR 模块 (ocr.rs)

**Files:**
- Create: `src-tauri/src/ocr.rs`

**说明：** 移植 `ocr.py`，使用 `windows` crate 调用 WinRT `Windows.Media.Ocr` API。移植图片预处理、坐标提取、地图名匹配、鬼序号提取。

- [ ] **Step 1: 定义数据类型和地图名映射表**

```rust
use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Debug, Clone, serde::Serialize)]
pub struct OcrResult {
    pub x: i32,
    pub y: i32,
    pub map_id: Option<String>,
    pub ghost_index: Option<i32>,
}

// 地图名 → ID 映射表
static MAP_NAME_TABLE: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    let mut table = HashMap::new();
    let json_str = include_str!("../../data/maps.json");
    let data: serde_json::Value = serde_json::from_str(json_str).unwrap();
    for cat in &["small", "big"] {
        if let Some(maps) = data.get(cat).and_then(|v| v.as_array()) {
            for m in maps {
                let name = m["name"].as_str().unwrap();
                let id = m["id"].as_str().unwrap();
                table.insert(name.to_string(), id.to_string());
                // 短名匹配（去掉末尾 城国山村洲洞层）
                let short: String = name.chars()
                    .take_while(|c| !"城国山村洲洞层".contains(*c))
                    .collect();
                if !short.is_empty() && short != name {
                    table.insert(short, id.to_string());
                }
            }
        }
    }
    table
});
```

- [ ] **Step 2: 实现文本解析函数**

```rust
pub fn extract_coords_from_text(text: &str) -> Option<(i32, i32)> {
    let patterns = [
        r"坐标\s*[：:]\s*(\d{1,3})\s*[,，]\s*(\d{1,3})",
        r"\((\d{1,3})\s*[,，]\s*(\d{1,3})\)",
        r"(\d{1,3})\s*[,，]\s*(\d{1,3})",
        r"(?<!\d)(\d{2,3})\s*[,，.。、\s]\s*(\d{2,3})(?!\d)",
    ];
    for pat in &patterns {
        if let Ok(re) = Regex::new(pat) {
            if let Some(caps) = re.captures(text) {
                if let (Some(mx), Some(my)) = (caps.get(1), caps.get(2)) {
                    if let (Ok(x), Ok(y)) = (mx.as_str().parse::<i32>(), my.as_str().parse::<i32>()) {
                        if (0..=999).contains(&x) && (0..=999).contains(&y) {
                            return Some((x, y));
                        }
                    }
                }
            }
        }
    }
    None
}

pub fn extract_ghost_index(text: &str) -> Option<i32> {
    let patterns = [
        r"第\s*(\d{1,2})\s*[只个]",
        r"(\d{1,2})\s*/\s*10",
        r"[第当]?\s*[前目]?\s*(\d{1,2})\s*[只个条]",
    ];
    for pat in &patterns {
        if let Ok(re) = Regex::new(pat) {
            if let Some(caps) = re.captures(text) {
                if let Some(m) = caps.get(1) {
                    if let Ok(idx) = m.as_str().parse::<i32>() {
                        if (1..=10).contains(&idx) {
                            return Some(idx);
                        }
                    }
                }
            }
        }
    }
    None
}

pub fn extract_map_id_from_text(text: &str) -> Option<String> {
    // 精确匹配
    for (name, id) in MAP_NAME_TABLE.iter() {
        if text.contains(name.as_str()) {
            return Some(id.clone());
        }
    }
    // 模糊匹配（70% 字符命中）
    for (name, id) in MAP_NAME_TABLE.iter() {
        if name.chars().count() >= 3 {
            let hit = name.chars().filter(|c| text.contains(*c)).count();
            if hit as f32 / name.chars().count() as f32 >= 0.7 {
                return Some(id.clone());
            }
        }
    }
    None
}
```

- [ ] **Step 3: 实现 WinRT OCR 调用**

```rust
use windows::Media::Ocr::OcrEngine;
use windows::Graphics::Imaging::{BitmapDecoder, SoftwareBitmap};
use windows::Storage::Streams::{DataWriter, InMemoryRandomAccessStream};
use windows::Foundation::Uri;

pub fn ocr_image_bytes(image_data: &[u8]) -> Option<String> {
    use windows::core::HSTRING;
    let rt = || -> windows::core::Result<String> {
        let stream = InMemoryRandomAccessStream::new()?;
        let writer = DataWriter::CreateDataWriter(&stream)?;
        writer.WriteBytes(image_data)?;
        writer.StoreAsync()?.get()?;
        writer.FlushAsync()?.get()?;
        stream.Seek(0)?;

        let decoder = BitmapDecoder::CreateAsync(&stream)?.get()?;
        let bitmap = decoder.GetSoftwareBitmapAsync(
            windows::Graphics::Imaging::BitmapPixelFormat::Bgra8,
            windows::Graphics::Imaging::BitmapAlphaMode::Premultiplied,
        )?.get()?;

        let engine = OcrEngine::TryCreateFromUserProfileLanguages()?;
        let result = engine.RecognizeAsync(&bitmap)?.get()?;
        Ok(result.Text()?.to_string())
    };
    rt().ok()
}
```

- [ ] **Step 4: 实现图片预处理和 OCR 统一入口**

```rust
use image::{DynamicImage, GrayImage, ImageFormat};
use image::imageops::colorops::contrast_in_place;

fn preprocess_image(img: &DynamicImage) -> GrayImage {
    let mut gray = img.to_luma8();
    // 对比度增强 2x
    contrast_in_place(&mut gray, 2.0f32);
    // 二值化
    for pixel in gray.pixels_mut() {
        let v = if pixel[0] > 128 { 255 } else { 0 };
        pixel[0] = v;
    }
    gray
}

fn dynamic_image_to_bytes(img: &DynamicImage) -> Option<Vec<u8>> {
    let mut buf = std::io::Cursor::new(Vec::new());
    img.write_to(&mut buf, ImageFormat::Png).ok()?;
    Some(buf.into_inner())
}

pub fn ocr_image_full(img: &DynamicImage) -> Option<OcrResult> {
    // 缩小大图
    let img = if img.width() > 600 || img.height() > 600 {
        let ratio = 600.0 / img.width().max(img.height()) as f32;
        img.resize_exact(
            (img.width() as f32 * ratio) as u32,
            (img.height() as f32 * ratio) as u32,
            image::imageops::FilterType::Lanczos3,
        )
    } else {
        img.clone()
    };

    // 先用原图 OCR，再用预处理图
    for use_preprocess in [false, true] {
        let target = if use_preprocess {
            DynamicImage::ImageLuma8(preprocess_image(&img))
        } else {
            img.clone()
        };
        if let Some(bytes) = dynamic_image_to_bytes(&target) {
            if let Some(text) = ocr_image_bytes(&bytes) {
                if let Some((x, y)) = extract_coords_from_text(&text) {
                    return Some(OcrResult {
                        x, y,
                        map_id: extract_map_id_from_text(&text),
                        ghost_index: extract_ghost_index(&text),
                    });
                }
            }
        }
    }
    None
}
```

- [ ] **Step 5: 编写单元测试**

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_coords() {
        assert_eq!(extract_coords_from_text("坐标：123，45"), Some((123, 45)));
        assert_eq!(extract_coords_from_text("(100,200)"), Some((100, 200)));
        assert_eq!(extract_coords_from_text("50，60"), Some((50, 60)));
    }

    #[test]
    fn test_extract_ghost_index() {
        assert_eq!(extract_ghost_index("第3只鬼"), Some(3));
        assert_eq!(extract_ghost_index("第10个"), Some(10));
        assert_eq!(extract_ghost_index("5/10"), Some(5));
    }

    #[test]
    fn test_extract_map_id() {
        assert_eq!(extract_map_id_from_text("建邺城"), Some("jianye".to_string()));
        assert_eq!(extract_map_id_from_text("普陀山"), Some("putuoshan".to_string()));
    }
}
```

- [ ] **Step 6: 运行测试验证**

```bash
cd d:/myself/temp/mhxy/src-tauri
cargo test ocr
```

- [ ] **Step 7: 提交**

```bash
git add src-tauri/src/ocr.rs
git commit -m "feat(tauri): 移植 OCR 模块 ocr.rs (WinRT OCR)"
```

---

## Task 5: 移植截图模块 (screenshot.rs)

**Files:**
- Create: `src-tauri/src/screenshot.rs`

**说明：** 移植 `screenshot.py`，使用 Win32 GDI API 实现全屏截图，通过 Tauri 事件驱动返回截图结果。

- [ ] **Step 1: 实现 Win32 全屏截图**

```rust
use image::DynamicImage;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};

pub fn capture_fullscreen() -> Option<DynamicImage> {
    unsafe {
        let w = GetSystemMetrics(SM_CXSCREEN);
        let h = GetSystemMetrics(SM_CYSCREEN);
        let screen_dc = GetDC(None);
        let mem_dc = CreateCompatibleDC(Some(screen_dc));
        let bitmap = CreateCompatibleBitmap(screen_dc, w, h);
        SelectObject(mem_dc, bitmap);
        BitBlt(mem_dc, 0, 0, w, h, screen_dc, 0, 0, SRCCOPY);

        // 读取像素数据
        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h, // top-down
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let buf_size = (w * h * 4) as usize;
        let mut pixels: Vec<u8> = vec![0u8; buf_size as usize];
        GetDIBits(
            mem_dc, bitmap, 0, h as u32,
            Some(pixels.as_mut_ptr() as *mut _),
            &mut bmi, DIB_RGB_COLORS,
        );

        DeleteObject(bitmap);
        DeleteDC(mem_dc);
        ReleaseDC(None, screen_dc);

        // BGRA → RGBA
        for chunk in pixels.chunks_exact_mut(4) {
            chunk.swap(0, 2); // B↔R
        }

        let img = image::RgbaImage::from_raw(w as u32, h as u32, pixels)?;
        Some(DynamicImage::ImageRgba8(img))
    }
}

pub fn capture_region(x1: i32, y1: i32, x2: i32, y2: i32) -> Option<DynamicImage> {
    let full = capture_fullscreen()?;
    let left = x1.min(x2) as u32;
    let top = y1.min(y2) as u32;
    let right = x1.max(x2) as u32;
    let bottom = y1.max(y2) as u32;
    Some(full.crop_imm(left, top, right - left, bottom - top))
}
```

- [ ] **Step 2: 实现剪贴板图片读取**

```rust
pub fn read_clipboard_image() -> Option<DynamicImage> {
    use windows::Win32::System::DataExchange::*;

    unsafe {
        if OpenClipboard(None).is_err() {
            return None;
        }
        let result = (|| -> Option<DynamicImage> {
            let handle = GetClipboardData(CF_DIB.0).ok()?;
            let ptr = GlobalLock(handle);
            if ptr.is_null() {
                return None;
            }
            let bmi = &*(ptr as *const BITMAPINFOHEADER);
            let w = bmi.biWidth;
            let h = bmi.biHeight.abs();
            let data_offset = bmi.biSize as usize;
            let total_size = (w * h * 4) as usize;
            let pixel_start = ptr.add(data_offset) as *const u8;
            let mut pixels = Vec::with_capacity(total_size);
            std::ptr::copy_nonoverlapping(pixel_start, pixels.as_mut_ptr(), total_size);
            pixels.set_len(total_size);
            GlobalUnlock(handle);

            // BGRA → RGBA
            for chunk in pixels.chunks_exact_mut(4) {
                chunk.swap(0, 2);
            }
            let img = image::RgbaImage::from_raw(w as u32, h as u32, pixels)?;
            Some(DynamicImage::ImageRgba8(img))
        })();
        let _ = CloseClipboard();
        result
    }
}
```

- [ ] **Step 3: 提交**

```bash
git add src-tauri/src/screenshot.rs
git commit -m "feat(tauri): 移植截图模块 screenshot.rs (Win32 GDI)"
```

---

## Task 6: 实现 Tauri Commands (commands.rs)

**Files:**
- Create: `src-tauri/src/commands.rs`

**说明：** 移植 `api.py` 的所有 `ToolboxApi` 方法为 Tauri commands。

- [ ] **Step 1: 实现所有 Tauri commands**

```rust
use crate::config;
use crate::ghost;
use crate::ocr;
use crate::screenshot;
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use image::DynamicImage;
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager, Emitter};

#[tauri::command]
pub fn get_maps(ghost_type: String) -> Result<Vec<ghost::MapEntry>, String> {
    let maps = ghost::load_maps();
    let list = maps.get(&ghost_type).cloned().unwrap_or_default();
    Ok(list)
}

#[tauri::command]
pub fn calculate_range(
    map_id: String,
    x: i32,
    y: i32,
    ghost_type: String,
) -> Result<ghost::RangeResult, String> {
    ghost::calculate_range(&map_id, x, y, &ghost_type)
        .ok_or_else(|| format!("未知地图 ID: {}", map_id))
}

#[tauri::command]
pub fn ocr_from_clipboard() -> Result<Option<ocr::OcrResult>, String> {
    match screenshot::read_clipboard_image() {
        Some(img) => Ok(ocr::ocr_image_full(&img)),
        None => Ok(None),
    }
}

#[tauri::command]
pub fn ocr_from_base64(b64_data: String) -> Result<Option<ocr::OcrResult>, String> {
    match BASE64.decode(&b64_data) {
        Ok(bytes) => {
            match image::load_from_memory(&bytes) {
                Ok(img) => Ok(ocr::ocr_image_full(&img)),
                Err(_) => Ok(None),
            }
        }
        Err(_) => Ok(None),
    }
}

#[tauri::command]
pub async fn take_screenshot(app: AppHandle) -> Result<serde_json::Value, String> {
    let app_clone = app.clone();
    // 截图在独立线程中执行，避免阻塞 UI
    let result = tokio::task::spawn_blocking(move || {
        match screenshot::capture_fullscreen() {
            Some(full_img) => {
                // 发送事件让前端打开选区窗口
                // 前端完成选区后通过 region_selected 事件传回坐标
                // 这里简化：直接返回全屏截图让前端处理
                // 实际实现需要前后端协作，见 Step 2
                app_clone.emit("screenshot-ready", ()).ok();
                serde_json::json!({"status": "capturing"})
            }
            None => serde_json::json!({"status": "failed"}),
        }
    }).await.map_err(|e| e.to_string())?;
    Ok(result)
}

#[tauri::command]
pub fn get_map_image(map_id: String) -> Result<String, String> {
    let info = ghost::get_map_info(&map_id)
        .ok_or_else(|| format!("未知地图 ID: {}", map_id))?;

    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));

    let maps_dir = exe_dir.join("data").join("maps");
    let img_path = maps_dir.join(&info.file);

    let img_path = if img_path.exists() {
        img_path
    } else {
        // 尝试其他扩展名
        for ext in &["jpg", "png", "jpeg"] {
            let alt = maps_dir.join(format!("{}.{}", info.id, ext));
            if alt.exists() {
                return Ok(alt.to_str().unwrap().to_string());
            }
        }
        return Err("地图图片不存在".to_string());
    };

    let data = fs::read(&img_path).map_err(|e| e.to_string())?;
    let mime = if info.file.ends_with(".png") { "image/png" } else { "image/jpeg" };
    let b64 = BASE64.encode(&data);
    Ok(format!("data:{};base64,{}", mime, b64))
}

#[tauri::command]
pub fn set_always_on_top(app: AppHandle, top: bool) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window.set_always_on_top(top).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn set_theme(theme: String) -> Result<(), String> {
    config::set_theme(&theme);
    Ok(())
}

#[tauri::command]
pub fn get_theme() -> Result<String, String> {
    Ok(config::get_theme())
}

#[tauri::command]
pub fn close_window(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window.close().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn minimize_to_tray(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn crop_and_ocr(x1: i32, y1: i32, x2: i32, y2: i32) -> Result<Option<ocr::OcrResult>, String> {
    let img = screenshot::capture_region(x1, y1, x2, y2)
        .ok_or("截图失败")?;
    Ok(ocr::ocr_image_full(&img))
}
```

- [ ] **Step 2: 更新 lib.rs 注册新 command**

在 `lib.rs` 的 `invoke_handler` 中添加 `commands::crop_and_ocr`。

- [ ] **Step 3: 提交**

```bash
git add src-tauri/src/commands.rs src-tauri/src/lib.rs
git commit -m "feat(tauri): 实现所有 Tauri commands"
```

---

## Task 7: 实现系统托盘 (tray.rs)

**Files:**
- Create: `src-tauri/src/tray.rs`

**说明：** 移植 `main.py` 的托盘功能，使用 Tauri 内置托盘支持。

- [ ] **Step 1: 实现系统托盘**

```rust
use tauri::{
    menu::{MenuBuilder, MenuItemBuilder},
    tray::{TrayIconBuilder, MouseButton, MouseButtonState, TrayIconEvent},
    AppHandle, Manager, Runtime,
};

pub fn setup_tray<R: Runtime>(app: &AppHandle<R>) -> Result<(), Box<dyn std::error::Error>> {
    let show = MenuItemBuilder::with_id("show", "显示").build(app)?;
    let quit = MenuItemBuilder::with_id("quit", "退出").build(app)?;
    let menu = MenuBuilder::new(app).items(&[&show, &quit]).build()?;

    TrayIconBuilder::new()
        .icon(app.default_window_icon().cloned().unwrap())
        .tooltip("梦幻工具箱")
        .menu(&menu)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                if let Some(window) = tray.app_handle().get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
        })
        .on_menu_event(move |app, event| {
            match event.id().as_ref() {
                "show" => {
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
                "quit" => {
                    app.exit(0);
                }
                _ => {}
            }
        })
        .build(app)?;

    Ok(())
}
```

- [ ] **Step 2: 更新 lib.rs 调用 setup_tray**

在 `lib.rs` 的 `setup` 闭包中调用 `tray::setup_tray(app.handle())`。

- [ ] **Step 3: 提交**

```bash
git add src-tauri/src/tray.rs src-tauri/src/lib.rs
git commit -m "feat(tauri): 实现系统托盘"
```

---

## Task 8: 前端 API 适配层

**Files:**
- Create: `ui/js/api-bridge.js`
- Modify: `ui/js/app.js`
- Modify: `ui/js/ghost.js`

**说明：** 创建 API 适配层，自动检测运行环境（pywebview 或 Tauri），提供统一的 API 调用接口。

- [ ] **Step 1: 创建 api-bridge.js**

```javascript
/* ===== api-bridge.js — API 适配层 ===== */
/* 自动检测运行环境（pywebview 或 Tauri），提供统一 API */

var isTauri = !!(window.__TAURI_INTERNALS__);

var bridge = {
  get_maps: function(ghostType) {
    if (isTauri) {
      return window.__TAURI_INTERNALS__.invoke('get_maps', { ghostType: ghostType });
    }
    return pywebview.api.get_maps(ghostType);
  },
  calculate_range: function(mapId, x, y, ghostType) {
    if (isTauri) {
      return window.__TAURI_INTERNALS__.invoke('calculate_range', { mapId: mapId, x: x, y: y, ghostType: ghostType });
    }
    return pywebview.api.calculate_range(mapId, x, y, ghostType);
  },
  ocr_from_clipboard: function() {
    if (isTauri) {
      return window.__TAURI_INTERNALS__.invoke('ocr_from_clipboard');
    }
    return pywebview.api.ocr_from_clipboard();
  },
  ocr_from_base64: function(b64Data) {
    if (isTauri) {
      return window.__TAURI_INTERNALS__.invoke('ocr_from_base64', { b64Data: b64Data });
    }
    return pywebview.api.ocr_from_base64(b64Data);
  },
  take_screenshot: function() {
    if (isTauri) {
      return window.__TAURI_INTERNALS__.invoke('take_screenshot');
    }
    return pywebview.api.take_screenshot();
  },
  get_map_image: function(mapId) {
    if (isTauri) {
      return window.__TAURI_INTERNALS__.invoke('get_map_image', { mapId: mapId });
    }
    return pywebview.api.get_map_image(mapId);
  },
  set_always_on_top: function(top) {
    if (isTauri) {
      return window.__TAURI_INTERNALS__.invoke('set_always_on_top', { top: top });
    }
    return pywebview.api.set_always_on_top(top);
  },
  set_theme: function(theme) {
    if (isTauri) {
      return window.__TAURI_INTERNALS__.invoke('set_theme', { theme: theme });
    }
    return pywebview.api.set_theme(theme);
  },
  save_theme: function(theme) {
    if (isTauri) {
      return window.__TAURI_INTERNALS__.invoke('set_theme', { theme: theme });
    }
    return pywebview.api.save_theme(theme);
  },
  get_theme: function() {
    if (isTauri) {
      return window.__TAURI_INTERNALS__.invoke('get_theme');
    }
    return pywebview.api.get_theme();
  },
  close_window: function() {
    if (isTauri) {
      return window.__TAURI_INTERNALS__.invoke('close_window');
    }
    return pywebview.api.close_window();
  },
  minimize_to_tray: function() {
    if (isTauri) {
      return window.__TAURI_INTERNALS__.invoke('minimize_to_tray');
    }
    return pywebview.api.minimize_to_tray();
  }
};
```

- [ ] **Step 2: 修改 app.js — 替换 pywebview.api 为 bridge**

需要修改的位置：

1. `togglePin()` 函数：`pywebview.api.set_always_on_top(pinned)` → `bridge.set_always_on_top(pinned)`
2. `toggleTheme()` 函数：`pywebview.api.save_theme(currentTheme)` → `bridge.save_theme(currentTheme)`
3. `minimizeTray()` 函数：`pywebview.api.minimize_to_tray()` → `bridge.minimize_to_tray()`
4. `closeWindow()` 函数：`pywebview.api.close_window()` → `bridge.close_window()`
5. 初始化事件：`window.addEventListener('pywebviewready', ...)` → 添加 Tauri 检测

修改后的初始化部分：

```javascript
/* ===== 初始化 ===== */
function initApp() {
  bridge.get_theme().then(function(theme) {
    if (isTauri) {
      setTheme(theme);
    } else {
      setTheme(theme);
    }
  });
  if (typeof initGhostPage === 'function') {
    initGhostPage();
  }
}

if (isTauri) {
  /* Tauri 环境直接初始化 */
  document.addEventListener('DOMContentLoaded', initApp);
} else {
  /* pywebview 环境等待 ready 事件 */
  window.addEventListener('pywebviewready', initApp);
}
startUptime();
```

- [ ] **Step 3: 修改 ghost.js — 替换 pywebview.api 为 bridge**

需要修改的位置（所有 `pywebview.api.xxx` 调用）：

1. `loadMapList()`: `pywebview.api.get_maps(ghostType)` → `bridge.get_maps(ghostType)`
2. `loadMapImage()`: `pywebview.api.get_map_image(currentMapId)` → `bridge.get_map_image(currentMapId)`
3. `locate()`: `pywebview.api.calculate_range(...)` → `bridge.calculate_range(...)`
4. `takeScreenshot()`: `pywebview.api.take_screenshot()` → `bridge.take_screenshot()`
5. `pasteImage()`: `pywebview.api.ocr_from_clipboard()` → `bridge.ocr_from_clipboard()`
6. `applyOcrResult()` 中: `pywebview.api.get_maps(otherType)` → `bridge.get_maps(otherType)`

注意：Tauri invoke 返回的是 Promise，且直接返回解析后的对象（不是 JSON 字符串）。需要在 bridge 层做格式适配：Tauri 版直接返回对象，pywebview 版需要 JSON.parse。

更新 bridge 中的格式适配：

```javascript
get_maps: function(ghostType) {
  if (isTauri) {
    // Tauri 返回已解析的对象数组
    return window.__TAURI_INTERNALS__.invoke('get_maps', { ghostType: ghostType })
      .then(function(arr) { return JSON.stringify(arr); }); // 包装为 JSON 字符串兼容原逻辑
  }
  return pywebview.api.get_maps(ghostType);
},
```

同理对 `calculate_range`、`ocr_from_clipboard` 等也做 JSON.stringify 包装。

- [ ] **Step 4: 在 index.html 中引入 api-bridge.js**

在 `ui/index.html` 的 `<head>` 中，在其他 JS 之前添加：

```html
<script src="js/api-bridge.js"></script>
```

- [ ] **Step 5: 验证 Python 版仍正常工作**

```bash
cd d:/myself/temp/mhxy
uv run python main.py
```

预期：Python 版功能正常，bridge 层正确走 pywebview 分支。

- [ ] **Step 6: 提交**

```bash
git add ui/js/api-bridge.js ui/js/app.js ui/js/ghost.js ui/index.html
git commit -m "feat: 添加前端 API 适配层，兼容 pywebview 和 Tauri"
```

---

## Task 9: 集成测试与调试

**Files:**
- Modify: `src-tauri/src/lib.rs` (热键注册)
- Modify: `src-tauri/tauri.conf.json` (管理员权限 manifest)

**说明：** 整合所有模块，运行 `cargo tauri dev` 进行端到端测试。

- [ ] **Step 1: 添加管理员权限 manifest**

在 `src-tauri/` 下创建 `app.manifest`：

```xml
<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="requireAdministrator" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
</assembly>
```

在 `tauri.conf.json` 的 bundle 配置中引用此 manifest。

或者在 `Cargo.toml` 中通过 build.rs 嵌入：

```rust
// src-tauri/build.rs
fn main() {
    // Windows 下嵌入管理员 manifest
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap() == "windows" {
        let manifest = std::path::Path::new("app.manifest");
        if manifest.exists() {
            println!("cargo:rerun-if-changed=app.manifest");
            embed_resource::compile("app.manifest");
        }
    }
}
```

- [ ] **Step 2: 注册 F8 全局热键**

在 `lib.rs` 的 `setup` 闭包中添加：

```rust
use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut, ShortcutState};

.setup(|app| {
    let shortcut = Shortcut::new(Some(Modifiers::empty()), Code::F8);
    app.plugin(
        tauri_plugin_global_shortcut::Builder::new()
            .with_handler(move |app, shortcut, event| {
                if event == ShortcutState::Pressed && shortcut == &Shortcut::new(Some(Modifiers::empty()), Code::F8) {
                    let _ = app.emit("hotkey-f8", ());
                }
            })
            .build(),
    )?;
    app.global_shortcut().register(shortcut)?;
    tray::setup_tray(app.handle())?;
    Ok(())
})
```

前端监听 `hotkey-f8` 事件：

```javascript
// 在 api-bridge.js 中添加
if (isTauri) {
  window.__TAURI_INTERNALS__.listen('hotkey-f8', function(event) {
    if (typeof toggleTimer === 'function') {
      toggleTimer();
    }
  });
}
```

- [ ] **Step 3: 运行 `cargo tauri dev` 验证**

```bash
cd d:/myself/temp/mhxy
cargo tauri dev
```

预期：
- 窗口正常启动，显示梦幻工具箱 UI
- 地图列表加载正常
- 截图功能正常
- OCR 识别正常
- F8 热键触发打坐计时器
- 系统托盘正常

- [ ] **Step 4: 提交**

```bash
git add src-tauri/
git commit -m "feat(tauri): 集成热键、托盘、管理员权限，端到端测试通过"
```

---

## Task 10: 构建与打包

**Files:**
- Modify: `src-tauri/tauri.conf.json` (打包配置)

**说明：** 构建发布版本，验证打包体积和绿色版可用性。

- [ ] **Step 1: 配置打包参数**

在 `tauri.conf.json` 中添加 bundle 配置：

```json
{
  "bundle": {
    "active": true,
    "targets": ["nsis", "msi"],
    "icon": ["icons/icon.ico"],
    "resources": ["../data/**"],
    "windows": {
      "webviewInstallMode": {
        "type": "downloadBootstrapper"
      }
    }
  }
}
```

确保 `data/` 目录（地图 JSON 和图片）被包含在安装包中。

- [ ] **Step 2: 构建发布版**

```bash
cd d:/myself/temp/mhxy
cargo tauri build
```

预期：生成安装包在 `src-tauri/target/release/bundle/` 下。

- [ ] **Step 3: 验证绿色版**

直接运行 `src-tauri/target/release/mhxy-toolbox.exe`，确认可以独立运行。

将 exe 和 `data/` 目录一起打包为绿色版 zip。

- [ ] **Step 4: 验证 Python 版不受影响**

```bash
cd d:/myself/temp/mhxy
uv run python main.py
```

预期：Python 版正常启动运行。

- [ ] **Step 5: 提交**

```bash
git add -A
git commit -m "feat(tauri): 构建与打包配置完成"
```

---

## 验证清单

- [ ] `cargo tauri dev` 启动正常
- [ ] 地图列表加载（小鬼/大鬼切换）
- [ ] 坐标输入 + 定位（Canvas 绘制搜索范围和推荐区域）
- [ ] 截图 → OCR 识别坐标/地图/鬼序号
- [ ] 粘贴图片 → OCR 识别
- [ ] F8 热键触发打坐计时器
- [ ] 系统托盘（最小化/恢复/退出）
- [ ] 窗口置顶
- [ ] 主题切换（深色/浅色）
- [ ] 配置持久化（config.json）
- [ ] `cargo tauri build` 构建成功
- [ ] 绿色版 exe 可独立运行
- [ ] Python 版 `uv run python main.py` 不受影响
