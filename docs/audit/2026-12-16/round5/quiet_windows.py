"""Measure background CPU while a Windows benchmark runs. Store only aggregate counts."""

import ctypes as c
from ctypes import wintypes as w
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import subprocess
import sys
import time

k = c.WinDLL("kernel32", use_last_error=True)
Tick = c.c_ulonglong


class Entry(c.Structure):
    _fields_ = [
        ("size", w.DWORD), ("usage", w.DWORD), ("pid", w.DWORD), ("heap", c.c_size_t),
        ("module", w.DWORD), ("threads", w.DWORD), ("parent", w.DWORD), ("base", w.LONG),
        ("flags", w.DWORD), ("name", c.c_wchar * 260),
    ]


def api(name, result, *args):
    f = getattr(k, name)
    f.argtypes = args
    f.restype = result
    return f


snapshot = api("CreateToolhelp32Snapshot", w.HANDLE, w.DWORD, w.DWORD)
first = api("Process32FirstW", w.BOOL, w.HANDLE, c.POINTER(Entry))
advance = api("Process32NextW", w.BOOL, w.HANDLE, c.POINTER(Entry))
close = api("CloseHandle", w.BOOL, w.HANDLE)
process = api("OpenProcess", w.HANDLE, w.DWORD, w.BOOL, w.DWORD)
times = api("GetProcessTimes", w.BOOL, w.HANDLE, *([c.POINTER(Tick)] * 4))
system = api("GetSystemTimes", w.BOOL, *([c.POINTER(Tick)] * 3))


def sample(root):
    idle, kernel, user = Tick(), Tick(), Tick()
    if not system(c.byref(idle), c.byref(kernel), c.byref(user)):
        raise c.WinError(c.get_last_error())
    rows = {}
    builds = 0
    handle = snapshot(2, 0)
    if handle == w.HANDLE(-1).value:
        raise c.WinError(c.get_last_error())
    try:
        e = Entry(size=c.sizeof(Entry))
        if not first(handle, c.byref(e)):
            raise c.WinError(c.get_last_error())
        while True:
            if e.pid:
                rows[e.pid] = e.parent
                builds += e.name.lower() in ("rustc.exe", "cargo.exe", "cl.exe", "link.exe", "clang.exe")
            if not advance(handle, c.byref(e)):
                if c.get_last_error() != 18:
                    raise c.WinError(c.get_last_error())
                break
    finally:
        close(handle)
    owned = {root}
    while True:
        more = {pid for pid, parent in rows.items() if parent in owned} - owned
        if not more:
            break
        owned.update(more)
    background = {}
    denied = 0
    for pid in rows.keys() - owned:
        h = process(0x1000, False, pid)
        if not h:
            denied += 1
            continue
        try:
            born, ended, kernel_time, user_time = Tick(), Tick(), Tick(), Tick()
            if times(h, c.byref(born), c.byref(ended), c.byref(kernel_time), c.byref(user_time)):
                background[(pid, born.value)] = kernel_time.value + user_time.value
            else:
                denied += 1
        finally:
            close(h)
    return idle.value, kernel.value + user.value, background, builds, denied


def interval(a, b):
    delta = b[1] - a[1]
    background = sum(b[2][k] - a[2][k] for k in a[2].keys() & b[2].keys())
    return dict(utc=datetime.now(timezone.utc).isoformat(), cpu_pct=round(100 * (1 - (b[0] - a[0]) / delta), 3),
                other_pct_min=round(100 * background / delta, 3), builds=b[3], denied=b[4],
                observed=len(b[2]), ticks=delta)


def watch():
    if len(sys.argv) == 1:
        a = sample(os.getpid())
        time.sleep(2)
        print(json.dumps(interval(a, sample(os.getpid()))))
        return 0
    path = Path(sys.argv[1])
    with path.open("x", encoding="ascii") as out:
        task = subprocess.Popen(sys.argv[2:])
        try:
            a = sample(task.pid)
            while True:
                try:
                    return task.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    b = sample(task.pid)
                    print(json.dumps(interval(a, b)), file=out, flush=True)
                    a = b
        except OSError as error:
            print(json.dumps(dict(sampler_failure=str(error))), file=out, flush=True)
            return task.wait()


if __name__ == "__main__":
    raise SystemExit(watch())
