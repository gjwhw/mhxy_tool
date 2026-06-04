"""底层全局热键模块。

使用 Windows WH_KEYBOARD_LL 低级键盘钩子，
比 keyboard 库优先级更高，能在游戏等 DirectX 程序中捕获按键。

需要以管理员权限运行才能在所有程序中生效。
"""
import ctypes
import ctypes.wintypes
import threading

user32 = ctypes.windll.user32
kernel32 = ctypes.windll.kernel32

# Windows 常量
WH_KEYBOARD_LL = 13
WM_KEYDOWN = 0x0100
WM_SYSKEYDOWN = 0x0104
VK_F8 = 0x77

# 回调类型
HOOKPROC = ctypes.CFUNCTYPE(
    ctypes.c_int,
    ctypes.c_int,     # nCode
    ctypes.wintypes.WPARAM,  # wParam
    ctypes.wintypes.LPARAM,  # lParam
)


class KBDLLHOOKSTRUCT(ctypes.Structure):
    _fields_ = [
        ("vkCode", ctypes.wintypes.DWORD),
        ("scanCode", ctypes.wintypes.DWORD),
        ("flags", ctypes.wintypes.DWORD),
        ("time", ctypes.wintypes.DWORD),
        ("dwExtraInfo", ctypes.c_void_p),
    ]


class LowLevelKeyboardHook:
    """Windows 低级键盘钩子，用于捕获全局按键。"""

    def __init__(self):
        self._hook = None
        self._callback_ptr = None  # 防止 GC 回收
        self._thread = None
        self._running = False
        self._handlers = {}  # vkCode -> callback

    def register(self, vk_code: int, callback):
        """注册一个按键回调。

        Args:
            vk_code: 虚拟键码（如 VK_F8 = 0x77）
            callback: 按下时调用的函数
        """
        self._handlers[vk_code] = callback

    def start(self):
        """在后台线程启动钩子。"""
        if self._running:
            return
        self._running = True
        self._thread = threading.Thread(target=self._hook_loop, daemon=True)
        self._thread.start()

    def stop(self):
        """停止钩子。"""
        self._running = False
        if self._hook:
            user32.UnhookWindowsHookEx(self._hook)
            self._hook = None

    def _hook_loop(self):
        """钩子消息循环（在后台线程运行）。"""
        def low_level_handler(n_code, w_param, l_param):
            if n_code >= 0 and w_param in (WM_KEYDOWN, WM_SYSKEYDOWN):
                kb = ctypes.cast(l_param, ctypes.POINTER(KBDLLHOOKSTRUCT)).contents
                vk = kb.vkCode
                if vk in self._handlers:
                    # 在另一个线程中调用回调，避免阻塞钩子
                    cb = self._handlers[vk]
                    threading.Thread(target=cb, daemon=True).start()
            return user32.CallNextHookEx(self._hook, n_code, w_param, l_param)

        self._callback_ptr = HOOKPROC(low_level_handler)
        self._hook = user32.SetWindowsHookExA(
            WH_KEYBOARD_LL,
            self._callback_ptr,
            kernel32.GetModuleHandleW(None),
            0,
        )

        if not self._hook:
            self._running = False
            return

        # 消息循环
        msg = ctypes.wintypes.MSG()
        while self._running:
            ret = user32.PeekMessageW(ctypes.byref(msg), 0, 0, 0, 1)  # PM_REMOVE=1
            if ret:
                user32.TranslateMessage(ctypes.byref(msg))
                user32.DispatchMessageW(ctypes.byref(msg))
            else:
                kernel32.Sleep(10)  # 避免空转

        if self._hook:
            user32.UnhookWindowsHookEx(self._hook)
            self._hook = None
