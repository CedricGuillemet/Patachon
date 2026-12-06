"""Check texture lifetimes and rectangular previews in an isolated Windows editor."""

import argparse
import ctypes
from ctypes import wintypes
from pathlib import Path
import time

from PIL import Image, ImageGrab

from test_mcp import Client
from test_preview import capture


def refined(client):
    deadline = time.monotonic() + 30
    while time.monotonic() < deadline:
        stats = client.call("get_graph")["rendering"]
        if stats["texture_size"] == 4096:
            return stats
        time.sleep(0.2)
    raise AssertionError(f"Refinement did not finish: {stats}")


def append_chain(client, source, count):
    for _ in range(count):
        target = client.call("create_node", {"type": "invert"})["id"]
        client.call("connect", {"source": {"node": source, "port": "out"},
                                "destination": {"node": target, "port": "in"}})
        source = target
    client.call("set_output", {"node": source, "port": "out"})
    return source


def bounded(stats):
    assert stats["retained_targets"] == 1, stats
    assert stats["pooled_targets"] <= 4, stats
    assert stats["peak_targets"] <= 4, stats
    assert stats["reused_targets"] > 0, stats
    assert stats["texture_bytes"] <= stats["gpu_bytes"], stats
    assert stats["gpu_bytes"] < 1.25 * 1024**3, stats


def own_window(pid):
    user32 = ctypes.windll.user32
    user32.SetProcessDPIAware()
    user32.GetWindowThreadProcessId.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.DWORD)]
    user32.IsWindowVisible.argtypes = [wintypes.HWND]
    user32.MoveWindow.argtypes = [wintypes.HWND, ctypes.c_int, ctypes.c_int,
                                  ctypes.c_int, ctypes.c_int, wintypes.BOOL]
    user32.GetWindowTextW.argtypes = [wintypes.HWND, wintypes.LPWSTR, ctypes.c_int]
    windows = []
    callback_type = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)

    @callback_type
    def visit(hwnd, _):
        owner = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        if owner.value != pid or not user32.IsWindowVisible(hwnd):
            return True
        title = ctypes.create_unicode_buffer(512)
        user32.GetWindowTextW(hwnd, title, len(title))
        if "Patachon" in title.value:
            windows.append(hwnd)
        return True

    user32.EnumWindows(visit, 0)
    assert len(windows) == 1, windows
    return user32, windows[0]


def screenshot(user32, hwnd, pid):
    user32.SetWindowPos.argtypes = [wintypes.HWND, wintypes.HWND, ctypes.c_int, ctypes.c_int,
                                   ctypes.c_int, ctypes.c_int, wintypes.UINT]
    user32.GetClientRect.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.RECT)]
    user32.ClientToScreen.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.POINT)]
    user32.WindowFromPoint.argtypes = [wintypes.POINT]
    user32.WindowFromPoint.restype = wintypes.HWND
    assert user32.SetWindowPos(hwnd, wintypes.HWND(-1), 0, 0, 0, 0, 0x0013)
    try:
        time.sleep(0.3)
        rect = wintypes.RECT()
        origin = wintypes.POINT()
        assert user32.GetClientRect(hwnd, ctypes.byref(rect))
        assert user32.ClientToScreen(hwnd, ctypes.byref(origin))
        for y in range(0, rect.bottom, 20):
            for x in range(0, rect.right, 20):
                visible = user32.WindowFromPoint(wintypes.POINT(origin.x + x, origin.y + y))
                owner = wintypes.DWORD()
                user32.GetWindowThreadProcessId(visible, ctypes.byref(owner))
                assert owner.value == pid, "Capture refused: another process obscures the editor"
        return ImageGrab.grab((origin.x, origin.y, origin.x + rect.right, origin.y + rect.bottom))
    finally:
        assert user32.SetWindowPos(hwnd, wintypes.HWND(-2), 0, 0, 0, 0, 0x0013)


def check(client, output, pid):
    output.mkdir(parents=True, exist_ok=True)
    client.call("new_graph")
    source = client.call("create_node", {"type": "solid", "params": {
        "color": [0.8, 0.15, 0.2, 1],
    }})["id"]
    end = append_chain(client, source, 24)
    first = refined(client)
    bounded(first)
    for green in [0.16, 0.17, 0.15]:
        client.call("set_params", {"id": source, "params": {"color": [0.8, green, 0.2, 1]}})
        capture(client)
        assert client.call("get_graph")["rendering"]["texture_size"] == 1024
        current = refined(client)
        bounded(current)
        assert current["textures"] == first["textures"], (first, current)
        assert current["gpu_bytes"] == first["gpu_bytes"], (first, current)

    append_chain(client, end, 24)
    longer = refined(client)
    bounded(longer)
    # Added card caches are small: 24 additional full 4K targets would use 3 GiB.
    assert 0 < longer["texture_bytes"] - first["texture_bytes"] < 8 * 1024**2, (first, longer)
    for _ in range(3):
        client.call("create_node", {"type": "pbr"})
    spheres = refined(client)
    bounded(spheres)
    assert 0 < spheres["texture_bytes"] - longer["texture_bytes"] < 4 * 1024**2, (longer, spheres)
    print("Stable allocations over repeated edits; 48-stage chain has bounded full-size targets:", spheres)

    client.call("set_app_options", {"preview_3d": {
        "mesh": "flat", "show_grid": False, "height_scale": 0,
    }})
    user32, hwnd = own_window(pid)
    extents = []
    for name, width, height in [("wide", 1800, 680), ("portrait", 900, 1050)]:
        assert user32.MoveWindow(hwnd, 40, 40, width, height, True)
        time.sleep(1)
        stats = client.call("get_graph")["rendering"]
        w, h = stats["preview_size"]
        assert w > 16 and h > 16 and w != h, stats
        extents.append((w, h))
        image = capture(client, view=True, size=768)
        assert max(image.size) == 768, image.size
        assert abs(image.width / image.height - w / h) < 2 / min(image.size), (image.size, w, h)
        mask = Image.new("L", image.size)
        mask.putdata([255 if abs(r - 204) < 3 and abs(g - 38) < 3 and abs(b - 51) < 3
                      else 0 for r, g, b, _ in image.getdata()])
        bounds = mask.getbbox()
        assert bounds is not None, "Flat material missing"
        left, top, right, bottom = bounds
        assert abs((right - left) - (bottom - top)) <= 2, bounds
        assert min(right-left, bottom-top) > min(image.size) * 0.85, (bounds, image.size)
        image.save(output / f"{name}-flat.png")
        client.call("set_app_options", {"preview_3d": {"mesh": "sphere"}})
        capture(client, view=True, size=768).save(output / f"{name}-sphere.png")
        screenshot(user32, hwnd, pid).save(output / f"{name}-editor.png")
        client.call("set_app_options", {"preview_3d": {"mesh": "flat"}})
    assert extents[0] != extents[1], extents
    print("Wide/portrait viewport sizes and undistorted square flat materials:", extents)

    client.call("new_graph")
    time.sleep(0.25)
    empty = client.call("get_graph")["rendering"]
    assert empty["retained_targets"] == empty["pooled_targets"] == 0, empty
    assert empty["peak_targets"] == empty["reused_targets"] == 0, empty
    assert empty["textures"] < first["textures"], (first, empty)
    assert empty["texture_size"] == 1024, empty
    print("Document reset releases material, card and pool allocations:", empty)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--url", required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--pid", type=int, required=True, help="PID of your isolated editor, never the user's instance")
    args = parser.parse_args()
    check(Client(args.url), args.output, args.pid)
