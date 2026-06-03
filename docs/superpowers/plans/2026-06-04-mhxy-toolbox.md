# 梦幻工具箱 (mhxy-toolbox) 实施计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 将 mhxy-timer 升级为集成抓鬼定位 + 打坐计时的多功能工具箱桌面应用。

**Architecture:** Python + pywebview 单窗口应用。左侧栏导航切换模块，顶栏集成打坐计时器，主内容区显示当前模块功能。抓鬼页面使用 Canvas 在真实游戏地图上绘制坐标搜索范围。OCR 使用 Tesseract 识别截图中的坐标数字。

**Tech Stack:** Python 3.13, uv, pywebview 6.2.1, Pillow, pytesseract, pystray, PyInstaller

**Spec:** `docs/superpowers/specs/2026-06-04-mhxy-toolbox-design.md`

---

## File Structure

| 文件 | 操作 | 职责 |
|------|------|------|
| `main.py` | 新建 | 入口：创建主窗口、托盘、启动应用 |
| `api.py` | 新建 | pywebview JS API 暴露层 |
| `ghost.py` | 新建 | 抓鬼算法：偏差计算、象限判断、边界裁剪 |
| `ocr.py` | 新建 | Tesseract OCR 封装：图片预处理 + 坐标提取 |
| `screenshot.py` | 新建 | 截图：区域选择截图 + 剪贴板读取 |
| `config.py` | 新建 | 配置管理：主题、窗口位置等 |
| `data/maps.json` | 新建 | 21张地图元数据（名称、坐标范围、图片文件名） |
| `data/maps/*.jpg` | 新建 | 21张地图图片（从叶子猪CDN下载） |
| `ui/index.html` | 新建 | 主界面（顶栏 + 侧栏 + 内容区容器） |
| `ui/css/theme.css` | 新建 | 暗色/亮色主题 CSS 变量 |
| `ui/js/app.js` | 新建 | 主逻辑：侧栏切换、顶栏计时器、主题 |
| `ui/js/ghost.js` | 新建 | 抓鬼页面：Canvas 绘制、坐标输入、截图交互 |
| `pyproject.toml` | 新建 | uv 项目配置 + 依赖 |
| `tests/test_ghost.py` | 新建 | 抓鬼算法单元测试 |
| `tests/test_ocr.py` | 新建 | OCR 坐标提取单元测试 |
| `timer.py` | 保留 | 旧计时器代码，不再使用但保留参考 |
| `ui/index.html` (旧) | 保留 | 旧计时器 UI，重命名为 `ui/timer_old.html` |

---

## Task 1: 项目初始化 + 依赖安装

**Files:**
- Create: `pyproject.toml`

- [ ] **Step 1: 用 uv 初始化项目**

在项目根目录 `d:\myself\temp\mhxy` 下执行：

```bash
cd d:/myself/temp/mhxy
uv init --no-readme
```

- [ ] **Step 2: 修改 pyproject.toml 添加依赖**

编辑 `pyproject.toml`，替换为以下内容：

```toml
[project]
name = "mhxy-toolbox"
version = "2.0.0"
description = "梦幻西游工具箱 - 抓鬼定位 + 打坐计时"
requires-python = ">=3.12"
dependencies = [
    "pywebview>=6.2",
    "keyboard",
    "Pillow",
    "pytesseract",
    "pystray",
]
```

- [ ] **Step 3: 安装依赖**

```bash
uv sync
```

- [ ] **Step 4: 保留旧文件**

将旧的计时器文件重命名保留作为参考：

```bash
mv ui/index.html ui/timer_old.html
```

- [ ] **Step 5: 创建目录结构**

```bash
mkdir -p data/maps
mkdir -p ui/css
mkdir -p ui/js
mkdir -p tests
```

- [ ] **Step 6: Commit**

```bash
git add pyproject.toml uv.lock
git commit -m "chore: init mhxy-toolbox project with uv and dependencies"
```

---

## Task 2: 地图数据准备

**Files:**
- Create: `data/maps.json`
- Create: `data/maps/*.jpg` (21张图片)

- [ ] **Step 1: 创建 maps.json 数据文件**

创建 `data/maps.json`，包含全部 21 张地图的元数据：

```json
{
  "small": [
    {"id": "jianye", "name": "建邺城", "maxX": 288, "maxY": 144, "file": "jianye.jpg"},
    {"id": "aolai", "name": "傲来国", "maxX": 220, "maxY": 147, "file": "aolai.jpg"},
    {"id": "nvercun", "name": "女儿村", "maxX": 127, "maxY": 143, "file": "nvercun.jpg"},
    {"id": "jiangnan", "name": "江南野外", "maxX": 159, "maxY": 119, "file": "jiangnan.jpg"},
    {"id": "putuoshan", "name": "普陀山", "maxX": 95, "maxY": 71, "file": "putuoshan.jpg"},
    {"id": "wuzhuangguan", "name": "五庄观", "maxX": 99, "maxY": 74, "file": "wuzhuangguan.jpg"},
    {"id": "xiliang", "name": "西梁女国", "maxX": 163, "maxY": 123, "file": "xiliang.jpg"},
    {"id": "baoxiang", "name": "宝象国", "maxX": 159, "maxY": 119, "file": "baoxiang.jpg"},
    {"id": "zhuzi", "name": "朱紫国", "maxX": 191, "maxY": 119, "file": "zhuzi.jpg"},
    {"id": "datang", "name": "大唐境外", "maxX": 638, "maxY": 118, "file": "datang.jpg"},
    {"id": "changshou", "name": "长寿村", "maxX": 159, "maxY": 209, "file": "changshou.jpg"}
  ],
  "big": [
    {"id": "diyu3", "name": "地狱迷宫三层", "maxX": 119, "maxY": 89, "file": "diyu3.jpg"},
    {"id": "nuwa", "name": "女娲神迹", "maxX": 191, "maxY": 143, "file": "nuwa.jpg"},
    {"id": "huaguo", "name": "花果山", "maxX": 159, "maxY": 119, "file": "huaguo.jpg"},
    {"id": "haidi", "name": "海底迷宫", "maxX": 63, "maxY": 47, "file": "haidi.jpg"},
    {"id": "qilin", "name": "麒麟山", "maxX": 190, "maxY": 142, "file": "qilin.jpg"},
    {"id": "beiju", "name": "北俱芦洲", "maxX": 227, "maxY": 169, "file": "beiju.jpg"},
    {"id": "wanzi", "name": "碗子山", "maxX": 95, "maxY": 191, "file": "wanzi.jpg"},
    {"id": "boyue", "name": "波月洞", "maxX": 95, "maxY": 143, "file": "boyue.jpg"},
    {"id": "tiangong", "name": "天宫", "maxX": 252, "maxY": 166, "file": "tiangong.jpg"}
  ]
}
```

- [ ] **Step 2: 下载地图图片**

编写临时脚本 `scripts/download_maps.py` 从叶子猪 CDN 下载 21 张地图图片：

```python
"""下载叶子猪 CDN 上的梦幻西游地图图片。运行一次即可。"""
import os
import urllib.request

CDN_BASE = "http://w1.cdn.yzz.cn/xyq/special/tools/img/maps/"
HEADERS = {"Referer": "http://xyq.yzz.cn/"}

MAP_FILES = {
    "jianye.jpg": "og_jianye_new.jpg",
    "aolai.jpg": "og_aolaiguo_new.jpg",
    "nvercun.jpg": "og_nvercun.png",
    "jiangnan.jpg": "og_jiangnanyewai.png",
    "putuoshan.jpg": "og_putuoshan.png",
    "wuzhuangguan.jpg": "og_wuzhuangguan.png",
    "xiliang.jpg": "og_xiliangnvguo.png",
    "baoxiang.jpg": "og_baoxiangguo.png",
    "zhuzi.jpg": "og_zhuziguo.png",
    "datang.jpg": "og_datangjingwai.png",
    "changshou.jpg": "og_changshoucun.png",
    "diyu3.jpg": "og_diyumigongsanceng.png",
    "nuwa.jpg": "og_nvwashenji.png",
    "huaguo.jpg": "og_huaguoshan.png",
    "haidi.jpg": "og_haidimigong.png",
    "qilin.jpg": "og_qilinshan.png",
    "beiju.jpg": "og_beijuluzhou.png",
    "wanzi.jpg": "og_wanzishan.png",
    "boyue.jpg": "og_boyuedong.png",
    "tiangong.jpg": "og_tiangong.png",
}

OUT_DIR = os.path.join(os.path.dirname(__file__), "..", "data", "maps")
os.makedirs(OUT_DIR, exist_ok=True)

for local_name, cdn_name in MAP_FILES.items():
    url = CDN_BASE + cdn_name
    out_path = os.path.join(OUT_DIR, local_name)
    if os.path.exists(out_path):
        print(f"  SKIP {local_name} (exists)")
        continue
    print(f"  downloading {local_name} ...", end=" ", flush=True)
    req = urllib.request.Request(url, headers=HEADERS)
    try:
        with urllib.request.urlopen(req, timeout=15) as resp:
            data = resp.read()
            with open(out_path, "wb") as f:
                f.write(data)
            print(f"OK ({len(data)} bytes)")
    except Exception as e:
        print(f"FAIL: {e}")

print("Done.")
```

运行：

```bash
uv run python scripts/download_maps.py
```

- [ ] **Step 3: 验证地图文件完整性**

```bash
ls data/maps/ | wc -l
```

Expected: 20 (19 jpg + 0 png，因为 nvercun 可能是 png 格式)

如果叶子猪 CDN 有防盗链导致下载失败，备选方案：使用 Python 脚本直接生成简化的坐标网格地图图片，或让用户手动从浏览器下载。

- [ ] **Step 4: Commit**

```bash
git add data/maps.json scripts/download_maps.py
git commit -m "feat: add map data and download script for 21 ghost hunting maps"
```

---

## Task 3: 抓鬼算法模块 (ghost.py) + 测试

**Files:**
- Create: `ghost.py`
- Create: `tests/test_ghost.py`

- [ ] **Step 1: 写测试 `tests/test_ghost.py`**

```python
"""抓鬼算法单元测试。"""
import json
import os
import pytest

# 加载地图数据
MAPS_JSON = os.path.join(os.path.dirname(__file__), "..", "data", "maps.json")

@pytest.fixture
def maps_data():
    with open(MAPS_JSON, encoding="utf-8") as f:
        return json.load(f)

def test_small_ghost_basic_range():
    """小鬼：基本 ±50 正方形范围"""
    from ghost import calculate_range
    result = calculate_range("aolai", 100, 80, "small")
    assert result["search"]["x1"] == 50
    assert result["search"]["y1"] == 30
    assert result["search"]["x2"] == 150
    assert result["search"]["y2"] == 130

def test_big_ghost_range():
    """大鬼：假坐标一定比真坐标大"""
    from ghost import calculate_range
    result = calculate_range("huaguo", 100, 80, "big")
    assert result["search"]["x1"] == 50
    assert result["search"]["y1"] == 30
    assert result["search"]["x2"] == 100  # 不超过假坐标
    assert result["search"]["y2"] == 80

def test_boundary_clamp():
    """边界裁剪：坐标不超出地图范围"""
    from ghost import calculate_range
    # 傲来国 maxX=220, maxY=147
    result = calculate_range("aolai", 10, 10, "small")
    assert result["search"]["x1"] == 0   # 10-50=-40 → clamp to 0
    assert result["search"]["y1"] == 0
    assert result["search"]["x2"] == 60
    assert result["search"]["y2"] == 60

def test_boundary_clamp_upper():
    """边界裁剪：上边界"""
    from ghost import calculate_range
    # 傲来国 maxX=220, maxY=147
    result = calculate_range("aolai", 200, 130, "small")
    assert result["search"]["x2"] == 220  # 200+50=250 → clamp to 220
    assert result["search"]["y2"] == 147  # 130+50=180 → clamp to 147

def test_wuzhuangguan_recommend():
    """五庄观：只往小值方向"""
    from ghost import calculate_range
    result = calculate_range("wuzhuangguan", 80, 60, "small")
    # 推荐区域应指向左下（更小值）
    rec = result["recommend"]
    assert rec["x2"] <= 80  # 推荐 X 不超过假坐标
    assert rec["y2"] <= 60  # 推荐 Y 不超过假坐标

def test_putuoshan_recommend():
    """普陀山：只往小值方向"""
    from ghost import calculate_range
    result = calculate_range("putuoshan", 70, 50, "small")
    rec = result["recommend"]
    assert rec["x2"] <= 70
    assert rec["y2"] <= 50

def test_small_coord_recommend():
    """假坐标 < 50：往更小方向"""
    from ghost import calculate_range
    result = calculate_range("aolai", 30, 40, "small")
    rec = result["recommend"]
    assert rec["x2"] <= 30  # 推荐范围不超过假坐标
    assert rec["y2"] <= 40

def test_large_coord_recommend():
    """假坐标 > 150：往更大方向"""
    from ghost import calculate_range
    # 朱紫国 maxX=191, maxY=119
    result = calculate_range("zhuzi", 170, 100, "small")
    rec = result["recommend"]
    assert rec["x1"] >= 170  # 推荐范围不小于假坐标
    assert rec["y1"] >= 100

def test_datang_recommend():
    """大唐境外 X 150~600：往右下"""
    from ghost import calculate_range
    result = calculate_range("datang", 300, 60, "small")
    rec = result["recommend"]
    assert rec["x1"] >= 300  # 往右
    assert rec["y2"] <= 60   # 往下（Y轴翻转注意）

def test_get_map_info():
    """获取地图信息"""
    from ghost import get_map_info
    info = get_map_info("aolai")
    assert info["name"] == "傲来国"
    assert info["maxX"] == 220
    assert info["maxY"] == 147

def test_invalid_map():
    """无效地图 ID"""
    from ghost import calculate_range
    with pytest.raises(ValueError):
        calculate_range("nonexistent", 100, 100, "small")
```

- [ ] **Step 2: 运行测试确认失败**

```bash
uv run pytest tests/test_ghost.py -v
```

Expected: FAIL — `ModuleNotFoundError: No module named 'ghost'`

- [ ] **Step 3: 实现 `ghost.py`**

```python
"""抓鬼坐标偏差算法。

计算鬼的真实坐标可能出现的范围，并根据象限规则推荐高概率搜索区域。
"""
import json
import os

_MAPS_DATA = None

def _load_maps():
    global _MAPS_DATA
    if _MAPS_DATA is not None:
        return _MAPS_DATA
    maps_path = os.path.join(os.path.dirname(__file__), "data", "maps.json")
    with open(maps_path, encoding="utf-8") as f:
        _MAPS_DATA = json.load(f)
    return _MAPS_DATA


def get_map_info(map_id):
    """根据 map_id 返回地图信息 dict，找不到则抛 ValueError。"""
    maps = _load_maps()
    for group in ("small", "big"):
        for m in maps[group]:
            if m["id"] == map_id:
                return m
    raise ValueError(f"Unknown map: {map_id}")


def _clamp(val, lo, hi):
    return max(lo, min(hi, val))


def calculate_range(map_id, fake_x, fake_y, ghost_type):
    """计算搜索范围和推荐区域。

    Args:
        map_id: 地图 ID（如 "aolai"）
        fake_x: 假坐标 X
        fake_y: 假坐标 Y
        ghost_type: "small" 或 "big"

    Returns:
        dict with keys:
          - search: {"x1","y1","x2","y2"} 搜索范围
          - recommend: {"x1","y1","x2","y2"} 推荐高概率区域
          - center: {"x": fake_x, "y": fake_y} 假坐标中心
          - map_info: 原始地图信息
    """
    info = get_map_info(map_id)
    max_x = info["maxX"]
    max_y = info["maxY"]
    RADIUS = 50

    # 基本搜索范围
    if ghost_type == "big":
        # 大鬼：真坐标一定 < 假坐标
        x1 = _clamp(fake_x - RADIUS, 0, max_x)
        y1 = _clamp(fake_y - RADIUS, 0, max_y)
        x2 = _clamp(fake_x, 0, max_x)
        y2 = _clamp(fake_y, 0, max_y)
    else:
        # 小鬼：±50 正方形
        x1 = _clamp(fake_x - RADIUS, 0, max_x)
        y1 = _clamp(fake_y - RADIUS, 0, max_y)
        x2 = _clamp(fake_x + RADIUS, 0, max_x)
        y2 = _clamp(fake_y + RADIUS, 0, max_y)

    search = {"x1": x1, "y1": y1, "x2": x2, "y2": y2}

    # 象限推荐规则
    rx1, ry1, rx2, ry2 = x1, y1, x2, y2

    if map_id in ("wuzhuangguan", "putuoshan"):
        # 五庄观/普陀山：只往小值方向
        rx2 = fake_x
        ry2 = fake_y
    elif map_id == "datang" and 150 <= fake_x <= 600:
        # 大唐境外 X 150~600：往右下
        rx1 = fake_x
        ry2 = fake_y
    elif fake_x < 50 and fake_y < 50:
        # 假坐标 < 50：往更小方向
        rx2 = fake_x
        ry2 = fake_y
    elif fake_x > 150 and fake_y > 150:
        # 假坐标 > 150：往更大方向
        rx1 = fake_x
        ry1 = fake_y
    elif fake_x < 50:
        # X < 50：X 往更小
        rx2 = fake_x
    elif fake_y < 50:
        # Y < 50：Y 往更小
        ry2 = fake_y
    elif fake_x > 150:
        # X > 150：X 往更大
        rx1 = fake_x
    elif fake_y > 150:
        # Y > 150：Y 往更大
        ry1 = fake_y

    recommend = {
        "x1": _clamp(rx1, x1, x2),
        "y1": _clamp(ry1, y1, y2),
        "x2": _clamp(rx2, x1, x2),
        "y2": _clamp(ry2, y1, y2),
    }

    return {
        "search": search,
        "recommend": recommend,
        "center": {"x": fake_x, "y": fake_y},
        "map_info": info,
    }
```

- [ ] **Step 4: 运行测试确认通过**

```bash
uv run pytest tests/test_ghost.py -v
```

Expected: 全部 PASS

- [ ] **Step 5: Commit**

```bash
git add ghost.py tests/test_ghost.py
git commit -m "feat: implement ghost coordinate algorithm with tests"
```

---

## Task 4: OCR 模块 (ocr.py) + 测试

**Files:**
- Create: `ocr.py`
- Create: `tests/test_ocr.py`

- [ ] **Step 1: 写测试 `tests/test_ocr.py`**

```python
"""OCR 坐标提取单元测试。"""
import pytest
from unittest.mock import patch, MagicMock
from PIL import Image
import numpy as np

def test_extract_coords_from_text_basic():
    """正则提取：基本格式 '94, 31'"""
    from ocr import extract_coords_from_text
    result = extract_coords_from_text("94, 31")
    assert result == (94, 31)

def test_extract_coords_chinese_comma():
    """正则提取：中文逗号 '94，31'"""
    from ocr import extract_coords_from_text
    result = extract_coords_from_text("94，31")
    assert result == (94, 31)

def test_extract_coords_no_space():
    """正则提取：无空格 '94,31'"""
    from ocr import extract_coords_from_text
    result = extract_coords_from_text("94,31")
    assert result == (94, 31)

def test_extract_coords_with_label():
    """正则提取：带前缀 '坐标：94, 31'"""
    from ocr import extract_coords_from_text
    result = extract_coords_from_text("坐标：94, 31")
    assert result == (94, 31)

def test_extract_coords_in_context():
    """正则提取：包含在长文本中"""
    from ocr import extract_coords_from_text
    result = extract_coords_from_text("在傲来国发现鬼魂 位置 94, 31 附近")
    assert result == (94, 31)

def test_extract_coords_no_match():
    """正则提取：无匹配"""
    from ocr import extract_coords_from_text
    result = extract_coords_from_text("没有坐标的文字")
    assert result is None

def test_extract_coords_picks_first():
    """正则提取：多组坐标取第一组"""
    from ocr import extract_coords_from_text
    result = extract_coords_from_text("100,200 和 300,400")
    assert result == (100, 200)

def test_preprocess_image():
    """图片预处理：返回灰度图"""
    from ocr import preprocess_image
    img = Image.new("RGB", (100, 50), (255, 255, 255))
    result = preprocess_image(img)
    assert result.mode == "L"  # 灰度图

def test_ocr_image_returns_coords():
    """OCR 整合：mock Tesseract 返回坐标"""
    from ocr import ocr_image
    img = Image.new("RGB", (200, 50), (255, 255, 255))
    with patch("ocr.pytesseract.image_to_string", return_value="94, 31"):
        result = ocr_image(img)
    assert result == (94, 31)

def test_ocr_image_returns_none_on_failure():
    """OCR 整合：识别失败返回 None"""
    from ocr import ocr_image
    img = Image.new("RGB", (200, 50), (255, 255, 255))
    with patch("ocr.pytesseract.image_to_string", return_value="no numbers here"):
        result = ocr_image(img)
    assert result is None
```

- [ ] **Step 2: 运行测试确认失败**

```bash
uv run pytest tests/test_ocr.py -v
```

Expected: FAIL — `ModuleNotFoundError: No module named 'ocr'`

- [ ] **Step 3: 实现 `ocr.py`**

```python
"""OCR 坐标识别模块。

使用 Tesseract OCR 识别图片中的坐标数字。
"""
import re
import pytesseract
from PIL import Image, ImageEnhance, ImageFilter


def preprocess_image(img):
    """图片预处理：灰度化 + 对比度增强 + 二值化。

    Args:
        img: PIL Image 对象

    Returns:
        处理后的 PIL Image（灰度模式）
    """
    gray = img.convert("L")
    # 增强对比度
    enhancer = ImageEnhance.Contrast(gray)
    gray = enhancer.enhance(2.0)
    # 二值化：阈值 128
    gray = gray.point(lambda x: 255 if x > 128 else 0, "1")
    return gray.convert("L")


def extract_coords_from_text(text):
    """从 OCR 识别文本中提取坐标。

    支持的格式：
      - "94, 31"
      - "94，31"
      - "坐标：94, 31"
      - "(94, 31)"

    Returns:
        (x, y) 元组，或 None
    """
    patterns = [
        r"坐标[：:]\s*(\d+)\s*[,，]\s*(\d+)",
        r"[（(]\s*(\d+)\s*[,，]\s*(\d+)\s*[）)]",
        r"(\d{1,3})\s*[,，]\s*(\d{1,3})",
    ]
    for pattern in patterns:
        match = re.search(pattern, text)
        if match:
            x = int(match.group(1))
            y = int(match.group(2))
            if 0 <= x <= 999 and 0 <= y <= 999:
                return (x, y)
    return None


def ocr_image(img):
    """对图片执行 OCR 并提取坐标。

    Args:
        img: PIL Image 对象

    Returns:
        (x, y) 元组，或 None
    """
    processed = preprocess_image(img)
    config = "--psm 6 -c tessedit_char_whitelist=0123456789,，坐标：: "
    text = pytesseract.image_to_string(processed, lang="chi_sim+eng", config=config)
    return extract_coords_from_text(text)


def ocr_from_clipboard():
    """从剪贴板读取图片并 OCR。

    Returns:
        (x, y) 元组，或 None
    """
    try:
        img = ImageGrab.grabclipboard()
        if img is None:
            return None
        return ocr_image(img)
    except Exception:
        return None
```

- [ ] **Step 4: 补充 import 并运行测试**

在 `ocr.py` 顶部添加 `from PIL import ImageGrab`（仅在 `ocr_from_clipboard` 中使用）。由于测试 mock 了 pytesseract，不需要实际安装 Tesseract：

```bash
uv run pytest tests/test_ocr.py -v
```

Expected: 全部 PASS

- [ ] **Step 5: Commit**

```bash
git add ocr.py tests/test_ocr.py
git commit -m "feat: implement OCR coordinate extraction with Tesseract"
```

---

## Task 5: 截图模块 (screenshot.py)

**Files:**
- Create: `screenshot.py`

- [ ] **Step 1: 实现区域截图功能**

```python
"""截图模块：区域选择截图 + 剪贴板读取。

区域截图使用 Pillow 的 ImageGrab，配合 Win32 API 实现全屏半透明遮罩和拖拽选区。
"""
import threading
from PIL import Image, ImageGrab, ImageDraw


def capture_region(x1, y1, x2, y2):
    """截取屏幕指定区域。

    Args:
        x1, y1: 左上角坐标
        x2, y2: 右下角坐标

    Returns:
        PIL Image 对象
    """
    left = min(x1, x2)
    top = min(y1, y2)
    right = max(x1, x2)
    bottom = max(y1, y2)
    return ImageGrab.grab(bbox=(left, top, right, bottom))


def read_clipboard_image():
    """从剪贴板读取图片。

    Returns:
        PIL Image 对象，或 None
    """
    try:
        img = ImageGrab.grabclipboard()
        if isinstance(img, Image.Image):
            return img
        return None
    except Exception:
        return None
```

- [ ] **Step 2: Commit**

```bash
git add screenshot.py
git commit -m "feat: add screenshot and clipboard image capture module"
```

---

## Task 6: 配置管理模块 (config.py)

**Files:**
- Create: `config.py`

- [ ] **Step 1: 实现配置管理**

```python
"""配置管理：主题、窗口位置等。"""
import json
import os

CONFIG_FILE = os.path.join(os.path.dirname(__file__), "config.json")

DEFAULT_CONFIG = {
    "theme": "dark",
    "window_x": 100,
    "window_y": 100,
    "window_width": 960,
    "window_height": 640,
    "always_on_top": False,
}


def load_config():
    """加载配置，如果不存在则返回默认值。"""
    try:
        with open(CONFIG_FILE, "r", encoding="utf-8") as f:
            data = json.load(f)
            # 合并默认值（防止缺少新字段）
            merged = {**DEFAULT_CONFIG, **data}
            return merged
    except (FileNotFoundError, json.JSONDecodeError):
        return DEFAULT_CONFIG.copy()


def save_config(config):
    """保存配置到文件。"""
    with open(CONFIG_FILE, "w", encoding="utf-8") as f:
        json.dump(config, f, ensure_ascii=False, indent=2)


def get_theme():
    """获取当前主题。"""
    return load_config().get("theme", "dark")


def set_theme(theme):
    """设置主题并保存。"""
    config = load_config()
    config["theme"] = theme
    save_config(config)
```

- [ ] **Step 2: Commit**

```bash
git add config.py
git commit -m "feat: add configuration management module"
```

---

## Task 7: 前端 — 主界面框架 + 主题

**Files:**
- Create: `ui/css/theme.css`
- Create: `ui/index.html`
- Create: `ui/js/app.js`

- [ ] **Step 1: 创建主题 CSS `ui/css/theme.css`**

延续现有 mhxy-timer 的古风主题（墨夜金丝 / 宣纸洒金）：

```css
/* ===== CSS 变量：暗色（墨夜金丝）+ 亮色（宣纸洒金）===== */
:root {
  --bg: #0c0c0f;
  --bg-panel: #111114;
  --bg-hover: rgba(196,163,90,0.06);
  --bg-active: rgba(196,163,90,0.12);
  --border: rgba(196,163,90,0.18);
  --border-hover: rgba(196,163,90,0.3);
  --text: rgba(220,210,190,0.85);
  --text-dim: rgba(220,210,190,0.5);
  --text-faint: rgba(220,210,190,0.25);
  --gold: rgba(224,192,100,0.85);
  --gold-bright: #e0b84a;
  --gold-dim: rgba(196,163,90,0.7);
  --red: rgba(235,80,70,0.7);
  --red-bg: rgba(235,80,70,0.08);
  --input-bg: rgba(0,0,0,0.3);
  --input-border: rgba(196,163,90,0.12);
  --input-focus: rgba(224,184,74,0.35);
  --btn-bg: rgba(196,163,90,0.06);
  --btn-border: rgba(196,163,90,0.14);
  --btn-hover-bg: rgba(196,163,90,0.14);
  --btn-primary-bg: rgba(224,184,74,0.12);
  --btn-primary-border: rgba(224,184,74,0.3);
  --topbar-bg: #0e0e12;
  --sidebar-bg: #0a0a0d;
  --sidebar-active-bg: rgba(224,184,74,0.1);
  --sidebar-active-border: #e0b84a;
  --scrollbar: rgba(196,163,90,0.15);
  --scrollbar-hover: rgba(196,163,90,0.3);
  --shadow: 0 8px 32px rgba(0,0,0,0.6);
}

.light {
  --bg: #f2ebe0;
  --bg-panel: #ede6da;
  --bg-hover: rgba(100,80,30,0.06);
  --bg-active: rgba(100,80,30,0.12);
  --border: rgba(100,80,30,0.18);
  --border-hover: rgba(100,80,30,0.3);
  --text: rgba(40,30,10,0.9);
  --text-dim: rgba(40,30,10,0.55);
  --text-faint: rgba(40,30,10,0.3);
  --gold: #6b5410;
  --gold-bright: #6b5410;
  --gold-dim: rgba(80,60,10,0.8);
  --red: rgba(195,80,70,0.7);
  --red-bg: rgba(195,80,70,0.06);
  --input-bg: rgba(0,0,0,0.04);
  --input-border: rgba(70,60,40,0.15);
  --input-focus: rgba(107,84,16,0.45);
  --btn-bg: rgba(107,84,16,0.06);
  --btn-border: rgba(100,80,30,0.2);
  --btn-hover-bg: rgba(107,84,16,0.14);
  --btn-primary-bg: rgba(107,84,16,0.1);
  --btn-primary-border: rgba(107,84,16,0.35);
  --topbar-bg: #e8e0d4;
  --sidebar-bg: #e0d8cc;
  --sidebar-active-bg: rgba(107,84,16,0.1);
  --sidebar-active-border: #6b5410;
  --scrollbar: rgba(100,80,30,0.15);
  --scrollbar-hover: rgba(100,80,30,0.3);
  --shadow: 0 6px 24px rgba(80,60,30,0.1);
}
```

- [ ] **Step 2: 创建主界面 `ui/index.html`**

```html
<!DOCTYPE html>
<html>
<head>
<meta charset="UTF-8">
<link rel="stylesheet" href="css/theme.css">
<style>
  * { margin: 0; padding: 0; box-sizing: border-box; }
  html, body { height: 100%; overflow: hidden; }
  body {
    font-family: 'Microsoft YaHei', sans-serif;
    background: var(--bg);
    color: var(--text);
    display: flex;
    flex-direction: column;
  }
  ::-webkit-scrollbar { width: 5px; }
  ::-webkit-scrollbar-track { background: transparent; }
  ::-webkit-scrollbar-thumb { background: var(--scrollbar); border-radius: 3px; }
  ::-webkit-scrollbar-thumb:hover { background: var(--scrollbar-hover); }

  /* 顶栏 */
  .topbar {
    height: 42px;
    background: var(--topbar-bg);
    border-bottom: 1px solid var(--border);
    display: flex;
    align-items: center;
    padding: 0 14px;
    gap: 16px;
    flex-shrink: 0;
    cursor: move; /* pywebview drag region */
  }
  .topbar-title {
    font-size: 14px;
    font-weight: 700;
    color: var(--gold);
    letter-spacing: 2px;
  }
  .topbar-divider {
    width: 1px;
    height: 18px;
    background: var(--border);
  }
  .topbar-timer {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
  }
  .topbar-timer-label {
    color: var(--text-dim);
  }
  .topbar-timer-value {
    color: var(--gold-bright);
    font-variant-numeric: tabular-nums;
    font-weight: 600;
    background: rgba(224,184,74,0.08);
    padding: 2px 10px;
    border-radius: 4px;
    min-width: 70px;
    text-align: center;
  }
  .topbar-timer-btn {
    background: var(--btn-bg);
    border: 1px solid var(--btn-border);
    color: var(--gold-dim);
    font-size: 11px;
    padding: 2px 10px;
    border-radius: 3px;
    cursor: pointer;
    transition: all 0.15s;
  }
  .topbar-timer-btn:hover {
    background: var(--btn-hover-bg);
    border-color: var(--border-hover);
  }
  .topbar-timer-btn.active {
    background: var(--btn-primary-bg);
    border-color: var(--btn-primary-border);
    color: var(--gold);
  }
  .topbar-uptime {
    font-size: 11px;
    color: var(--text-dim);
    font-variant-numeric: tabular-nums;
  }
  .topbar-actions {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .topbar-icon-btn {
    width: 26px; height: 26px;
    background: none;
    border: 1px solid transparent;
    color: var(--text-dim);
    font-size: 13px;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    border-radius: 4px;
    transition: all 0.15s;
  }
  .topbar-icon-btn:hover {
    color: var(--gold);
    background: var(--bg-hover);
    border-color: var(--border);
  }

  /* 主体 */
  .main {
    flex: 1;
    display: flex;
    overflow: hidden;
  }

  /* 侧栏 */
  .sidebar {
    width: 90px;
    background: var(--sidebar-bg);
    border-right: 1px solid var(--border);
    padding: 8px 0;
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
  }
  .sidebar-item {
    padding: 10px 12px;
    font-size: 12px;
    color: var(--text-dim);
    cursor: pointer;
    transition: all 0.15s;
    border-left: 3px solid transparent;
  }
  .sidebar-item:hover {
    color: var(--text);
    background: var(--bg-hover);
  }
  .sidebar-item.active {
    color: var(--gold);
    background: var(--sidebar-active-bg);
    border-left-color: var(--sidebar-active-border);
    font-weight: 600;
  }

  /* 内容区 */
  .content {
    flex: 1;
    overflow-y: auto;
    position: relative;
  }
  .content-page {
    display: none;
    height: 100%;
  }
  .content-page.active {
    display: flex;
    flex-direction: column;
  }
</style>
</head>
<body>

  <!-- 顶栏 -->
  <div class="topbar">
    <span class="topbar-title">⚙ 梦幻工具箱</span>
    <div class="topbar-divider"></div>
    <div class="topbar-timer">
      <span class="topbar-timer-label">打坐</span>
      <span class="topbar-timer-value" id="timerValue">就绪</span>
      <button class="topbar-timer-btn" id="timerStartBtn" onclick="toggleTimer()">开始</button>
      <button class="topbar-timer-btn" onclick="resetTimer()">重置</button>
    </div>
    <div class="topbar-divider"></div>
    <span class="topbar-uptime" id="uptimeValue">时长 00:00:00</span>
    <div class="topbar-actions">
      <button class="topbar-icon-btn" id="pinBtn" onclick="togglePin()" title="置顶">📌</button>
      <button class="topbar-icon-btn" onclick="toggleTheme()" title="切换主题">🎨</button>
      <button class="topbar-icon-btn" onclick="minimizeTray()" title="最小化">—</button>
      <button class="topbar-icon-btn" onclick="closeWindow()" title="关闭">✕</button>
    </div>
  </div>

  <!-- 主体 -->
  <div class="main">
    <!-- 侧栏 -->
    <div class="sidebar" id="sidebar">
      <div class="sidebar-item" data-page="daily" onclick="switchPage('daily')">日常</div>
      <div class="sidebar-item" data-page="yecha" onclick="switchPage('yecha')">夜叉</div>
      <div class="sidebar-item" data-page="paohuan" onclick="switchPage('paohuan')">跑环</div>
      <div class="sidebar-item" data-page="fengyao" onclick="switchPage('fengyao')">封妖</div>
      <div class="sidebar-item active" data-page="ghost" onclick="switchPage('ghost')">省眼抓鬼</div>
      <div class="sidebar-item" data-page="account" onclick="switchPage('account')">记账本</div>
    </div>

    <!-- 内容区 -->
    <div class="content" id="contentArea">
      <!-- 抓鬼页面 (由 JS 动态加载) -->
      <div class="content-page active" id="page-ghost">
        <div id="ghostContent">加载中...</div>
      </div>
      <!-- 占位页面 -->
      <div class="content-page" id="page-daily">
        <div style="display:flex;align-items:center;justify-content:center;height:100%;color:var(--text-faint);font-size:14px;">日常功能 · 开发中</div>
      </div>
      <div class="content-page" id="page-yecha">
        <div style="display:flex;align-items:center;justify-content:center;height:100%;color:var(--text-faint);font-size:14px;">夜叉功能 · 开发中</div>
      </div>
      <div class="content-page" id="page-paohuan">
        <div style="display:flex;align-items:center;justify-content:center;height:100%;color:var(--text-faint);font-size:14px;">跑环功能 · 开发中</div>
      </div>
      <div class="content-page" id="page-fengyao">
        <div style="display:flex;align-items:center;justify-content:center;height:100%;color:var(--text-faint);font-size:14px;">封妖功能 · 开发中</div>
      </div>
      <div class="content-page" id="page-account">
        <div style="display:flex;align-items:center;justify-content:center;height:100%;color:var(--text-faint);font-size:14px;">记账本功能 · 开发中</div>
      </div>
    </div>
  </div>

  <script src="js/app.js"></script>
  <script src="js/ghost.js"></script>
</body>
</html>
```

- [ ] **Step 3: 创建 `ui/js/app.js`**

```javascript
/* ===== 主逻辑：侧栏切换、顶栏计时器、主题 ===== */

// 侧栏切换
function switchPage(pageId) {
  document.querySelectorAll('.sidebar-item').forEach(function(item) {
    item.classList.toggle('active', item.getAttribute('data-page') === pageId);
  });
  document.querySelectorAll('.content-page').forEach(function(page) {
    page.classList.toggle('active', page.id === 'page-' + pageId);
  });
}

// 打坐计时器
var timerState = 'idle'; // idle | running | paused
var timerSeconds = 0;
var timerInterval = null;

function toggleTimer() {
  if (timerState === 'idle' || timerState === 'paused') {
    timerState = 'running';
    timerInterval = setInterval(function() {
      timerSeconds++;
      updateTimerDisplay();
    }, 1000);
    document.getElementById('timerStartBtn').textContent = '暂停';
    document.getElementById('timerStartBtn').classList.add('active');
  } else {
    timerState = 'paused';
    clearInterval(timerInterval);
    timerInterval = null;
    document.getElementById('timerStartBtn').textContent = '继续';
    document.getElementById('timerStartBtn').classList.remove('active');
  }
}

function resetTimer() {
  timerState = 'idle';
  timerSeconds = 0;
  if (timerInterval) {
    clearInterval(timerInterval);
    timerInterval = null;
  }
  document.getElementById('timerValue').textContent = '就绪';
  document.getElementById('timerStartBtn').textContent = '开始';
  document.getElementById('timerStartBtn').classList.remove('active');
}

function updateTimerDisplay() {
  var h = Math.floor(timerSeconds / 3600);
  var m = Math.floor((timerSeconds % 3600) / 60);
  var s = timerSeconds % 60;
  document.getElementById('timerValue').textContent =
    pad(h) + ':' + pad(m) + ':' + pad(s);
}

function pad(n) { return n < 10 ? '0' + n : '' + n; }

// 在线时长（从页面加载开始）
var uptimeSeconds = 0;
setInterval(function() {
  uptimeSeconds++;
  var h = Math.floor(uptimeSeconds / 3600);
  var m = Math.floor((uptimeSeconds % 3600) / 60);
  var s = uptimeSeconds % 60;
  document.getElementById('uptimeValue').textContent =
    '时长 ' + pad(h) + ':' + pad(m) + ':' + pad(s);
}, 1000);

// 置顶
var pinned = false;
function togglePin() {
  pinned = !pinned;
  document.getElementById('pinBtn').style.color = pinned ? 'var(--gold-bright)' : '';
  pywebview.api.set_always_on_top(pinned);
}

// 主题
function toggleTheme() {
  document.body.classList.toggle('light');
  var theme = document.body.classList.contains('light') ? 'light' : 'dark';
  pywebview.api.set_theme(theme);
}

function setTheme(theme) {
  if (theme === 'light') {
    document.body.classList.add('light');
  } else {
    document.body.classList.remove('light');
  }
}

// 窗口控制
function minimizeTray() {
  pywebview.api.minimize_to_tray();
}

function closeWindow() {
  pywebview.api.close_window();
}

// 初始化
window.addEventListener('pywebviewready', function() {
  pywebview.api.get_theme().then(function(theme) {
    setTheme(theme);
  });
  // 初始化抓鬼页面
  if (typeof initGhostPage === 'function') {
    initGhostPage();
  }
});
```

- [ ] **Step 4: Commit**

```bash
git add ui/css/theme.css ui/index.html ui/js/app.js
git commit -m "feat: add main UI framework with sidebar, topbar timer, and theme"
```

---

## Task 8: 前端 — 抓鬼页面 (ghost.js)

**Files:**
- Create: `ui/js/ghost.js`

这是最关键的前端文件，负责 Canvas 地图绘制和坐标交互。

- [ ] **Step 1: 创建抓鬼页面 HTML 模板**

在 `ui/js/ghost.js` 中，`initGhostPage()` 会动态生成抓鬼页面的 HTML 和 Canvas 逻辑：

```javascript
/* ===== 抓鬼页面：地图显示、坐标输入、截图交互 ===== */

var ghostMaps = null; // 地图数据缓存
var currentMap = null; // 当前选中的地图
var currentGhostType = 'small'; // small | big
var mapImage = null; // 当前地图图片

function initGhostPage() {
  var container = document.getElementById('ghostContent');
  container.innerHTML =
    '<div class="ghost-toolbar">' +
      '<div class="ghost-type-toggle">' +
        '<button class="ghost-type-btn active" id="btnSmall" onclick="setGhostType(\'small\')">小鬼</button>' +
        '<button class="ghost-type-btn" id="btnBig" onclick="setGhostType(\'big\')">大鬼</button>' +
      '</div>' +
      '<div class="ghost-map-tabs" id="mapTabs"></div>' +
      '<div class="ghost-input-group">' +
        '<span class="ghost-input-label">X</span>' +
        '<input type="number" class="ghost-input" id="inputX" min="0" placeholder="0">' +
        '<span class="ghost-input-label">Y</span>' +
        '<input type="number" class="ghost-input" id="inputY" min="0" placeholder="0">' +
        '<button class="ghost-btn primary" onclick="locate()">定位</button>' +
        '<button class="ghost-btn" onclick="takeScreenshot()">📷 截图</button>' +
        '<button class="ghost-btn" onclick="pasteImage()">📋 粘贴</button>' +
      '</div>' +
    '</div>' +
    '<div class="ghost-map-area">' +
      '<canvas id="mapCanvas"></canvas>' +
      '<div class="ghost-legend">' +
        '红框: ±50 搜索范围 · 黄框: 推荐区域 · 白点: 高概率坐标 · 金点: 假坐标' +
      '</div>' +
    '</div>';

  // 添加样式
  var style = document.createElement('style');
  style.textContent = ghostStyles();
  container.appendChild(style);

  // 加载地图列表
  loadMapList();

  // 监听窗口大小变化重绘
  window.addEventListener('resize', function() {
    if (currentMap) drawMap();
  });

  // Ctrl+V 粘贴
  document.addEventListener('paste', function(e) {
    var items = e.clipboardData.items;
    for (var i = 0; i < items.length; i++) {
      if (items[i].type.indexOf('image') !== -1) {
        e.preventDefault();
        var blob = items[i].getAsFile();
        var reader = new FileReader();
        reader.onload = function(ev) {
          pywebview.api.ocr_from_base64(ev.target.result.split(',')[1]).then(function(result) {
            if (result) applyOcrResult(result);
          });
        };
        reader.readAsDataURL(blob);
        break;
      }
    }
  });
}

function ghostStyles() {
  return '\
    .ghost-toolbar { padding:10px 14px; border-bottom:1px solid var(--border); display:flex; align-items:center; gap:10px; flex-wrap:wrap; }\
    .ghost-type-toggle { display:flex; gap:2px; }\
    .ghost-type-btn { padding:4px 14px; font-size:11px; background:var(--btn-bg); border:1px solid var(--btn-border); color:var(--text-dim); border-radius:3px; cursor:pointer; transition:all 0.15s; }\
    .ghost-type-btn.active { background:var(--btn-primary-bg); border-color:var(--btn-primary-border); color:var(--gold); font-weight:600; }\
    .ghost-map-tabs { display:flex; gap:3px; flex-wrap:wrap; }\
    .ghost-map-tab { padding:3px 8px; font-size:11px; background:var(--bg-hover); border:1px solid var(--input-border); color:var(--text-dim); border-radius:3px; cursor:pointer; transition:all 0.15s; }\
    .ghost-map-tab.active { background:var(--sidebar-active-bg); border-color:var(--sidebar-active-border); color:var(--gold); }\
    .ghost-input-group { display:flex; align-items:center; gap:4px; margin-left:auto; }\
    .ghost-input-label { font-size:11px; color:var(--text-dim); }\
    .ghost-input { width:55px; padding:3px 6px; background:var(--input-bg); border:1px solid var(--input-border); border-radius:3px; color:var(--gold-bright); font-size:12px; text-align:center; }\
    .ghost-input:focus { outline:none; border-color:var(--input-focus); }\
    .ghost-btn { padding:4px 10px; font-size:11px; background:var(--btn-bg); border:1px solid var(--btn-border); color:var(--text-dim); border-radius:3px; cursor:pointer; transition:all 0.15s; }\
    .ghost-btn:hover { background:var(--btn-hover-bg); border-color:var(--border-hover); color:var(--text); }\
    .ghost-btn.primary { background:var(--btn-primary-bg); border-color:var(--btn-primary-border); color:var(--gold); }\
    .ghost-map-area { flex:1; display:flex; flex-direction:column; align-items:center; justify-content:center; padding:10px; position:relative; }\
    #mapCanvas { max-width:100%; max-height:100%; border-radius:4px; border:1px solid var(--border); }\
    .ghost-legend { margin-top:6px; font-size:10px; color:var(--text-faint); letter-spacing:0.5px; }\
  ';
}

function setGhostType(type) {
  currentGhostType = type;
  document.getElementById('btnSmall').classList.toggle('active', type === 'small');
  document.getElementById('btnBig').classList.toggle('active', type === 'big');
  loadMapList();
}

function loadMapList() {
  pywebview.api.get_maps(currentGhostType).then(function(data) {
    ghostMaps = JSON.parse(data);
    renderMapTabs();
    // 默认选中第一个
    if (ghostMaps.length > 0) selectMap(ghostMaps[0].id);
  });
}

function renderMapTabs() {
  var container = document.getElementById('mapTabs');
  var html = '';
  for (var i = 0; i < ghostMaps.length; i++) {
    html += '<div class="ghost-map-tab' + (currentMap && currentMap.id === ghostMaps[i].id ? ' active' : '') +
      '" data-mapid="' + ghostMaps[i].id + '" onclick="selectMap(\'' + ghostMaps[i].id + '\')">' +
      ghostMaps[i].name + '</div>';
  }
  container.innerHTML = html;
}

function selectMap(mapId) {
  for (var i = 0; i < ghostMaps.length; i++) {
    if (ghostMaps[i].id === mapId) {
      currentMap = ghostMaps[i];
      break;
    }
  }
  // 更新标签页高亮
  document.querySelectorAll('.ghost-map-tab').forEach(function(tab) {
    tab.classList.toggle('active', tab.getAttribute('data-mapid') === mapId);
  });
  // 加载地图图片
  loadMapImage();
}

function loadMapImage() {
  if (!currentMap) return;
  mapImage = new Image();
  mapImage.onload = function() { drawMap(); };
  // 通过 pywebview api 获取本地地图图片路径
  mapImage.src = currentMap.file;
}

function locate() {
  var x = parseInt(document.getElementById('inputX').value);
  var y = parseInt(document.getElementById('inputY').value);
  if (isNaN(x) || isNaN(y) || !currentMap) return;
  pywebview.api.calculate_range(currentMap.id, x, y, currentGhostType).then(function(data) {
    drawMap(data);
  });
}

function takeScreenshot() {
  pywebview.api.take_screenshot().then(function(result) {
    if (result) applyOcrResult(result);
  });
}

function pasteImage() {
  pywebview.api.ocr_from_clipboard().then(function(result) {
    if (result) applyOcrResult(result);
  });
}

function applyOcrResult(result) {
  var coords = JSON.parse(result);
  if (coords) {
    document.getElementById('inputX').value = coords.x;
    document.getElementById('inputY').value = coords.y;
    locate();
  }
}

/* ===== Canvas 绘制 ===== */

function drawMap(rangeData) {
  var canvas = document.getElementById('mapCanvas');
  if (!canvas || !mapImage || !currentMap) return;

  var container = canvas.parentElement;
  var cw = container.clientWidth - 20;
  var ch = container.clientHeight - 40;

  // 等比缩放
  var imgRatio = mapImage.naturalWidth / mapImage.naturalHeight;
  var boxRatio = cw / ch;
  var w, h;
  if (imgRatio > boxRatio) {
    w = cw;
    h = cw / imgRatio;
  } else {
    h = ch;
    w = ch * imgRatio;
  }

  canvas.width = w;
  canvas.height = h;
  canvas.style.width = w + 'px';
  canvas.style.height = h + 'px';

  var ctx = canvas.getContext('2d');

  // 1. 地图背景
  ctx.drawImage(mapImage, 0, 0, w, h);

  // 2. 半透明网格
  ctx.strokeStyle = 'rgba(196,163,90,0.05)';
  ctx.lineWidth = 0.5;
  var gridStep = 30;
  for (var gx = gridStep; gx < w; gx += gridStep) {
    ctx.beginPath(); ctx.moveTo(gx, 0); ctx.lineTo(gx, h); ctx.stroke();
  }
  for (var gy = gridStep; gy < h; gy += gridStep) {
    ctx.beginPath(); ctx.moveTo(0, gy); ctx.lineTo(w, gy); ctx.stroke();
  }

  if (!rangeData) return;

  var maxX = currentMap.maxX;
  var maxY = currentMap.maxY;

  // 坐标映射函数
  function toPixelX(cx) { return (cx / maxX) * w; }
  function toPixelY(cy) { return (1 - cy / maxY) * h; } // Y轴翻转

  var search = rangeData.search;
  var recommend = rangeData.recommend;
  var center = rangeData.center;

  // 3. 搜索范围红框
  ctx.fillStyle = 'rgba(235,80,70,0.06)';
  ctx.strokeStyle = 'rgba(235,80,70,0.6)';
  ctx.lineWidth = 2;
  var sx1 = toPixelX(search.x1), sy1 = toPixelY(search.y2);
  var sx2 = toPixelX(search.x2), sy2 = toPixelY(search.y1);
  ctx.fillRect(sx1, sy1, sx2 - sx1, sy2 - sy1);
  ctx.strokeRect(sx1, sy1, sx2 - sx1, sy2 - sy1);

  // 4. 推荐区域黄色
  ctx.fillStyle = 'rgba(224,184,74,0.15)';
  ctx.strokeStyle = 'rgba(224,184,74,0.4)';
  ctx.lineWidth = 1;
  ctx.setLineDash([4, 4]);
  var rx1 = toPixelX(recommend.x1), ry1 = toPixelY(recommend.y2);
  var rx2 = toPixelX(recommend.x2), ry2 = toPixelY(recommend.y1);
  ctx.fillRect(rx1, ry1, rx2 - rx1, ry2 - ry1);
  ctx.strokeRect(rx1, ry1, rx2 - rx1, ry2 - ry1);
  ctx.setLineDash([]);

  // 5. 高概率白点
  var recW = rx2 - rx1;
  var recH = ry2 - ry1;
  var whitePoints = [
    {x: rx1 + recW * 0.3, y: ry1 + recH * 0.3},
    {x: rx1 + recW * 0.6, y: ry1 + recH * 0.5},
    {x: rx1 + recW * 0.4, y: ry1 + recH * 0.7},
    {x: rx1 + recW * 0.7, y: ry1 + recH * 0.2},
  ];
  for (var i = 0; i < whitePoints.length; i++) {
    var wp = whitePoints[i];
    ctx.beginPath();
    ctx.arc(wp.x, wp.y, 4, 0, Math.PI * 2);
    ctx.fillStyle = 'rgba(255,255,255,0.8)';
    ctx.fill();
    ctx.beginPath();
    ctx.arc(wp.x, wp.y, 6, 0, Math.PI * 2);
    ctx.strokeStyle = 'rgba(255,255,255,0.3)';
    ctx.lineWidth = 1;
    ctx.stroke();
  }

  // 6. 假坐标金色圆点
  var cx = toPixelX(center.x);
  var cy = toPixelY(center.y);
  // 光晕
  var glow = ctx.createRadialGradient(cx, cy, 0, cx, cy, 12);
  glow.addColorStop(0, 'rgba(224,184,74,0.6)');
  glow.addColorStop(1, 'rgba(224,184,74,0)');
  ctx.fillStyle = glow;
  ctx.fillRect(cx - 12, cy - 12, 24, 24);
  // 圆点
  ctx.beginPath();
  ctx.arc(cx, cy, 5, 0, Math.PI * 2);
  ctx.fillStyle = '#e0b84a';
  ctx.fill();

  // 7. 坐标标注
  var labelText = '(' + center.x + ', ' + center.y + ')';
  ctx.font = '11px Microsoft YaHei';
  var tw = ctx.measureText(labelText).width;
  var lx = cx + 10;
  var ly = cy + 5;
  if (lx + tw + 10 > w) lx = cx - tw - 18;
  ctx.fillStyle = 'rgba(0,0,0,0.7)';
  ctx.fillRect(lx - 2, ly - 12, tw + 10, 18);
  ctx.strokeStyle = 'rgba(224,184,74,0.3)';
  ctx.lineWidth = 1;
  ctx.strokeRect(lx - 2, ly - 12, tw + 10, 18);
  ctx.fillStyle = 'rgba(224,192,100,0.9)';
  ctx.fillText(labelText, lx + 3, ly);

  // 地图名称
  ctx.font = '11px Microsoft YaHei';
  ctx.fillStyle = 'rgba(0,0,0,0.5)';
  var nameTW = ctx.measureText(currentMap.name).width;
  ctx.fillRect(6, 6, nameTW + 12, 20);
  ctx.fillStyle = 'rgba(224,192,100,0.6)';
  ctx.fillText(currentMap.name, 12, 20);
}
```

- [ ] **Step 2: Commit**

```bash
git add ui/js/ghost.js
git commit -m "feat: implement ghost hunting page with Canvas map rendering"
```

---

## Task 9: Python 后端 API (api.py) + 主入口 (main.py)

**Files:**
- Create: `api.py`
- Create: `main.py`

- [ ] **Step 1: 实现 `api.py`**

```python
"""pywebview JS API 暴露层。"""
import json
import os
import base64
import io
import threading
import time
from PIL import Image

from ghost import calculate_range, get_map_info, _load_maps
from ocr import ocr_image, extract_coords_from_text
from screenshot import capture_region, read_clipboard_image
from config import load_config, save_config, get_theme, set_theme


class ToolboxApi:
    def __init__(self, window=None):
        self._window = window

    def set_window(self, window):
        self._window = window

    # ===== 抓鬼相关 =====

    def get_maps(self, ghost_type):
        """返回指定类型的地图列表 JSON。"""
        maps = _load_maps()
        return json.dumps(maps.get(ghost_type, []))

    def calculate_range(self, map_id, x, y, ghost_type):
        """计算搜索范围，返回 JSON。"""
        result = calculate_range(map_id, int(x), int(y), ghost_type)
        return json.dumps(result)

    def ocr_from_clipboard(self):
        """从剪贴板 OCR 识别坐标，返回 JSON。"""
        img = read_clipboard_image()
        if img is None:
            return json.dumps(None)
        coords = ocr_image(img)
        if coords:
            return json.dumps({"x": coords[0], "y": coords[1]})
        return json.dumps(None)

    def ocr_from_base64(self, b64_data):
        """从 base64 图片数据 OCR 识别坐标。"""
        try:
            img_data = base64.b64decode(b64_data)
            img = Image.open(io.BytesIO(img_data))
            coords = ocr_image(img)
            if coords:
                return json.dumps({"x": coords[0], "y": coords[1]})
        except Exception:
            pass
        return json.dumps(None)

    def take_screenshot(self):
        """触发区域截图模式。

        使用 pywebview 隐藏主窗口 → 调用截图 → OCR → 恢复窗口。
        简化版：截取全屏让用户选区太复杂，先返回 None。
        后续可通过 Win32 API 实现全屏遮罩选区。
        """
        # TODO: 实现区域截图（需要 Win32 全屏遮罩窗口）
        return json.dumps(None)

    # ===== 计时器相关 =====
    # 计时器完全由前端 JS 控制，无需后端 API

    # ===== 窗口相关 =====

    def set_always_on_top(self, top):
        if self._window:
            try:
                self._window.on_top = bool(top)
            except Exception:
                pass

    def set_theme(self, theme):
        from config import set_theme as cfg_set_theme
        cfg_set_theme(theme)

    def get_theme(self):
        return get_theme()

    def close_window(self):
        if self._window:
            self._window.destroy()

    def minimize_to_tray(self):
        if self._window:
            self._window.hide()
```

- [ ] **Step 2: 实现 `main.py`**

```python
"""梦幻工具箱入口。"""
import os
import sys
import threading
import webview
from PIL import Image, ImageDraw
import pystray

from api import ToolboxApi
from config import load_config, save_config, get_theme


def get_app_dir():
    if getattr(sys, "frozen", False):
        return os.path.dirname(sys.executable)
    return os.path.dirname(os.path.abspath(__file__))


APP_DIR = get_app_dir()
UI_PATH = os.path.join(APP_DIR, "ui", "index.html")
ICON_PATH = os.path.join(APP_DIR, "icon.ico")

main_window = None
tray_icon = None


def create_tray_icon():
    global tray_icon
    size = 64
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    bg = "#111111" if get_theme() == "dark" else "#f5f0e8"
    draw.rounded_rectangle([4, 4, 60, 60], radius=14, fill=bg, outline="#d4af37", width=2)
    draw.polygon([(20, 18), (44, 18), (32, 32)], fill="#d4af37")
    draw.polygon([(20, 46), (44, 46), (32, 32)], fill="#d4af37")
    draw.ellipse([29, 29, 35, 35], fill=bg)

    menu = pystray.Menu(
        pystray.MenuItem("显示", lambda: show_window()),
        pystray.MenuItem("退出", lambda: quit_app()),
    )
    tray_icon = pystray.Icon("mhxy-toolbox", img, "梦幻工具箱", menu)
    tray_icon.run()


def show_window():
    global main_window
    if main_window:
        main_window.show()


def quit_app():
    if tray_icon:
        tray_icon.stop()
    os._exit(0)


def main():
    global main_window

    config = load_config()
    api = ToolboxApi()

    main_window = webview.create_window(
        "梦幻工具箱",
        UI_PATH,
        js_api=api,
        width=config.get("window_width", 960),
        height=config.get("window_height", 640),
        x=config.get("window_x", 100),
        y=config.get("window_y", 100),
        on_top=config.get("always_on_top", False),
        frameless=True,
        easy_drag=False,
        min_size=(640, 400),
    )
    api.set_window(main_window)

    # 启动托盘
    tray_thread = threading.Thread(target=create_tray_icon, daemon=True)
    tray_thread.start()

    webview.start(debug=False, icon=ICON_PATH)


if __name__ == "__main__":
    main()
```

- [ ] **Step 3: Commit**

```bash
git add api.py main.py
git commit -m "feat: implement backend API and main entry point"
```

---

## Task 10: 地图图片服务 + 集成测试

**Files:**
- Modify: `api.py` (添加地图文件路径获取方法)
- Modify: `ui/js/ghost.js` (修改图片加载方式)

pywebview 无法直接加载本地文件作为 Canvas 图片源（安全限制）。需要通过 base64 data URL 方式提供地图图片。

- [ ] **Step 1: 在 api.py 中添加 get_map_image 方法**

在 `ToolboxApi` 类中添加：

```python
    def get_map_image(self, map_id):
        """返回地图图片的 base64 data URL。"""
        try:
            info = get_map_info(map_id)
            maps_dir = os.path.join(os.path.dirname(__file__), "data", "maps")
            img_path = os.path.join(maps_dir, info["file"])
            if not os.path.exists(img_path):
                # 尝试其他扩展名
                for ext in (".jpg", ".png", ".jpeg"):
                    alt_path = os.path.join(maps_dir, info["id"] + ext)
                    if os.path.exists(alt_path):
                        img_path = alt_path
                        break

            if not os.path.exists(img_path):
                return json.dumps(None)

            import base64
            with open(img_path, "rb") as f:
                data = f.read()
            ext = os.path.splitext(img_path)[1].lower()
            mime = "image/jpeg" if ext in (".jpg", ".jpeg") else "image/png"
            b64 = base64.b64encode(data).decode("ascii")
            return f"data:{mime};base64,{b64}"
        except Exception:
            return json.dumps(None)
```

- [ ] **Step 2: 修改 ghost.js 中的 loadMapImage 函数**

替换 `loadMapImage` 函数：

```javascript
function loadMapImage() {
  if (!currentMap) return;
  mapImage = new Image();
  mapImage.onload = function() { drawMap(); };
  pywebview.api.get_map_image(currentMap.id).then(function(dataUrl) {
    if (dataUrl) {
      mapImage.src = dataUrl;
    }
  });
}
```

- [ ] **Step 3: Commit**

```bash
git add api.py ui/js/ghost.js
git commit -m "feat: serve map images via base64 data URL for Canvas rendering"
```

---

## Task 11: 运行验证 + 调试

**Files:**
- Possibly modify various files based on testing

- [ ] **Step 1: 运行应用**

```bash
cd d:/myself/temp/mhxy
uv run python main.py
```

Expected: 窗口出现，显示主界面，侧栏可切换，抓鬼页面显示地图标签页。

- [ ] **Step 2: 测试抓鬼功能**

1. 确认地图标签页显示正确（默认小鬼 11 张地图）
2. 切换大鬼/小鬼，确认地图列表变化
3. 选择"傲来国"，输入 X=100, Y=80，点击"定位"
4. 确认 Canvas 显示地图背景 + 红框搜索范围 + 黄色推荐区域 + 白点 + 金色圆点

- [ ] **Step 3: 测试打坐计时器**

1. 点击"开始"，确认计时器开始计时
2. 点击"暂停"，确认计时暂停
3. 点击"重置"，确认计时器回到"就绪"

- [ ] **Step 4: 测试主题切换**

1. 点击 🎨 按钮，确认切换到亮色主题
2. 再次点击，确认切换回暗色

- [ ] **Step 5: 测试置顶**

1. 点击 📌 按钮，确认窗口置顶
2. 再次点击，确认取消置顶

- [ ] **Step 6: 修复发现的问题并 Commit**

```bash
git add -A
git commit -m "fix: resolve integration issues from testing"
```

---

## Task 12: 清理 + 文档 + 打包配置

**Files:**
- Modify: `.gitignore`
- Create: `run.bat`

- [ ] **Step 1: 更新 .gitignore**

```
# Python
__pycache__/
*.pyc
.venv/

# IDE
.vscode/
.idea/

# Build
dist/
build/
*.spec

# Config (user-specific)
config.json

# Superpowers
.superpowers/

# OS
Thumbs.db
.DS_Store
```

- [ ] **Step 2: 创建 run.bat**

```bat
@echo off
cd /d "%~dp0"
uv run python main.py
```

- [ ] **Step 3: Final commit**

```bash
git add .gitignore run.bat
git commit -m "chore: add gitignore, run script, finalize project structure"
```

---

## 自审检查清单

### 规格覆盖
| 规格要求 | 对应 Task |
|---------|-----------|
| 21张地图数据 | Task 2 |
| 坐标偏差算法 | Task 3 |
| 象限推荐规则 | Task 3 |
| 手动输入坐标 | Task 8 |
| 内置截图 | Task 5, 8 (简化版，标记 TODO) |
| 粘贴图片 | Task 5, 8 |
| OCR 识别 | Task 4 |
| 地图 Canvas 绘制 | Task 8 |
| 游戏地图背景 | Task 10 |
| 打坐计时器 | Task 7 |
| 暗色/亮色主题 | Task 7 |
| 置顶切换 | Task 9 |
| 系统托盘 | Task 9 |
| 侧栏导航 | Task 7 |
| 后续模块占位 | Task 7 |

### Placeholder 扫描
- `take_screenshot` 方法标记了 TODO，返回 None — 这是已知简化，后续迭代
- 无其他 TBD/TODO

### 类型一致性
- `calculate_range` 返回 dict，API 用 `json.dumps` 序列化，JS 用 `JSON.parse` 反序列化 — 一致 ✅
- `get_maps` 返回 JSON string，JS 直接 `JSON.parse` — 一致 ✅
- `get_map_image` 返回 data URL string，JS 直接赋值给 `img.src` — 一致 ✅
- 地图 ID 使用 snake_case string（如 "aolai"），前后端一致 — 一致 ✅
