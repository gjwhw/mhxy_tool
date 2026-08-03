/// 腾讯云 OCR - 使用 TC3-HMAC-SHA256 签名
/// 参考: https://cloud.tencent.com/document/api/1061/40304

use base64::Engine;
use hmac::{Hmac, Mac};
use image::DynamicImage;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::io::Cursor;

use crate::config;
use crate::ocr::OcrResult;

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Deserialize)]
struct TencentResponse {
    #[serde(rename = "Response")]
    response: TencentResponseData,
}

#[derive(Debug, Deserialize)]
struct TencentResponseData {
    #[serde(rename = "TextDetections")]
    text_detections: Option<Vec<TextDetection>>,
    #[serde(rename = "Error")]
    error: Option<TencentError>,
}

#[derive(Debug, Deserialize)]
struct TextDetection {
    #[serde(rename = "DetectedText")]
    detected_text: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TencentError {
    #[serde(rename = "Code")]
    code: Option<String>,
    #[serde(rename = "Message")]
    message: Option<String>,
}

/// TC3-HMAC-SHA256 签名
fn tc3_sign(secret_key: &str, date: &str, service: &str, string_to_sign: &str) -> String {
    // 签名密钥：k_date = HMAC("TC3" + SecretKey, Date)
    let mut k_date = HmacSha256::new_from_slice(("TC3".to_string() + secret_key).as_bytes()).unwrap();
    k_date.update(date.as_bytes());
    let k_date_result = k_date.finalize().into_bytes();

    // k_service = HMAC(k_date, Service)
    let mut k_service = HmacSha256::new_from_slice(&k_date_result).unwrap();
    k_service.update(service.as_bytes());
    let k_service_result = k_service.finalize().into_bytes();

    // k_signing = HMAC(k_service, "tc3_request")
    let mut k_signing = HmacSha256::new_from_slice(&k_service_result).unwrap();
    k_signing.update(b"tc3_request");
    let k_signing_result = k_signing.finalize().into_bytes();

    // signature = HMAC(k_signing, StringToSign)
    let mut signature = HmacSha256::new_from_slice(&k_signing_result).unwrap();
    signature.update(string_to_sign.as_bytes());
    let sig_result = signature.finalize().into_bytes();

    format!("{:x}", sig_result)
}

/// 生成 TC3 签名。secret_id / secret_key 由调用方从配置传入。
fn make_signature(
    secret_id: &str,
    secret_key: &str,
    timestamp: i64,
    payload: &str,
) -> (String, String, String) {
    let date = timestamp_to_date(timestamp);

    // 1. 拼接规范请求串 (CanonicalRequest)
    let http_request_method = "POST";
    let canonical_uri = "/";
    let canonical_querystring = "";
    // 注意：header 名必须小写，且按字典序排列
    let canonical_headers = "content-type:application/json\nhost:ocr.tencentcloudapi.com\n";
    let signed_headers = "content-type;host";
    let hashed_request_payload = format!("{:x}", Sha256::digest(payload.as_bytes()));

    let canonical_request = format!(
        "{}\n{}\n{}\n{}\n{}\n{}",
        http_request_method,
        canonical_uri,
        canonical_querystring,
        canonical_headers,
        signed_headers,
        hashed_request_payload
    );

    log_to_file(&format!("[TencentOCR] canonical_request:\n{}", canonical_request));

    // 2. 拼接签名原文字符串 (StringToSign)
    let hashed_canonical_request = format!("{:x}", Sha256::digest(canonical_request.as_bytes()));
    let string_to_sign = format!(
        "TC3-HMAC-SHA256\n{}\n{}/{}/tc3_request\n{}",
        timestamp,
        date,
        "ocr",
        hashed_canonical_request
    );

    log_to_file(&format!("[TencentOCR] string_to_sign:\n{}", string_to_sign));

    // 3. 计算签名
    let signature = tc3_sign(secret_key, &date, "ocr", &string_to_sign);

    let authorization = format!(
        "TC3-HMAC-SHA256 Credential={}/{}/ocr/tc3_request, SignedHeaders={}, Signature={}",
        secret_id, date, signed_headers, signature
    );

    (authorization, date, signature)
}

/// 将时间戳转换为 YYYY-MM-DD 格式
fn timestamp_to_date(timestamp: i64) -> String {
    use chrono::{TimeZone, Utc};
    Utc.timestamp_opt(timestamp, 0)
        .single()
        .map(|dt| dt.format("%Y-%m-%d").to_string())
        .unwrap_or_else(|| {
            let days = timestamp / 86400;
            let year = 1970 + days / 365;
            format!("{}-01-01", year)
        })
}

/// 写日志到文件和控制台
fn log_to_file(msg: &str) {
    eprintln!("{}", msg);
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("d:/myself/temp/mhxy/tencent_ocr.log")
    {
        use std::io::Write;
        let timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
        let _ = writeln!(file, "[{}] {}", timestamp, msg);
    }
}

/// 调用腾讯云高精度 OCR。
/// 密钥从 config.json 读取；任一为空（未配置）则返回 None，上游会按降级链处理。
pub fn ocr_image_tencent(img: &DynamicImage) -> Option<OcrResult> {
    log_to_file("[TencentOCR] 开始识别...");

    // 从配置读取密钥
    let (_, _, secret_id, secret_key) = config::get_ocr_keys();
    if secret_id.is_empty() || secret_key.is_empty() {
        log_to_file("[TencentOCR] 未配置腾讯云密钥，跳过");
        return None;
    }

    // 转换图片为 PNG bytes
    let mut buf = Vec::new();
    img.write_to(&mut Cursor::new(&mut buf), image::ImageFormat::Png).ok()?;
    log_to_file(&format!("[TencentOCR] 图片大小: {} bytes", buf.len()));

    let img_base64 = base64::engine::general_purpose::STANDARD.encode(&buf);
    log_to_file(&format!("[TencentOCR] Base64长度: {}", img_base64.len()));

    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;

    // 构建 JSON body
    let json_body = serde_json::json!({
        "ImageBase64": img_base64,
    });
    let payload = serde_json::to_string(&json_body).ok()?;
    log_to_file(&format!("[TencentOCR] Payload长度: {}", payload.len()));

    // 生成签名
    let (authorization, date, signature) = make_signature(&secret_id, &secret_key, timestamp, &payload);

    log_to_file(&format!("[TencentOCR] timestamp: {}, date: {}", timestamp, date));
    log_to_file(&format!("[TencentOCR] signature: {}", signature));
    log_to_file(&format!("[TencentOCR] authorization: {}", authorization));

    // 发送请求
    let client = reqwest::blocking::Client::new();
    log_to_file("[TencentOCR] 发送请求到腾讯云...");

    let resp = match client
        .post("https://ocr.tencentcloudapi.com")
        .header("Content-Type", "application/json")
        .header("Host", "ocr.tencentcloudapi.com")
        .header("Authorization", &authorization)
        .header("X-TC-Timestamp", &timestamp.to_string())
        .header("X-TC-Version", "2018-11-19")
        .header("X-TC-Region", "ap-guangzhou")
        .header("X-TC-Action", "GeneralBasicOCR")
        .body(payload)
        .timeout(std::time::Duration::from_secs(30))
        .send()
    {
        Ok(r) => {
            log_to_file(&format!("[TencentOCR] 响应状态: {}", r.status()));
            r
        }
        Err(e) => {
            log_to_file(&format!("[TencentOCR] 请求失败: {}", e));
            return None;
        }
    };

    let resp_text = match resp.text() {
        Ok(text) => text,
        Err(e) => {
            log_to_file(&format!("[TencentOCR] resp.text() error: {}", e));
            return None;
        }
    };

    log_to_file(&format!("[TencentOCR] response length: {}", resp_text.len()));
    if resp_text.is_empty() {
        log_to_file("[TencentOCR] response is empty!");
        return None;
    }

    // 保存完整响应到文件
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("d:/myself/temp/mhxy/tencent_response_full.log")
    {
        use std::io::Write;
        let timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
        let _ = writeln!(file, "=== {} ===", timestamp);
        let _ = writeln!(file, "{}", resp_text);
        let _ = writeln!(file, "");
    }

    let show_resp = if resp_text.len() > 500 {
        format!("{}...", resp_text.chars().take(500).collect::<String>())
    } else {
        resp_text.clone()
    };
    log_to_file(&format!("[TencentOCR] response: {}", show_resp));

    let result: TencentResponse = match serde_json::from_str(&resp_text) {
        Ok(r) => r,
        Err(e) => {
            log_to_file(&format!("[TencentOCR] JSON parse error: {}", e));
            return None;
        }
    };

    if let Some(error) = result.response.error {
        log_to_file(&format!(
            "[TencentOCR] error: {} - {}",
            error.code.unwrap_or_default(),
            error.message.unwrap_or_default()
        ));
        return None;
    }

    let texts = result.response.text_detections?;

    // 合并所有识别文字
    let mut all_text = String::new();
    for text in &texts {
        if let Some(t) = &text.detected_text {
            all_text.push_str(t);
            all_text.push('\n');
        }
    }

    log_to_file(&format!("[TencentOCR] recognized text:\n{}", all_text));

    // 保存完整识别结果到文件
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("d:/myself/temp/mhxy/ocr_full_result.log")
    {
        use std::io::Write;
        let _ = writeln!(file, "=== {} ===", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"));
        let _ = writeln!(file, "{}", all_text);
        let _ = writeln!(file, "");
    }

    // 使用已有的坐标提取逻辑
    let coords = super::ocr::extract_coords_from_text(&all_text)?;
    let map_id = super::ocr::extract_map_id_from_text(&all_text);
    let ghost_index = super::ocr::extract_ghost_index(&all_text);

    log_to_file(&format!(
        "[TencentOCR] 识别成功! x={}, y={}, map_id={:?}, ghost_index={:?}",
        coords.0, coords.1, map_id, ghost_index
    ));

    Some(OcrResult {
        x: coords.0,
        y: coords.1,
        map_id,
        ghost_index,
    })
}