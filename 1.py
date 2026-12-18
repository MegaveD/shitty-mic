# Плохой микрофон: берёт звук с настоящего микрофона, портит его эффектами
# и отправляет в виртуальный кабель VB-Cable. В игре выбирается микрофон
# "CABLE Output", а в Discord остаётся обычный микрофон без эффектов.

import queue
import tkinter as tk
from tkinter import ttk, messagebox

import numpy as np
import sounddevice as sd
from scipy.signal import butter, sosfilt, sosfilt_zi

SR = 48000      # частота дискретизации, Гц
BLOCK = 480     # размер блока: 480 отсчётов = 10 мс
FILE = "настройки.txt"

# Параметры: ключ, подпись, минимум, максимум, значение по умолчанию, группа
PARAMS = [
    ("voice",   "Громкость голоса, %",        0, 200,   100,  "Голос и микрофон"),
    ("lowcut",  "Срез низов, Гц",             20, 1500, 20,   "Голос и микрофон"),
    ("highcut", "Срез верхов, Гц",            800, 20000, 20000, "Голос и микрофон"),
    ("pump",    "Подтяжка фона, дБ",          0, 40,    0,    "Голос и микрофон"),
    ("noise",   "Шипение, %",                 0, 100,   0,    "Шум и писк"),
    ("hum",     "Гул 50 Гц, %",               0, 100,   0,    "Шум и писк"),
    ("whine",   "Громкость писка, %",         0, 100,   0,    "Шум и писк"),
    ("whine_f", "Частота писка, Гц",          1000, 16000, 9000, "Шум и писк"),
    ("gain",    "Усиление, дБ",               0, 40,    0,    "Громкость и перегруз"),
    ("drive",   "Перегруз (хрип), %",         0, 100,   0,    "Громкость и перегруз"),
    ("bits",    "Разрядность (16 = чисто)",   2, 16,    16,   "Громкость и перегруз"),
    ("out",     "Общая громкость, %",         0, 200,   100,  "Громкость и перегруз"),
    ("echo_mix", "Громкость эха, %",          0, 100,   0,    "Эхо"),
    ("echo_ms", "Задержка эха, мс",           30, 1000, 250,  "Эхо"),
    ("echo_fb", "Повторы эха, %",             0, 90,    40,   "Эхо"),
    ("crackle", "Треск, %",                   0, 100,   0,    "Плохая связь"),
    ("drops",   "Обрывы, %",                  0, 100,   0,    "Плохая связь"),
]

DEFAULT = {p[0]: p[4] for p in PARAMS}

# Готовые пресеты: только те параметры, что отличаются от умолчания
PRESETS = {
    "Чистый звук": {},
    "Очень громко": {"gain": 30, "drive": 70, "out": 150},
    "Писк на фоне": {"whine": 25, "whine_f": 11000, "noise": 10},
    "Эхо": {"echo_mix": 70, "echo_ms": 300, "echo_fb": 55},
    "Тихий голос, громкий фон": {"voice": 25, "pump": 32, "noise": 25, "hum": 20},
    "Дешёвая гарнитура": {"lowcut": 500, "highcut": 3000, "gain": 12,
                          "drive": 40, "noise": 15, "bits": 8},
    "Плохая связь": {"lowcut": 300, "highcut": 3400, "bits": 6,
                     "crackle": 40, "drops": 40},
    "Всё сразу": {"voice": 60, "lowcut": 400, "highcut": 4000, "pump": 20,
                  "noise": 30, "hum": 25, "whine": 20, "gain": 20, "drive": 60,
                  "bits": 7, "echo_mix": 40, "echo_fb": 40, "crackle": 30,
                  "drops": 20, "out": 120},
}


class Effects:
    """Обработка звука блоками по 10 мс."""

    def __init__(self):
        self.p = dict(DEFAULT)
        self.enabled = True
        self.n = 0                          # счётчик отсчётов (для синусов)
        self.pump_gain = 1.0                # текущее усиление подтяжки фона
        self.echo_buf = np.zeros(SR * 2, dtype=np.float32)  # буфер эха на 2 с
        self.echo_pos = 0
        self.drop_left = 0                  # сколько блоков ещё молчать
        self.filt_key = None
        self.set_filters()

    def set_filters(self):
        """Пересчитывает фильтры среза низов и верхов, если ползунки сдвинули."""
        key = (self.p["lowcut"], self.p["highcut"])
        if key == self.filt_key:
            return
        self.filt_key = key
        self.hp = butter(2, max(key[0], 20), "highpass", fs=SR, output="sos")
        self.lp = butter(2, min(key[1], SR / 2 - 100), "lowpass", fs=SR, output="sos")
        self.hp_zi = sosfilt_zi(self.hp) * 0
        self.lp_zi = sosfilt_zi(self.lp) * 0

    def process(self, x):
        p = self.p
        n = len(x)
        t = (self.n + np.arange(n)) / SR    # время каждого отсчёта, с
        self.n += n
        if not self.enabled:
            return x

        x = x * (p["voice"] / 100)

        # Дешёвый микрофон: срезаем низы и верхи
        self.set_filters()
        if p["lowcut"] > 20:
            x, self.hp_zi = sosfilt(self.hp, x, zi=self.hp_zi)
        if p["highcut"] < 20000:
            x, self.lp_zi = sosfilt(self.lp, x, zi=self.lp_zi)

        # Шипение и гул (до подтяжки фона, чтобы в паузах они тоже вылезали)
        if p["noise"]:
            x = x + np.random.randn(n) * 0.03 * p["noise"] / 100
        if p["hum"]:
            hum = np.sin(2 * np.pi * 50 * t) + 0.4 * np.sin(2 * np.pi * 150 * t)
            x = x + hum * 0.04 * p["hum"] / 100

        # Подтяжка фона: тихие места усиливаются сильнее, чем голос,
        # поэтому фон в паузах становится почти таким же громким, как речь
        if p["pump"]:
            rms = np.sqrt(np.mean(x ** 2)) + 1e-6
            g = min(0.15 / rms, 10 ** (p["pump"] / 20))
            new = self.pump_gain + (g - self.pump_gain) * 0.3
            x = x * np.linspace(self.pump_gain, new, n)
            self.pump_gain = new
        else:
            self.pump_gain = 1.0

        # Усиление и перегруз
        x = x * 10 ** (p["gain"] / 20)
        if p["drive"]:
            k = 1 + p["drive"] / 100 * 20
            x = np.tanh(k * x) / np.tanh(k) * 0.9

        # Разрядность: чем меньше бит, тем грубее и "цифровее" звук
        if p["bits"] < 16:
            q = 2 ** (p["bits"] - 1)
            x = np.round(x * q) / q

        # Писк
        if p["whine"]:
            x = x + np.sin(2 * np.pi * p["whine_f"] * t) * 0.15 * p["whine"] / 100

        # Эхо: задержка с обратной связью через кольцевой буфер
        size = len(self.echo_buf)
        d = int(p["echo_ms"] / 1000 * SR)
        read = (self.echo_pos - d + np.arange(n)) % size
        write = (self.echo_pos + np.arange(n)) % size
        delayed = self.echo_buf[read]
        self.echo_buf[write] = x + delayed * p["echo_fb"] / 100
        self.echo_pos = (self.echo_pos + n) % size
        x = x + delayed * p["echo_mix"] / 100

        # Треск: редкие случайные щелчки
        if p["crackle"]:
            clicks = np.random.rand(n) < 0.002 * p["crackle"] / 100
            x = x + clicks * np.random.uniform(-0.8, 0.8, n)

        # Обрывы: иногда звук пропадает на 30-300 мс
        if self.drop_left > 0:
            self.drop_left -= 1
            x = x * 0.02
        elif p["drops"] and np.random.rand() < 0.02 * p["drops"] / 100:
            self.drop_left = np.random.randint(3, 30)

        x = x * (p["out"] / 100)
        return np.clip(x, -1, 1).astype(np.float32)


def mme_devices(kind):
    """Список устройств MME: (номер, имя). kind = 'input' или 'output'."""
    mme = [i for i, h in enumerate(sd.query_hostapis()) if h["name"] == "MME"][0]
    res = []
    for i, d in enumerate(sd.query_devices()):
        if d["hostapi"] == mme and d[f"max_{kind}_channels"] > 0:
            res.append((i, d["name"]))
    return res


class App:
    def __init__(self, root):
        self.root = root
        self.fx = Effects()
        self.stream = None
        self.mon_stream = None
        self.mon_q = queue.Queue(maxsize=20)
        self.level = 0.0

        root.title("Плохой микрофон")
        self.ins = mme_devices("input")
        self.outs = mme_devices("output")

        # Устройства
        dev = ttk.LabelFrame(root, text="Устройства")
        dev.grid(row=0, column=0, columnspan=2, sticky="ew", padx=6, pady=4)
        dev.columnconfigure(1, weight=1)
        self.in_var = tk.StringVar()
        self.out_var = tk.StringVar()
        self.mon_var = tk.StringVar()
        rows = [("Микрофон:", self.in_var, self.ins),
                ("Выход (CABLE Input):", self.out_var, self.outs),
                ("Слушать себя в:", self.mon_var, self.outs)]
        for r, (text, var, lst) in enumerate(rows):
            ttk.Label(dev, text=text).grid(row=r, column=0, sticky="w", padx=4)
            ttk.Combobox(dev, textvariable=var, values=[d[1] for d in lst],
                         state="readonly", width=45).grid(row=r, column=1, sticky="ew", padx=4, pady=2)

        # По умолчанию: системный микрофон, кабель и системные наушники
        def_in, def_out = sd.default.device
        self.in_var.set(next((nm for i, nm in self.ins if i == def_in), self.ins[0][1]))
        cable = [nm for i, nm in self.outs if "CABLE Input" in nm]
        self.out_var.set(cable[0] if cable else "")
        self.mon_var.set(next((nm for i, nm in self.outs if i == def_out), self.outs[0][1]))

        # Кнопки
        top = ttk.Frame(root)
        top.grid(row=1, column=0, columnspan=2, sticky="ew", padx=6)
        self.btn = ttk.Button(top, text="Запустить", command=self.toggle)
        self.btn.pack(side="left", padx=2)
        self.on_var = tk.BooleanVar(value=True)
        ttk.Checkbutton(top, text="Эффекты включены", variable=self.on_var,
                        command=self.apply).pack(side="left", padx=8)
        self.mon_on = tk.BooleanVar(value=False)
        ttk.Checkbutton(top, text="Слушать себя", variable=self.mon_on).pack(side="left", padx=8)
        ttk.Label(top, text="Пресет:").pack(side="left", padx=(12, 2))
        self.preset = tk.StringVar()
        cb = ttk.Combobox(top, textvariable=self.preset, values=list(PRESETS),
                          state="readonly", width=24)
        cb.pack(side="left")
        cb.bind("<<ComboboxSelected>>", lambda e: self.load_preset())

        # Индикатор уровня
        self.meter = ttk.Progressbar(root, maximum=1.0)
        self.meter.grid(row=2, column=0, columnspan=2, sticky="ew", padx=10, pady=4)

        # Ползунки по группам в две колонки
        self.vars = {}
        groups = {}
        for key, label, lo, hi, default, group in PARAMS:
            if group not in groups:
                k = len(groups)
                f = ttk.LabelFrame(root, text=group)
                f.grid(row=3 + k // 2, column=k % 2, sticky="nsew", padx=6, pady=4)
                groups[group] = f
            f = groups[group]
            var = tk.IntVar(value=default)
            self.vars[key] = var
            tk.Scale(f, label=label, from_=lo, to=hi, orient="horizontal",
                     variable=var, length=320, command=lambda v: self.apply()
                     ).pack(fill="x", padx=4)

        self.status = ttk.Label(root, text="Остановлено")
        self.status.grid(row=10, column=0, columnspan=2, sticky="w", padx=8, pady=4)

        self.load_settings()
        self.apply()
        root.protocol("WM_DELETE_WINDOW", self.close)
        self.update_meter()

    def apply(self):
        """Переносит значения ползунков в обработчик."""
        self.fx.p = {k: v.get() for k, v in self.vars.items()}
        self.fx.enabled = self.on_var.get()

    def load_preset(self):
        values = dict(DEFAULT)
        values.update(PRESETS[self.preset.get()])
        for k, v in values.items():
            self.vars[k].set(v)
        self.apply()

    def dev_index(self, name, lst):
        return next(i for i, nm in lst if nm == name)

    def callback(self, indata, outdata, frames, time, status):
        y = self.fx.process(indata[:, 0].copy())
        outdata[:] = y[:, None]
        self.level = max(self.level * 0.9, float(np.max(np.abs(y))))
        if self.mon_on.get():
            try:
                self.mon_q.put_nowait(y)
            except queue.Full:
                pass

    def mon_callback(self, outdata, frames, time, status):
        try:
            y = self.mon_q.get_nowait()
        except queue.Empty:
            y = np.zeros(frames, dtype=np.float32)
        outdata[:] = y[:, None]

    def toggle(self):
        if self.stream:
            self.stop()
            return
        if not self.out_var.get():
            messagebox.showwarning("Нет кабеля", "Не найден выход CABLE Input.\n"
                                   "Установи VB-Audio Virtual Cable и перезапусти программу.")
            return
        try:
            i = self.dev_index(self.in_var.get(), self.ins)
            o = self.dev_index(self.out_var.get(), self.outs)
            m = self.dev_index(self.mon_var.get(), self.outs)
            self.stream = sd.Stream(samplerate=SR, blocksize=BLOCK, device=(i, o),
                                    channels=1, dtype="float32", callback=self.callback)
            self.mon_stream = sd.OutputStream(samplerate=SR, blocksize=BLOCK, device=m,
                                              channels=1, dtype="float32",
                                              callback=self.mon_callback)
            self.stream.start()
            self.mon_stream.start()
        except Exception as e:
            self.stop()
            messagebox.showerror("Ошибка звука", str(e))
            return
        self.btn.config(text="Остановить")
        self.status.config(text="Работает: " + self.in_var.get() + "  ->  " + self.out_var.get())

    def stop(self):
        for s in (self.stream, self.mon_stream):
            if s:
                s.stop()
                s.close()
        self.stream = self.mon_stream = None
        self.btn.config(text="Запустить")
        self.status.config(text="Остановлено")

    def update_meter(self):
        self.meter["value"] = self.level
        self.root.after(50, self.update_meter)

    def load_settings(self):
        """Читает настройки.txt: строки вида ключ=значение."""
        try:
            with open(FILE, encoding="utf-8") as f:
                for line in f:
                    k, _, v = line.strip().partition("=")
                    if k in self.vars:
                        self.vars[k].set(int(v))
                    elif k == "mic" and v in [d[1] for d in self.ins]:
                        self.in_var.set(v)
                    elif k == "monitor" and v in [d[1] for d in self.outs]:
                        self.mon_var.set(v)
        except FileNotFoundError:
            pass

    def close(self):
        with open(FILE, "w", encoding="utf-8") as f:
            for k, v in self.vars.items():
                f.write(f"{k}={v.get()}\n")
            f.write(f"mic={self.in_var.get()}\n")
            f.write(f"monitor={self.mon_var.get()}\n")
        self.stop()
        self.root.destroy()


if __name__ == "__main__":
    try:
        # Чёткий текст при масштабе 200 %
        import ctypes
        ctypes.windll.shcore.SetProcessDpiAwareness(1)
    except Exception:
        pass
    root = tk.Tk()
    App(root)
    root.mainloop()
