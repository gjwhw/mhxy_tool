use image::{DynamicImage, GrayImage, ImageFormat};
use regex::Regex;
use serde::Serialize;
use std::collections::HashMap;
use std::io::Cursor;
use std::sync::LazyLock;

#[derive(Debug, Clone, Serialize)]
pub struct OcrResult {
    pub x: i32,
    pub y: i32,
    pub map_id: Option<String>,
    pub ghost_index: Option<i32>,
}

// 地图名 -> ID 映射表（编译时加载）
static MAP_NAME_TABLE: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    let mut table = HashMap::new();
    let json_str = include_str!("../../data/maps.json");
    let data: serde_json::Value = serde_json::from_str(json_str).unwrap();
    for cat in &["small", "big"] {
        if let Some(maps) = data.get(cat).and_then(|v| v.as_array()) {
            for m in maps {
                let name = m["name"].as_str().unwrap();
                let id = m["id"].as_str().unwrap();
                table.insert(name.to_string(), id.to_string());
                // 短名匹配：去掉"城国山村洲洞层"后缀
                let suffixes = "城国山村洲洞层";
                let short: String = name
                    .chars()
                    .take_while(|c| !suffixes.contains(*c))
                    .collect();
                if !short.is_empty() && short != name {
                    table.insert(short, id.to_string());
                }
            }
        }
    }
    table
});

/// 检查 OCR 文本是否为抓鬼任务描述
/// 抓鬼任务文字固定包含 "钟馗抓鬼" 或 "附近抓" 等关键词
/// 真实格式如: "钟馗抓鬼(第1个):去 五庄观91,90附近抓午时三刻含掺鬼。"
pub fn is_ghost_task_text(text: &str) -> bool {
    let keywords = ["钟馗抓鬼", "附近抓", "捉鬼", "抓鬼"];
    keywords.iter().any(|k| text.contains(k))
}

pub fn extract_coords_from_text(text: &str) -> Option<(i32, i32)> {
    // 先校验是否为抓鬼任务文字，避免误识别桌面其他文字
    if !is_ghost_task_text(text) {
        eprintln!("[OCR] 文本非抓鬼任务，跳过坐标提取");
        return None;
    }

    // 预处理：统一全角括号和点号为半角
    let normalized = text
        .replace('（', "(").replace('）', ")")
        .replace('。', ".").replace('、', ",");

    let patterns = [
        // 坐标：123，45 或 坐标:123,45
        r"坐标\s*[：:]\s*(\d{1,3})\s*[,，]\s*(\d{1,3})",
        // 地图名[123,45] 格式（如 藏经阁[16,16]）
        r"\[(\d{1,3})\s*[,，]\s*(\d{1,3})\]",
        // (123, 45) 或 (123，45)
        r"\((\d{1,3})\s*[,，]\s*(\d{1,3})\)",
        // 123，45 或 123,45（使用单词边界代替 lookbehind）
        r"(?:^|\D)(\d{1,3})\s*[,，]\s*(\d{1,3})(?:\D|$)",
        // 地名+数字+逗号+数字（如 五庄观91,90）
        r"[^\d](\d{2,3})\s*[,，]\s*(\d{2,3})[^\d]",
        // 10.122 格式（OCR把逗号识别成点号）
        r"\((\d{1,3})\.(\d{1,3})\)",
        // 独立的 数字.数字 格式
        r"(?:^|\D)(\d{1,3})\.(\d{1,3})(?:\D|$)",
    ];

    for pat in &patterns {
        if let Ok(re) = Regex::new(pat) {
            if let Some(caps) = re.captures(&normalized) {
                if let (Some(mx), Some(my)) = (caps.get(1), caps.get(2)) {
                    if let (Ok(x), Ok(y)) = (mx.as_str().parse::<i32>(), my.as_str().parse::<i32>())
                    {
                        // x 应该是 0-999，y 也应该是 0-999
                        if (0..=999).contains(&x) && (0..=999).contains(&y) {
                            return Some((x, y));
                        }
                    }
                }
            }
        }
    }
    None
}

pub fn extract_ghost_index(text: &str) -> Option<i32> {
    let patterns = [
        r"第\s*(\d{1,2})\s*[只个]",
        r"(\d{1,2})\s*/\s*10",
        r"[第当]?\s*[前目]?\s*(\d{1,2})\s*[只个条]",
    ];
    for pat in &patterns {
        if let Ok(re) = Regex::new(pat) {
            if let Some(caps) = re.captures(text) {
                if let Some(m) = caps.get(1) {
                    if let Ok(idx) = m.as_str().parse::<i32>() {
                        if (1..=10).contains(&idx) {
                            return Some(idx);
                        }
                    }
                }
            }
        }
    }
    None
}

pub fn extract_map_id_from_text(text: &str) -> Option<String> {
    // 精确匹配（含短名）
    for (name, id) in MAP_NAME_TABLE.iter() {
        if text.contains(name.as_str()) {
            return Some(id.clone());
        }
    }
    // 模糊匹配：>=70% 字符命中
    for (name, id) in MAP_NAME_TABLE.iter() {
        if name.chars().count() >= 3 {
            let hit = name.chars().filter(|c| text.contains(*c)).count();
            if hit as f32 / name.chars().count() as f32 >= 0.7 {
                return Some(id.clone());
            }
        }
    }
    None
}

/// 调用 Windows WinRT OCR API 识别图像中的文字
#[cfg(target_os = "windows")]
pub fn ocr_image_bytes(image_data: &[u8]) -> Option<String> {
    use windows::Graphics::Imaging::BitmapDecoder;
    use windows::Media::Ocr::OcrEngine;
    use windows::Storage::Streams::InMemoryRandomAccessStream;

    let rt = || -> windows::core::Result<String> {
        let stream = InMemoryRandomAccessStream::new()?;

        // 将字节写入流
        let writer =
            windows::Storage::Streams::DataWriter::CreateDataWriter(&stream)?;
        writer.WriteBytes(image_data)?;
        writer.StoreAsync()?.get()?;
        writer.FlushAsync()?.get()?;

        // Seek back to beginning
        stream.Seek(0)?;

        let decoder = BitmapDecoder::CreateAsync(&stream)?.get()?;
        let bitmap = decoder.GetSoftwareBitmapAsync()?.get()?;

        let engine = OcrEngine::TryCreateFromUserProfileLanguages()?;
        let result = engine.RecognizeAsync(&bitmap)?.get()?;
        Ok(result.Text()?.to_string())
    };
    rt().ok()
}

#[cfg(not(target_os = "windows"))]
pub fn ocr_image_bytes(_image_data: &[u8]) -> Option<String> {
    None
}

/// 对比度增强 + 二值化预处理
fn preprocess_image(img: &DynamicImage) -> GrayImage {
    let mut gray = img.to_luma8();
    for pixel in gray.pixels_mut() {
        let v = pixel[0] as f32;
        let enhanced = ((v - 128.0) * 2.0 + 128.0).clamp(0.0, 255.0) as u8;
        pixel[0] = if enhanced > 128 { 255 } else { 0 };
    }
    gray
}

fn dynamic_image_to_png_bytes(img: &DynamicImage) -> Option<Vec<u8>> {
    let mut buf = Cursor::new(Vec::new());
    img.write_to(&mut buf, ImageFormat::Png).ok()?;
    Some(buf.into_inner())
}

pub fn ocr_image_full(img: &DynamicImage) -> Option<OcrResult> {
    // 缩小大图
    let img = if img.width() > 600 || img.height() > 600 {
        let ratio = 600.0 / img.width().max(img.height()) as f32;
        img.resize_exact(
            (img.width() as f32 * ratio) as u32,
            (img.height() as f32 * ratio) as u32,
            image::imageops::FilterType::Lanczos3,
        )
    } else {
        img.clone()
    };

    for use_preprocess in [false, true] {
        let target = if use_preprocess {
            DynamicImage::ImageLuma8(preprocess_image(&img))
        } else {
            img.clone()
        };
        if let Some(bytes) = dynamic_image_to_png_bytes(&target) {
            if let Some(text) = ocr_image_bytes(&bytes) {
                eprintln!("[OCR] 原始识别文本: '{}'", text);
                if let Some((x, y)) = extract_coords_from_text(&text) {
                    eprintln!("[OCR] 提取坐标成功: ({}, {})", x, y);
                    return Some(OcrResult {
                        x,
                        y,
                        map_id: extract_map_id_from_text(&text),
                        ghost_index: extract_ghost_index(&text),
                    });
                }
            }
        }
    }
    eprintln!("[OCR] 未找到坐标，返回 None");
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_coords() {
        // 先逐个正则测试 "50，60"
        let text = "50，60";
        let patterns = [
            r"坐标\s*[：:]\s*(\d{1,3})\s*[,，]\s*(\d{1,3})",
            r"\[(\d{1,3})\s*[,，]\s*(\d{1,3})\]",
            r"\((\d{1,3})\s*[,，]\s*(\d{1,3})\)",
            r"(?<!\d)(\d{1,3})\s*[,，]\s*(\d{1,3})(?!\d)",
        ];
        for (i, p) in patterns.iter().enumerate() {
            if let Ok(re) = regex::Regex::new(p) {
                if let Some(caps) = re.captures(text) {
                    eprintln!("  pattern[{}] MATCH: caps={:?}, g1={}, g2={}", i, caps, &caps[1], &caps[2]);
                } else {
                    eprintln!("  pattern[{}] NO MATCH for '{}'", i, text);
                }
            }
        }

        assert_eq!(
            extract_coords_from_text("坐标：123，45"),
            Some((123, 45))
        );
        assert_eq!(extract_coords_from_text("(100,200)"), Some((100, 200)));
        assert_eq!(extract_coords_from_text("50，60"), Some((50, 60)));
    }

    #[test]
    fn test_extract_ghost_index() {
        assert_eq!(extract_ghost_index("第3只鬼"), Some(3));
        assert_eq!(extract_ghost_index("第10个"), Some(10));
        assert_eq!(extract_ghost_index("5/10"), Some(5));
    }

    #[test]
    fn test_extract_map_id() {
        assert_eq!(
            extract_map_id_from_text("建邺城"),
            Some("jianye".to_string())
        );
        assert_eq!(
            extract_map_id_from_text("普陀山"),
            Some("putuoshan".to_string())
        );
    }
}
