/// 截图模块：全屏截图、区域截图、剪贴板图片读取。
/// 使用 Win32 GDI API 实现。

use image::DynamicImage;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};

/// 全屏截图，返回 DynamicImage
pub fn capture_fullscreen() -> Option<DynamicImage> {
    unsafe {
        let w = GetSystemMetrics(SM_CXSCREEN);
        let h = GetSystemMetrics(SM_CYSCREEN);
        if w <= 0 || h <= 0 {
            return None;
        }
        let screen_dc = GetDC(None);
        let mem_dc = CreateCompatibleDC(screen_dc);
        let bitmap = CreateCompatibleBitmap(screen_dc, w, h);
        let _old = SelectObject(mem_dc, bitmap);
        let _ = BitBlt(mem_dc, 0, 0, w, h, screen_dc, 0, 0, SRCCOPY);

        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h, // top-down
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };

        let buf_size = (w * h * 4) as usize;
        let mut pixels: Vec<u8> = vec![0u8; buf_size];
        let result = GetDIBits(
            mem_dc,
            bitmap,
            0,
            h as u32,
            Some(pixels.as_mut_ptr() as *mut _),
            &mut bmi,
            DIB_RGB_COLORS,
        );

        let _ = DeleteObject(bitmap);
        let _ = DeleteDC(mem_dc);
        let _ = ReleaseDC(None, screen_dc);

        if result == 0 {
            return None;
        }

        // BGRA → RGBA
        for chunk in pixels.chunks_exact_mut(4) {
            chunk.swap(0, 2);
        }

        let img = image::RgbaImage::from_raw(w as u32, h as u32, pixels)?;
        Some(DynamicImage::ImageRgba8(img))
    }
}

/// 区域截图
pub fn capture_region(x1: i32, y1: i32, x2: i32, y2: i32) -> Option<DynamicImage> {
    let full = capture_fullscreen()?;
    let left = x1.min(x2).max(0) as u32;
    let top = y1.min(y2).max(0) as u32;
    let right = x1.max(x2).max(0) as u32;
    let bottom = y1.max(y2).max(0) as u32;
    if right <= left || bottom <= top {
        return None;
    }
    Some(full.crop_imm(left, top, right - left, bottom - top))
}

/// 从剪贴板读取图片
pub fn read_clipboard_image() -> Option<DynamicImage> {
    use windows::Win32::Foundation::HGLOBAL;
    use windows::Win32::Graphics::Gdi::BITMAPINFOHEADER;
    use windows::Win32::System::DataExchange::*;
    use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};

    // CF_DIB = 8 (标准 Windows 剪贴板格式)
    const CF_DIB: u32 = 8;

    unsafe {
        if OpenClipboard(None).is_err() {
            return None;
        }
        let result = (|| -> Option<DynamicImage> {
            let handle = GetClipboardData(CF_DIB).ok()?;
            // HANDLE → HGLOBAL（两者都是 *mut c_void 的透明包装）
            let hglobal = HGLOBAL(handle.0);
            let ptr = GlobalLock(hglobal);
            if ptr.is_null() {
                return None;
            }
            let bmi = &*(ptr as *const BITMAPINFOHEADER);
            let w = bmi.biWidth;
            let h = bmi.biHeight.abs();
            if w <= 0 || h <= 0 {
                let _ = GlobalUnlock(hglobal);
                return None;
            }
            let data_offset = bmi.biSize as usize;
            let pixel_count = (w * h * 4) as usize;
            let pixel_start = ptr.add(data_offset) as *const u8;
            let mut pixels = Vec::with_capacity(pixel_count);
            std::ptr::copy_nonoverlapping(pixel_start, pixels.as_mut_ptr(), pixel_count);
            pixels.set_len(pixel_count);
            let _ = GlobalUnlock(hglobal);

            // BGRA → RGBA
            for chunk in pixels.chunks_exact_mut(4) {
                chunk.swap(0, 2);
            }
            let img = image::RgbaImage::from_raw(w as u32, h as u32, pixels)?;
            Some(DynamicImage::ImageRgba8(img))
        })();
        let _ = CloseClipboard();
        result
    }
}
