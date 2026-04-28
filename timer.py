import os
import sys
import json
import time
import threading
import ctypes
import ctypes.wintypes
import webview
import keyboard
from configparser import ConfigParser
from PIL import Image, ImageDraw
import pystray


def get_app_dir():
    if getattr(sys, 'frozen', False):
        return os.path.dirname(sys.executable)
    return os.path.dirname(os.path.abspath(__file__))


def get_res_dir():
    if getattr(sys, 'frozen', False):
        return os.path.join(sys._MEIPASS, "res")
    return os.path.dirname(os.path.abspath(__file__))


APP_DIR = get_app_dir()
RES_DIR = get_res_dir()
CONFIG_PATH = os.path.join(APP_DIR, "config.ini")
THEME_PATH = os.path.join(APP_DIR, "theme.json")
UI_PATH = os.path.join(RES_DIR, "ui", "index.html")
SETTINGS_PATH = os.path.join(RES_DIR, "ui", "settings.html")
ICON_PATH = os.path.join(RES_DIR, "icon.ico")

timers = []
windows = []
window_pinned = []
last_fire = {}
settings_win = None
tray_icon = None
current_theme = "dark"


def load_theme():
    global current_theme
    try:
        with open(THEME_PATH, "r", encoding="utf-8") as f:
            data = json.load(f)
            current_theme = data.get("theme", "dark")
    except Exception:
        current_theme = "dark"


def save_theme():
    with open(THEME_PATH, "w", encoding="utf-8") as f:
        json.dump({"theme": current_theme}, f)


def load_config():
    global timers
    timers = []
    config = ConfigParser()
    config.read(CONFIG_PATH, encoding="utf-8")

    if not config.has_section("Timers"):
        return

    for key, val in config.items("Timers"):
        parts = val.split(",", 2)
        if len(parts) < 2:
            continue
        name = parts[0].strip()
        secs = int(parts[1].strip())
        mode = parts[2].strip() if len(parts) > 2 else "countdown"
        timers.append({"key": key, "name": name, "secs": secs, "mode": mode})


def save_config_file(timers_list):
    config = ConfigParser()
    config["Timers"] = {}
    for t in timers_list:
        mode = t.get("mode", "countdown")
        config["Timers"][t["key"]] = f"{t['name']},{t['secs']},{mode}"
    with open(CONFIG_PATH, "w", encoding="utf-8") as f:
        config.write(f)


class TimerApi:
    def __init__(self, idx):
        self.idx = idx

    def set_always_on_top(self, top):
        window_pinned[self.idx] = top
        _win32_set_topmost(self.idx, top)

    def resize_window(self, width, height):
        if self.idx < len(windows) and windows[self.idx]:
            win = windows[self.idx]
            try:
                win.resize(int(width), int(height))
            except Exception:
                pass

    def hide_window(self):
        if self.idx < len(windows) and windows[self.idx]:
            windows[self.idx].hide()


class SettingsApi:
    def __init__(self):
        self.record_hook = None

    def load_timers(self):
        return json.dumps(timers)

    def get_theme(self):
        return current_theme

    def close_window(self):
        global settings_win
        if settings_win:
            try:
                settings_win.destroy()
            except Exception:
                pass
        settings_win = None

    def start_record(self):
        if self.record_hook:
            keyboard.unhook(self.record_hook)
        self.record_hook = keyboard.hook(self._on_key_event)

    def _on_key_event(self, event):
        if event.event_type != keyboard.KEY_DOWN:
            return
        key_name = event.name
        if key_name in ('ctrl', 'alt', 'shift', 'windows'):
            return
        if self.record_hook:
            keyboard.unhook(self.record_hook)
            self.record_hook = None
        mods = []
        if keyboard.is_pressed('ctrl'):
            mods.append('ctrl')
        if keyboard.is_pressed('alt'):
            mods.append('alt')
        if keyboard.is_pressed('shift'):
            mods.append('shift')
        if keyboard.is_pressed('windows'):
            mods.append('windows')
        combo = '+'.join(mods + [key_name])
        if settings_win:
            try:
                settings_win.evaluate_js(f"onRecordResult('{combo}')")
            except Exception:
                pass

    def save_config(self, timers_json):
        global windows
        timers_list = json.loads(timers_json)
        save_config_file(timers_list)

        keyboard.unhook_all()

        for w in windows:
            if w:
                w.destroy()
        windows = []

        load_config()
        register_hotkeys()
        create_all_windows()

        if settings_win:
            settings_win.evaluate_js("showToast('已保存')")


def _patch_window(idx):
    if idx >= len(windows) or windows[idx] is None:
        return
    win = windows[idx]
    win.focus = True
    try:
        form = win.native
        # 移除 on_activated 事件中的 WS_EX_NOACTIVATE 逻辑
        form.Activated -= form.on_activated
        # 移除已有的 WS_EX_NOACTIVATE 样式
        hwnd = form.Handle.ToInt32()
        ex_style = ctypes.windll.user32.GetWindowLongW(hwnd, -20)
        ctypes.windll.user32.SetWindowLongW(hwnd, -20, ex_style & ~0x8000000)
    except Exception:
        pass


def _win32_set_topmost(idx, top):
    if idx >= len(windows) or windows[idx] is None:
        return
    win = windows[idx]
    try:
        form = win.native
        if form.InvokeRequired:
            import System
            form.Invoke(System.Action(lambda: setattr(form, 'TopMost', top)))
        else:
            form.TopMost = top
    except Exception:
        try:
            hwnd = form.Handle.ToInt64()
            SWP_NOMOVE = 0x0002
            SWP_NOSIZE = 0x0001
            HWND_TOPMOST = -1
            HWND_NOTOPMOST = -2
            target = HWND_TOPMOST if top else HWND_NOTOPMOST
            ctypes.windll.user32.SetWindowPos(hwnd, target, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE)
        except Exception:
            pass


def on_hotkey(idx):
    now = time.time()
    key = timers[idx]["key"]
    if key in last_fire and (now - last_fire[key]) < 1.0:
        return
    last_fire[key] = now

    if idx >= len(windows) or windows[idx] is None:
        return

    fg_win = ctypes.windll.user32.GetForegroundWindow()

    win = windows[idx]
    win.evaluate_js("onHotkey()")
    if win.hidden:
        win.show()
    _win32_set_topmost(idx, window_pinned[idx])
    ctypes.windll.user32.SetForegroundWindow(fg_win)


def create_all_windows():
    global windows, window_pinned
    windows = [None] * len(timers)
    window_pinned = [True] * len(timers)
    for i, timer in enumerate(timers):
        offset_x = i * 260 + 100
        api = TimerApi(i)
        win = webview.create_window(
            timer["name"],
            UI_PATH,
            js_api=api,
            width=240,
            height=240,
            x=offset_x,
            y=100,
            on_top=True,
            frameless=True,
            easy_drag=True,
            hidden=True,
            focus=False,
        )
        idx = i
        win.events.loaded += lambda i=idx: (
            windows[i].evaluate_js(f"setTheme('{current_theme}')"),
            windows[i].evaluate_js(f"initTimer('{timers[i]['name']}', {timers[i]['secs']}, '{timers[i].get('mode', 'countdown')}')"),
            _patch_window(i),
        )
        windows[idx] = win


def open_settings():
    global settings_win
    if settings_win:
        try:
            settings_win.show()
            settings_win.evaluate_js(f"loadTimers('{json.dumps(timers)}')")
            return
        except Exception:
            settings_win = None

    settings_win = webview.create_window(
        "热键配置",
        SETTINGS_PATH,
        js_api=SettingsApi(),
        width=460,
        height=420,
        on_top=False,
        frameless=True,
        easy_drag=False,
    )
    settings_win.events.loaded += lambda: (
        settings_win.evaluate_js(f"setTheme('{current_theme}')"),
        settings_win.evaluate_js(f"loadTimers('{json.dumps(timers)}')"),
    )


def toggle_theme():
    global current_theme
    current_theme = "light" if current_theme == "dark" else "dark"
    save_theme()
    for w in windows:
        if w:
            try:
                w.evaluate_js(f"setTheme('{current_theme}')")
            except Exception:
                pass
    if settings_win:
        try:
            settings_win.evaluate_js(f"setTheme('{current_theme}')")
        except Exception:
            pass
    update_tray_menu()


def show_all():
    for i, w in enumerate(windows):
        if w:
            w.show()
            _win32_set_topmost(i, window_pinned[i] if i < len(window_pinned) else True)


def hide_all():
    for w in windows:
        if w:
            w.hide()


def quit_app():
    keyboard.unhook_all()
    if tray_icon:
        tray_icon.stop()
    os._exit(0)


def create_tray_icon():
    global tray_icon
    size = 64
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    if current_theme == "dark":
        bg = "#111111"
    else:
        bg = "#f5f0e8"
    draw.rounded_rectangle([4, 4, 60, 60], radius=14, fill=bg, outline="#d4af37", width=2)
    draw.polygon([(20, 18), (44, 18), (32, 32)], fill="#d4af37")
    draw.polygon([(20, 46), (44, 46), (32, 32)], fill="#d4af37")
    draw.ellipse([29, 29, 35, 35], fill=bg)

    theme_label = "切换浅色" if current_theme == "dark" else "切换深色"
    menu = pystray.Menu(
        pystray.MenuItem("显示所有窗口", lambda: show_all()),
        pystray.MenuItem("隐藏所有窗口", lambda: hide_all()),
        pystray.Menu.SEPARATOR,
        pystray.MenuItem("热键配置", lambda: open_settings()),
        pystray.MenuItem(theme_label, lambda: toggle_theme()),
        pystray.Menu.SEPARATOR,
        pystray.MenuItem("退出", lambda: quit_app()),
    )

    tray_icon = pystray.Icon("timer", img, "冷却计时器", menu)
    tray_icon.run()


def update_tray_icon():
    global tray_icon
    size = 64
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    if current_theme == "dark":
        bg = "#111111"
    else:
        bg = "#f5f0e8"
    draw.rounded_rectangle([4, 4, 60, 60], radius=14, fill=bg, outline="#d4af37", width=2)
    draw.polygon([(20, 18), (44, 18), (32, 32)], fill="#d4af37")
    draw.polygon([(20, 46), (44, 46), (32, 32)], fill="#d4af37")
    draw.ellipse([29, 29, 35, 35], fill=bg)
    if tray_icon:
        tray_icon.icon = img


def update_tray_menu():
    if not tray_icon:
        return
    theme_label = "切换浅色" if current_theme == "dark" else "切换深色"
    menu = pystray.Menu(
        pystray.MenuItem("显示所有窗口", lambda: show_all()),
        pystray.MenuItem("隐藏所有窗口", lambda: hide_all()),
        pystray.Menu.SEPARATOR,
        pystray.MenuItem("热键配置", lambda: open_settings()),
        pystray.MenuItem(theme_label, lambda: toggle_theme()),
        pystray.Menu.SEPARATOR,
        pystray.MenuItem("退出", lambda: quit_app()),
    )
    tray_icon.menu = menu
    tray_icon.update_menu()


def register_hotkeys():
    for i, timer in enumerate(timers):
        keyboard.add_hotkey(timer["key"], lambda idx=i: on_hotkey(idx))


def main():
    load_theme()
    load_config()
    if not timers:
        print("错误: config.ini 中无有效热键配置")
        return

    create_all_windows()

    tray_thread = threading.Thread(target=create_tray_icon, daemon=True)
    tray_thread.start()

    webview.start(register_hotkeys, debug=False, icon=ICON_PATH)


if __name__ == "__main__":
    main()
