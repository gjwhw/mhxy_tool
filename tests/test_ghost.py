"""抓鬼算法模块测试"""

import pytest

from ghost import (
    big_ghost_true_range,
    get_map_info,
    recommend_quadrant,
    small_ghost_true_range,
)


# ────────────────────────────────────────────
# 1. 小鬼基本范围
# ────────────────────────────────────────────
def test_small_ghost_basic_range():
    """小鬼真坐标在假坐标 ±50 的正方形范围内"""
    fake_x, fake_y = 100, 100
    x1, y1, x2, y2 = small_ghost_true_range(fake_x, fake_y)
    assert (x1, y1, x2, y2) == (50, 50, 150, 150)


# ────────────────────────────────────────────
# 2. 大鬼范围：假坐标一定更大
# ────────────────────────────────────────────
def test_big_ghost_range():
    """大鬼：真坐标上限就是假坐标本身（假坐标一定 >= 真坐标）"""
    fake_x, fake_y = 200, 150
    x1, y1, x2, y2 = big_ghost_true_range(fake_x, fake_y)
    # 真坐标范围 [fx-50, fy-50] ~ [fx, fy]
    assert (x1, y1, x2, y2) == (150, 100, 200, 150)
    # 上界等于假坐标，说明假坐标一定 >= 真坐标
    assert x2 == fake_x
    assert y2 == fake_y


# ────────────────────────────────────────────
# 3. 边界裁剪 - 下边界
# ────────────────────────────────────────────
def test_boundary_clamp():
    """坐标不超出地图下边界 (0)"""
    # 假坐标很小，减 50 后为负数，应被裁剪到 0
    fake_x, fake_y = 10, 10
    x1, y1, x2, y2 = small_ghost_true_range(fake_x, fake_y, "jianye")
    assert x1 == 0
    assert y1 == 0


# ────────────────────────────────────────────
# 4. 边界裁剪 - 上边界
# ────────────────────────────────────────────
def test_boundary_clamp_upper():
    """坐标不超出地图上边界"""
    # 建邺城 maxX=288, maxY=144
    fake_x, fake_y = 280, 140
    x1, y1, x2, y2 = small_ghost_true_range(fake_x, fake_y, "jianye")
    assert x2 <= 288
    assert y2 <= 144
    # 280+50=330 应被裁到 288
    assert x2 == 288
    # 140+50=190 应被裁到 144
    assert y2 == 144


# ────────────────────────────────────────────
# 5. 五庄观推荐象限：只往小值方向
# ────────────────────────────────────────────
def test_wuzhuangguan_recommend():
    """五庄观 → 只往小值方向 (rx2=fake_x, ry2=fake_y)"""
    fake_x, fake_y = 50, 40
    rx1, ry1, rx2, ry2 = recommend_quadrant("wuzhuangguan", fake_x, fake_y)
    # 往小值方向：推荐区域的右下角就是假坐标本身
    assert rx2 == fake_x
    assert ry2 == fake_y


# ────────────────────────────────────────────
# 6. 普陀山推荐象限：只往小值方向
# ────────────────────────────────────────────
def test_putuoshan_recommend():
    """普陀山 → 只往小值方向 (rx2=fake_x, ry2=fake_y)"""
    fake_x, fake_y = 60, 50
    rx1, ry1, rx2, ry2 = recommend_quadrant("putuoshan", fake_x, fake_y)
    assert rx2 == fake_x
    assert ry2 == fake_y


# ────────────────────────────────────────────
# 7. 假坐标 < 50 → 往更小方向
# ────────────────────────────────────────────
def test_small_coord_recommend():
    """假坐标 < 50 → 推荐往更小方向 (rx2=fake_x, ry2=fake_y)"""
    # 用一个普通地图（不是五庄观/普陀山/大唐境外）
    fake_x, fake_y = 30, 25
    rx1, ry1, rx2, ry2 = recommend_quadrant("jianye", fake_x, fake_y)
    assert rx2 == fake_x
    assert ry2 == fake_y


# ────────────────────────────────────────────
# 8. 假坐标 > 150 → 往更大方向
# ────────────────────────────────────────────
def test_large_coord_recommend():
    """假坐标 > 150 → 推荐往更大方向 (rx1=fake_x, ry1=fake_y)"""
    # 用一个地图，坐标都 > 150
    fake_x, fake_y = 200, 180
    rx1, ry1, rx2, ry2 = recommend_quadrant("jianye", fake_x, fake_y)
    assert rx1 == fake_x
    assert ry1 == fake_y


# ────────────────────────────────────────────
# 9. 大唐境外 X∈[150,600] → 往右下
# ────────────────────────────────────────────
def test_datang_recommend():
    """大唐境外 X∈[150,600] → 往右下 (rx1=fake_x, ry2=fake_y)"""
    fake_x, fake_y = 300, 60
    rx1, ry1, rx2, ry2 = recommend_quadrant("datang", fake_x, fake_y)
    # 往右下：X 方向往大，Y 方向往小
    assert rx1 == fake_x  # X 起点 = fake_x（往更大）
    assert ry2 == fake_y  # Y 终点 = fake_y（往更小）


# ────────────────────────────────────────────
# 10. 获取地图信息
# ────────────────────────────────────────────
def test_get_map_info():
    """能正确获取已知地图信息"""
    info = get_map_info("jianye")
    assert info["name"] == "建邺城"
    assert info["maxX"] == 288
    assert info["maxY"] == 144

    info_big = get_map_info("nuwa")
    assert info_big["name"] == "女娲神迹"


# ────────────────────────────────────────────
# 11. 无效地图 ID 抛 ValueError
# ────────────────────────────────────────────
def test_invalid_map():
    """传入不存在的地图 ID 应抛出 ValueError"""
    with pytest.raises(ValueError):
        get_map_info("nonexistent_map")
