"""OCR 模块 - 识别截图中的坐标数字。

使用 rapidocr-onnxruntime（纯 Python 安装，无需系统级依赖）。
打包进 exe 后在任何电脑都能直接用，不需要额外安装。
"""
import re
from PIL import Image, ImageEnhance

# RapidOCR 引擎（懒加载，首次使用时初始化）
_ocr_engine = None


def _get_engine():
    global _ocr_engine
    if _ocr_engine is None:
        from rapidocr_onnxruntime import RapidOCR
        _ocr_engine = RapidOCR()
    return _ocr_engine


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


def ocr_image(img: Image.Image) -> tuple[int, int] | None:
    """对图片执行 OCR 并提取坐标。"""
    try:
        engine = _get_engine()
        result, _ = engine(img)
        if result:
            # result 格式: [[bbox, text, confidence], ...]
            all_text = " ".join([str(item[1]) for item in result])
            coords = extract_coords_from_text(all_text)
            if coords:
                return coords
    except Exception:
        pass

    # 备选：尝试预处理后再识别
    try:
        engine = _get_engine()
        processed = preprocess_image(img)
        result, _ = engine(processed)
        if result:
            all_text = " ".join([str(item[1]) for item in result])
            return extract_coords_from_text(all_text)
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
