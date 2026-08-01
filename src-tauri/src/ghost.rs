use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapEntry {
    pub id: String,
    pub name: String,
    #[serde(rename = "maxX")]
    pub max_x: i32,
    #[serde(rename = "maxY")]
    pub max_y: i32,
    pub file: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct RangeResult {
    pub search: RangeRect,
    pub center: Point,
    pub map_info: MapEntry,
    /// 高概率点（仅 fx/fy ∈ [50,150] 时输出十字形 5 个点，否则空数组）。
    /// 前端 `ui/js/ghost.js` 用 `rangeData.high_prob || []` 渲染白色高亮圆点。
    pub high_prob: Vec<Point>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RangeRect {
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
}

#[derive(Debug, Clone, Serialize)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

static MAPS_DATA: LazyLock<HashMap<String, Vec<MapEntry>>> = LazyLock::new(|| {
    let json_str = include_str!("../../data/maps.json");
    let raw: HashMap<String, Vec<MapEntry>> = serde_json::from_str(json_str)
        .expect("Failed to parse maps.json");
    raw
});

pub fn load_maps() -> &'static HashMap<String, Vec<MapEntry>> {
    &MAPS_DATA
}

pub fn get_map_info(map_id: &str) -> Option<MapEntry> {
    for maps in MAPS_DATA.values() {
        for m in maps {
            if m.id == map_id {
                return Some(m.clone());
            }
        }
    }
    None
}

fn clamp(x1: i32, y1: i32, x2: i32, y2: i32, map_id: Option<&str>) -> (i32, i32, i32, i32) {
    let (mut x1, mut y1, mut x2, mut y2) = (x1.max(0), y1.max(0), x2.max(0), y2.max(0));
    if let Some(id) = map_id {
        if let Some(info) = get_map_info(id) {
            x1 = x1.min(info.max_x);
            x2 = x2.min(info.max_x);
            y1 = y1.min(info.max_y);
            y2 = y2.min(info.max_y);
        }
    }
    (x1, y1, x2, y2)
}

/// 把坐标值离散到 3 档 bin 索引：
///   0 = <lo，1 = [lo, hi]，2 = >hi。
/// 小鬼用 (60, 140)，大鬼用 (50, 150)——与 xlsm 主界面公式阈值一致。
fn bin_index(v: i32, lo: i32, hi: i32) -> usize {
    if v < lo {
        0
    } else if v <= hi {
        1
    } else {
        2
    }
}

/// 五庄观/普陀山：小地图，假坐标贴近上边界 → 搜索区固定取往小值方向的 50×50 子区域
/// `[fx-50, fx] × [fy-50, fy]`（xlsm 主界面 B14:C17 special 分支：B14/B17=B13, B15/B16=B13-50）。
/// 其它地图进入 3×3 分段偏移。
fn special_single_point(map_id: Option<&str>, fx: i32, fy: i32) -> Option<(i32, i32, i32, i32)> {
    let id = map_id?;
    if id != "wuzhuangguan" && id != "putuoshan" {
        return None;
    }
    Some(clamp(fx - 50, fy - 50, fx, fy, map_id))
}

/// 单轴的分段偏移：[bin] → (low_off, high_off)，相对 fx 或 fy。
///   bin 0 (< 阈值下界) → (-50, -2)   跨度 48，假坐标在该轴矩形的外侧（高端外）
///   bin 1 (中间档)     → (-50, +50)  跨度 100，满宽对称
///   bin 2 (> 阈值上界) → (+2, +50)   跨度 48，假坐标在该轴矩形的外侧（低端外）
///
/// 来源：xlsm 主界面公式逐格验证（小鬼 A14:B17 与大鬼 A26:B29 产出**相同**的 4 顶点矩形）。
/// 每个坐标轴**独立**查表：x 用 fx_bin，y 用 fy_bin，矩形 = 两轴区间的笛卡尔积。
const AXIS_OFFSETS: [(i32, i32); 3] = [(-50, -2), (-50, 50), (2, 50)];

/// 热点十字点相对假坐标的偏移量。
/// xlsm 原作用 60，但 60 超出搜索框（±50）边界，逻辑上"高概率点在搜索范围外"无意义，
/// 故改为 40（落在搜索框内，距框边留 10 余量）。
const HOTSPOT_OFFSET: i32 = 40;

pub fn small_ghost_true_range(fake_x: i32, fake_y: i32, map_id: Option<&str>) -> (i32, i32, i32, i32) {
    if let Some(rect) = special_single_point(map_id, fake_x, fake_y) {
        return rect;
    }
    // 每轴独立分段：x 用 (60,140)，y 用 (60,140)。
    let (xlo, xhi) = AXIS_OFFSETS[bin_index(fake_x, 60, 140)];
    let (ylo, yhi) = AXIS_OFFSETS[bin_index(fake_y, 60, 140)];
    clamp(fake_x + xlo, fake_y + ylo, fake_x + xhi, fake_y + yhi, map_id)
}

pub fn big_ghost_true_range(fake_x: i32, fake_y: i32, map_id: Option<&str>) -> (i32, i32, i32, i32) {
    if let Some(rect) = special_single_point(map_id, fake_x, fake_y) {
        return rect;
    }
    // xlsm 大鬼公式 (A26:B29) 与小鬼产出相同的对称矩形，仅阈值不同：(50,150)。
    let (xlo, xhi) = AXIS_OFFSETS[bin_index(fake_x, 50, 150)];
    let (ylo, yhi) = AXIS_OFFSETS[bin_index(fake_y, 50, 150)];
    clamp(fake_x + xlo, fake_y + ylo, fake_x + xhi, fake_y + yhi, map_id)
}

pub fn calculate_range(map_id: &str, fake_x: i32, fake_y: i32, ghost_type: &str) -> Option<RangeResult> {
    let info = get_map_info(map_id)?;
    let (x1, y1, x2, y2) = if ghost_type == "big" {
        big_ghost_true_range(fake_x, fake_y, Some(map_id))
    } else {
        small_ghost_true_range(fake_x, fake_y, Some(map_id))
    };
    let cx = fake_x.clamp(0, info.max_x);
    let cy = fake_y.clamp(0, info.max_y);

    // 热点鬼高概率点：仅当 fx,fy 都在 [60,140]（搜索框满宽区间）时输出 4 个十字点。
    // 触发条件收紧到 [60,140]，保证 ±40 热点必然落在 ±50 搜索框内。
    let high_prob = if (60..=140).contains(&cx) && (60..=140).contains(&cy) {
        vec![
            Point { x: cx - HOTSPOT_OFFSET, y: cy },
            Point { x: cx + HOTSPOT_OFFSET, y: cy },
            Point { x: cx, y: cy - HOTSPOT_OFFSET },
            Point { x: cx, y: cy + HOTSPOT_OFFSET },
        ]
    } else {
        vec![]
    };

    Some(RangeResult {
        search: RangeRect { x1, y1, x2, y2 },
        center: Point { x: cx, y: cy },
        map_info: info,
        high_prob,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // ───────────── 基础 ─────────────

    #[test]
    fn test_load_maps() {
        let maps = load_maps();
        assert!(maps.contains_key("small"));
        assert!(maps.contains_key("big"));
        assert!(!maps["small"].is_empty());
    }

    // ───────────── 小鬼 3×3 矩阵（阈值 60/140，各轴独立分段）─────────────
    // ground truth 来自 xlsm 主界面公式逐格验证：
    //   bin 0 (<60)  → 该轴 (v-50, v-2)   跨度 48
    //   bin 1 (60~140) → 该轴 (v-50, v+50) 跨度 100
    //   bin 2 (>140) → 该轴 (v+2, v+50)   跨度 48
    // 矩形 = (fx+xlo, fy+ylo, fx+xhi, fy+yhi)，x/y 各自独立查表。

    #[test]
    fn small_bin_30_30() {
        // fx<60, fy<60 → 纯公式 (-20,-20,28,28)；None 时下界 clamp 到 0
        let (x1, y1, x2, y2) = small_ghost_true_range(30, 30, None);
        assert_eq!((x1, y1, x2, y2), (0, 0, 28, 28));
    }

    #[test]
    fn small_bin_30_100() {
        // fx<60, fy 中间 → 纯公式 x:(-20,28), y:(50,150)；x1 clamp 到 0
        let (x1, y1, x2, y2) = small_ghost_true_range(30, 100, None);
        assert_eq!((x1, y1, x2, y2), (0, 50, 28, 150));
    }

    #[test]
    fn small_bin_30_200() {
        // fx<60, fy>140 → x:(-20,28), y:(202,250)；x1 clamp 到 0
        let (x1, y1, x2, y2) = small_ghost_true_range(30, 200, None);
        assert_eq!((x1, y1, x2, y2), (0, 202, 28, 250));
    }

    #[test]
    fn small_bin_100_30() {
        // fx 中间, fy<60 → x:(50,150), y:(-20,28)；y1 clamp 到 0
        let (x1, y1, x2, y2) = small_ghost_true_range(100, 30, None);
        assert_eq!((x1, y1, x2, y2), (50, 0, 150, 28));
    }

    #[test]
    fn small_bin_100_100() {
        // fx 中间, fy 中间 → 满宽 100×100
        let (x1, y1, x2, y2) = small_ghost_true_range(100, 100, None);
        assert_eq!((x1, y1, x2, y2), (50, 50, 150, 150));
    }

    #[test]
    fn small_bin_100_200() {
        let (x1, y1, x2, y2) = small_ghost_true_range(100, 200, None);
        assert_eq!((x1, y1, x2, y2), (50, 202, 150, 250));
    }

    #[test]
    fn small_bin_200_30() {
        // fx>140, fy<60 → x:(202,250), y:(-20,28)；y1 clamp 到 0
        let (x1, y1, x2, y2) = small_ghost_true_range(200, 30, None);
        assert_eq!((x1, y1, x2, y2), (202, 0, 250, 28));
    }

    #[test]
    fn small_bin_200_100() {
        let (x1, y1, x2, y2) = small_ghost_true_range(200, 100, None);
        assert_eq!((x1, y1, x2, y2), (202, 50, 250, 150));
    }

    #[test]
    fn small_bin_200_200() {
        let (x1, y1, x2, y2) = small_ghost_true_range(200, 200, None);
        assert_eq!((x1, y1, x2, y2), (202, 202, 250, 250));
    }

    // ───────────── 大鬼 3×3 矩阵（阈值 50/150）─────────────
    // xlsm 大鬼公式 (A26:B29) 与小鬼产出**相同的对称矩形**，仅阈值不同。
    // 30/100/200 在 (50,150) 阈值下分档 = (60,140) 阈值下相同，故断言数值一致。

    #[test]
    fn big_bin_30_30() {
        let (x1, y1, x2, y2) = big_ghost_true_range(30, 30, None);
        assert_eq!((x1, y1, x2, y2), (0, 0, 28, 28));
    }

    #[test]
    fn big_bin_30_100() {
        let (x1, y1, x2, y2) = big_ghost_true_range(30, 100, None);
        assert_eq!((x1, y1, x2, y2), (0, 50, 28, 150));
    }

    #[test]
    fn big_bin_30_200() {
        let (x1, y1, x2, y2) = big_ghost_true_range(30, 200, None);
        assert_eq!((x1, y1, x2, y2), (0, 202, 28, 250));
    }

    #[test]
    fn big_bin_100_30() {
        let (x1, y1, x2, y2) = big_ghost_true_range(100, 30, None);
        assert_eq!((x1, y1, x2, y2), (50, 0, 150, 28));
    }

    #[test]
    fn big_bin_100_100() {
        let (x1, y1, x2, y2) = big_ghost_true_range(100, 100, None);
        assert_eq!((x1, y1, x2, y2), (50, 50, 150, 150));
    }

    #[test]
    fn big_bin_100_200() {
        let (x1, y1, x2, y2) = big_ghost_true_range(100, 200, None);
        assert_eq!((x1, y1, x2, y2), (50, 202, 150, 250));
    }

    #[test]
    fn big_bin_200_30() {
        let (x1, y1, x2, y2) = big_ghost_true_range(200, 30, None);
        assert_eq!((x1, y1, x2, y2), (202, 0, 250, 28));
    }

    #[test]
    fn big_bin_200_100() {
        let (x1, y1, x2, y2) = big_ghost_true_range(200, 100, None);
        assert_eq!((x1, y1, x2, y2), (202, 50, 250, 150));
    }

    #[test]
    fn big_bin_200_200() {
        let (x1, y1, x2, y2) = big_ghost_true_range(200, 200, None);
        assert_eq!((x1, y1, x2, y2), (202, 202, 250, 250));
    }

    // ───────────── 阈值边界：大鬼用 50/150，小鬼用 60/140 ─────────────

    #[test]
    fn big_threshold_50_vs_small_60() {
        // fx=55：小鬼 <60 是 bin0，大鬼 ≥50 是 bin1 → 两者矩形不同
        let (sx1, _, sx2, _) = small_ghost_true_range(55, 100, None);
        let (bx1, _, bx2, _) = big_ghost_true_range(55, 100, None);
        // 小鬼 bin0: x=(5, 53)；大鬼 bin1: x=(5, 105)
        assert_eq!((sx1, sx2), (5, 53));
        assert_eq!((bx1, bx2), (5, 105));
    }

    // ───────────── 五庄/普陀特例：[fx-50,fx]×[fy-50,fy] 子区域 ─────────────

    #[test]
    fn wuzhuangguan_subregion_small() {
        // 五庄观 maxX=99, maxY=74；fx=50,fy=40 → [0,0,50,40]
        let (x1, y1, x2, y2) = small_ghost_true_range(50, 40, Some("wuzhuangguan"));
        assert_eq!((x1, y1, x2, y2), (0, 0, 50, 40));
    }

    #[test]
    fn putuoshan_subregion_big() {
        // 普陀山 maxX=95, maxY=71；fx=60,fy=50 → [10,0,60,50]
        let (x1, y1, x2, y2) = big_ghost_true_range(60, 50, Some("putuoshan"));
        assert_eq!((x1, y1, x2, y2), (10, 0, 60, 50));
    }

    // ───────────── Clamp 测试 ─────────────

    #[test]
    fn small_ghost_clamp_zero() {
        // aolai maxX=220, maxY=147；fx=10, fy=10 都 bin0 → (-40,-40,8,8)
        // 负数被 clamp 到 0 → (0, 0, 8, 8)
        let (x1, y1, x2, y2) = small_ghost_true_range(10, 10, Some("aolai"));
        assert_eq!((x1, y1, x2, y2), (0, 0, 8, 8));
    }

    #[test]
    fn small_ghost_clamp_map_max() {
        // jianye maxX=288, maxY=144
        // fx=280 (>140) bin2 → x:(282, 330) clamp x2 到 288
        // fy=140 (60~140) bin1 → y:(90, 190) clamp y2 到 144
        let (x1, y1, x2, y2) = small_ghost_true_range(280, 140, Some("jianye"));
        assert_eq!((x1, y1, x2, y2), (282, 90, 288, 144));
    }

    // ───────────── high_prob 推荐点 ─────────────

    #[test]
    fn high_prob_in_range() {
        // fx=100, fy=100 都在 [50,150] → 4 个十字热点（上下左右 ±40，落在搜索框内）
        let result = calculate_range("jianye", 100, 100, "small").unwrap();
        assert_eq!(result.high_prob.len(), 4);
        let pts: Vec<(i32, i32)> = result.high_prob.iter().map(|p| (p.x, p.y)).collect();
        assert!(pts.contains(&(60, 100)));   // 西
        assert!(pts.contains(&(140, 100)));  // 东
        assert!(pts.contains(&(100, 60)));   // 北
        assert!(pts.contains(&(100, 140)));  // 南
    }

    #[test]
    fn high_prob_below_range() {
        // fx=50, fy=50 都不在 [60,140] → 空（触发条件已收紧）
        let result = calculate_range("jianye", 50, 50, "small").unwrap();
        assert!(result.high_prob.is_empty());
    }

    #[test]
    fn high_prob_above_range() {
        // fx=200, fy=200 → 空
        let result = calculate_range("jianye", 200, 200, "small").unwrap();
        assert!(result.high_prob.is_empty());
    }

    #[test]
    fn high_prob_at_boundary() {
        // fx=60, fy=140 → 边界 inclusive，应有 4 个点
        let result = calculate_range("jianye", 60, 140, "small").unwrap();
        assert_eq!(result.high_prob.len(), 4);
    }

    // ───────────── calculate_range 完整流 ─────────────

    #[test]
    fn calculate_range_full() {
        let result = calculate_range("jianye", 100, 100, "small").unwrap();
        assert_eq!(result.center.x, 100);
        assert_eq!(result.center.y, 100);
        assert_eq!(result.map_info.id, "jianye");
        // fx=100, fy=100 都中间档 → 满宽 (50, 50, 150, 150)；jianye maxY=144 → y2 clamp 到 144
        assert_eq!((result.search.x1, result.search.y1, result.search.x2, result.search.y2), (50, 50, 150, 144));
        assert_eq!(result.high_prob.len(), 4);
    }

    #[test]
    fn calculate_range_big_same_as_small_at_100() {
        // 大鬼 fx=100, fy=100 → bin(1,1) → 与小鬼相同的满宽矩形；jianye maxY=144 clamp
        let result = calculate_range("jianye", 100, 100, "big").unwrap();
        assert_eq!((result.search.x1, result.search.y1, result.search.x2, result.search.y2), (50, 50, 150, 144));
    }

    #[test]
    fn calculate_range_invalid_map() {
        let result = calculate_range("nonexistent_map", 100, 100, "small");
        assert!(result.is_none());
    }
}