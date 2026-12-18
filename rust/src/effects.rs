// Эффекты "плохого микрофона". Звук обрабатывается по одному отсчёту.

pub const N: usize = 17;

pub struct Param {
    pub key: &'static str,   // имя в настройки.txt
    pub short: &'static str, // подпись под ручкой
    pub unit: &'static str,  // единица измерения
    pub min: f32,
    pub max: f32,
    pub def: f32,
}

const fn p(key: &'static str, short: &'static str, unit: &'static str, min: f32, max: f32, def: f32) -> Param {
    Param { key, short, unit, min, max, def }
}

// Параметры: ключ, подпись, единица, минимум, максимум, по умолчанию
pub const PARAMS: [Param; N] = [
    p("voice", "ГОЛОС", "%", 0.0, 200.0, 100.0),
    p("lowcut", "СРЕЗ НИЗА", "ГЦ", 20.0, 1500.0, 20.0),
    p("highcut", "СРЕЗ ВЕРХА", "ГЦ", 800.0, 20000.0, 20000.0),
    p("pump", "ПОДТЯЖКА", "ДБ", 0.0, 40.0, 0.0),
    p("noise", "ШИПЕНИЕ", "%", 0.0, 100.0, 0.0),
    p("hum", "ГУЛ 50 ГЦ", "%", 0.0, 100.0, 0.0),
    p("whine", "ПИСК", "%", 0.0, 100.0, 0.0),
    p("whine_f", "ЧАСТОТА", "ГЦ", 1000.0, 16000.0, 9000.0),
    p("gain", "УСИЛЕНИЕ", "ДБ", 0.0, 40.0, 0.0),
    p("drive", "ПЕРЕГРУЗ", "%", 0.0, 100.0, 0.0),
    p("bits", "РАЗРЯДНОСТЬ", "БИТ", 2.0, 16.0, 16.0),
    p("out", "ГРОМКОСТЬ", "%", 0.0, 200.0, 100.0),
    p("echo_mix", "УРОВЕНЬ", "%", 0.0, 100.0, 0.0),
    p("echo_ms", "ЗАДЕРЖКА", "МС", 30.0, 1000.0, 250.0),
    p("echo_fb", "ПОВТОРЫ", "%", 0.0, 90.0, 40.0),
    p("crackle", "ТРЕСК", "%", 0.0, 100.0, 0.0),
    p("drops", "ОБРЫВЫ", "%", 0.0, 100.0, 0.0),
];

// Номера параметров в массиве
pub const VOICE: usize = 0;
pub const LOWCUT: usize = 1;
pub const HIGHCUT: usize = 2;
pub const PUMP: usize = 3;
pub const NOISE: usize = 4;
pub const HUM: usize = 5;
pub const WHINE: usize = 6;
pub const WHINE_F: usize = 7;
pub const GAIN: usize = 8;
pub const DRIVE: usize = 9;
pub const BITS: usize = 10;
pub const OUT: usize = 11;
pub const ECHO_MIX: usize = 12;
pub const ECHO_MS: usize = 13;
pub const ECHO_FB: usize = 14;
pub const CRACKLE: usize = 15;
pub const DROPS: usize = 16;

// Блоки цепочки эффектов: ключ, название, какие ручки в блоке
pub const BLOCKS: [(&str, &str, &[usize]); 8] = [
    ("filter", "ФИЛЬТР", &[LOWCUT, HIGHCUT]),
    ("voice", "ГОЛОС", &[VOICE, PUMP]),
    ("noise", "ШУМ", &[NOISE, HUM]),
    ("whine", "ПИСК", &[WHINE, WHINE_F]),
    ("drive", "ПЕРЕГРУЗ", &[GAIN, DRIVE]),
    ("bits", "БИТЫ", &[BITS]),
    ("echo", "ЭХО", &[ECHO_MIX, ECHO_MS, ECHO_FB]),
    ("link", "СВЯЗЬ", &[CRACKLE, DROPS]),
];
pub const B: usize = BLOCKS.len();

/// Блок включён, если хоть одна его ручка не в положении по умолчанию
pub fn block_used(values: &[f32; N], b: usize) -> bool {
    BLOCKS[b].2.iter().any(|&i| values[i] != PARAMS[i].def)
}

// Пресеты: только параметры, которые отличаются от умолчания
pub const PRESETS: &[(&str, &[(usize, f32)])] = &[
    ("Чистый звук", &[]),
    ("Очень громко", &[(GAIN, 30.0), (DRIVE, 70.0), (OUT, 150.0)]),
    ("Писк на фоне", &[(WHINE, 25.0), (WHINE_F, 11000.0), (NOISE, 10.0)]),
    ("Эхо", &[(ECHO_MIX, 70.0), (ECHO_MS, 300.0), (ECHO_FB, 55.0)]),
    ("Тихий голос, громкий фон", &[(VOICE, 25.0), (PUMP, 32.0), (NOISE, 25.0), (HUM, 20.0)]),
    ("Дешёвая гарнитура", &[(LOWCUT, 500.0), (HIGHCUT, 3000.0), (GAIN, 12.0), (DRIVE, 40.0), (NOISE, 15.0), (BITS, 8.0)]),
    ("Плохая связь", &[(LOWCUT, 300.0), (HIGHCUT, 3400.0), (BITS, 6.0), (CRACKLE, 40.0), (DROPS, 40.0)]),
    ("Всё сразу", &[(VOICE, 60.0), (LOWCUT, 400.0), (HIGHCUT, 4000.0), (PUMP, 20.0), (NOISE, 30.0), (HUM, 25.0),
                    (WHINE, 20.0), (GAIN, 20.0), (DRIVE, 60.0), (BITS, 7.0), (ECHO_MIX, 40.0), (ECHO_FB, 40.0),
                    (CRACKLE, 30.0), (DROPS, 20.0), (OUT, 120.0)]),
];

pub fn defaults() -> [f32; N] {
    let mut v = [0.0; N];
    for i in 0..N {
        v[i] = PARAMS[i].def;
    }
    v
}

pub fn preset(i: usize) -> [f32; N] {
    let mut v = defaults();
    for &(k, x) in PRESETS[i].1 {
        v[k] = x;
    }
    v
}

/// Фильтр 2-го порядка (Баттерворт): срез низов или верхов
struct Biquad {
    b0: f32, b1: f32, b2: f32, a1: f32, a2: f32,
    z1: f32, z2: f32,
}

impl Biquad {
    fn new() -> Self {
        Biquad { b0: 1.0, b1: 0.0, b2: 0.0, a1: 0.0, a2: 0.0, z1: 0.0, z2: 0.0 }
    }

    /// Пересчёт коэффициентов. high = true: срез низов, false: срез верхов
    fn set(&mut self, high: bool, f: f32, sr: f32) {
        let w = 2.0 * std::f32::consts::PI * f / sr;
        let cs = w.cos();
        let alpha = w.sin() / (2.0 * 0.7071);
        let a0 = 1.0 + alpha;
        let (b0, b1, b2) = if high {
            ((1.0 + cs) / 2.0, -(1.0 + cs), (1.0 + cs) / 2.0)
        } else {
            ((1.0 - cs) / 2.0, 1.0 - cs, (1.0 - cs) / 2.0)
        };
        self.b0 = b0 / a0;
        self.b1 = b1 / a0;
        self.b2 = b2 / a0;
        self.a1 = -2.0 * cs / a0;
        self.a2 = (1.0 - alpha) / a0;
    }

    fn run(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

pub struct Effects {
    sr: f32,
    n: u64,              // счётчик отсчётов (для синусов)
    hp: Biquad,
    lp: Biquad,
    filt: (f32, f32),    // текущие частоты среза
    ms: f32,             // средний квадрат сигнала (для подтяжки фона)
    pump_gain: f32,      // текущее усиление подтяжки фона
    echo: Vec<f32>,      // кольцевой буфер эха на 2 с
    echo_pos: usize,
    drop_left: u32,      // сколько отсчётов ещё молчать при обрыве
    rng: u64,            // состояние генератора случайных чисел
}

impl Effects {
    pub fn new(sr: f32) -> Self {
        Effects {
            sr,
            n: 0,
            hp: Biquad::new(),
            lp: Biquad::new(),
            filt: (0.0, 0.0),
            ms: 0.0,
            pump_gain: 1.0,
            echo: vec![0.0; (sr * 2.0) as usize],
            echo_pos: 0,
            drop_left: 0,
            rng: 0x2545F4914F6CDD1D,
        }
    }

    /// Случайное число от 0 до 1 (генератор xorshift)
    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Случайное число с нормальным распределением (для белого шума)
    fn gauss(&mut self) -> f32 {
        let u1 = self.rand().max(1e-7);
        let u2 = self.rand();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f32::consts::PI * u2).cos()
    }

    pub fn process(&mut self, p: &[f32; N], x: f32) -> f32 {
        let sr = self.sr;
        let t = self.n as f64 / sr as f64; // время отсчёта, с
        self.n += 1;
        let tau = 0.01 * sr;               // 10 мс в отсчётах

        let mut x = x * p[VOICE] / 100.0;

        // Дешёвый микрофон: срезаем низы и верхи
        if (p[LOWCUT], p[HIGHCUT]) != self.filt {
            self.filt = (p[LOWCUT], p[HIGHCUT]);
            self.hp.set(true, p[LOWCUT], sr);
            self.lp.set(false, p[HIGHCUT].min(sr / 2.0 - 100.0), sr);
        }
        if p[LOWCUT] > 20.0 {
            x = self.hp.run(x);
        }
        if p[HIGHCUT] < 20000.0 {
            x = self.lp.run(x);
        }

        // Шипение и гул (до подтяжки фона, чтобы в паузах они тоже вылезали)
        if p[NOISE] > 0.0 {
            x += self.gauss() * 0.03 * p[NOISE] / 100.0;
        }
        if p[HUM] > 0.0 {
            let w = 2.0 * std::f64::consts::PI * 50.0 * t;
            let hum = w.sin() + 0.4 * (3.0 * w).sin();
            x += hum as f32 * 0.04 * p[HUM] / 100.0;
        }

        // Подтяжка фона: тихие места усиливаются сильнее, чем голос,
        // поэтому фон в паузах становится почти таким же громким, как речь
        if p[PUMP] > 0.0 {
            self.ms += (1.0 - (-1.0 / tau).exp()) * (x * x - self.ms);
            let rms = self.ms.sqrt() + 1e-6;
            let g = (0.15 / rms).min(10f32.powf(p[PUMP] / 20.0));
            self.pump_gain += (g - self.pump_gain) * (1.0 - 0.7f32.powf(1.0 / tau));
            x *= self.pump_gain;
        } else {
            self.pump_gain = 1.0;
        }

        // Усиление и перегруз
        x *= 10f32.powf(p[GAIN] / 20.0);
        if p[DRIVE] > 0.0 {
            let k = 1.0 + p[DRIVE] / 100.0 * 20.0;
            x = (k * x).tanh() / k.tanh() * 0.9;
        }

        // Разрядность: чем меньше бит, тем грубее звук
        if p[BITS] < 16.0 {
            let q = 2f32.powf(p[BITS] - 1.0);
            x = (x * q).round() / q;
        }

        // Писк
        if p[WHINE] > 0.0 {
            let s = (2.0 * std::f64::consts::PI * p[WHINE_F] as f64 * t).sin() as f32;
            x += s * 0.15 * p[WHINE] / 100.0;
        }

        // Эхо: задержка с обратной связью через кольцевой буфер
        let size = self.echo.len();
        let d = (p[ECHO_MS] / 1000.0 * sr) as usize;
        let delayed = self.echo[(self.echo_pos + size - d) % size];
        self.echo[self.echo_pos] = x + delayed * p[ECHO_FB] / 100.0;
        self.echo_pos = (self.echo_pos + 1) % size;
        x += delayed * p[ECHO_MIX] / 100.0;

        // Треск: редкие случайные щелчки
        if p[CRACKLE] > 0.0 && self.rand() < 0.002 * p[CRACKLE] / 100.0 {
            x += self.rand() * 1.6 - 0.8;
        }

        // Обрывы: иногда звук пропадает на 30-300 мс
        if self.drop_left > 0 {
            self.drop_left -= 1;
            x *= 0.02;
        } else if p[DROPS] > 0.0 && self.rand() < 0.02 * p[DROPS] / 100.0 / tau {
            self.drop_left = ((0.03 + self.rand() * 0.27) * sr) as u32;
        }

        (x * p[OUT] / 100.0).clamp(-1.0, 1.0)
    }
}

// Проверка уровней на искусственном "голосе": cargo test -- --nocapture
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels() {
        let sr = 48000.0;
        for (i, (name, _)) in PRESETS.iter().enumerate() {
            let p = preset(i);
            let mut fx = Effects::new(sr);
            let (mut sp, mut ns, mut pa, mut np, mut peak) = (0.0f64, 0, 0.0f64, 0, 0.0f32);
            for k in 0..(3 * 48000) {
                let t = k as f32 / sr;
                let on = t % 1.0 < 0.5; // слово 0,5 с, пауза 0,5 с
                let w = 2.0 * std::f32::consts::PI * 200.0 * t;
                let mut x = 0.002 * fx.gauss();
                if on {
                    x += 0.2 * (w.sin() + 0.5 * (2.0 * w).sin() + 0.3 * (4.0 * w).sin());
                }
                let y = fx.process(&p, x);
                assert!(y.is_finite());
                peak = peak.max(y.abs());
                if on { sp += (y * y) as f64; ns += 1; } else { pa += (y * y) as f64; np += 1; }
            }
            println!("{:28} речь RMS={:.3} пауза RMS={:.3} пик={:.2}",
                     name, (sp / ns as f64).sqrt(), (pa / np as f64).sqrt(), peak);
        }
    }
}
