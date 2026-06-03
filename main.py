"""梦幻工具箱入口。"""
import os
import sys
import threading
import webview
from PIL import Image, ImageDraw
import pystray
import keyboard

from api import ToolboxApi
from config import load_config, get_theme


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
    keyboard.unhook_all()
    if tray_icon:
        tray_icon.stop()
    os._exit(0)


def on_timer_hotkey():
    """打坐计时器热键：切换开始/暂停。"""
    if main_window:
        try:
            main_window.evaluate_js("toggleTimer()")
        except Exception:
            pass


def on_reset_hotkey():
    """打坐计时器热键：重置。"""
    if main_window:
        try:
            main_window.evaluate_js("resetTimer()")
        except Exception:
            pass


def register_hotkeys():
    """注册全局热键。"""
    # F5 = 开始/暂停打坐计时
    keyboard.add_hotkey('f5', on_timer_hotkey)
    # F6 = 重置打坐计时
    keyboard.add_hotkey('f6', on_reset_hotkey)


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
        easy_drag=True,
        min_size=(640, 400),
    )
    api.set_window(main_window)

    tray_thread = threading.Thread(target=create_tray_icon, daemon=True)
    tray_thread.start()

    webview.start(register_hotkeys, debug=False, icon=ICON_PATH)


if __name__ == "__main__":
    main()
