/// 百度云 OCR - 使用通用文字识别 API
/// 参考: https://ai.baidu.com/ai-doc/OCR/Ek3h7y961

use base64::Engine;
use image::DynamicImage;
use serde::Deserialize;
use std::io::Cursor;
use std::sync::Mutex;

use crate::config;
use crate::ocr::OcrResult;

/// 缓存的 access_token 和过期时间。
/// api_key 一并存入：换密钥后命中校验失败会重新获取，避免用到旧 token。
struct TokenCache {
    api_key: String,
    token: Option<String>,
    expires_at: std::time::Instant,
}

static TOKEN_CACHE: Mutex<Option<TokenCache>> = Mutex::new(None);

#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: Option<String>,
    expires_in: Option<u64>,
    error: Option<String>,
    error_description: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OcrResponse {
    words_result: Option<Vec<WordsResult>>,
    error_code: Option<i32>,
    error_msg: Option<String>,
}

#[derive(Debug, Deserialize)]
struct WordsResult {
    words: String,
}

/// 写日志到控制台
fn log(msg: &str) {
    eprintln!("{}", msg);
}

/// 安全截断字符串（按字符数，避免UTF-8边界问题）
fn truncate_str(s: &str, max_chars: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars {
        s.to_string()
    } else {
        chars[..max_chars].iter().collect()
    }
}

/// 获取百度 access_token（带缓存）。
/// api_key / secret_key 由调用方从配置传入。
fn get_access_token(api_key: &str, secret_key: &str) -> Option<String> {
    // 先检查缓存（同时校验 api_key 一致，避免换密钥后用旧 token）
    {
        let cache = TOKEN_CACHE.lock().ok()?;
        if let Some(ref c) = *cache {
            if c.api_key == api_key {
                if let Some(ref token) = c.token {
                    if std::time::Instant::now() < c.expires_at {
                        return Some(token.clone());
                    }
                }
            }
        }
    }

    // 缓存过期或不存在，重新获取
    log("[BaiduOCR] 正在获取 access_token...");

    let url = format!(
        "https://aip.baidubce.com/oauth/2.0/token?grant_type=client_credentials&client_id={}&client_secret={}",
        api_key, secret_key
    );

    let client = reqwest::blocking::Client::new();
    let resp = client
        .get(&url)
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .ok()?;

    let resp_text = resp.text().ok()?;
    log(&format!("[BaiduOCR] token响应: {}", truncate_str(&resp_text, 200)));

    let data: TokenResponse = serde_json::from_str(&resp_text).ok()?;

    if let Some(error) = data.error {
        log(&format!("[BaiduOCR] 获取token失败: {} - {:?}", error, data.error_description));
        return None;
    }

    let token = data.access_token?;
    let expires_in = data.expires_in.unwrap_or(2592000);

    log(&format!(
        "[BaiduOCR] 成功获取token: {}... (有效期{}秒)",
        truncate_str(&token, 20),
        expires_in
    ));

    // 缓存（提前5分钟过期）
    let cache = TokenCache {
        api_key: api_key.to_string(),
        token: Some(token.clone()),
        expires_at: std::time::Instant::now() + std::time::Duration::from_secs(expires_in - 300),
    };
    if let Ok(mut guard) = TOKEN_CACHE.lock() {
        *guard = Some(cache);
    }

    Some(token)
}

/// 调用百度通用文字识别（高精度版，每月50次免费）
fn call_baidu_ocr(image_b64: &str, token: &str) -> Option<Vec<String>> {
    let url = format!(
        "https://aip.baidubce.com/rest/2.0/ocr/v1/accurate_basic?access_token={}",
        token
    );

    // 百度OCR要求 application/x-www-form-urlencoded
    let body = format!("image={}", urlencoding::encode(image_b64));

    let client = reqwest::blocking::Client::new();
    let resp = client
        .post(&url)
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(body)
        .timeout(std::time::Duration::from_secs(30))
        .send()
        .ok()?;

    let resp_text = resp.text().ok()?;

    log(&format!("[BaiduOCR] API响应: {}...", truncate_str(&resp_text, 500)));

    let data: OcrResponse = serde_json::from_str(&resp_text).ok()?;

    if let Some(code) = data.error_code {
        log(&format!(
            "[BaiduOCR] 错误: code={}, msg={:?}",
            code, data.error_msg
        ));
        return None;
    }

    let words = data.words_result?;
    let texts: Vec<String> = words.into_iter().map(|w| w.words).collect();
    log(&format!("[BaiduOCR] 识别到{}行文字", texts.len()));
    for (i, t) in texts.iter().enumerate() {
        log(&format!("[BaiduOCR]   [{}] {}", i + 1, t));
    }

    Some(texts)
}

/// 使用百度OCR识别图片，提取坐标、地图名、鬼序号。
/// 密钥从 config.json 读取；任一为空（未配置）则返回 None，上游会按降级链处理。
pub fn ocr_image_baidu(img: &DynamicImage) -> Option<OcrResult> {
    log("[BaiduOCR] 开始识别...");

    // 从配置读取密钥
    let (api_key, secret_key, _, _) = config::get_ocr_keys();
    if api_key.is_empty() || secret_key.is_empty() {
        log("[BaiduOCR] 未配置百度云密钥，跳过");
        return None;
    }

    // 获取 token
    let token = get_access_token(&api_key, &secret_key)?;

    // 转换图片为 PNG bytes 再 base64
    let mut buf = Vec::new();
    img.write_to(&mut Cursor::new(&mut buf), image::ImageFormat::Png)
        .ok()?;
    log(&format!("[BaiduOCR] 图片大小: {} bytes", buf.len()));

    let img_b64 = base64::engine::general_purpose::STANDARD.encode(&buf);
    log(&format!("[BaiduOCR] Base64长度: {}", img_b64.len()));

    // 调用OCR
    let texts = call_baidu_ocr(&img_b64, &token)?;

    // 合并文本
    let all_text = texts.join(" ");
    log(&format!("[BaiduOCR] 合并文本: '{}'", all_text));

    // 使用已有的坐标提取逻辑
    let coords = crate::ocr::extract_coords_from_text(&all_text)?;

    let map_id = crate::ocr::extract_map_id_from_text(&all_text);
    let ghost_index = crate::ocr::extract_ghost_index(&all_text);

    log(&format!(
        "[BaiduOCR] 识别成功! x={}, y={}, map_id={:?}, ghost_index={:?}",
        coords.0, coords.1, map_id, ghost_index
    ));

    Some(OcrResult {
        x: coords.0,
        y: coords.1,
        map_id,
        ghost_index,
    })
}
