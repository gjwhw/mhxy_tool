[根目录](../CLAUDE.md) > **tests**

# 测试模块

> 变更记录 (Changelog)
> - 2026-06-06 21:01:45 — 首次生成代码图谱

## 模块职责

包含项目的自动化测试用例，覆盖抓鬼算法和 OCR 文本解析两个核心模块。

## 入口与启动

```bash
# 运行全部测试
uv run pytest tests/ -v

# 运行单个测试文件
uv run pytest tests/test_ghost.py -v
uv run pytest tests/test_ocr.py -v
```

## 测试用例概览

### test_ghost.py（11 个用例）

| 测试函数 | 覆盖内容 |
|----------|---------|
| `test_small_ghost_basic_range` | 小鬼基本范围（假坐标 +-50 正方形） |
| `test_big_ghost_range` | 大鬼范围（真坐标上限=假坐标） |
| `test_boundary_clamp` | 下边界裁剪（坐标 < 0 裁到 0） |
| `test_boundary_clamp_upper` | 上边界裁剪（坐标 > maxX/maxY 裁剪） |
| `test_wuzhuangguan_recommend` | 五庄观推荐象限（只往小值方向） |
| `test_putuoshan_recommend` | 普陀山推荐象限（只往小值方向） |
| `test_small_coord_recommend` | 假坐标 < 50 推荐往更小方向 |
| `test_large_coord_recommend` | 假坐标 > 150 推荐往更大方向 |
| `test_datang_recommend` | 大唐境外往右下推荐 |
| `test_get_map_info` | 地图信息查询 |
| `test_invalid_map` | 无效地图 ID 抛 ValueError |

### test_ocr.py（9 个用例）

| 测试函数 | 覆盖内容 |
|----------|---------|
| `test_extract_coords_from_text_basic` | 基本坐标提取 "94, 31" |
| `test_extract_coords_chinese_comma` | 中文逗号 "94，31" |
| `test_extract_coords_no_space` | 无空格 "94,31" |
| `test_extract_coords_with_label` | 带标签 "坐标：94, 31" |
| `test_extract_coords_in_context` | 上下文中提取 |
| `test_extract_coords_no_match` | 无坐标文本返回 None |
| `test_extract_coords_picks_first` | 多个坐标取第一个 |
| `test_preprocess_image` | 图片预处理（灰度+对比度+二值化） |
| `test_ocr_image_returns_coords/none` | OCR 集成（使用 mock） |

## 测试与质量

- 使用 pytest 框架 + unittest.mock
- **覆盖缺口**：
  - `screenshot.py` 无测试（依赖 Tkinter GUI）
  - `hotkey.py` 无测试（依赖 Windows API）
  - `api.py` 无测试（依赖 pywebview）
  - `timer.py` 无测试（独立应用）
  - UI 前端无测试

## 相关文件清单

| 文件 | 说明 |
|------|------|
| `__init__.py` | 包标识 |
| `test_ghost.py` | 抓鬼算法测试（11 个用例） |
| `test_ocr.py` | OCR 文本解析测试（9 个用例） |
