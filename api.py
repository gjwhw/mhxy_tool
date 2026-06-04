"""pywebview JS API 暴露层。"""
import json
import os
import base64
import io
from PIL import Image

from ghost import calculate_range, get_map_info, _load_maps
from ocr import ocr_image, ocr_image_full
from screenshot import read_clipboard_image, region_capture_screenshot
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
        """从剪贴板 OCR 识别坐标和地图，返回 JSON。"""
        img = read_clipboard_image()
        if img is None:
            return json.dumps(None)
        result = ocr_image_full(img)
        if result and result.get("x") is not None:
            return json.dumps(result)
        return json.dumps(None)

    def ocr_from_base64(self, b64_data):
        """从 base64 图片数据 OCR 识别坐标和地图。"""
        try:
            img_data = base64.b64decode(b64_data)
            img = Image.open(io.BytesIO(img_data))
            result = ocr_image_full(img)
            if result and result.get("x") is not None:
                return json.dumps(result)
        except Exception:
            pass
        return json.dumps(None)

    def take_screenshot(self):
        """区域截图并 OCR 识别坐标。

        先最小化工具箱窗口，然后进入区域选择模式，
        用户框选包含坐标数字的区域后自动 OCR 识别。
        结果通过 JS 回调传递给前端。
        """
        def on_captured(img):
            """截图回调：OCR 识别后通过 JS 回调通知前端。"""
            try:
                if img is not None:
                    result = ocr_image_full(img)
                    if result and result.get("x") is not None and self._window:
                        x = result["x"]
                        y = result["y"]
                        map_id = result.get("map_id")
                        ghost_idx = result.get("ghost_index")

                        # 构建完整的 JS，直接填值并定位
                        js_code = f'''
                        (function() {{
                          var xi = document.getElementById('ghostInputX');
                          var yi = document.getElementById('ghostInputY');
                          if (xi) xi.value = {x};
                          if (yi) yi.value = {y};
                          lastGhostIndex = {json.dumps(ghost_idx)};
                        '''
                        if map_id:
                            js_code += f'''
                              selectMap('{map_id}');
                              setTimeout(function() {{ locate(); }}, 600);
                            '''
                        else:
                            js_code += ' locate(); '
                        js_code += '})();'

                        self._window.evaluate_js(js_code)
                        return
                # 识别失败或取消
                if self._window:
                    self._window.evaluate_js(
                        "document.getElementById('ghostHint') && "
                        "(document.getElementById('ghostHint').textContent='⚠ 未识别到坐标，请重试') && "
                        "(document.getElementById('ghostHint').style.color='#e0504a')"
                    )
            except Exception:
                pass

        # 截图前不最小化窗口，保持可见

        region_capture_screenshot(on_captured)
        return json.dumps({"status": "capturing"})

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
