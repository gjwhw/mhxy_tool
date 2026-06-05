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
    pub recommend: RangeRect,
    pub center: Point,
    pub map_info: MapEntry,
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

pub fn small_ghost_true_range(fake_x: i32, fake_y: i32, map_id: Option<&str>) -> (i32, i32, i32, i32) {
    clamp(fake_x - 50, fake_y - 50, fake_x + 50, fake_y + 50, map_id)
}

pub fn big_ghost_true_range(fake_x: i32, fake_y: i32, map_id: Option<&str>) -> (i32, i32, i32, i32) {
    clamp(fake_x - 50, fake_y - 50, fake_x, fake_y, map_id)
}

pub fn recommend_quadrant(map_id: &str, fake_x: i32, fake_y: i32) -> (i32, i32, i32, i32) {
    // 规则 C: 五庄观/普陀山 或 x<=50 且 y<=50 → 左下
    if map_id == "wuzhuangguan" || map_id == "putuoshan" || (fake_x <= 50 && fake_y <= 50) {
        return clamp(fake_x - 50, fake_y - 50, fake_x, fake_y, Some(map_id));
    }
    // 规则 B: x >= 150 且 y >= 150 → 右上
    if fake_x >= 150 && fake_y >= 150 {
        return clamp(fake_x, fake_y, fake_x + 50, fake_y + 50, Some(map_id));
    }
    // 规则 D: x > y，或 x >= 150 且 y <= 50 → 右下
    if fake_x > fake_y || (fake_x >= 150 && fake_y <= 50) {
        return clamp(fake_x, fake_y - 50, fake_x + 50, fake_y, Some(map_id));
    }
    // 规则 A: x < y 且 x > 50 且 y > 50 → 左上
    if fake_x < fake_y && fake_x > 50 && fake_y > 50 {
        return clamp(fake_x - 50, fake_y, fake_x, fake_y + 50, Some(map_id));
    }
    // 默认: 全范围
    small_ghost_true_range(fake_x, fake_y, Some(map_id))
}

pub fn calculate_range(map_id: &str, fake_x: i32, fake_y: i32, ghost_type: &str) -> Option<RangeResult> {
    let info = get_map_info(map_id)?;
    let (x1, y1, x2, y2) = if ghost_type == "big" {
        big_ghost_true_range(fake_x, fake_y, Some(map_id))
    } else {
        small_ghost_true_range(fake_x, fake_y, Some(map_id))
    };
    let (rx1, ry1, rx2, ry2) = recommend_quadrant(map_id, fake_x, fake_y);
    let rx1 = rx1.max(x1);
    let ry1 = ry1.max(y1);
    let rx2 = rx2.min(x2);
    let ry2 = ry2.min(y2);
    let cx = fake_x.clamp(0, info.max_x);
    let cy = fake_y.clamp(0, info.max_y);

    Some(RangeResult {
        search: RangeRect { x1, y1, x2, y2 },
        recommend: RangeRect { x1: rx1, y1: ry1, x2: rx2, y2: ry2 },
        center: Point { x: cx, y: cy },
        map_info: info,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_load_maps() {
        let maps = load_maps();
        assert!(maps.contains_key("small"));
        assert!(maps.contains_key("big"));
        assert!(!maps["small"].is_empty());
    }

    #[test]
    fn test_small_ghost_range() {
        let (x1, y1, x2, y2) = small_ghost_true_range(100, 100, None);
        assert_eq!((x1, y1, x2, y2), (50, 50, 150, 150));
    }

    #[test]
    fn test_small_ghost_range_clamp() {
        let (x1, _, _, _) = small_ghost_true_range(10, 10, None);
        assert_eq!(x1, 0);
    }

    #[test]
    fn test_big_ghost_range() {
        let (x1, y1, x2, y2) = big_ghost_true_range(100, 100, None);
        assert_eq!((x1, y1, x2, y2), (50, 50, 100, 100));
    }

    #[test]
    fn test_recommend_quadrant_a() {
        let (x1, y1, _, _) = recommend_quadrant("jianye", 80, 100);
        assert_eq!(x1, 30);
        assert_eq!(y1, 100);
    }

    #[test]
    fn test_recommend_quadrant_b() {
        // 规则D: x > y → 右下
        // datang: maxX=638, maxY=118
        let (x1, y1, x2, y2) = recommend_quadrant("datang", 200, 100);
        // x(200) > y(100) → 右下: clamp(200, 100-50, 200+50, 100, "datang")
        assert_eq!(x1, 200);
        assert_eq!(y1, 50);
        assert_eq!(x2, 250);
        assert_eq!(y2, 100);
    }

    #[test]
    fn test_recommend_quadrant_b_topright() {
        // 规则B: x>=150 且 y>=150 → 右上
        // jianye: maxX=288, maxY=144, y会被clamp到144
        let (x1, y1, x2, y2) = recommend_quadrant("jianye", 200, 200);
        assert_eq!(x1, 200);  // 不变
        assert_eq!(y1, 144);  // min(200, 144) = 144
        assert_eq!(x2, 250);  // min(250, 288) = 250
        assert_eq!(y2, 144);  // min(250, 144) = 144
    }

    #[test]
    fn test_calculate_range() {
        let result = calculate_range("jianye", 100, 100, "small").unwrap();
        assert_eq!(result.center.x, 100);
        assert_eq!(result.center.y, 100);
        assert_eq!(result.map_info.id, "jianye");
    }
}
