"""Capture only an isolated Windows editor window for the README."""

import ctypes
from ctypes import wintypes
from pathlib import Path
import sys
import time

from PIL import ImageGrab

from test_mcp import Client


def capture(pid, url):
    user32 = ctypes.windll.user32
    user32.ShowWindow.argtypes = [wintypes.HWND, ctypes.c_int]
    user32.SetForegroundWindow.argtypes = [wintypes.HWND]
    user32.SetWindowPos.argtypes = [
        wintypes.HWND, wintypes.HWND, ctypes.c_int, ctypes.c_int,
        ctypes.c_int, ctypes.c_int, wintypes.UINT,
    ]
    user32.GetClientRect.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.RECT)]
    user32.ClientToScreen.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.POINT)]
    user32.GetWindowThreadProcessId.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.DWORD)]
    user32.WindowFromPoint.argtypes = [wintypes.POINT]
    user32.WindowFromPoint.restype = wintypes.HWND
    user32.SetCursorPos.argtypes = [ctypes.c_int, ctypes.c_int]
    user32.SetProcessDPIAware()
    handles = []
    callback_type = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)

    @callback_type
    def visit(handle, _):
        owner = wintypes.DWORD()
        user32.GetWindowThreadProcessId(handle, ctypes.byref(owner))
        if owner.value == pid and user32.IsWindowVisible(handle):
            handles.append(handle)
        return True

    user32.EnumWindows(visit, 0)
    if not handles:
        raise RuntimeError("The isolated editor has no visible window")
    handle = handles[0]
    user32.ShowWindow(handle, 9)
    if not user32.SetWindowPos(handle, wintypes.HWND(-1), 30, 30, 1440, 900, 0x0040):
        raise ctypes.WinError()
    user32.SetForegroundWindow(handle)
    client = Client(url)
    client.call("set_app_options", {
        "windows": {"logger": False, "script": False},
        "preview_3d": {"mesh": "sphere", "show_grid": True},
    })
    output = Path("docs/images")
    output.mkdir(parents=True, exist_ok=True)
    for name, graph in [
        ("editor-material", "material_blend"),
        ("editor-shape", "transform"),
    ]:
        client.call("load", {"path": str(Path(f"docs/examples/{graph}.json").resolve())})
        time.sleep(2)
        user32.SetForegroundWindow(handle)
        time.sleep(0.5)
        # Stay inside the editor's client area, excluding the OS frame.
        rect = wintypes.RECT()
        user32.GetClientRect(handle, ctypes.byref(rect))
        origin = wintypes.POINT(0, 0)
        user32.ClientToScreen(handle, ctypes.byref(origin))
        for y in range(0, rect.bottom, 25):
            for x in range(0, rect.right, 25):
                visible = user32.WindowFromPoint(wintypes.POINT(origin.x + x, origin.y + y))
                owner = wintypes.DWORD()
                user32.GetWindowThreadProcessId(visible, ctypes.byref(owner))
                if owner.value != pid:
                    raise RuntimeError("Capture refused: another process occludes the editor")
        cursor = wintypes.POINT()
        user32.GetCursorPos(ctypes.byref(cursor))
        x, y = (817, 260) if graph == "material_blend" else (385, 388)
        try:
            user32.SetCursorPos(origin.x + x, origin.y + y)
            user32.mouse_event(2, 0, 0, 0, 0)
            user32.mouse_event(4, 0, 0, 0, 0)
            time.sleep(0.5)
        finally:
            user32.SetCursorPos(cursor.x, cursor.y)
        image = ImageGrab.grab((origin.x, origin.y, origin.x + rect.right, origin.y + rect.bottom))
        image.save(output / f"{name}.png")
        print(output / f"{name}.png")


if __name__ == "__main__":
    capture(int(sys.argv[1]), sys.argv[2])
