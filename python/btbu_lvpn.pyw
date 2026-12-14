#!/usr/bin/env python3
"""
北京工商大学 (BTBU) LVPN 极简客户端 (CustomTkinter + Windows 原生 L2TP/IPsec)
Author: lztttt
"""

import argparse
import base64
import ctypes
import ctypes.wintypes
import getpass
import json
import locale
import subprocess
import sys
import threading
import time
import webbrowser
import io
import tkinter as tk
import winreg
from pathlib import Path

import customtkinter as ctk

ICO_PATH = Path.home() / ".btbu_lvpn.ico"
_APP_ICO_B64 = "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"
_SHIELD_PNG_B64 = "iVBORw0KGgoAAAANSUhEUgAAABAAAAAQCAYAAAAf8/9hAAACmElEQVR4nHWTyWsUQRTGf6+qZ0tmjCHuyxCVuKEYxQVECCIueBBBT6KIHqKg+Tv0ELwJ4sGDihcVcvCgiAqiF40baNQIKnEJLsGYyUymZ7rrSbXRCOoHr+l+9X1fvfeqCzxUBVWDquWWBkkOSD+oLvHx6ztZ85yfXOF/aOn5UuBt1CXP4yEfDERHk9w/IMmz90MDLbOKmGghmE2E7MyOmGLTNRCB0lao5N2ABvQg7gYS9DP0cYDVsyuJgXkUddIop1KfjaSHoeEZZF+5OABTqRlKNeeCZcZqO4w1QTTdKWU97FYGp5N+XcFNy79OydRzLnQWixhjG8WWQmhrdWxZjr3Z69yLC8a1BC7+tM9kysX6tGRzxluRejIaGzdKYPNqvo1Ca4tyYi9MKUB3J6Y4T4PQYW2E+m0mDJSySyEqSiDwrQRtM5VDm+HsbeVIt/K9DCvmKpWaPx7EayYMRAfjDNhAGCnDhsXK+S4ILMxuhuNHhEwKrj6GSXmop73GDHppMN5Bf5yDSoBtbVaO7YGuM8q6NlizQMhn4cBJJa4LtgGbGOD6Jyr4nOqLc/HgcLNhdVHdpxG4dt//X3D3JezqFip1Q1Zw4QxDlIsHveanwS0NWC9jLieXzUbkZq+6cg3uHBc6lgo99yCbhnQKNMSV1iGk9bLXeK0kswfN3h+bExYyT5uuUJj8RN38RWKfD/hZCZmMIsMSl1dhvmxzpexouKy6Jvc+mQQijouY6tqGd1p1+0d2GBltt7bvKVHaCFmTiKNyO/brdoTQ7fdcr/HaiQvhL4lIzMP6bvLmTNNLUyhcR1H4vhkpLXYlRt1BVqUu/eb+Bb/gj/l2dSFvoov2XuR8+Pck9wfn/xgnJKX11zroq3X8LvMf4h9kQC6/4rZVDgAAAABJRU5ErkJggg=="
_GH_LIGHT_B64 = "iVBORw0KGgoAAAANSUhEUgAAAA4AAAAOCAYAAAAfSC3RAAACS0lEQVR4nG1SPWgUURCeeT+bbO7OEA3IkYBa2IS0IsHCxlaxCUIInl5kGyOxSR2uEYJFbEy49Ta6oBCIRQoRGztRERFEhSBXnIhcIUQxcnv39r0ZeTEnKA4MDMx88+b73ocAANPT03Jzc9NVKpWjYRheZebzzFz2PURsI+JWlmW30zRt9WexX8zNzV0OguCWlPKAMQaYmfaBQmsNRPTDGHM9SZK7HoO+GUVRJQzDe91ud4eZhwcHByUzwz4QsixjRNwJw/BQlmWX4jhOsVqtHtFav1NKFXq93ikhhFVKXcjz/BMAkNb6mHNuy1q7OzAw8MZam1lrJ5WUclEpVXLO+e0ujuPXAODzr6hWq5PWWqm1LjLzogKAc4jIRPS2WCy+9/ePjIyIcrm8d2u73UZft1qtplLqOSJOIeJZAQCjQgjP9dnKyko2MTGBcRzntVrN+vS1X5CmaRcAXvhZZj7sgQERedVG+y/8eyYA+Dmv9MF90SRGUfRZaz3uyed5Pra+vr77HyDMzs4WCoXCtpRyzFr7xXN8QkQXhRDNIAieRlF0TUr5cW1t7bsHLCwsDBtjjhPRDSHEuP8eZn4snHPLRMTGmA0i+lAqlV4652b8ZT47nc6MUuoVIp5hZpfn+U+t9U2RJEmTmeeHhoaWAeB+lmWne73eg6WlpT6vbfc7KAgCCQDzq6urTeHlj+O4YYyJpJQbiPgwCIKpWq32x3IeIKX81ul0rnjXeIzwPvVFvV6/Q0QnEPERIu7x25NTiK95nteJ6GSj0Uj63v4FpP89GrLCONcAAAAASUVORK5CYII="
_GH_DARK_B64 = "iVBORw0KGgoAAAANSUhEUgAAAA4AAAAOCAYAAAAfSC3RAAACZElEQVR4nG1STWgTQRSeNzPJzLbJpmipSAvqwZ68ilQPXrwqnjawbaOB4EUFLz2XXoTixYsHUYkNyRKKhxxEvEgvoiIiiAol9BAR8RBo0s2ym/2ZNzLBQgU/eMNj5vv43vsYIISQ7e1t5jiOqtfrp4vF4m1EvK6UOmneGGO/KaWd0Wj0qFqt9g65cNg0Go2qZVkPOef2eDwmWms0QgCgUkqSZZkfRdG9SqVSNxowj57n3SiVSs99399HxJJt2wxxoiOUUuL7vqaU7tu2ffzg4OCm67pb0Gw2TzHGvkopp4MguMQYy6SU5SiKfhBC0LKsM0mSdBBxJIT4nCRJpJQ6xwFgTQhRTJLEGCjXdT8RQkz9g3a7fS5JEialLIRhuMYJIdcAQCulvgghvpn5B4MBXVxc1EbQ7XbB9L1eb08I8Q4AlgDgqhHOMsYAEd86jhPt7Oxwx3HSo27mrlqtjlut1nvG2EWt9QlKCMn/DWLWHMVicRLYUfT7fcMzSR8zXABg4HneTyHEQpqmoyAI5mu12oj8B41GYzqfz+/mcrn5OI5/mVFfI2KFc75n2/Ybz/Puaq27rusOjaDT6ZTiOD4LAPcppQsAYJxfUc75JiLqMAzbiPh9bm7ug9baNYGZCsPQnZqa+ggAV5RSKo7jIJfLPaCO4+xlWXZnZmZmU2vdDILgcpqmrfX19cleALCbpqnKsgwLhQIzXKOhJv7l5eWnURTdYoy1CSEvpJRLGxsbk8S01tSyLMY5HwyHw9rq6uqW0RhHZZpyufxEKXVea/0SESf7GSil+uPx+HEYhhdWVlaeHf7tP0FcSeqvS8gyAAAAAElFTkSuQmCC"


def ensure_app_ico() -> str | None:
    try:
        raw = base64.b64decode(_APP_ICO_B64)
        if not ICO_PATH.exists() or ICO_PATH.stat().st_size != len(raw):
            ICO_PATH.write_bytes(raw)
        return str(ICO_PATH)
    except Exception:
        return None


def _make_icon_image(light_b64: str, dark_b64: str, size: tuple[int, int]):
    try:
        from PIL import Image

        li = Image.open(io.BytesIO(base64.b64decode(light_b64)))
        di = Image.open(io.BytesIO(base64.b64decode(dark_b64)))
        return ctk.CTkImage(light_image=li, dark_image=di, size=size)
    except Exception:
        is_dark = ctk.get_appearance_mode().lower() == "dark"
        return tk.PhotoImage(data=dark_b64 if is_dark else light_b64)

VPN_NAME = "BTBU_LVPN"
DEFAULT_SERVER = "lvpn.btbu.edu.cn"
VPN_PSK = "BTBU"
SELF_SERVICE_URL = "https://self.btbu.edu.cn"
GITHUB_URL = "https://github.com/lztttt/BTBU-LVPN"
GITHUB_TEXT = "lztttt/BTBU-LVPN"
CONFIG_PATH = Path.home() / ".btbu_lvpn.json"
LOG_PATH = Path.home() / ".btbu_lvpn.log"
RUN_REG_PATH = r"Software\Microsoft\Windows\CurrentVersion\Run"
RUN_REG_NAME = "BTBU_LVPN"
SINGLE_INSTANCE_MUTEX = "Local\\BTBU_LVPN_SingleInstance"
TRAY_IPC_TITLE = "BTBU_LVPN_TRAY_IPC"
_MUTEX_HANDLE = None


# =====================================================================
# 启动与开机自启辅助
# =====================================================================
def write_log(msg: str) -> None:
    try:
        if LOG_PATH.exists() and LOG_PATH.stat().st_size > 32768:
            lines = LOG_PATH.read_text(encoding="utf-8", errors="replace").splitlines()[-100:]
            LOG_PATH.write_text("\n".join(lines) + "\n", encoding="utf-8")
        ts = time.strftime("%Y-%m-%d %H:%M:%S")
        with LOG_PATH.open("a", encoding="utf-8") as f:
            f.write(f"[{ts}] {msg}\n")
    except Exception:
        pass


def hide_console_for_gui() -> None:
    try:
        kernel32 = ctypes.windll.kernel32
        user32 = ctypes.windll.user32
        hwnd = kernel32.GetConsoleWindow()
        if not hwnd:
            return
        pids = (ctypes.wintypes.DWORD * 4)()
        count = kernel32.GetConsoleProcessList(pids, 4)
        # 双击 .py/.pyw 经由 py.exe/PyManager 拉起时通常为 1~2 个进程
        if count <= 2:
            user32.ShowWindow(hwnd, 0)
            kernel32.FreeConsole()
    except Exception:
        pass


def _get_pythonw_exe() -> str:
    exe = Path(sys.executable)
    if exe.name.lower() == "pythonw.exe":
        return str(exe)
    pw = exe.with_name("pythonw.exe")
    return str(pw if pw.exists() else exe)


def ensure_single_instance() -> bool:
    """确保仅运行一个 GUI 实例；若已存在则唤醒旧实例窗口并返回 False。"""
    global _MUTEX_HANDLE
    kernel32 = ctypes.windll.kernel32
    user32 = ctypes.windll.user32
    _MUTEX_HANDLE = kernel32.CreateMutexW(None, False, SINGLE_INSTANCE_MUTEX)
    if kernel32.GetLastError() == 183:  # ERROR_ALREADY_EXISTS
        hwnd = user32.FindWindowW(None, TRAY_IPC_TITLE)
        if hwnd:
            user32.PostMessageW(hwnd, WM_SHOW_INSTANCE, 0, 0)
        return False
    return True


def is_autostart_enabled() -> bool:
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, RUN_REG_PATH, 0, winreg.KEY_READ) as key:
            val, _ = winreg.QueryValueEx(key, RUN_REG_NAME)
            return bool(val)
    except OSError:
        return False


def set_autostart(enabled: bool) -> tuple[bool, str]:
    try:
        with winreg.OpenKey(
            winreg.HKEY_CURRENT_USER, RUN_REG_PATH, 0, winreg.KEY_SET_VALUE
        ) as key:
            if enabled:
                if getattr(sys, "frozen", False) or "__compiled__" in globals():
                    cmd = f'"{Path(sys.executable).resolve()}" --tray'
                else:
                    cmd = f'"{_get_pythonw_exe()}" "{Path(__file__).resolve()}" --tray'
                winreg.SetValueEx(key, RUN_REG_NAME, 0, winreg.REG_SZ, cmd)
            else:
                try:
                    winreg.DeleteValue(key, RUN_REG_NAME)
                except FileNotFoundError:
                    pass
        return True, ""
    except OSError as e:
        return False, str(e)


# =====================================================================
# Windows DPAPI 加密/解密
# =====================================================================
class _DATA_BLOB(ctypes.Structure):
    _fields_ = [
        ("cbData", ctypes.wintypes.DWORD),
        ("pbData", ctypes.POINTER(ctypes.c_char)),
    ]


def _dpapi_protect(plaintext: str) -> str:
    data = plaintext.encode("utf-8")
    in_blob = _DATA_BLOB(len(data), ctypes.create_string_buffer(data, len(data)))
    out_blob = _DATA_BLOB()
    if not ctypes.windll.crypt32.CryptProtectData(
        ctypes.byref(in_blob), None, None, None, None, 0, ctypes.byref(out_blob)
    ):
        raise ctypes.WinError()
    try:
        raw = ctypes.string_at(out_blob.pbData, out_blob.cbData)
        return base64.b64encode(raw).decode("ascii")
    finally:
        ctypes.windll.kernel32.LocalFree(out_blob.pbData)


def _dpapi_unprotect(cipher_b64: str) -> str:
    raw = base64.b64decode(cipher_b64.encode("ascii"))
    in_blob = _DATA_BLOB(len(raw), ctypes.create_string_buffer(raw, len(raw)))
    out_blob = _DATA_BLOB()
    if not ctypes.windll.crypt32.CryptUnprotectData(
        ctypes.byref(in_blob), None, None, None, None, 0, ctypes.byref(out_blob)
    ):
        raise ctypes.WinError()
    try:
        return ctypes.string_at(out_blob.pbData, out_blob.cbData).decode("utf-8")
    finally:
        ctypes.windll.kernel32.LocalFree(out_blob.pbData)


def load_saved_config() -> dict:
    default = {
        "username": "",
        "password": "",
        "server": DEFAULT_SERVER,
        "auto_connect": False,
    }
    if not CONFIG_PATH.exists():
        return default
    try:
        data = json.loads(CONFIG_PATH.read_text(encoding="utf-8"))
        username = data.get("username", "")
        enc_pw = data.get("password_dpapi", "")
        password = _dpapi_unprotect(enc_pw) if enc_pw else ""
        server = data.get("server", DEFAULT_SERVER) or DEFAULT_SERVER
        auto_connect = bool(data.get("auto_connect", False))
        return {
            "username": username,
            "password": password,
            "server": server,
            "auto_connect": auto_connect,
        }
    except Exception:
        return default


def save_config(
    username: str,
    password: str,
    server: str = DEFAULT_SERVER,
    auto_connect: bool | None = None,
) -> None:
    if auto_connect is None:
        auto_connect = load_saved_config().get("auto_connect", False)
    payload = {
        "username": username,
        "password_dpapi": _dpapi_protect(password) if password else "",
        "server": server or DEFAULT_SERVER,
        "auto_connect": bool(auto_connect),
    }
    CONFIG_PATH.write_text(json.dumps(payload, ensure_ascii=False, indent=2), encoding="utf-8")


# =====================================================================
# 系统命令与 L2TP/RAS 操作
# =====================================================================
def _run_cmd(cmd: list[str], timeout: int = 25) -> tuple[int, str]:
    enc = locale.getpreferredencoding(False) or "gbk"
    startupinfo = subprocess.STARTUPINFO()
    startupinfo.dwFlags |= subprocess.STARTF_USESHOWWINDOW
    startupinfo.wShowWindow = 0
    try:
        proc = subprocess.run(
            cmd,
            stdin=subprocess.DEVNULL,
            capture_output=True,
            startupinfo=startupinfo,
            creationflags=subprocess.CREATE_NO_WINDOW,
            timeout=timeout,
        )
        out = (proc.stdout + proc.stderr).decode(enc, errors="replace").strip()
        return proc.returncode, out
    except subprocess.TimeoutExpired:
        return -1, f"命令执行超时 ({timeout}s): {' '.join(cmd[:2])}"
    except Exception as e:
        return -1, f"命令执行异常: {e}"


def _run_powershell(script: str) -> tuple[int, str]:
    return _run_cmd(["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", script])


def ensure_vpn_profile(server: str = DEFAULT_SERVER) -> tuple[bool, str]:
    pbk = Path.home() / "AppData/Roaming/Microsoft/Network/Connections/Pbk/rasphone.pbk"
    if pbk.exists():
        try:
            text = pbk.read_text(encoding="utf-8", errors="ignore")
            section = f"[{VPN_NAME}]"
            if section in text:
                block = text.split(section, 1)[1].split("\n[", 1)[0]
                if f"PhoneNumber={server}" in block:
                    return True, ""
        except Exception:
            pass

    code, out = _run_powershell(
        f'Get-VpnConnection -Name "{VPN_NAME}" -ErrorAction SilentlyContinue | '
        f"Select-Object -ExpandProperty ServerAddress"
    )
    if code == 0 and out.strip():
        if out.strip().lower() == server.strip().lower():
            return True, ""
        c2, o2 = _run_powershell(
            f'Set-VpnConnection -Name "{VPN_NAME}" -ServerAddress "{server}" -Force'
        )
        return (c2 == 0, o2 if c2 != 0 else "")

    ps_create = (
        f'Add-VpnConnection -Name "{VPN_NAME}" '
        f'-ServerAddress "{server}" '
        f"-TunnelType L2tp "
        f'-L2tpPsk "{VPN_PSK}" '
        f"-AuthenticationMethod Pap,Chap,MSChapv2 "
        f"-EncryptionLevel Optional "
        f"-Force"
    )
    code, out = _run_powershell(ps_create)
    return (code == 0, out if code != 0 else "")


class _GUID(ctypes.Structure):
    _fields_ = [
        ("Data1", ctypes.wintypes.DWORD),
        ("Data2", ctypes.wintypes.WORD),
        ("Data3", ctypes.wintypes.WORD),
        ("Data4", ctypes.c_ubyte * 8),
    ]


class _RASCONNW(ctypes.Structure):
    _pack_ = 4
    _fields_ = [
        ("dwSize", ctypes.wintypes.DWORD),
        ("hrasconn", ctypes.wintypes.HANDLE),
        ("szEntryName", ctypes.wintypes.WCHAR * 257),
        ("szDeviceType", ctypes.wintypes.WCHAR * 17),
        ("szDeviceName", ctypes.wintypes.WCHAR * 129),
        ("szPhonebook", ctypes.wintypes.WCHAR * 260),
        ("dwSubEntry", ctypes.wintypes.DWORD),
        ("guidEntry", _GUID),
        ("dwFlags", ctypes.wintypes.DWORD),
        ("luid", ctypes.c_uint64),
        ("guidCorrelationId", _GUID),
    ]


class _RAS_STATS(ctypes.Structure):
    _pack_ = 4
    _fields_ = [
        ("dwSize", ctypes.wintypes.DWORD),
        ("dwBytesXmited", ctypes.wintypes.DWORD),
        ("dwBytesRcved", ctypes.wintypes.DWORD),
        ("dwFramesXmited", ctypes.wintypes.DWORD),
        ("dwFramesRcved", ctypes.wintypes.DWORD),
        ("dwCrcErr", ctypes.wintypes.DWORD),
        ("dwTimeoutErr", ctypes.wintypes.DWORD),
        ("dwAlignmentErr", ctypes.wintypes.DWORD),
        ("dwHardwareOverrunErr", ctypes.wintypes.DWORD),
        ("dwFramingErr", ctypes.wintypes.DWORD),
        ("dwBufferOverrunErr", ctypes.wintypes.DWORD),
        ("dwCompressionRatioIn", ctypes.wintypes.DWORD),
        ("dwCompressionRatioOut", ctypes.wintypes.DWORD),
        ("dwBps", ctypes.wintypes.DWORD),
        ("dwConnectDuration", ctypes.wintypes.DWORD),
    ]


def get_vpn_connect_duration_sec() -> float | None:
    """通过 Windows rasapi32 获取当前活动 VPN 的真实已连接秒数；未连接返回 None。"""
    try:
        ras = ctypes.windll.rasapi32
        buf = (_RASCONNW * 8)()
        buf[0].dwSize = ctypes.sizeof(_RASCONNW)
        cb = ctypes.wintypes.DWORD(ctypes.sizeof(buf))
        cnt = ctypes.wintypes.DWORD(0)
        if ras.RasEnumConnectionsW(ctypes.byref(buf), ctypes.byref(cb), ctypes.byref(cnt)) != 0:
            return None
        for i in range(cnt.value):
            if buf[i].szEntryName.lower() == VPN_NAME.lower():
                stats = _RAS_STATS()
                stats.dwSize = ctypes.sizeof(_RAS_STATS)
                if ras.RasGetConnectionStatistics(buf[i].hrasconn, ctypes.byref(stats)) == 0:
                    return stats.dwConnectDuration / 1000.0
                return 0.0
    except Exception:
        pass
    return None


def is_connected() -> bool:
    if get_vpn_connect_duration_sec() is not None:
        return True
    code, out = _run_cmd(["rasdial"])
    if code == 0 and VPN_NAME.lower() in out.lower():
        return True
    ps = (
        f'(Get-VpnConnection -Name "{VPN_NAME}" -ErrorAction SilentlyContinue).'
        "ConnectionStatus -eq 'Connected'"
    )
    code2, out2 = _run_powershell(ps)
    return code2 == 0 and out2.strip().lower() == "true"


def disconnect_vpn() -> tuple[bool, str]:
    code, out = _run_cmd(["rasdial", VPN_NAME, "/disconnect"])
    return code == 0, out


def short_ras_error(out: str) -> str:
    if any(code in out for code in ("868", "800", "678")):
        return "无法访问LVPN服务器，请检查网络或确认是否已连接校园网"
    if "809" in out:
        return "错误 809：NAT 穿透受限，需设置 PolicyAgent 注册表并重启"
    if "789" in out:
        return "错误 789：L2TP/IPsec 协商失败（端口受限或服务未启动）"
    if "691" in out:
        return "错误 691：账号、密码或验证码错误"
    first_line = next((ln.strip() for ln in out.splitlines() if ln.strip()), "连接失败")
    return first_line[:48]


# =====================================================================
# Windows 系统托盘 
# =====================================================================
WM_USER = 0x0400
WM_TRAYICON = WM_USER + 20
WM_SHOW_INSTANCE = WM_USER + 21
WM_DESTROY = 0x0002
WM_LBUTTONUP = 0x0202
WM_LBUTTONDBLCLK = 0x0203
WM_RBUTTONUP = 0x0205

NIM_ADD = 0x00000000
NIM_MODIFY = 0x00000001
NIM_DELETE = 0x00000002
NIF_MESSAGE = 0x00000001
NIF_ICON = 0x00000002
NIF_TIP = 0x00000004

IDI_APPLICATION = 32512
MF_STRING = 0x00000000
MF_SEPARATOR = 0x00000800
TPM_RIGHTALIGN = 0x0008
TPM_BOTTOMALIGN = 0x0020
TPM_RETURNCMD = 0x0100

CMD_SHOW = 1001
CMD_TOGGLE = 1002
CMD_SELF = 1003
CMD_EXIT = 1004

LRESULT = ctypes.c_ssize_t
WNDPROC = ctypes.WINFUNCTYPE(
    LRESULT, ctypes.wintypes.HWND, ctypes.wintypes.UINT, ctypes.wintypes.WPARAM, ctypes.wintypes.LPARAM
)


class WNDCLASSEXW(ctypes.Structure):
    _fields_ = [
        ("cbSize", ctypes.wintypes.UINT),
        ("style", ctypes.wintypes.UINT),
        ("lpfnWndProc", WNDPROC),
        ("cbClsExtra", ctypes.c_int),
        ("cbWndExtra", ctypes.c_int),
        ("hInstance", ctypes.wintypes.HINSTANCE),
        ("hIcon", ctypes.wintypes.HICON),
        ("hCursor", ctypes.wintypes.HANDLE),
        ("hbrBackground", ctypes.wintypes.HBRUSH),
        ("lpszMenuName", ctypes.wintypes.LPCWSTR),
        ("lpszClassName", ctypes.wintypes.LPCWSTR),
        ("hIconSm", ctypes.wintypes.HICON),
    ]


class NOTIFYICONDATAW(ctypes.Structure):
    _fields_ = [
        ("cbSize", ctypes.wintypes.DWORD),
        ("hWnd", ctypes.wintypes.HWND),
        ("uID", ctypes.wintypes.UINT),
        ("uFlags", ctypes.wintypes.UINT),
        ("uCallbackMessage", ctypes.wintypes.UINT),
        ("hIcon", ctypes.wintypes.HICON),
        ("szTip", ctypes.wintypes.WCHAR * 128),
    ]


class Win32Tray:
    def __init__(self, on_show, on_toggle, on_exit, is_connected_fn):
        self.on_show = on_show
        self.on_toggle = on_toggle
        self.on_exit = on_exit
        self.is_connected_fn = is_connected_fn
        self.hwnd = None
        self._thread = None
        self._ready = threading.Event()
        self._wndproc_ref = None
        self._last_tip = ""

    def start(self) -> None:
        self._thread = threading.Thread(target=self._run_loop, daemon=True)
        self._thread.start()
        self._ready.wait(timeout=3)

    def _run_loop(self) -> None:
        user32 = ctypes.windll.user32
        shell32 = ctypes.windll.shell32
        kernel32 = ctypes.windll.kernel32

        user32.DefWindowProcW.argtypes = [
            ctypes.wintypes.HWND,
            ctypes.wintypes.UINT,
            ctypes.wintypes.WPARAM,
            ctypes.wintypes.LPARAM,
        ]
        user32.DefWindowProcW.restype = LRESULT

        hinstance = kernel32.GetModuleHandleW(None)
        class_name = f"BTBULVPNTray_{id(self)}"

        def wndproc(hwnd, msg, wparam, lparam):
            if msg == WM_TRAYICON:
                if lparam in (WM_LBUTTONDBLCLK, WM_LBUTTONUP):
                    self.on_show()
                elif lparam == WM_RBUTTONUP:
                    self._show_menu(hwnd)
                return 0
            if msg == WM_SHOW_INSTANCE:
                self.on_show()
                return 0
            if msg == WM_DESTROY:
                user32.PostQuitMessage(0)
                return 0
            return user32.DefWindowProcW(hwnd, msg, wparam, lparam)

        self._wndproc_ref = WNDPROC(wndproc)
        wc = WNDCLASSEXW()
        wc.cbSize = ctypes.sizeof(WNDCLASSEXW)
        wc.lpfnWndProc = self._wndproc_ref
        wc.hInstance = hinstance
        wc.lpszClassName = class_name
        user32.RegisterClassExW(ctypes.byref(wc))

        self.hwnd = user32.CreateWindowExW(
            0, class_name, TRAY_IPC_TITLE, 0, 0, 0, 0, 0, None, None, hinstance, None
        )

        ico_file = ensure_app_ico()
        hicon = None
        if ico_file:
            hicon = user32.LoadImageW(None, ico_file, 1, 0, 0, 0x00000010 | 0x00000040)
        if not hicon:
            hicon = user32.LoadIconW(None, ctypes.cast(IDI_APPLICATION, ctypes.wintypes.LPCWSTR))
        nid = NOTIFYICONDATAW()
        nid.cbSize = ctypes.sizeof(NOTIFYICONDATAW)
        nid.hWnd = self.hwnd
        nid.uID = 1
        nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP
        nid.uCallbackMessage = WM_TRAYICON
        nid.hIcon = hicon
        nid.szTip = "BTBU LVPN - 未连接"
        self._last_tip = nid.szTip
        shell32.Shell_NotifyIconW(NIM_ADD, ctypes.byref(nid))
        self._ready.set()

        msg = ctypes.wintypes.MSG()
        while user32.GetMessageW(ctypes.byref(msg), None, 0, 0) > 0:
            user32.TranslateMessage(ctypes.byref(msg))
            user32.DispatchMessageW(ctypes.byref(msg))

    def _show_menu(self, hwnd) -> None:
        user32 = ctypes.windll.user32
        menu = user32.CreatePopupMenu()
        toggle_text = "断开连接" if self.is_connected_fn() else "连接 VPN"
        user32.AppendMenuW(menu, MF_STRING, CMD_SHOW, "显示窗口")
        user32.AppendMenuW(menu, MF_STRING, CMD_TOGGLE, toggle_text)
        user32.AppendMenuW(menu, MF_STRING, CMD_SELF, "校园网服务")
        user32.AppendMenuW(menu, MF_SEPARATOR, 0, None)
        user32.AppendMenuW(menu, MF_STRING, CMD_EXIT, "退出")

        pt = ctypes.wintypes.POINT()
        user32.GetCursorPos(ctypes.byref(pt))
        user32.SetForegroundWindow(hwnd)
        cmd = user32.TrackPopupMenu(
            menu, TPM_RIGHTALIGN | TPM_BOTTOMALIGN | TPM_RETURNCMD, pt.x, pt.y, 0, hwnd, None
        )
        user32.DestroyMenu(menu)
        if cmd == CMD_SHOW:
            self.on_show()
        elif cmd == CMD_TOGGLE:
            self.on_toggle()
        elif cmd == CMD_SELF:
            webbrowser.open(SELF_SERVICE_URL)
        elif cmd == CMD_EXIT:
            self.on_exit()

    def update_tip(self, text: str) -> None:
        text = text[:127]
        if not self.hwnd or text == self._last_tip:
            return
        self._last_tip = text
        nid = NOTIFYICONDATAW()
        nid.cbSize = ctypes.sizeof(NOTIFYICONDATAW)
        nid.hWnd = self.hwnd
        nid.uID = 1
        nid.uFlags = NIF_TIP
        nid.szTip = text
        ctypes.windll.shell32.Shell_NotifyIconW(NIM_MODIFY, ctypes.byref(nid))

    def stop(self) -> None:
        if not self.hwnd:
            return
        nid = NOTIFYICONDATAW()
        nid.cbSize = ctypes.sizeof(NOTIFYICONDATAW)
        nid.hWnd = self.hwnd
        nid.uID = 1
        ctypes.windll.shell32.Shell_NotifyIconW(NIM_DELETE, ctypes.byref(nid))
        ctypes.windll.user32.PostMessageW(self.hwnd, WM_DESTROY, 0, 0)
        self.hwnd = None


# =====================================================================
# CustomTkinter 无边框极简卡片界面
# =====================================================================
class MinimalLvpnApp:
    WIDTH = 320

    def __init__(self, root: ctk.CTk, start_in_tray: bool = False):
        self.root = root
        self.root.title("BTBU LVPN")
        self.root.overrideredirect(True)
        self.root.resizable(False, False)

        self.connected = False
        self.busy = False
        self.awaiting_otp = False
        self.settings_open = False
        self.connected_at: float | None = None
        self._tick_count = 0
        self._drag_x = 0
        self._drag_y = 0

        cfg = load_saved_config()
        self._saved_server = cfg["server"]
        self._saved_user = cfg["username"]
        self._saved_pass = cfg["password"]
        self.var_auto_connect = ctk.BooleanVar(value=cfg["auto_connect"])
        self.var_autostart = ctk.BooleanVar(value=is_autostart_enabled())
        self.var_status = ctk.StringVar(value="检测中...")
        self.var_duration = ctk.StringVar(value="00:00:00")
        self.var_hint = ctk.StringVar(value="")

        self._build_ui()

        if not (cfg["username"] and cfg["password"]):
            self.toggle_settings(force=True, center=True)
        else:
            self._fit_height(center=True)

        self._apply_win11_rounded_corners()

        self.tray = Win32Tray(
            on_show=lambda: self.root.after(0, self.show_window),
            on_toggle=lambda: self.root.after(0, self.on_primary_click),
            on_exit=lambda: self.root.after(0, self.quit_app),
            is_connected_fn=lambda: self.connected,
        )
        self.tray.start()

        if start_in_tray:
            self.root.withdraw()

        self._sync_initial_status(auto_connect=cfg["auto_connect"])
        self._tick()

    def _apply_win11_rounded_corners(self) -> None:
        try:
            ico_file = ensure_app_ico()
            if ico_file:
                self.root.iconbitmap(ico_file)
            self.root.update_idletasks()
            hwnd = ctypes.windll.user32.GetParent(self.root.winfo_id()) or self.root.winfo_id()
            if sys.getwindowsversion().build >= 22000:
                # Win11: DWMWA_WINDOW_CORNER_PREFERENCE = 33, DWMWCP_ROUND = 2
                val = ctypes.c_int(2)
                ctypes.windll.dwmapi.DwmSetWindowAttribute(hwnd, 33, ctypes.byref(val), 4)
            else:
                self._apply_win10_round_region(hwnd)
            if ico_file:
                u32 = ctypes.windll.user32
                h_sm = u32.LoadImageW(None, ico_file, 1, 16, 16, 0x00000010)
                h_lg = u32.LoadImageW(None, ico_file, 1, 32, 32, 0x00000010)
                if h_sm:
                    u32.SendMessageW(hwnd, 0x0080, 0, h_sm)
                if h_lg:
                    u32.SendMessageW(hwnd, 0x0080, 1, h_lg)
        except Exception:
            pass

    def _apply_win10_round_region(self, hwnd: int | None = None) -> None:
        if sys.getwindowsversion().build >= 22000:
            return
        try:
            if hwnd is None:
                hwnd = ctypes.windll.user32.GetParent(self.root.winfo_id()) or self.root.winfo_id()
            w = self.root.winfo_width()
            h = self.root.winfo_height()
            if w > 0 and h > 0:
                scale = ctk.ScalingTracker.get_window_scaling(self.root) or 1.0
                r = int(round(16 * scale))
                rgn = ctypes.windll.gdi32.CreateRoundRectRgn(0, 0, w + 1, h + 1, r, r)
                ctypes.windll.user32.SetWindowRgn(hwnd, rgn, True)
        except Exception:
            pass

    def _fit_height(self, center: bool = False) -> None:
        self.root.update_idletasks()
        scale = ctk.ScalingTracker.get_window_scaling(self.root) or 1.0
        h = int(round(self.card.winfo_reqheight() / scale))
        if center:
            sw = self.root.winfo_screenwidth()
            sh = self.root.winfo_screenheight()
            x = int(round((sw / scale - self.WIDTH) / 2))
            y = int(round((sh / scale - h) / 2))
            self.root.geometry(f"{self.WIDTH}x{h}+{x}+{y}")
        else:
            self.root.geometry(f"{self.WIDTH}x{h}")
        self.root.update_idletasks()
        self._apply_win10_round_region()

    def _start_drag(self, event) -> None:
        self._drag_x = event.x
        self._drag_y = event.y

    def _on_drag(self, event) -> None:
        x = self.root.winfo_x() + (event.x - self._drag_x)
        y = self.root.winfo_y() + (event.y - self._drag_y)
        self.root.geometry(f"+{x}+{y}")

    def _build_ui(self) -> None:
        self.card = ctk.CTkFrame(
            self.root,
            corner_radius=8,
            border_width=0,
        )
        self.card.pack(fill="x", anchor="n")

        # 0. 自定义标题栏（风格一致的三按钮：隐藏 / 置顶 / 隐藏到托盘）
        titlebar = ctk.CTkFrame(self.card, fg_color="transparent", height=30)
        titlebar.pack(fill="x", padx=10, pady=(6, 0))
        titlebar.bind("<Button-1>", self._start_drag)
        titlebar.bind("<B1-Motion>", self._on_drag)

        self._img_shield = _make_icon_image(_SHIELD_PNG_B64, _SHIELD_PNG_B64, (15, 15))
        lbl_title = ctk.CTkLabel(
            titlebar,
            text=" BTBU LVPN",
            image=self._img_shield,
            compound="left",
            font=ctk.CTkFont(size=12, weight="bold"),
            text_color=("gray30", "gray75"),
        )
        lbl_title.pack(side="left", padx=(4, 0))
        lbl_title.bind("<Button-1>", self._start_drag)
        lbl_title.bind("<B1-Motion>", self._on_drag)

        btn_cfg = {
            "width": 26,
            "height": 24,
            "corner_radius": 6,
            "fg_color": "transparent",
            "hover_color": ("gray86", "gray26"),
            "text_color": ("gray35", "gray75"),
            "font": ctk.CTkFont(size=12),
        }

        self.btn_close = ctk.CTkButton(
            titlebar,
            text="✕",
            hover_color=("#e53935", "#c62828"),
            command=self.hide_to_tray,
            **{k: v for k, v in btn_cfg.items() if k != "hover_color"},
        )
        self.btn_close.pack(side="right", padx=(2, 0))

        self.btn_min = ctk.CTkButton(
            titlebar,
            text="—",
            command=self.hide_to_tray,
            **btn_cfg,
        )
        self.btn_min.pack(side="right", padx=2)

        # 1. 状态行：状态点 + 状态名 + 时长
        top = ctk.CTkFrame(self.card, fg_color="transparent")
        top.pack(fill="x", padx=16, pady=(6, 6))

        self.lbl_dot = ctk.CTkLabel(
            top, text="●", text_color="#8e8e93", font=ctk.CTkFont(size=14), width=16
        )
        self.lbl_dot.pack(side="left")

        self.lbl_status = ctk.CTkLabel(
            top, textvariable=self.var_status, font=ctk.CTkFont(size=14, weight="bold")
        )
        self.lbl_status.pack(side="left", padx=(6, 0))

        self.lbl_dur = ctk.CTkLabel(
            top,
            textvariable=self.var_duration,
            font=ctk.CTkFont(family="Consolas", size=14),
            text_color="#8e8e93",
        )
        self.lbl_dur.pack(side="right")

        # 2. 核心交互容器（主按钮 / 内嵌验证码输入 互斥切换）
        self.action_box = ctk.CTkFrame(self.card, fg_color="transparent")
        self.action_box.pack(fill="x", padx=16, pady=(2, 6))

        self.btn_main = ctk.CTkButton(
            self.action_box,
            text="连接 VPN",
            height=36,
            corner_radius=8,
            font=ctk.CTkFont(size=14, weight="bold"),
            command=self.on_primary_click,
        )
        self.btn_main.pack(fill="x")

        self.otp_row = ctk.CTkFrame(self.action_box, fg_color="transparent")
        self.ent_otp = ctk.CTkEntry(
            self.otp_row,
            placeholder_text="输入 6 位短信验证码",
            height=36,
            corner_radius=8,
            font=ctk.CTkFont(family="Consolas", size=14),
            justify="center",
        )
        self.ent_otp.pack(side="left", fill="x", expand=True)
        self.ent_otp.bind("<Return>", lambda _e: self.submit_otp())

        self.btn_otp_ok = ctk.CTkButton(
            self.otp_row,
            text="确认",
            width=60,
            height=36,
            corner_radius=8,
            command=self.submit_otp,
        )
        self.btn_otp_ok.pack(side="left", padx=(6, 0))

        self.btn_otp_cancel = ctk.CTkButton(
            self.otp_row,
            text="✕",
            width=36,
            height=36,
            corner_radius=8,
            fg_color="transparent",
            border_width=1,
            text_color=("gray20", "gray80"),
            command=self.cancel_otp,
        )
        self.btn_otp_cancel.pack(side="left", padx=(6, 0))

        # 3. 提示信息（平时隐藏不占高度，仅在有提示时动态展开）
        self.lbl_hint = ctk.CTkLabel(
            self.card,
            textvariable=self.var_hint,
            font=ctk.CTkFont(size=11),
            text_color="#e53935",
            wraplength=286,
            justify="left",
            anchor="w",
        )

        # 4. 底部栏：账号设置 | 校园网服务 | 作者信息
        self.bottom = ctk.CTkFrame(self.card, fg_color="transparent")
        self.bottom.pack(fill="x", padx=12, pady=(0, 8))

        link_cfg = {
            "height": 24,
            "fg_color": "transparent",
            "hover_color": ("gray88", "gray25"),
            "text_color": ("gray40", "gray65"),
            "font": ctk.CTkFont(size=11),
        }

        self.btn_settings = ctk.CTkButton(
            self.bottom,
            text="设置 ▾",
            width=52,
            command=self.toggle_settings,
            **link_cfg,
        )
        self.btn_settings.pack(side="left")

        ctk.CTkButton(
            self.bottom,
            text="校园网服务",
            width=68,
            command=lambda: webbrowser.open(SELF_SERVICE_URL),
            **link_cfg,
        ).pack(side="left", padx=(2, 0))

        self._img_github = _make_icon_image(_GH_LIGHT_B64, _GH_DARK_B64, (14, 14))
        ctk.CTkButton(
            self.bottom,
            text=f" {GITHUB_TEXT}",
            image=self._img_github,
            compound="left",
            width=132,
            command=lambda: webbrowser.open(GITHUB_URL),
            **link_cfg,
        ).pack(side="right")

        # 5. 折叠账号设置面板
        self.settings_panel = ctk.CTkFrame(self.card, corner_radius=8)
        self.ent_server = ctk.CTkEntry(
            self.settings_panel,
            placeholder_text="服务器 (lvpn.btbu.edu.cn)",
            height=30,
        )
        if self._saved_server:
            self.ent_server.insert(0, self._saved_server)
        self.ent_server.pack(fill="x", padx=10, pady=(10, 6))

        self.ent_user = ctk.CTkEntry(
            self.settings_panel,
            placeholder_text="学号 / 工号",
            height=30,
        )
        if self._saved_user:
            self.ent_user.insert(0, self._saved_user)
        self.ent_user.pack(fill="x", padx=10, pady=(0, 6))

        self.ent_pass = ctk.CTkEntry(
            self.settings_panel,
            placeholder_text="统一身份认证密码",
            height=30,
        )
        if self._saved_pass:
            self.ent_pass.insert(0, self._saved_pass)
            self.ent_pass.configure(show="•")
        self.ent_pass.bind("<FocusIn>", lambda _e: self.ent_pass.configure(show="•"))
        self.ent_pass.bind("<FocusOut>", self._sync_pass_mask)
        self.ent_pass.pack(fill="x", padx=10, pady=(0, 8))

        opt_row = ctk.CTkFrame(self.settings_panel, fg_color="transparent")
        opt_row.pack(fill="x", padx=10, pady=(0, 8))

        ctk.CTkCheckBox(
            opt_row,
            text="自动连接",
            variable=self.var_auto_connect,
            checkbox_width=16,
            checkbox_height=16,
            font=ctk.CTkFont(size=12),
            command=self._on_auto_connect_toggle,
        ).pack(side="left")

        ctk.CTkCheckBox(
            opt_row,
            text="开机自启",
            variable=self.var_autostart,
            checkbox_width=16,
            checkbox_height=16,
            font=ctk.CTkFont(size=12),
            command=self._on_autostart_toggle,
        ).pack(side="right")

        ctk.CTkButton(
            self.settings_panel,
            text="保存设置",
            height=28,
            command=self.save_settings,
        ).pack(fill="x", padx=10, pady=(0, 10))

    def _sync_pass_mask(self, _event=None) -> None:
        self.ent_pass.configure(show="•" if self.ent_pass.get() else "")

    def _on_auto_connect_toggle(self) -> None:
        user = self.ent_user.get().strip()
        pw = self.ent_pass.get()
        server = self.ent_server.get().strip() or DEFAULT_SERVER
        if user and pw:
            save_config(user, pw, server, auto_connect=self.var_auto_connect.get())

    def _on_autostart_toggle(self) -> None:
        enabled = self.var_autostart.get()
        ok, err = set_autostart(enabled)
        if not ok:
            self.var_autostart.set(not enabled)
            self._set_hint(f"设置开机自启失败: {err}", is_error=True)
        else:
            self._set_hint("已开启开机自启" if enabled else "已取消开机自启", is_error=False)

    def toggle_settings(self, force: bool | None = None, center: bool = False) -> None:
        target = (not self.settings_open) if force is None else force
        if target == self.settings_open:
            return
        self.settings_open = target
        if target:
            self.settings_panel.pack(fill="x", padx=16, pady=(0, 10))
            self.btn_settings.configure(text="设置 ▴")
        else:
            self.settings_panel.pack_forget()
            self.btn_settings.configure(text="设置 ▾")
        self._fit_height(center=center)

    def save_settings(self) -> None:
        server = self.ent_server.get().strip() or DEFAULT_SERVER
        user = self.ent_user.get().strip()
        pw = self.ent_pass.get()
        if not user or not pw:
            self._set_hint("请输入学号和密码", is_error=True)
            return
        save_config(user, pw, server, auto_connect=self.var_auto_connect.get())
        self.ent_server.delete(0, "end")
        self.ent_server.insert(0, server)
        self._set_hint("凭据已加密保存", is_error=False)
        self.toggle_settings(force=False)

    def _set_hint(self, text: str, is_error: bool = True) -> None:
        self.var_hint.set(text)
        if text:
            self.lbl_hint.configure(text_color="#e53935" if is_error else "#2e7d32")
            if not self.lbl_hint.winfo_ismapped():
                self.lbl_hint.pack(fill="x", padx=16, pady=(0, 4), before=self.bottom)
        else:
            self.lbl_hint.pack_forget()
        self._fit_height()

    def _show_otp_mode(self, show: bool) -> None:
        self.awaiting_otp = show
        if show:
            self.btn_main.pack_forget()
            self.ent_otp.delete(0, "end")
            self.otp_row.pack(fill="x")
            self.show_window()
            self.ent_otp.focus_set()
        else:
            self.otp_row.pack_forget()
            self.btn_main.pack(fill="x")
        self._fit_height()

    def _set_state(self, text: str, color: str, connected: bool | None = None) -> None:
        self.var_status.set(text)
        self.lbl_dot.configure(text_color=color)
        if connected is not None:
            self.connected = connected
            if connected:
                if self.connected_at is None:
                    self.connected_at = time.time()
                self.lbl_dur.configure(text_color=("gray15", "gray90"))
                self.btn_main.configure(
                    text="断开连接",
                    fg_color="#d32f2f",
                    hover_color="#b71c1c",
                )
            else:
                self.connected_at = None
                self.var_duration.set("00:00:00")
                self.lbl_dur.configure(text_color="#8e8e93")
                self.btn_main.configure(
                    text="连接 VPN",
                    fg_color=("#1f6aa5", "#1f6aa5"),
                    hover_color=("#144870", "#144870"),
                )
                self.tray.update_tip(f"BTBU LVPN - {text}")

    def _sync_initial_status(self, auto_connect: bool = False) -> None:
        def worker():
            dur = get_vpn_connect_duration_sec()
            if dur is not None:
                def apply_connected():
                    self.connected_at = time.time() - dur
                    self._set_state("已连接", "#2e7d32", True)

                self.root.after(0, apply_connected)
                return

            if is_connected():
                self.root.after(0, lambda: self._set_state("已连接", "#2e7d32", True))
            else:
                self.root.after(0, lambda: self._set_state("未连接", "#8e8e93", False))
                if auto_connect and self._saved_user and self._saved_pass:
                    self.root.after(300, self.on_primary_click)

        threading.Thread(target=worker, daemon=True).start()

    def _tick(self) -> None:
        if self.connected:
            self._tick_count += 1
            if self._tick_count % 10 == 0:
                threading.Thread(target=self._check_still_alive, daemon=True).start()
            if self.connected_at is not None:
                sec = int(time.time() - self.connected_at)
                h, rem = divmod(sec, 3600)
                m, s = divmod(rem, 60)
                dur = f"{h:02d}:{m:02d}:{s:02d}"
                self.var_duration.set(dur)
                self.tray.update_tip(f"BTBU LVPN - 已连接 ({dur})")
        self.root.after(1000, self._tick)

    def _check_still_alive(self) -> None:
        if self.connected and not is_connected():
            self.root.after(0, lambda: self._set_state("未连接", "#8e8e93", False))

    def on_primary_click(self) -> None:
        if self.busy:
            return
        if self.connected:
            self.busy = True
            self.btn_main.configure(state="disabled")
            self._set_state("正在断开...", "#f57c00")
            self._set_hint("")
            threading.Thread(target=self._do_disconnect, daemon=True).start()
            return

        user = self.ent_user.get().strip()
        pw = self.ent_pass.get()
        server = self.ent_server.get().strip() or DEFAULT_SERVER
        if not user or not pw:
            self.show_window()
            self.toggle_settings(force=True)
            self._set_hint("请先填写并保存学号与密码", is_error=True)
            return

        save_config(user, pw, server, auto_connect=self.var_auto_connect.get())
        write_log(f"on_primary_click: server={server}, user={user}")
        self.busy = True
        self.btn_main.configure(state="disabled")
        self._set_hint("")
        self._set_state("触发短信中...", "#1976d2")
        threading.Thread(target=self._do_first_dial, args=(server, user, pw), daemon=True).start()

    def _do_disconnect(self) -> None:
        try:
            ok, out = disconnect_vpn()
            write_log(f"disconnect: ok={ok}, out={out}")

            def finish():
                self.busy = False
                self.btn_main.configure(state="normal")
                if ok or not is_connected():
                    self._set_state("未连接", "#8e8e93", False)
                else:
                    self._set_state("已连接", "#2e7d32", True)
                    self._set_hint(short_ras_error(out), is_error=True)

            self.root.after(0, finish)
        except Exception as e:
            write_log(f"disconnect exception: {e}")
            self.root.after(0, lambda: self._fail_reset("断开异常", str(e)[:45]))

    def _do_first_dial(self, server: str, user: str, pw: str) -> None:
        try:
            write_log(f"first_dial start: server={server}, user={user}")
            ok, err = ensure_vpn_profile(server)
            if not ok:
                write_log(f"ensure_vpn_profile failed: {err}")
                self.root.after(0, lambda: self._fail_reset("配置失败", short_ras_error(err)))
                return

            code, out = _run_cmd(["rasdial", VPN_NAME, user, pw], timeout=25)
            write_log(f"first_dial rasdial code={code}, out={out}")
            if code == 0:
                self.root.after(0, self._finish_success)
                return

            if code == -1 or any(e in out for e in ("868", "800", "678", "809", "789")):
                self.root.after(0, lambda: self._fail_reset("连接失败", short_ras_error(out)))
                return

            def enter_otp():
                self.busy = False
                self.btn_main.configure(state="normal")
                self._set_state("等待验证码", "#f57c00")
                self._set_hint("已发送短信，请输入 6 位验证码", is_error=False)
                self._show_otp_mode(True)

            self.root.after(0, enter_otp)
        except Exception as e:
            write_log(f"first_dial exception: {e}")
            self.root.after(0, lambda: self._fail_reset("连接异常", str(e)[:45]))

    def submit_otp(self) -> None:
        if self.busy:
            return
        otp = self.ent_otp.get().strip()
        if not otp:
            self._set_hint("请输入短信验证码", is_error=True)
            return
        user = self.ent_user.get().strip()
        self.busy = True
        self.btn_otp_ok.configure(state="disabled")
        self._set_hint("")
        self._set_state("正在验证...", "#1976d2")
        threading.Thread(target=self._do_second_dial, args=(user, otp), daemon=True).start()

    def cancel_otp(self) -> None:
        if self.busy:
            return
        self._show_otp_mode(False)
        self._set_hint("")
        self._set_state("未连接", "#8e8e93", False)

    def _do_second_dial(self, user: str, otp: str) -> None:
        try:
            code2, out2 = _run_cmd(["rasdial", VPN_NAME, user, otp], timeout=25)
            write_log(f"second_dial rasdial code={code2}, out={out2}")
            if code2 == 0:
                self.root.after(0, self._finish_success)
                return

            def retry():
                self.busy = False
                self.btn_otp_ok.configure(state="normal")
                self._set_state("验证失败", "#e53935")
                self._set_hint(short_ras_error(out2), is_error=True)
                self.ent_otp.select_range(0, "end")
                self.ent_otp.focus_set()

            self.root.after(0, retry)
        except Exception as e:
            write_log(f"second_dial exception: {e}")
            self.root.after(0, lambda: self._fail_reset("验证异常", str(e)[:45]))

    def _finish_success(self) -> None:
        self.busy = False
        self.btn_main.configure(state="normal")
        self.btn_otp_ok.configure(state="normal")
        self._show_otp_mode(False)
        self._set_hint("")
        self._set_state("已连接", "#2e7d32", True)

    def _fail_reset(self, status_text: str, hint: str) -> None:
        self.busy = False
        self.btn_main.configure(state="normal")
        self._show_otp_mode(False)
        self._set_state(status_text, "#e53935", False)
        self._set_hint(hint, is_error=True)

    def hide_to_tray(self) -> None:
        self.root.withdraw()

    def show_window(self) -> None:
        self.root.deiconify()
        self.root.lift()
        self.root.focus_force()

    def quit_app(self) -> None:
        self.tray.stop()
        self.root.destroy()


# =====================================================================
# CLI 命令行模式
# =====================================================================
def cli_load_credentials(force_reconfig: bool = False) -> tuple[str, str, str]:
    cfg = load_saved_config()
    if not force_reconfig and cfg["username"] and cfg["password"]:
        return cfg["username"], cfg["password"], cfg["server"]

    print("=== 配置校园网统一身份认证凭据 (Windows DPAPI 加密保存) ===")
    username = input("学号/工号: ").strip()
    password = getpass.getpass("统一身份认证密码: ")
    server = input(f"服务器地址 (默认 {DEFAULT_SERVER}): ").strip() or DEFAULT_SERVER
    if not username or not password:
        print("[-] 账号或密码不能为空。")
        sys.exit(1)
    save_config(username, password, server)
    print(f"[+] 凭据已加密保存至: {CONFIG_PATH}\n")
    return username, password, server


def cli_connect(username: str, password: str, server: str) -> None:
    if is_connected():
        print(f"[+] {VPN_NAME} 当前已处于连接状态。")
        return

    ok, err = ensure_vpn_profile(server)
    if not ok:
        print(f"[-] 配置失败: {err}")
        sys.exit(1)

    print(f"[1/2] 正在使用账号 {username} 触发短信验证码...")
    code, out = _run_cmd(["rasdial", VPN_NAME, username, password])
    if code == 0:
        print(f"[+] 连接成功！已接入 {VPN_NAME}。")
        return

    if any(e in out for e in ("868", "800", "678", "809", "789")):
        print(f"[-] {short_ras_error(out)}\n{out}")
        sys.exit(1)

    print("[+] 已触发认证请求，请查收手机短信验证码。")
    while True:
        otp = input("\n[2/2] 请输入 6 位短信验证码 (直接回车取消): ").strip()
        if not otp:
            sys.exit(0)
        code2, out2 = _run_cmd(["rasdial", VPN_NAME, username, otp])
        if code2 == 0:
            print(f"[+] 连接成功！已接入 {VPN_NAME}。")
            return
        print(f"[-] {short_ras_error(out2)}")
        if input("是否重新输入验证码? (y/N): ").strip().lower() != "y":
            sys.exit(1)


def main() -> None:
    parser = argparse.ArgumentParser(description="BTBU LVPN 极简客户端 (by bHp0)")
    parser.add_argument("--tray", action="store_true", help="启动后直接隐藏至系统托盘")
    parser.add_argument("--cli", action="store_true", help="使用命令行交互模式")
    parser.add_argument("-d", "--disconnect", action="store_true", help="断开当前 VPN 连接")
    parser.add_argument("-s", "--status", action="store_true", help="查看当前 VPN 连接状态")
    parser.add_argument("-r", "--reset", action="store_true", help="重新配置并保存账号密码 (CLI)")
    args = parser.parse_args()

    if args.disconnect:
        ok, out = disconnect_vpn()
        print(f"[+] 已断开 {VPN_NAME}。" if ok else f"[!] 断开结果:\n{out}")
        return
    if args.status:
        _, out = _run_cmd(["rasdial"])
        print(out)
        return
    if args.cli or args.reset:
        user, pw, server = cli_load_credentials(force_reconfig=args.reset)
        if args.reset and input("凭据已更新，是否立即连接? (Y/n): ").strip().lower() == "n":
            return
        cli_connect(user, pw, server)
        return

    hide_console_for_gui()
    if not ensure_single_instance():
        return
    write_log("app_start")
    ctk.set_appearance_mode("System")
    ctk.set_default_color_theme("blue")
    root = ctk.CTk()
    MinimalLvpnApp(root, start_in_tray=args.tray)
    root.mainloop()


if __name__ == "__main__":
    main()
