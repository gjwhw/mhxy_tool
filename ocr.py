"""OCR 模块 - 识别截图中的坐标数字和地图名称。

使用 rapidocr-onnxruntime（纯 Python 安装，无需系统级依赖）。
打包进 exe 后在任何电脑都能直接用，不需要额外安装。
"""
import json
import re
from pathlib import Path
from PIL import Image, ImageEnhance

# RapidOCR 引擎（懒加载，首次使用时初始化）
_ocr_engine = None

# 地图名 → 地图 ID 映射表（懒加载）
_map_name_to_id: dict[str, str] | None = None


def _get_engine():
    global _ocr_engine
    if _ocr_engine is None:
        from rapidocr_onnxruntime import RapidOCR
        _ocr_engine = RapidOCR()
    return _ocr_engine


def _get_map_name_table() -> dict[str, str]:
    """加载地图名 → ID 映射表。"""
    global _map_name_to_id
    if _map_name_to_id is None:
        maps_path = Path(__file__).parent / "data" / "maps.json"
        with maps_path.open(encoding="utf-8") as f:
            data = json.load(f)
        _map_name_to_id = {}
        for category in ("small", "big"):
            for m in data.get(category, []):
                _map_name_to_id[m["name"]] = m["id"]
                # 同时加入不带"城"/"国"等后缀的简写，提高匹配率
                short = m["name"].rstrip("城国山村洲洞层")
                if short and short != m["name"]:
                    _map_name_to_id[short] = m["id"]
    return _map_name_to_id


def preprocess_image(img: Image.Image) -> Image.Image:
    """预处理图片：灰度化 → 对比度增强 → 二值化 → 返回灰度图"""
    gray = img.convert("L")
    enhancer = ImageEnhance.Contrast(gray)
    enhanced = enhancer.enhance(2.0)
    threshold = 128
    binary = enhanced.point(lambda p: 255 if p > threshold else 0, "L")
    return binary


def extract_coords_from_text(text: str) -> tuple[int, int] | None:
    """从文本中提取坐标，返回 (x, y) 或 None。"""
    num = r"(\d{1,3})"
    comma = r"\s*[,，]\s*"

    patterns = [
        rf"坐标\s*[：:]\s*{num}{comma}{num}",
        rf"\({num}{comma}{num}\)",
        rf"{num}{comma}{num}",
        # OCR 可能丢失逗号，用连续数字模式：3位数+2~3位数
        rf"(?<!\d)(\d{{2,3}})\s*[,，.。、\s]\s*(\d{{2,3}})(?!\d)",
    ]

    for pattern in patterns:
        match = re.search(pattern, text)
        if match:
            x, y = int(match.group(1)), int(match.group(2))
            if 0 <= x <= 999 and 0 <= y <= 999:
                return (x, y)

    return None


def extract_map_id_from_text(text: str) -> str | None:
    """从文本中匹配地图名称，返回地图 ID 或 None。"""
    name_table = _get_map_name_table()

    # 先尝试完整匹配
    for name, map_id in name_table.items():
        if name in text:
            return map_id

    # 再尝试模糊匹配（OCR 可能识别错误，如"建邺"→"建耶"）
    # 简单的编辑距离容忍：检查是否有 80% 以上的字符重叠
    for name, map_id in name_table.items():
        if len(name) >= 3:
            match_count = sum(1 for c in name if c in text)
            if match_count / len(name) >= 0.7:
                return map_id

    return None


def ocr_image(img: Image.Image) -> tuple[int, int] | None:
    """对图片执行 OCR 并提取坐标。"""
    result = ocr_image_full(img)
    if result and result.get("x") is not None:
        return (result["x"], result["y"])
    return None


def ocr_image_full(img: Image.Image) -> dict | None:
    """对图片执行 OCR，提取坐标和地图名。

    Returns:
        {"x": int, "y": int, "map_id": str|None} 或 None
    """
    for preprocess in (False, True):
        try:
            engine = _get_engine()
            target = preprocess_image(img) if preprocess else img
            result, _ = engine(target)
            if result:
                # result 格式: [[bbox, text, confidence], ...]
                all_text = " ".join([str(item[1]) for item in result])
                coords = extract_coords_from_text(all_text)
                map_id = extract_map_id_from_text(all_text)

                if coords:
                    return {
                        "x": coords[0],
                        "y": coords[1],
                        "map_id": map_id,
                    }
        except Exception:
            pass

    return None


def ocr_from_clipboard() -> tuple[int, int] | None:
    """从剪贴板读取图片并 OCR 提取坐标。"""
    try:
        from PIL import ImageGrab
        img = ImageGrab.grabclipboard()
        if img is None:
            return None
        if not isinstance(img, Image.Image):
            return None
        return ocr_image(img)
    except Exception:
        return None
