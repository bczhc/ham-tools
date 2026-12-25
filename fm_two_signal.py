#!/usr/bin/env python3
"""双 FM 信号发生器（FM capture-effect 测试）— Python 移植自 ``src/bin/demo3.rs``。

``demo3.rs`` 从 ``/home/bczhc/Music/1.bin``（f32 LE、48 kHz）读音频，做 FM 调制
（``f_instant = carrier + deviation·audio``，相位累积），写出到命名管道。
本程序把它扩展为两个独立的 FM 源，叠加到同一个 baseband 上：

    iq = gain1 · polar(1, φ1) + gain2 · polar(1, φ2)

两个源各自有 carrier、deviation、gain 可实时调节。让两个 carrier 调到相同
（重合），再调 gain 一强一弱，即可观察 FM 的「捕获效应 / 压制效应」：接收机
解调出较强那个信号，压制较弱的。

输出为交错的 f32 little-endian ``(I, Q)``，写到命名管道（FIFO），供 SDR 软件
（SDR++ 等）实时显示 baseband 频谱。

Run::

    python3 fm_two_signal.py [--scale N]
"""

import argparse
import array
import cmath
import errno
import json
import math
import os
import struct
import subprocess
import threading
import time
import tkinter as tk
from tkinter import ttk

DEFAULT_PIPE = "/home/bczhc/pipe"
DEFAULT_AUDIO1 = "/home/bczhc/Music/1.bin"
DEFAULT_AUDIO2 = "/home/bczhc/Music/2.bin"

AUDIO_RATE = 48000
BASEBAND_RATES = [384000, 768000, 960000, 1536000, 1920000]

CARRIER_MIN = -380000
CARRIER_MAX = 380000
DEV_MAX = 50000
GAIN_MAX = 3.0


def load_audio(path: str) -> array.array:
    """读取原始 f32（小端）音频为紧凑数组，便于循环播放。"""
    a = array.array("f")  # 本机字节序 f32；x86_64 Linux 即小端 = LE
    n = os.path.getsize(path) // 4
    with open(path, "rb") as f:
        a.fromfile(f, n)
    return a


def open_fifo(state: dict, stop_event: threading.Event):
    """打开 FIFO 写入端（返回裸 fd）；阻塞但可中断地等待 reader。"""
    path = state["path"]
    while not stop_event.is_set():
        try:
            fd = os.open(path, os.O_WRONLY | os.O_NONBLOCK)
        except FileNotFoundError:
            if state["auto_create"]:
                try:
                    os.mkfifo(path)
                except FileExistsError:
                    pass
                except OSError as e:
                    state["status"] = f"cannot create fifo: {e}"
                    time.sleep(0.5)
                continue
            state["status"] = f"pipe not found: {path}"
            time.sleep(0.5)
            continue
        except OSError as e:
            if e.errno == errno.ENXIO:
                state["status"] = "waiting for reader..."
                time.sleep(0.05)
                continue
            raise
        os.set_blocking(fd, True)
        return fd
    return None


def stream_worker(state: dict, stop_event: threading.Event):
    """生成叠加的双 FM IQ 流，实时写入 FIFO。"""
    fd = None
    status = "stopped"

    audio1 = state["audio1"]
    audio2 = state["audio2"]
    len1 = len(audio1)
    len2 = len(audio2)

    phase1 = 0.0
    phase2 = 0.0
    idx1 = 0
    idx2 = 0
    n = 0
    cnt = 0
    two_pi = 2.0 * math.pi
    exp = cmath.exp

    try:
        fd = open_fifo(state, stop_event)
        if fd is None:
            return
        status = "streaming"

        next_time = time.perf_counter()
        while not stop_event.is_set():
            carrier1 = state["carrier1"]
            carrier2 = state["carrier2"]
            deviation1 = state["deviation1"]
            deviation2 = state["deviation2"]
            gain1 = state["gain1"]
            gain2 = state["gain2"]
            baseband = state["sample_rate"]
            audio_rate = state["audio_rate"]

            read_every = max(1, baseband // audio_rate)
            block = max(1, baseband // 100)  # ~10 ms 每块
            buf = bytearray(block * 8)
            off = 0
            for _ in range(block):
                if cnt == 0:
                    v = audio1[idx1]
                    amp1 = v if -1.0 <= v <= 1.0 else (1.0 if v > 1.0 else -1.0)
                    idx1 += 1
                    if idx1 >= len1:
                        idx1 = 0
                    v = audio2[idx2]
                    amp2 = v if -1.0 <= v <= 1.0 else (1.0 if v > 1.0 else -1.0)
                    idx2 += 1
                    if idx2 >= len2:
                        idx2 = 0
                cnt += 1
                if cnt >= read_every:
                    cnt = 0

                phase1 = (phase1 + two_pi * (carrier1 + deviation1 * amp1) / baseband) % two_pi
                phase2 = (phase2 + two_pi * (carrier2 + deviation2 * amp2) / baseband) % two_pi

                c1 = exp(1j * phase1)
                c2 = exp(1j * phase2)
                re = gain1 * c1.real + gain2 * c2.real
                im = gain1 * c1.imag + gain2 * c2.imag

                struct.pack_into("<ff", buf, off, re, im)
                off += 8
                n += 1

            view = memoryview(buf)
            while view:
                view = view[os.write(fd, view):]
            state["n"] = n

            # 实时 pacing，保持管道接近空（低延迟）。
            next_time += block / baseband
            now = time.perf_counter()
            if now > next_time:
                next_time = now
            else:
                time.sleep(next_time - now)
    except BrokenPipeError:
        status = "reader disconnected"
    except OSError as e:
        status = f"error: {e}"
    finally:
        if fd is not None:
            try:
                os.close(fd)
            except OSError:
                pass
        state["status"] = status


class App:
    def __init__(self, root: tk.Tk):
        self.root = root
        root.title("双 FM 信号发生器 (FM capture test)")
        root.resizable(False, False)

        self.stop_event = threading.Event()
        self.worker = None
        self.state = {
            "path": DEFAULT_PIPE,
            "sample_rate": 768000,
            "audio_rate": AUDIO_RATE,
            "carrier1": 0.0,
            "carrier2": 100000.0,
            "deviation1": 10000.0,
            "deviation2": 10000.0,
            "gain1": 1.0,
            "gain2": 1.0,
            "auto_create": True,
            "audio1": None,
            "audio2": None,
            "n": 0,
            "status": "idle",
        }
        self.sig = {}

        self._build_ui()
        self.refresh()

    # ------------------------------------------------------------------ UI
    def _build_ui(self):
        pad = {"padx": 8, "pady": 4}
        main = ttk.Frame(self.root, padding=12)
        main.grid(row=0, column=0, sticky="nsew")

        row = 0

        # Pipe
        ttk.Label(main, text="Pipe (FIFO):").grid(row=row, column=0, sticky="w", **pad)
        self.pipe_var = tk.StringVar(value=self.state["path"])
        ttk.Entry(main, textvariable=self.pipe_var, width=32).grid(
            row=row, column=1, columnspan=2, sticky="ew", **pad
        )
        row += 1
        self.auto_create_var = tk.BooleanVar(value=self.state["auto_create"])
        ttk.Checkbutton(
            main, text="auto-create FIFO if missing", variable=self.auto_create_var,
            command=self._on_auto_create,
        ).grid(row=row, column=1, columnspan=2, sticky="w", **pad)
        row += 1

        # Sample rates
        ttk.Label(main, text="Baseband rate:").grid(row=row, column=0, sticky="w", **pad)
        self.sr_var = tk.StringVar(value=str(self.state["sample_rate"]))
        ttk.Combobox(
            main, textvariable=self.sr_var, values=[str(r) for r in BASEBAND_RATES],
            state="readonly", width=10,
        ).grid(row=row, column=1, sticky="w", **pad)
        self.sr_var.trace_add("write", self._on_sample_rate)
        row += 1
        ttk.Label(main, text="Audio rate:").grid(row=row, column=0, sticky="w", **pad)
        self.ar_var = tk.StringVar(value=str(self.state["audio_rate"]))
        ttk.Entry(main, textvariable=self.ar_var, width=10).grid(
            row=row, column=1, sticky="w", **pad
        )
        self.ar_var.trace_add("write", self._on_audio_rate)
        row += 1

        # 两个信号面板
        row = self._build_signal_panel(main, row, "1", DEFAULT_AUDIO1, self.state["carrier1"])
        row = self._build_signal_panel(main, row, "2", DEFAULT_AUDIO2, self.state["carrier2"])

        # Buttons
        btns = ttk.Frame(main)
        btns.grid(row=row, column=0, columnspan=3, sticky="w", **pad)
        self.start_btn = ttk.Button(btns, text="Start", command=self.start)
        self.start_btn.pack(side=tk.LEFT, padx=(0, 6))
        self.stop_btn = ttk.Button(btns, text="Stop", command=self.stop, state=tk.DISABLED)
        self.stop_btn.pack(side=tk.LEFT)
        row += 1

        # Status
        self.status_var = tk.StringVar(value="Status: idle")
        ttk.Label(main, textvariable=self.status_var).grid(
            row=row, column=0, columnspan=3, sticky="w", **pad
        )
        row += 1
        self.samples_var = tk.StringVar(value="Samples: 0")
        ttk.Label(main, textvariable=self.samples_var).grid(
            row=row, column=0, columnspan=3, sticky="w", **pad
        )

    def _build_signal_panel(self, main, row, tag, default_file, default_carrier):
        pad = {"padx": 8, "pady": 4}
        frame = ttk.LabelFrame(main, text=f"Signal {tag}")
        frame.grid(row=row, column=0, columnspan=3, sticky="ew", padx=8, pady=6)
        r = 0

        ttk.Label(frame, text="Audio file:").grid(row=r, column=0, sticky="w", **pad)
        audio_var = tk.StringVar(value=default_file)
        ttk.Entry(frame, textvariable=audio_var, width=40).grid(
            row=r, column=1, columnspan=2, sticky="ew", **pad
        )
        r += 1

        # Carrier: slider + spinbox（可精确输入使两路重合）
        ttk.Label(frame, text="Carrier (Hz):").grid(row=r, column=0, sticky="w", **pad)
        carrier_scale = tk.Scale(
            frame, from_=CARRIER_MIN, to=CARRIER_MAX, resolution=1000,
            orient=tk.HORIZONTAL, length=280, showvalue=False,
            command=lambda pos, t=tag: self._on_carrier(t, pos),
        )
        carrier_scale.grid(row=r, column=1, sticky="ew", **pad)
        carrier_spin = tk.Spinbox(
            frame, from_=CARRIER_MIN, to=CARRIER_MAX, increment=1000, width=10,
            command=lambda t=tag: self._on_carrier_spin(t),
        )
        carrier_spin.grid(row=r, column=2, sticky="e", **pad)
        r += 1
        carrier_label = ttk.Label(frame, text="")
        carrier_label.grid(row=r, column=1, columnspan=2, sticky="w", **pad)
        r += 1

        # Deviation
        ttk.Label(frame, text="Deviation (Hz):").grid(row=r, column=0, sticky="w", **pad)
        deviation_scale = tk.Scale(
            frame, from_=0, to=DEV_MAX, resolution=100, orient=tk.HORIZONTAL,
            length=280, showvalue=False,
            command=lambda pos, t=tag: self._on_deviation(t, pos),
        )
        deviation_scale.grid(row=r, column=1, columnspan=2, sticky="ew", **pad)
        r += 1
        deviation_label = ttk.Label(frame, text="")
        deviation_label.grid(row=r, column=1, columnspan=2, sticky="w", **pad)
        r += 1

        # Gain
        ttk.Label(frame, text="Gain (×):").grid(row=r, column=0, sticky="w", **pad)
        gain_scale = tk.Scale(
            frame, from_=0.0, to=GAIN_MAX, resolution=0.01, orient=tk.HORIZONTAL,
            length=280, showvalue=False,
            command=lambda pos, t=tag: self._on_gain(t, pos),
        )
        gain_scale.grid(row=r, column=1, columnspan=2, sticky="ew", **pad)
        r += 1
        gain_label = ttk.Label(frame, text="")
        gain_label.grid(row=r, column=1, columnspan=2, sticky="w", **pad)
        r += 1

        self.sig[tag] = {
            "audio_var": audio_var,
            "carrier_scale": carrier_scale,
            "carrier_spin": carrier_spin,
            "carrier_label": carrier_label,
            "deviation_scale": deviation_scale,
            "deviation_label": deviation_label,
            "gain_scale": gain_scale,
            "gain_label": gain_label,
        }
        # 初始化显示
        self._set_carrier(tag, default_carrier)
        self._on_deviation(tag, self.state[f"deviation{tag}"])
        self._on_gain(tag, self.state[f"gain{tag}"])

        return row + 1

    # ------------------------------------------------------------- callbacks
    def _set_carrier(self, tag, value):
        self.state[f"carrier{tag}"] = value
        s = self.sig[tag]
        s["carrier_scale"].set(value)
        s["carrier_spin"].delete(0, "end")
        s["carrier_spin"].insert(0, f"{value:.0f}")
        s["carrier_label"].config(text=f"carrier = {value:+.0f} Hz")

    def _on_carrier(self, tag, pos):
        self._set_carrier(tag, float(pos))

    def _on_carrier_spin(self, tag):
        try:
            value = float(self.sig[tag]["carrier_spin"].get())
        except ValueError:
            return
        self._set_carrier(tag, min(max(value, CARRIER_MIN), CARRIER_MAX))

    def _on_deviation(self, tag, pos):
        try:
            value = float(pos)
        except ValueError:
            return
        self.state[f"deviation{tag}"] = value
        self.sig[tag]["deviation_label"].config(text=f"deviation = {value:.0f} Hz")

    def _on_gain(self, tag, pos):
        try:
            value = float(pos)
        except ValueError:
            return
        self.state[f"gain{tag}"] = value
        self.sig[tag]["gain_label"].config(text=f"gain = {value:.2f}×")

    def _on_sample_rate(self, *_):
        try:
            self.state["sample_rate"] = int(self.sr_var.get())
        except ValueError:
            pass

    def _on_audio_rate(self, *_):
        try:
            self.state["audio_rate"] = int(self.ar_var.get())
        except ValueError:
            pass

    def _on_auto_create(self):
        self.state["auto_create"] = self.auto_create_var.get()

    # ------------------------------------------------------------------ run
    def start(self):
        if self.worker is not None and self.worker.is_alive():
            return
        path1 = self.sig["1"]["audio_var"].get().strip()
        path2 = self.sig["2"]["audio_var"].get().strip()
        try:
            audio1 = load_audio(path1)
            audio2 = load_audio(path2)
        except OSError as e:
            self.state["status"] = f"cannot load audio: {e}"
            return
        if len(audio1) == 0 or len(audio2) == 0:
            self.state["status"] = "audio file empty"
            return

        self.state["audio1"] = audio1
        self.state["audio2"] = audio2
        self.state["path"] = self.pipe_var.get().strip() or DEFAULT_PIPE
        self.state["n"] = 0
        self.stop_event.clear()
        self.worker = threading.Thread(
            target=stream_worker, args=(self.state, self.stop_event), daemon=True
        )
        self.worker.start()
        self.start_btn.config(state=tk.DISABLED)
        self.stop_btn.config(state=tk.NORMAL)

    def stop(self):
        self.stop_event.set()
        self.start_btn.config(state=tk.NORMAL)
        self.stop_btn.config(state=tk.DISABLED)

    def refresh(self):
        self.status_var.set(f"Status: {self.state['status']}")
        self.samples_var.set(f"Samples: {self.state['n']:,}")
        if self.worker is not None and not self.worker.is_alive():
            self.start_btn.config(state=tk.NORMAL)
            self.stop_btn.config(state=tk.DISABLED)
        self.root.after(100, self.refresh)

    def on_close(self):
        self.stop_event.set()
        self.root.destroy()


def detect_scale() -> float:
    """Wayland/XWayland 下尽力检测 HiDPI 缩放系数。"""
    for var in ("TK_SCALE", "GDK_SCALE", "QT_SCALE_FACTOR"):
        raw = os.environ.get(var)
        if raw:
            try:
                value = float(raw)
                if value > 0:
                    return value
            except ValueError:
                pass

    try:
        out = subprocess.run(
            ["niri", "msg", "--json", "outputs"],
            capture_output=True, text=True, timeout=2,
        ).stdout
        data = json.loads(out)
        scales = [
            float(o["logical"]["scale"])
            for o in data.values()
            if isinstance(o, dict) and isinstance(o.get("logical"), dict)
        ]
        if scales:
            return max(scales)
    except (OSError, ValueError, KeyError, subprocess.TimeoutExpired):
        pass

    try:
        out = subprocess.run(
            ["xrdb", "-query"], capture_output=True, text=True, timeout=2
        ).stdout
        for line in out.splitlines():
            if line.startswith("Xft.dpi:"):
                dpi = float(line.split()[1])
                if dpi > 0:
                    return dpi / 96.0
    except (OSError, ValueError, IndexError, subprocess.TimeoutExpired):
        pass
    return 1.0


def main():
    parser = argparse.ArgumentParser(description="双 FM 信号发生器 (FM capture test)")
    parser.add_argument("--scale", type=float, default=None,
                        help="HiDPI scale factor (default: auto-detect)")
    args = parser.parse_args()

    root = tk.Tk()
    scale = args.scale if args.scale is not None else detect_scale()
    if scale != 1.0:
        root.tk.call("tk", "scaling", 1.3333333333333333 * scale)
    print(f"HiDPI scale factor: {scale}", flush=True)

    app = App(root)
    root.protocol("WM_DELETE_WINDOW", app.on_close)
    root.mainloop()


if __name__ == "__main__":
    main()
