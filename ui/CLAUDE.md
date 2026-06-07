[根目录](../CLAUDE.md) > **ui**

# UI 前端模块

> 变更记录 (Changelog)
> - 2026-06-06 21:01:45 — 首次生成代码图谱

## 模块职责

梦幻工具箱的前端界面，使用原生 HTML/CSS/JS（无框架），通过 pywebview 或 Tauri 与 Python 后端通信。提供抓鬼地图可视化、打坐计时器、多页面侧栏导航、双主题切换等功能。

## 入口与启动

- **主入口**：`index.html` — pywebview 窗口加载的首页面
- **辅助页面**：
  - `settings.html` — 冷却计时器的热键配置窗口（由 `timer.py` 调用）
  - `preview.html` — 配色方案预览页（设计用）
  - `timer_old.html` — 旧版计时器页面

## 对外接口

### Python → JS（后端调用前端）

| 场景 | 调用方式 |
|------|---------|
| 截图 OCR 结果回传 | `window.evaluate_js("applyOcrResult(...)")` |
| F8 热键触发打坐计时 | `window.evaluate_js("toggleTimer()")` |
| 主题切换 | `window.evaluate_js("setTheme('dark')")` |

### JS → Python（前端调用后端）

通过 `pywebview.api` 对象调用 `api.py` 中 `ToolboxApi` 类的方法：

| API 方法 | 功能 | 返回值 |
|----------|------|--------|
| `get_maps(ghostType)` | 获取地图列表 | JSON 数组 |
| `calculate_range(mapId, x, y, ghostType)` | 计算搜索范围 | JSON 对象 |
| `ocr_from_clipboard()` | 剪贴板 OCR | JSON 或 null |
| `ocr_from_base64(b64_data)` | Base64 图片 OCR | JSON 或 null |
| `take_screenshot()` | 区域截图+OCR | JSON status |
| `get_map_image(mapId)` | 获取地图图片 | data URL |
| `set_always_on_top(top)` | 窗口置顶 | - |
| `set_theme(theme)` / `save_theme(theme)` | 主题设置 | - |
| `get_theme()` | 获取当前主题 | 字符串 |
| `close_window()` | 关闭窗口 | - |
| `minimize_to_tray()` | 最小化到托盘 | - |

### Tauri 适配

`index.html` 内嵌了 pywebview → Tauri 的 API 桥接代码，`api-bridge.js` 提供了统一的 `bridge` 对象，通过检测 `window.__TAURI__` 自动选择调用路径。

## 关键依赖与配置

- **CSS 主题变量**：`css/theme.css` 定义了 `:root`（暗色）和 `.light`（亮色）两套 CSS 变量
- **JS 库**：无第三方 JS 依赖，全部原生代码
- **地图绘制**：使用 HTML5 Canvas，Y 轴翻转坐标系（游戏坐标系 Y 向上）

## 数据模型

### 地图数据结构（JS 端）

```javascript
// mapList 数组元素
{ id: "jianye", name: "建邺城", maxX: 288, maxY: 144, file: "jianye.jpg" }

// calculate_range 返回
{
  search: { x1, y1, x2, y2 },     // 搜索范围（红框）
  recommend: { x1, y1, x2, y2 },  // 推荐区域（黄虚线框）
  center: { x, y },                // 假坐标中心点（金色圆点）
  map_info: { id, name, maxX, maxY, file }
}
```

## 常见问题 (FAQ)

- **Q: 如何新增功能页面？**
  A: 在 `index.html` 的 `.sidebar` 添加按钮（`data-page="xxx"`），在 `.content` 添加 `<div class="content-page" id="page-xxx">`，`switchPage()` 函数会自动处理切换。

- **Q: 地图 Canvas 坐标映射逻辑？**
  A: `toPixelX(cx) = (cx / maxX) * w`，`toPixelY(cy) = (1 - cy / maxY) * h`（Y 轴翻转）。Canvas 绘制分层：背景 → 网格 → 搜索范围 → 推荐区域 → 高概率点 → 假坐标标记 → 地图名称。

## 相关文件清单

| 文件 | 说明 |
|------|------|
| `index.html` | 主界面（顶栏+侧栏+内容区+pywebview/Tauri桥接） |
| `settings.html` | 冷却计时器热键配置页面 |
| `preview.html` | 配色方案预览页 |
| `timer_old.html` | 旧版计时器页面 |
| `css/theme.css` | 双主题 CSS 变量定义 |
| `js/app.js` | 主界面逻辑（页面切换、打坐计时、在线时长、主题、窗口控制） |
| `js/ghost.js` | 抓鬼页面（Canvas 地图绘制、坐标输入、OCR 结果处理、截图/粘贴） |
| `js/api-bridge.js` | Tauri/pywebview 统一 API 适配层 |
