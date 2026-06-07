/// 截图模块：全屏截图、区域截图、剪贴板图片读取。
/// 使用 Win32 GDI API 实现。

use image::DynamicImage;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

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
                biHeight: h, // bottom-up (positive = bottom-up)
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

        // Windows GDI returns bottom-up (origin at bottom-left)
        // Convert to top-down by flipping vertically
        let row_size = (w * 4) as usize;
        let half_h = h as usize / 2;
        for y in 0..half_h {
            let top = y * row_size;
            let bottom = (h as usize - 1 - y) * row_size;
            for x in 0..row_size {
                pixels.swap(top + x, bottom + x);
            }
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
            let pixel_start = ptr.add(data_offset);

            // 使用 Vec::from_raw_parts 来正确处理内存
            let mut pixels: Vec<u8> = vec![0u8; pixel_count];
            std::ptr::copy_nonoverlapping(pixel_start as *const u8, pixels.as_mut_ptr(), pixel_count);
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

/// 游戏窗口标题关键字（用于 EnumWindows 查找，包含匹配）
const GAME_WINDOW_KEYWORD: &str = "梦幻西游 ONLINE";

/// 查找游戏窗口（用 EnumWindows + 模糊匹配标题）
fn find_game_window() -> Option<HWND> {
    let keyword: Vec<u16> = GAME_WINDOW_KEYWORD.encode_utf16().collect();
    let mut found: Option<HWND> = None;

    eprintln!("[Screenshot] 正在查找游戏窗口，关键字: {:?}", GAME_WINDOW_KEYWORD);

    // 把 keyword 和 found 的指针打包到 lparam
    struct EnumData {
        keyword: Vec<u16>,
        found: Option<HWND>,
    }
    let mut data = EnumData { keyword, found: None };

    unsafe {
        let _ = EnumWindows(
            Some(find_window_enum_callback),
            LPARAM(&mut data as *mut EnumData as isize),
        );
    }

    found = data.found;

    match found {
        Some(hwnd) => {
            unsafe {
                let mut rect = RECT::default();
                let _ = GetWindowRect(hwnd, &mut rect);
                let w = rect.right - rect.left;
                let h = rect.bottom - rect.top;
                let mut buf = [0u16; 512];
                let len = GetWindowTextW(hwnd, &mut buf) as usize;
                let title = String::from_utf16_lossy(&buf[..len]);
                eprintln!("[Screenshot] 找到游戏窗口! hwnd={:?} size={}x{} title=[{}]", hwnd, w, h, title);
            }
            Some(hwnd)
        }
        None => {
            eprintln!("[Screenshot] 未找到游戏窗口，将回退到全屏截图");
            None
        }
    }
}

unsafe extern "system" fn find_window_enum_callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let data: &mut EnumData = unsafe {
        &mut *(lparam.0 as *mut EnumData)
    };

    if IsWindowVisible(hwnd).as_bool() {
        let mut buf = [0u16; 512];
        let len = GetWindowTextW(hwnd, &mut buf) as usize;
        if len > 0 {
            let title = &buf[..len];
            // 调试：打印每个可见窗口
            let title_str = String::from_utf16_lossy(title);
            eprintln!("[Screenshot] 枚举窗口: [{}]", title_str);
            if title.windows(data.keyword.len()).any(|w| w == data.keyword) {
                data.found = Some(hwnd);
                return BOOL(0); // 找到了，停止枚举
            }
        }
    }
    BOOL(1) // 继续枚举
}

struct EnumData {
    keyword: Vec<u16>,
    found: Option<HWND>,
}

/// 截取游戏窗口（静默截图，不激活窗口）
pub fn capture_game_window() -> Option<DynamicImage> {
    let hwnd = find_game_window()?;
    capture_window_hwnd(hwnd)
}

/// 截取指定窗口句柄
fn capture_window_hwnd(hwnd: HWND) -> Option<DynamicImage> {
    unsafe {
        let mut rect = RECT::default();
        GetWindowRect(hwnd, &mut rect).ok()?;
        let w = rect.right - rect.left;
        let h = rect.bottom - rect.top;
        if w <= 0 || h <= 0 {
            return None;
        }

        eprintln!("[Screenshot] 截取窗口 size={}x{}", w, h);

        let hwnd_dc = GetDC(hwnd);
        let mem_dc = CreateCompatibleDC(hwnd_dc);
        let bitmap = CreateCompatibleBitmap(hwnd_dc, w, h);
        let _old = SelectObject(mem_dc, bitmap);

        // BitBlt 从屏幕DC复制窗口内容（比 PrintWindow 兼容性更好）
        let screen_dc = GetDC(None);
        let _ = BitBlt(mem_dc, 0, 0, w, h, screen_dc, rect.left, rect.top, SRCCOPY);
        let _ = ReleaseDC(None, screen_dc);

        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: h,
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
        let _ = ReleaseDC(hwnd, hwnd_dc);

        if result == 0 {
            return None;
        }

        // 翻转（GDI bottom-up）
        let row_size = (w * 4) as usize;
        let half_h = h as usize / 2;
        for y in 0..half_h {
            let top = y * row_size;
            let bottom = (h as usize - 1 - y) * row_size;
            for x in 0..row_size {
                pixels.swap(top + x, bottom + x);
            }
        }

        // BGRA → RGBA
        for chunk in pixels.chunks_exact_mut(4) {
            chunk.swap(0, 2);
        }

        let img = image::RgbaImage::from_raw(w as u32, h as u32, pixels)?;
        Some(DynamicImage::ImageRgba8(img))
    }
}
