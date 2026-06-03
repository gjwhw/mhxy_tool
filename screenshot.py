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
