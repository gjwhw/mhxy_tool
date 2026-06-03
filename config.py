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
