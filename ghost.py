"""抓鬼算法模块

提供小鬼/大鬼的坐标偏差计算和象限推荐功能。
地图元数据从 data/maps.json 懒加载。
"""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any

# ────────────────────────────────────────────
# 地图数据懒加载
# ────────────────────────────────────────────

_maps_data: dict[str, list[dict[str, Any]]] | None = None


def _load_maps() -> dict[str, list[dict[str, Any]]]:
    """懒加载 data/maps.json，返回 {"small": [...], "big": [...]}"""
    global _maps_data
    if _maps_data is None:
        maps_path = Path(__file__).parent / "data" / "maps.json"
        with maps_path.open(encoding="utf-8") as f:
            _maps_data = json.load(f)
    return _maps_data


def _all_maps() -> dict[str, dict[str, Any]]:
    """返回 {map_id: map_info} 的合并字典，包含所有地图"""
    data = _load_maps()
    result: dict[str, dict[str, Any]] = {}
    for category in ("small", "big"):
        for m in data.get(category, []):
            result[m["id"]] = m
    return result


# ────────────────────────────────────────────
# 公共 API
# ────────────────────────────────────────────

def get_map_info(map_id: str) -> dict[str, Any]:
    """根据地图 ID 获取地图元数据。

    Args:
        map_id: 地图标识，如 "jianye"、"nuwa"

    Returns:
        包含 id、name、maxX、maxY、file 的字典

    Raises:
        ValueError: 地图 ID 不存在
    """
    all_maps = _all_maps()
    if map_id not in all_maps:
        raise ValueError(f"未知的地图 ID: {map_id}")
    return all_maps[map_id]


def small_ghost_true_range(
    fake_x: int,
    fake_y: int,
    map_id: str | None = None,
) -> tuple[int, int, int, int]:
    """计算小鬼真坐标范围（±50 正方形）。

    真坐标 ∈ [fx-50, fy-50] ~ [fx+50, fy+50]

    Args:
        fake_x: 假 X 坐标
        fake_y: 假 Y 坐标
        map_id: 可选地图 ID，用于边界裁剪

    Returns:
        (x1, y1, x2, y2) 真坐标范围
    """
    x1 = fake_x - 50
    y1 = fake_y - 50
    x2 = fake_x + 50
    y2 = fake_y + 50
    return _clamp(x1, y1, x2, y2, map_id)


def big_ghost_true_range(
    fake_x: int,
    fake_y: int,
    map_id: str | None = None,
) -> tuple[int, int, int, int]:
    """计算大鬼真坐标范围。

    大鬼假坐标一定 >= 真坐标。
    真坐标 ∈ [fx-50, fy-50] ~ [fx, fy]

    Args:
        fake_x: 假 X 坐标
        fake_y: 假 Y 坐标
        map_id: 可选地图 ID，用于边界裁剪

    Returns:
        (x1, y1, x2, y2) 真坐标范围
    """
    x1 = fake_x - 50
    y1 = fake_y - 50
    x2 = fake_x
    y2 = fake_y
    return _clamp(x1, y1, x2, y2, map_id)


def recommend_quadrant(
    map_id: str,
    fake_x: int,
    fake_y: int,
) -> tuple[int, int, int, int]:
    """根据地图和假坐标推荐搜索象限。

    推荐规则（A/B/C/D 四象限）：
    A: x < y 且 x > 50 且 y > 50 → 左上（真坐标 x∈[fx-50,fx], y∈[fy,fy+50]）
    B: x >= 150 且 y >= 150 → 右上（真坐标 x∈[fx,fx+50], y∈[fy,fy+50]）
    C: x <= 50 且 y <= 50，或五庄观/普陀山 → 左下（真坐标 x∈[fx-50,fx], y∈[fy-50,fy]）
    D: x > y，或 x >= 150 且 y <= 50 → 右下（真坐标 x∈[fx,fx+50], y∈[fy-50,fy]）
    默认: 全范围

    Args:
        map_id: 地图 ID
        fake_x: 假 X 坐标
        fake_y: 假 Y 坐标

    Returns:
        (rx1, ry1, rx2, ry2) 推荐搜索区域
    """
    # 规则 C: 五庄观/普陀山 或 x<=50 且 y<=50 → 左下
    if map_id in ("wuzhuangguan", "putuoshan") or (fake_x <= 50 and fake_y <= 50):
        return (max(0, fake_x - 50), max(0, fake_y - 50), fake_x, fake_y)

    # 规则 B: x >= 150 且 y >= 150 → 右上
    if fake_x >= 150 and fake_y >= 150:
        return (fake_x, fake_y, fake_x + 50, fake_y + 50)

    # 规则 D: x > y，或 x >= 150 且 y <= 50 → 右下
    if fake_x > fake_y or (fake_x >= 150 and fake_y <= 50):
        return (fake_x, max(0, fake_y - 50), fake_x + 50, fake_y)

    # 规则 A: x < y 且 x > 50 且 y > 50 → 左上
    if fake_x < fake_y and fake_x > 50 and fake_y > 50:
        return (max(0, fake_x - 50), fake_y, fake_x, fake_y + 50)

    # 默认: 返回全范围（基于小鬼范围）
    return small_ghost_true_range(fake_x, fake_y, map_id)


# ────────────────────────────────────────────
# 统一入口（供 api.py 调用）
# ────────────────────────────────────────────

def calculate_range(
    map_id: str,
    fake_x: int,
    fake_y: int,
    ghost_type: str,
) -> dict[str, Any]:
    """计算搜索范围和推荐区域（统一入口）。

    Args:
        map_id: 地图 ID
        fake_x: 假坐标 X
        fake_y: 假坐标 Y
        ghost_type: "small" 或 "big"

    Returns:
        {"search": {x1,y1,x2,y2}, "recommend": {x1,y1,x2,y2},
         "center": {x,y}, "map_info": dict}
    """
    info = get_map_info(map_id)

    if ghost_type == "big":
        x1, y1, x2, y2 = big_ghost_true_range(fake_x, fake_y, map_id)
    else:
        x1, y1, x2, y2 = small_ghost_true_range(fake_x, fake_y, map_id)

    rx1, ry1, rx2, ry2 = recommend_quadrant(map_id, fake_x, fake_y)

    # 确保 recommend 不超过 search 范围
    rx1 = max(rx1, x1)
    ry1 = max(ry1, y1)
    rx2 = min(rx2, x2)
    ry2 = min(ry2, y2)

    # center 钳位到地图边界，避免标记点画到地图外面
    max_x_val = info["maxX"]
    max_y_val = info["maxY"]
    cx = max(0, min(fake_x, max_x_val))
    cy = max(0, min(fake_y, max_y_val))

    # 生成高概率点位：推荐区域内的关键位置
    high_prob = _generate_high_prob_points(rx1, ry1, rx2, ry2, max_x_val, max_y_val)

    return {
        "search": {"x1": x1, "y1": y1, "x2": x2, "y2": y2},
        "recommend": {"x1": rx1, "y1": ry1, "x2": rx2, "y2": ry2},
        "center": {"x": cx, "y": cy},
        "high_prob": high_prob,
        "map_info": info,
    }


def _generate_high_prob_points(
    rx1: int, ry1: int, rx2: int, ry2: int,
    max_x: int, max_y: int,
) -> list[dict[str, int]]:
    """在推荐区域内生成高概率点位。

    生成推荐区域的中心点、四角点、以及几条边的中点。
    每个点都钳位到地图边界内。
    """
    points = []

    def add_point(px: int, py: int):
        px = max(0, min(px, max_x))
        py = max(0, min(py, max_y))
        # 去重
        for p in points:
            if p["x"] == px and p["y"] == py:
                return
        points.append({"x": px, "y": py})

    # 中心点（最高概率）
    cx = (rx1 + rx2) // 2
    cy = (ry1 + ry2) // 2
    add_point(cx, cy)

    # 四角
    add_point(rx1, ry1)
    add_point(rx1, ry2)
    add_point(rx2, ry1)
    add_point(rx2, ry2)

    # 边中点
    add_point(cx, ry1)
    add_point(cx, ry2)
    add_point(rx1, cy)
    add_point(rx2, cy)

    return points


# ────────────────────────────────────────────
# 内部工具
# ────────────────────────────────────────────

def _clamp(
    x1: int,
    y1: int,
    x2: int,
    y2: int,
    map_id: str | None,
) -> tuple[int, int, int, int]:
    """将坐标范围裁剪到地图边界 [0, maxX] × [0, maxY]。

    如果 map_id 为 None 则不裁剪（只保证 >= 0）。
    """
    if map_id is not None:
        info = get_map_info(map_id)
        max_x = info["maxX"]
        max_y = info["maxY"]
    else:
        max_x = None
        max_y = None

    # 下边界 >= 0
    x1 = max(x1, 0)
    y1 = max(y1, 0)
    x2 = max(x2, 0)
    y2 = max(y2, 0)

    # 上边界 <= max
    if max_x is not None:
        x1 = min(x1, max_x)
        x2 = min(x2, max_x)
    if max_y is not None:
        y1 = min(y1, max_y)
        y2 = min(y2, max_y)

    return (x1, y1, x2, y2)
