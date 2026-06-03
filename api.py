"""pywebview JS API 暴露层。"""
import json
import os
import base64
import io
from PIL import Image

from ghost import calculate_range, get_map_info, _load_maps
from ocr import ocr_image
from screenshot import read_clipboard_image
from config import get_theme, set_theme as cfg_set_theme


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
        """截取全屏并 OCR 识别坐标。"""
        try:
            from PIL import ImageGrab
            import io
            import base64
            img = ImageGrab.grab()
            coords = ocr_image(img)
            if coords:
                return json.dumps({"x": coords[0], "y": coords[1]})
        except Exception:
            pass
        return json.dumps(None)

    def get_map_image(self, map_id):
        """返回地图图片的 base64 data URL。"""
        try:
            info = get_map_info(map_id)
            maps_dir = os.path.join(os.path.dirname(os.path.abspath(__file__)), "data", "maps")
            img_path = os.path.join(maps_dir, info["file"])
            if not os.path.exists(img_path):
                for ext in (".jpg", ".png", ".jpeg"):
                    alt_path = os.path.join(maps_dir, info["id"] + ext)
                    if os.path.exists(alt_path):
                        img_path = alt_path
                        break
            if not os.path.exists(img_path):
                return json.dumps(None)
            with open(img_path, "rb") as f:
                data = f.read()
            ext = os.path.splitext(img_path)[1].lower()
            mime = "image/jpeg" if ext in (".jpg", ".jpeg") else "image/png"
            b64 = base64.b64encode(data).decode("ascii")
            return f"data:{mime};base64,{b64}"
        except Exception:
            return json.dumps(None)

    # ===== 窗口相关 =====

    def set_always_on_top(self, top):
        if self._window:
            try:
                self._window.on_top = bool(top)
            except Exception:
                pass

    def set_theme(self, theme):
        cfg_set_theme(theme)

    def save_theme(self, theme):
        cfg_set_theme(theme)

    def get_theme(self):
        return get_theme()

    def close_window(self):
        if self._window:
            self._window.destroy()

    def minimize_to_tray(self):
        if self._window:
            self._window.hide()
