#!/usr/bin/env python3
"""AM/FM IQ stream generator (GUI) — Python port of ``src/bin/demo2.rs``.

``demo2.rs`` generates a baseband IQ signal and writes it to a named pipe as
interleaved f32 little-endian ``(I, Q)`` samples. It has two modulations:

    * message:   ``m(t)`` — sine / triangle / square (FSK) wave, period
                 ``1/s_freq`` s, selectable in the GUI

    * AM:  ``carrier = polar(1, φ),  φ += 2π·carrier/sample_rate``
           ``iq = carrier · m(t)``

    * FM:  ``f_instant = carrier + deviation · m(t)``
           ``φ += 2π · f_instant / sample_rate``
           ``iq = polar(1, φ)``

This program does the exact same thing, but with a Tkinter GUI so ``s_freq``
(plus carrier, deviation and sample rate) can be tweaked in real time. The
output is written to a FIFO (named pipe) so an SDR app such as SDR++ can
consume the live stream.

Run::

    python3 am_iq_generator.py [--scale N]

``--scale N`` forces a HiDPI scale factor (e.g. ``2``). By default the app
tries to auto-detect it from ``GDK_SCALE`` / ``QT_SCALE_FACTOR`` or ``Xft.dpi``.
"""

import argparse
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

# `s_freq` slider spans 0.01 Hz .. 5 kHz on a logarithmic scale.
S_FREQ_MIN = 0.01
S_FREQ_MAX = 5000.0
S_FREQ_DECADES = math.log10(S_FREQ_MAX / S_FREQ_MIN)
SLIDER_MAX = 1000

SAMPLE_RATES = [8000, 16000, 22050, 44100, 48000, 96000, 100000, 1000000]

# demo2.rs defaults per modulation mode.
CARRIER_DEFAULT = {"AM": 2000.0, "FM": 1000.0}
DEVIATION_DEFAULT = 2000.0

# Square-wave (FSK) message levels from demo2.rs.
FSK_F1 = 0.0
FSK_F2 = 0.5


def value_to_pos(value: float) -> float:
    value = min(max(value, S_FREQ_MIN), S_FREQ_MAX)
    return math.log10(value / S_FREQ_MIN) / S_FREQ_DECADES * SLIDER_MAX


def pos_to_value(pos: float) -> float:
    return S_FREQ_MIN * 10.0 ** (S_FREQ_DECADES * pos / SLIDER_MAX)


def open_fifo(state: dict, stop_event: threading.Event):
    """Open the FIFO for writing, blocking (but stop-able) until a reader appears.

    A FIFO opened ``O_WRONLY`` fails with ``ENXIO`` while no reader is
    connected, so we open non-blocking and retry until a reader shows up.
    Once connected, the fd is switched back to blocking so ``write`` blocks on
    a full pipe. Returns the raw fd (unbuffered), or ``None`` if stopped.
    """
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
    """Generate the AM/FM IQ stream and write it to the FIFO until stopped.

    Samples are produced in ~10 ms blocks and paced to the sample rate (an
    absolute wall-clock schedule) so the FIFO stays nearly empty instead of
    filling its 64 KiB buffer — this keeps UI changes responsive in the
    consumer. Writes go straight to the raw fd (no Python buffering).
    """
    fd = None
    status = "stopped"

    phase = 0.0
    n = 0
    two_pi = 2.0 * math.pi

    try:
        fd = open_fifo(state, stop_event)
        if fd is None:
            return
        status = "streaming"

        next_time = time.perf_counter()
        while not stop_event.is_set():
            mode = state["mode"]
            waveform = state["waveform"]
            sample_rate = state["sample_rate"]
            carrier = state["carrier"]
            deviation = state["deviation"]
            s_freq = state["s_freq"]

            # ~10 ms of samples per block; parameters are re-read per block,
            # so slider changes apply within one block.
            block = max(1, sample_rate // 100)
            buf = bytearray(block * 8)
            off = 0
            for _ in range(block):
                t = n / sample_rate
                if waveform == "triangle":
                    x = (s_freq * t) % 1.0
                    amp = 2.0 * x if x < 0.5 else -2.0 * x + 2.0
                elif waveform == "square":
                    amp = FSK_F1 if (s_freq * t) % 1.0 < 0.5 else FSK_F2
                else:  # sine
                    amp = math.cos(two_pi * s_freq * t)

                if mode == "FM":
                    f_instant = carrier + deviation * amp
                    phase += two_pi * f_instant / sample_rate
                    phase %= two_pi
                    iq_re = math.cos(phase)
                    iq_im = math.sin(phase)
                else:  # AM
                    phase = (phase + two_pi * carrier / sample_rate) % two_pi
                    iq_re = math.cos(phase) * amp
                    iq_im = math.sin(phase) * amp

                struct.pack_into("<ff", buf, off, iq_re, iq_im)
                off += 8
                n += 1

            view = memoryview(buf)
            while view:
                view = view[os.write(fd, view):]
            state["n"] = n

            # Pace to real time; resync if we fell behind so we never build a
            # backlog of buffered samples.
            next_time += block / sample_rate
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
        root.title("AM/FM IQ Generator")
        root.resizable(False, False)

        self.stop_event = threading.Event()
        self.worker = None
        self.state = {
            "path": DEFAULT_PIPE,
            "mode": "FM",
            "waveform": "square",
            "s_freq": 1.0,
            "carrier": CARRIER_DEFAULT["FM"],
            "deviation": DEVIATION_DEFAULT,
            "sample_rate": 8000,
            "auto_create": True,
            "n": 0,
            "status": "idle",
        }

        self._build_ui()
        self._sync_s_freq_display(self.state["s_freq"])
        self._on_mode_change()
        self.refresh()

    # ------------------------------------------------------------------ UI
    def _build_ui(self):
        pad = {"padx": 8, "pady": 4}
        main = ttk.Frame(self.root, padding=12)
        main.grid(row=0, column=0, sticky="nsew")

        row = 0

        # Pipe path
        ttk.Label(main, text="Pipe (FIFO):").grid(row=row, column=0, sticky="w", **pad)
        self.path_var = tk.StringVar(value=self.state["path"])
        ttk.Entry(main, textvariable=self.path_var, width=32).grid(
            row=row, column=1, columnspan=2, sticky="ew", **pad
        )
        row += 1

        self.auto_create_var = tk.BooleanVar(value=self.state["auto_create"])
        ttk.Checkbutton(
            main, text="auto-create FIFO if missing", variable=self.auto_create_var,
            command=self._on_auto_create,
        ).grid(row=row, column=1, columnspan=2, sticky="w", **pad)
        row += 1

        # Modulation mode
        ttk.Label(main, text="Modulation:").grid(row=row, column=0, sticky="w", **pad)
        mode_frame = ttk.Frame(main)
        mode_frame.grid(row=row, column=1, columnspan=2, sticky="w", **pad)
        self.mode_var = tk.StringVar(value=self.state["mode"])
        ttk.Radiobutton(
            mode_frame, text="AM", value="AM", variable=self.mode_var,
            command=self._on_mode_change,
        ).pack(side=tk.LEFT)
        ttk.Radiobutton(
            mode_frame, text="FM", value="FM", variable=self.mode_var,
            command=self._on_mode_change,
        ).pack(side=tk.LEFT, padx=(12, 0))
        row += 1

        # Message waveform
        ttk.Label(main, text="Waveform:").grid(row=row, column=0, sticky="w", **pad)
        wave_frame = ttk.Frame(main)
        wave_frame.grid(row=row, column=1, columnspan=2, sticky="w", **pad)
        self.wave_var = tk.StringVar(value=self.state["waveform"])
        ttk.Radiobutton(
            wave_frame, text="Sine", value="sine", variable=self.wave_var,
            command=self._on_wave_change,
        ).pack(side=tk.LEFT)
        ttk.Radiobutton(
            wave_frame, text="Triangle", value="triangle", variable=self.wave_var,
            command=self._on_wave_change,
        ).pack(side=tk.LEFT, padx=(12, 0))
        ttk.Radiobutton(
            wave_frame, text="Square", value="square", variable=self.wave_var,
            command=self._on_wave_change,
        ).pack(side=tk.LEFT, padx=(12, 0))
        row += 1

        # s_freq (log slider + spinbox)
        ttk.Label(main, text="s_freq:").grid(row=row, column=0, sticky="w", **pad)
        self.s_freq_scale = tk.Scale(
            main, from_=0, to=SLIDER_MAX, orient=tk.HORIZONTAL, length=260,
            showvalue=False, command=self._on_s_freq_slider,
        )
        self.s_freq_scale.grid(row=row, column=1, sticky="ew", **pad)
        self.s_freq_spin = tk.Spinbox(
            main, from_=S_FREQ_MIN, to=S_FREQ_MAX, increment=0.01,
            width=8, command=self._on_s_freq_spin,
        )
        self.s_freq_spin.grid(row=row, column=2, sticky="e", **pad)
        row += 1

        self.s_freq_label = ttk.Label(main, text="")
        self.s_freq_label.grid(row=row, column=1, columnspan=2, sticky="w", **pad)
        row += 1

        # Carrier
        ttk.Label(main, text="Carrier:").grid(row=row, column=0, sticky="w", **pad)
        self.carrier_scale = tk.Scale(
            main, from_=0, to=20000, resolution=50, orient=tk.HORIZONTAL, length=260,
            command=self._on_carrier,
        )
        self.carrier_scale.grid(row=row, column=1, columnspan=2, sticky="ew", **pad)
        row += 1
        self.carrier_label = ttk.Label(main, text="")
        self.carrier_label.grid(row=row, column=1, columnspan=2, sticky="w", **pad)
        row += 1

        # Deviation (FM only)
        self.deviation_scale = tk.Scale(
            main, from_=0, to=20000, resolution=50, orient=tk.HORIZONTAL, length=260,
            command=self._on_deviation,
        )
        self.deviation_scale.set(self.state["deviation"])
        self.deviation_label = ttk.Label(main, text="Deviation:")
        self.deviation_value = ttk.Label(main, text="")
        self.deviation_label.grid(row=row, column=0, sticky="w", **pad)
        self.deviation_scale.grid(row=row, column=1, columnspan=2, sticky="ew", **pad)
        row += 1
        self.deviation_value.grid(row=row, column=1, columnspan=2, sticky="w", **pad)
        row += 1

        # Sample rate
        ttk.Label(main, text="Sample rate:").grid(row=row, column=0, sticky="w", **pad)
        self.sr_var = tk.StringVar(value=str(self.state["sample_rate"]))
        ttk.Combobox(
            main, textvariable=self.sr_var, values=[str(r) for r in SAMPLE_RATES],
            state="readonly", width=10,
        ).grid(row=row, column=1, sticky="w", **pad)
        self.sr_var.trace_add("write", self._on_sample_rate)
        row += 1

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

    # ------------------------------------------------------------- callbacks
    def _sync_s_freq_display(self, value: float):
        self.state["s_freq"] = value
        self.s_freq_scale.set(int(round(value_to_pos(value))))
        self.s_freq_spin.delete(0, "end")
        self.s_freq_spin.insert(0, f"{value:.4g}")
        self.s_freq_label.config(text=f"s_freq = {value:.4g} Hz")

    def _on_s_freq_slider(self, pos: str):
        self._sync_s_freq_display(pos_to_value(int(float(pos))))

    def _on_s_freq_spin(self):
        try:
            value = float(self.s_freq_spin.get())
        except ValueError:
            return
        self._sync_s_freq_display(min(max(value, S_FREQ_MIN), S_FREQ_MAX))

    def _set_carrier(self, value: float):
        self.state["carrier"] = value
        self.carrier_scale.set(value)
        self.carrier_label.config(text=f"carrier = {value:.0f} Hz")

    def _on_carrier(self, value):
        try:
            carrier = float(value)
        except ValueError:
            return
        self._set_carrier(carrier)

    def _on_deviation(self, value):
        try:
            deviation = float(value)
        except ValueError:
            return
        self.state["deviation"] = deviation
        self.deviation_value.config(text=f"deviation = {deviation:.0f} Hz")

    def _on_mode_change(self):
        mode = self.mode_var.get()
        self.state["mode"] = mode
        self._set_carrier(CARRIER_DEFAULT[mode])
        if mode == "FM":
            self.deviation_label.grid()
            self.deviation_scale.grid()
            self.deviation_value.grid()
            self._on_deviation(self.state["deviation"])
        else:
            self.deviation_label.grid_remove()
            self.deviation_scale.grid_remove()
            self.deviation_value.grid_remove()

    def _on_wave_change(self):
        self.state["waveform"] = self.wave_var.get()

    def _on_sample_rate(self, *_):
        try:
            self.state["sample_rate"] = int(self.sr_var.get())
        except ValueError:
            pass

    def _on_auto_create(self):
        self.state["auto_create"] = self.auto_create_var.get()

    # ------------------------------------------------------------------ run
    def start(self):
        if self.worker is not None and self.worker.is_alive():
            return
        self.state["path"] = self.path_var.get().strip() or DEFAULT_PIPE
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
    """Best-effort HiDPI scale factor under Wayland/XWayland."""
    for var in ("TK_SCALE", "GDK_SCALE", "QT_SCALE_FACTOR"):
        raw = os.environ.get(var)
        if raw:
            try:
                value = float(raw)
                if value > 0:
                    return value
            except ValueError:
                pass

    # niri compositor reports per-output scale over its JSON IPC.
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

    # Xft.dpi via xrdb (used by other XWayland setups).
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
    parser = argparse.ArgumentParser(description="AM/FM IQ generator GUI")
    parser.add_argument(
        "--scale", type=float, default=None,
        help="HiDPI scale factor (default: auto-detect)",
    )
    args = parser.parse_args()

    root = tk.Tk()

    scale = args.scale if args.scale is not None else detect_scale()
    if scale != 1.0:
        # `tk scaling` is pixels-per-point; 1.3333... is the 96 dpi baseline.
        # Multiply it by the display scale to enlarge the whole UI.
        root.tk.call("tk", "scaling", 1.3333333333333333 * scale)
    print(f"HiDPI scale factor: {scale}", flush=True)

    app = App(root)
    root.protocol("WM_DELETE_WINDOW", app.on_close)
    root.mainloop()


if __name__ == "__main__":
    main()
