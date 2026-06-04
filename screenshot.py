"""截图模块：区域选择截图 + 剪贴板读取。

区域截图使用 Pillow 的 ImageGrab，配合 Tkinter 实现全屏半透明遮罩和拖拽选区。
"""
import threading
from PIL import Image, ImageGrab, ImageDraw


def capture_region(x1, y1, x2, y2):
    """截取屏幕指定区域。

    Args:
        x1, y1: 左上角坐标
        x2, y2: 右下角坐标

    Returns:
        PIL Image 对象
    """
    left = min(x1, x2)
    top = min(y1, y2)
    right = max(x1, x2)
    bottom = max(y1, y2)
    return ImageGrab.grab(bbox=(left, top, right, bottom))


def read_clipboard_image():
    """从剪贴板读取图片。

    Returns:
        PIL Image 对象，或 None
    """
    try:
        img = ImageGrab.grabclipboard()
        if isinstance(img, Image.Image):
            return img
        return None
    except Exception:
        return None


def region_capture_screenshot(callback):
    """启动区域截图流程。

    1. 先截取全屏截图
    2. 创建全屏 Tkinter 窗口显示截图，覆盖半透明遮罩
    3. 用户拖拽选择区域
    4. 裁剪选区图片，调用 callback(cropped_image)

    Args:
        callback: 回调函数，接收裁剪后的 PIL Image 或 None（取消）
    """
    def _run():
        try:
            import tkinter as tk

            # 1. 先截全屏
            fullscreen = ImageGrab.grab()

            # 2. 创建 Tkinter 窗口
            root = tk.Tk()
            root.attributes("-fullscreen", True)
            root.attributes("-topmost", True)
            root.configure(cursor="cross")

            # 用 Canvas 显示截图
            canvas = tk.Canvas(root, bg="black", highlightthickness=0)
            canvas.pack(fill=tk.BOTH, expand=True)

            screen_w = root.winfo_screenwidth()
            screen_h = root.winfo_screenheight()

            # 将全屏截图转为 Tkinter PhotoImage
            # 缩小到屏幕尺寸以防多显示器问题
            display_img = fullscreen.resize((screen_w, screen_h), Image.LANCZOS)
            tk_img = tk.PhotoImage(master=root)

            # 用 Pillow 生成带半透明遮罩的预览
            from PIL import ImageTk

            # 先显示原图
            bg_photo = ImageTk.PhotoImage(display_img, master=root)
            canvas.create_image(0, 0, anchor=tk.NW, image=bg_photo)

            # 选区状态
            state = {"start_x": None, "start_y": None, "rect_id": None, "dark_id": None}
            # 创建半透明遮罩（用深色矩形覆盖）
            dark_overlay = canvas.create_rectangle(0, 0, screen_w, screen_h, fill="black", stipple="gray50")

            def on_press(event):
                state["start_x"] = event.x
                state["start_y"] = event.y
                if state["rect_id"]:
                    canvas.delete(state["rect_id"])
                state["rect_id"] = canvas.create_rectangle(
                    event.x, event.y, event.x, event.y,
                    outline="red", width=2
                )

            def on_motion(event):
                if state["rect_id"] and state["start_x"] is not None:
                    canvas.coords(state["rect_id"],
                                  state["start_x"], state["start_y"],
                                  event.x, event.y)

            def on_release(event):
                sx, sy = state["start_x"], state["start_y"]
                ex, ey = event.x, event.y
                root.destroy()

                if sx is None or abs(ex - sx) < 5 or abs(ey - sy) < 5:
                    # 选区太小，视为取消
                    callback(None)
                    return

                # 计算选区在全屏截图上的坐标
                # 如果显示图被缩放过，需要映射回原图坐标
                orig_w, orig_h = fullscreen.size
                scale_x = orig_w / screen_w
                scale_y = orig_h / screen_h

                x1 = int(min(sx, ex) * scale_x)
                y1 = int(min(sy, ey) * scale_y)
                x2 = int(max(sx, ex) * scale_x)
                y2 = int(max(sy, ey) * scale_y)

                # 裁剪
                cropped = fullscreen.crop((x1, y1, x2, y2))
                callback(cropped)

            def on_escape(event):
                root.destroy()
                callback(None)

            canvas.bind("<ButtonPress-1>", on_press)
            canvas.bind("<B1-Motion>", on_motion)
            canvas.bind("<ButtonRelease-1>", on_release)
            root.bind("<Escape>", on_escape)

            # 保持引用
            root._bg_photo = bg_photo
            root._fullscreen = fullscreen

            root.mainloop()

        except Exception:
            callback(None)

    # 在子线程中运行 Tkinter（避免阻塞 pywebview 主线程）
    t = threading.Thread(target=_run, daemon=True)
    t.start()
