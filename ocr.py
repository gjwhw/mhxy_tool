"""OCR 模块 - 识别截图中的坐标数字"""

import re
from PIL import Image, ImageEnhance
import pytesseract


def preprocess_image(img: Image.Image) -> Image.Image:
    """预处理图片：灰度化 → 对比度增强(x2.0) → 二值化(阈值128) → 返回灰度图"""
    # 灰度化
    gray = img.convert("L")
    # 对比度增强
    enhancer = ImageEnhance.Contrast(gray)
    enhanced = enhancer.enhance(2.0)
    # 二值化（阈值128）
    threshold = 128
    binary = enhanced.point(lambda p: 255 if p > threshold else 0, "L")
    return binary


def extract_coords_from_text(text: str) -> tuple[int, int] | None:
    """从文本中提取坐标，返回 (x, y) 或 None。

    模式优先级:
    1. "坐标：XX, YY"
    2. "(XX, YY)"
    3. "XX, YY"（含中文逗号）
    """
    # 坐标范围 0-999
    num = r"(\d{1,3})"
    # 统一处理中英文逗号（可选空格）
    comma = r"\s*[,，]\s*"

    patterns = [
        # 优先级1: "坐标：XX, YY" 或 "坐标:XX, YY"
        rf"坐标\s*[：:]\s*{num}{comma}{num}",
        # 优先级2: "(XX, YY)"
        rf"\({num}{comma}{num}\)",
        # 优先级3: 裸坐标 "XX, YY"
        rf"{num}{comma}{num}",
    ]

    for pattern in patterns:
        match = re.search(pattern, text)
        if match:
            x, y = int(match.group(1)), int(match.group(2))
            if 0 <= x <= 999 and 0 <= y <= 999:
                return (x, y)

    return None


def ocr_image(img: Image.Image) -> tuple[int, int] | None:
    """对图片执行 OCR 并提取坐标。预处理 → pytesseract → 提取坐标。"""
    processed = preprocess_image(img)
    text = pytesseract.image_to_string(processed)
    return extract_coords_from_text(text)


def ocr_from_clipboard() -> tuple[int, int] | None:
    """从剪贴板读取图片并 OCR 提取坐标。"""
    from PIL import ImageGrab
    img = ImageGrab.grabclipboard()
    if img is None:
        return None
    return ocr_image(img)
