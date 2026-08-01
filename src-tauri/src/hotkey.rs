/// 全局键盘钩子模块 - 使用 Win32 WH_KEYBOARD_LL 低级键盘钩子。
///
/// 运行在独立后台线程中，有自己的消息循环。

use std::sync::Mutex;
use tauri::{AppHandle, Emitter};
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const VK_F8: u16 = 0x77;
/// 反引号键 `~（键盘 1 左边、Esc 下方），用于全局截图快捷键。
const VK_OEM_3: u16 = 0xC0;

struct HookData {
    app: AppHandle,
}
unsafe impl Send for HookData {}
unsafe impl Sync for HookData {}

static HOOK_DATA: Mutex<Option<HookData>> = Mutex::new(None);

#[repr(C)]
struct KBDLLHOOKSTRUCT {
    vk_code: u32,
    scan_code: u32,
    flags: u32,
    time: u32,
    dw_extra_info: usize,
}

const WH_KEYBOARD_LL: i32 = 13;
const WM_KEYDOWN: u32 = 0x0100;
const WM_SYSKEYDOWN: u32 = 0x0104;

type HOOKPROC = Option<unsafe extern "system" fn(i32, WPARAM, LPARAM) -> LRESULT>;

#[link(name = "user32")]
extern "system" {
    fn SetWindowsHookExW(idHook: i32, lpfn: HOOKPROC, hmod: HINSTANCE, dwThreadId: u32) -> HHOOK;
    fn CallNextHookEx(hhk: HHOOK, nCode: i32, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    fn UnhookWindowsHookEx(hhk: HHOOK) -> i32;
}

pub fn start_f8_hook(app: AppHandle) {
    {
        let mut data = HOOK_DATA.lock().unwrap();
        *data = Some(HookData { app });
    }

    std::thread::spawn(|| {
        unsafe {
            let hook = SetWindowsHookExW(
                WH_KEYBOARD_LL,
                Some(keyboard_hook_callback),
                HINSTANCE::default(),
                0,
            );

            if hook.is_invalid() {
                eprintln!("[Hotkey] 键盘钩子安装失败");
                return;
            }

            eprintln!("[Hotkey] F8 键盘钩子已安装 (线程 {:?})", std::thread::current().id());

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                let _ = DispatchMessageW(&msg);
            }

            let _ = UnhookWindowsHookEx(hook);
        }
    });

    eprintln!("[Hotkey] F8 键盘钩子线程已启动");
}

unsafe extern "system" fn keyboard_hook_callback(
    n_code: i32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    if n_code >= 0 {
        let msg = w_param.0 as u32;
        if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
            let kb = &*(l_param.0 as *const KBDLLHOOKSTRUCT);
            let vk = kb.vk_code as u16;
            if vk == VK_F8 {
                let state = HOOK_DATA.lock().unwrap();
                if let Some(ref data) = *state {
                    eprintln!("[Hotkey] F8 按键触发");
                    let _ = data.app.emit("hotkey-f8", ());
                }
            } else if vk == VK_OEM_3 {
                let state = HOOK_DATA.lock().unwrap();
                if let Some(ref data) = *state {
                    eprintln!("[Hotkey] ` (截图) 按键触发");
                    let _ = data.app.emit("hotkey-screenshot", ());
                }
            }
        }
    }

    CallNextHookEx(HHOOK::default(), n_code, w_param, l_param)
}
