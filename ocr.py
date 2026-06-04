"""OCR 模块 - 识别截图中的坐标数字和地图名称。

使用 rapidocr-onnxruntime，模型自带无需额外下载。
优化：限制线程数 + 缩小图片，减少游戏卡顿。
"""
import json
import re
from pathlib import Path
from PIL import Image, ImageEnhance

# OCR 引擎（懒加载）
_rapidocr_engine = None

# 地图名 → 地图 ID 映射表（懒加载）
_map_name_to_id: dict[str, str] | None = None


def _get_rapidocr_engine():
    """获取 RapidOCR 引擎（备选）。"""
    global _rapidocr_engine
    if _rapidocr_engine is None:
        try:
            import onnxruntime
            onnxruntime.set_default_logger_verbosity(0)
            sess_options = onnxruntime.SessionOptions()
            sess_options.intra_op_num_threads = 1
            sess_options.inter_op_num_threads = 1
            sess_options.execution_mode = onnxruntime.ExecutionMode.ORT_SEQUENTIAL

            from rapidocr_onnxruntime import RapidOCR
            _rapidocr_engine = RapidOCR()
            _rapidocr_engine._session_options = sess_options
        except Exception:
            pass
    return _rapidocr_engine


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
        rf"(?<!\d)(\d{{2,3}})\s*[,，.。、\s]\s*(\d{{2,3}})(?!\d)",
    ]

    for pattern in patterns:
        match = re.search(pattern, text)
        if match:
            x, y = int(match.group(1)), int(match.group(2))
            if 0 <= x <= 999 and 0 <= y <= 999:
                return (x, y)

    return None


def extract_ghost_index(text: str) -> int | None:
    """从文本中提取第几只鬼的序号。

    匹配模式：第X只、第X个、X/10 等。
    """
    patterns = [
        r"第\s*(\d{1,2})\s*[只个]",
        r"(\d{1,2})\s*/\s*10",
        r"[第当]?\s*[前目]?\s*(\d{1,2})\s*[只个条]",
    ]
    for pattern in patterns:
        match = re.search(pattern, text)
        if match:
            idx = int(match.group(1))
            if 1 <= idx <= 10:
                return idx
    return None


def extract_map_id_from_text(text: str) -> str | None:
    """从文本中匹配地图名称，返回地图 ID 或 None。"""
    name_table = _get_map_name_table()

    for name, map_id in name_table.items():
        if name in text:
            return map_id

    for name, map_id in name_table.items():
        if len(name) >= 3:
            match_count = sum(1 for c in name if c in text)
            if match_count / len(name) >= 0.7:
                return map_id

    return None


def _ocr_rapidocr(img: Image.Image) -> str | None:
    """使用 RapidOCR 识别图片文本。"""
    try:
        # 降低当前线程优先级，避免影响游戏
        import ctypes
        THREAD_PRIORITY_BELOW_NORMAL = -1
        THREAD_PRIORITY_LOWEST = -2
        ctypes.windll.kernel32.SetThreadPriority(
            ctypes.windll.kernel32.GetCurrentThread(),
            THREAD_PRIORITY_LOWEST
        )

        engine = _get_rapidocr_engine()
        if engine is None:
            return None
        result, _ = engine(img)
        if result:
            return " ".join([str(item[1]) for item in result])
    except Exception:
        pass
    return None


def ocr_image(img: Image.Image) -> tuple[int, int] | None:
    """对图片执行 OCR 并提取坐标。"""
    result = ocr_image_full(img)
    if result and result.get("x") is not None:
        return (result["x"], result["y"])
    return None


def ocr_image_full(img: Image.Image) -> dict | None:
    """对图片执行 OCR，提取坐标和地图名。

    优化：缩小大图 + 限制线程，减少游戏卡顿。

    Returns:
        {"x": int, "y": int, "map_id": str|None, "ghost_index": int|None} 或 None
    """
    # 缩小图片加速识别（坐标数字不需要高分辨率）
    max_size = 600
    if img.width > max_size or img.height > max_size:
        ratio = min(max_size / img.width, max_size / img.height)
        new_w = int(img.width * ratio)
        new_h = int(img.height * ratio)
        img = img.resize((new_w, new_h), Image.LANCZOS)

    for preprocess in (False, True):
        try:
            all_text = _ocr_rapidocr(preprocess_image(img) if preprocess else img)
            if all_text:
                coords = extract_coords_from_text(all_text)
                map_id = extract_map_id_from_text(all_text)
                ghost_idx = extract_ghost_index(all_text)
                if coords:
                    return {
                        "x": coords[0],
                        "y": coords[1],
                        "map_id": map_id,
                        "ghost_index": ghost_idx,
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
