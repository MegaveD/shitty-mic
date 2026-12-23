// Эффекты "плохого микрофона". Звук обрабатывается по одному отсчёту.

pub const N: usize = 19;

// Общее понижение громкости на выходе: 0.708 = -3 дБ, действует в любом режиме
pub const TRIM: f32 = 0.708;

// Надпись на двух языках: [английский, русский]. Номер языка: 0 или 1
pub type Text = [&'static str; 2];

pub struct Param {
    pub key: &'static str,   // имя в настройки.txt
    pub short: Text,         // подпись под ручкой
    pub unit: Text,          // единица измерения
    pub min: f32,
    pub max: f32,
    pub def: f32,
}

const fn p(key: &'static str, short: Text, unit: Text, min: f32, max: f32, def: f32) -> Param {
    Param { key, short, unit, min, max, def }
}

// Параметры: ключ, подпись [англ., рус.], единица, минимум, максимум, по умолчанию
pub const PARAMS: [Param; N] = [
    p("voice", ["VOICE", "ГОЛОС"], ["%", "%"], 0.0, 200.0, 100.0),
    p("lowcut", ["LOW CUT", "СРЕЗ НИЗА"], ["HZ", "ГЦ"], 20.0, 1500.0, 20.0),
    p("highcut", ["HIGH CUT", "СРЕЗ ВЕРХА"], ["HZ", "ГЦ"], 800.0, 20000.0, 20000.0),
    p("pump", ["NOISE PUMP", "ПОДТЯЖКА"], ["DB", "ДБ"], 0.0, 40.0, 0.0),
    p("noise", ["HISS", "ШИПЕНИЕ"], ["%", "%"], 0.0, 100.0, 0.0),
    p("hum", ["50 HZ HUM", "ГУЛ 50 ГЦ"], ["%", "%"], 0.0, 100.0, 0.0),
    p("whine", ["WHINE", "ПИСК"], ["%", "%"], 0.0, 100.0, 0.0),
    p("whine_f", ["FREQUENCY", "ЧАСТОТА"], ["HZ", "ГЦ"], 1000.0, 16000.0, 9000.0),
    p("gain", ["GAIN", "УСИЛЕНИЕ"], ["DB", "ДБ"], 0.0, 40.0, 0.0),
    p("drive", ["DRIVE", "ПЕРЕГРУЗ"], ["%", "%"], 0.0, 100.0, 0.0),
    p("bits", ["BIT DEPTH", "РАЗРЯДНОСТЬ"], ["BIT", "БИТ"], 2.0, 16.0, 16.0),
    p("out", ["VOLUME", "ГРОМКОСТЬ"], ["%", "%"], 0.0, 200.0, 100.0),
    p("echo_mix", ["LEVEL", "УРОВЕНЬ"], ["%", "%"], 0.0, 100.0, 0.0),
    p("echo_ms", ["DELAY", "ЗАДЕРЖКА"], ["MS", "МС"], 30.0, 1000.0, 250.0),
    p("echo_fb", ["REPEATS", "ПОВТОРЫ"], ["%", "%"], 0.0, 90.0, 40.0),
    p("rustle", ["RUSTLE", "ШУРШАНИЕ"], ["%", "%"], 0.0, 100.0, 0.0),
    p("drops", ["DROPOUTS", "ОБРЫВЫ"], ["%", "%"], 0.0, 100.0, 0.0),
    p("geiger", ["VOLUME", "ГРОМКОСТЬ"], ["%", "%"], 0.0, 100.0, 0.0),
    p("geiger_rate", ["CLICKS", "ЩЕЛЧКОВ"], ["/S", "/С"], 1.0, 200.0, 8.0),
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
pub const RUSTLE: usize = 15;
pub const DROPS: usize = 16;
pub const GEIGER: usize = 17;
pub const GEIGER_RATE: usize = 18;

// Блоки цепочки эффектов: ключ, название, какие ручки в блоке
pub const BLOCKS: [(&str, Text, &[usize]); 9] = [
    ("filter", ["FILTER", "ФИЛЬТР"], &[LOWCUT, HIGHCUT]),
    ("voice", ["VOICE", "ГОЛОС"], &[VOICE, PUMP]),
    ("noise", ["NOISE", "ШУМ"], &[NOISE, HUM]),
    ("whine", ["WHINE", "ПИСК"], &[WHINE, WHINE_F]),
    ("geiger", ["GEIGER", "ГЕЙГЕР"], &[GEIGER, GEIGER_RATE]),
    ("drive", ["DRIVE", "ПЕРЕГРУЗ"], &[GAIN, DRIVE]),
    ("bits", ["BITS", "БИТЫ"], &[BITS]),
    ("echo", ["ECHO", "ЭХО"], &[ECHO_MIX, ECHO_MS, ECHO_FB]),
    ("link", ["LINK", "СВЯЗЬ"], &[RUSTLE, DROPS]),
];
pub const B: usize = BLOCKS.len();

/// Блок включён, если хоть одна его ручка не в положении по умолчанию
pub fn block_used(values: &[f32; N], b: usize) -> bool {
    BLOCKS[b].2.iter().any(|&i| values[i] != PARAMS[i].def)
}

// Пресеты: только параметры, которые отличаются от умолчания
pub const PRESETS: &[(Text, &[(usize, f32)])] = &[
    (["Clean", "Чистый звук"], &[]),
    (["Very loud", "Очень громко"], &[(GAIN, 30.0), (DRIVE, 70.0), (OUT, 150.0)]),
    (["Background whine", "Писк на фоне"], &[(WHINE, 25.0), (WHINE_F, 11000.0), (NOISE, 10.0)]),
    (["Echo", "Эхо"], &[(ECHO_MIX, 70.0), (ECHO_MS, 300.0), (ECHO_FB, 55.0)]),
    (["Quiet voice, loud noise", "Тихий голос, громкий фон"], &[(VOICE, 25.0), (PUMP, 32.0), (NOISE, 25.0), (HUM, 20.0)]),
    (["Cheap headset", "Дешёвая гарнитура"], &[(LOWCUT, 500.0), (HIGHCUT, 3000.0), (GAIN, 12.0), (DRIVE, 40.0), (NOISE, 15.0), (BITS, 8.0)]),
    (["Bad connection", "Плохая связь"], &[(LOWCUT, 300.0), (HIGHCUT, 3400.0), (BITS, 6.0), (RUSTLE, 40.0), (DROPS, 40.0)]),
    // Все эффекты понемногу: каждый не больше 10 %. Перегруз сам по себе
    // усиливает звук, поэтому общая громкость убавлена
    (["Everything", "Всё сразу"], &[(LOWCUT, 400.0), (HIGHCUT, 4000.0), (PUMP, 4.0), (NOISE, 10.0), (HUM, 10.0),
                    (WHINE, 10.0), (GEIGER, 10.0), (DRIVE, 10.0), (BITS, 10.0), (ECHO_MIX, 10.0), (ECHO_FB, 10.0),
                    (RUSTLE, 10.0), (DROPS, 10.0), (OUT, 50.0)]),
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
    click_n: u32,        // номер отсчёта внутри щелчка счётчика Гейгера
    click_on: bool,      // идёт ли сейчас щелчок
    click_lp: f32,       // шум щелчка после фильтра (убирает высокие частоты)
    voice_env: f32,      // огибающая голоса: насколько громко сейчас говорят
    rustle_hp: Biquad,   // полоса шуршания: срез низов 700 Гц
    rustle_lp: Biquad,   // и срез верхов 5000 Гц
    grain: f32,          // текущая "крупинка" шуршания (от 0 до 1)
    grain_left: u32,     // сколько отсчётов ещё держать эту крупинку
    rng: u64,            // состояние генератора случайных чисел
}

impl Effects {
    pub fn new(sr: f32) -> Self {
        let mut fx = Effects {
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
            click_n: 0,
            click_on: false,
            click_lp: 0.0,
            voice_env: 0.0,
            rustle_hp: Biquad::new(),
            rustle_lp: Biquad::new(),
            grain: 0.0,
            grain_left: 0,
            rng: 0x2545F4914F6CDD1D,
        };
        fx.rustle_hp.set(true, 700.0, sr);
        fx.rustle_lp.set(false, 5000.0, sr);
        fx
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

        // Шуршание от голоса: шум в полосе 700-5000 Гц звучит только пока
        // говорят (умножается на огибающую голоса) и рвётся на мелкие
        // "крупинки" по 2-15 мс, поэтому получается шуршание, а не шипение
        if p[RUSTLE] > 0.0 {
            let a = x.abs();
            let time = if a > self.voice_env { 0.005 } else { 0.03 }; // нарастает за 5 мс, спадает за 30 мс
            self.voice_env += (1.0 - (-1.0 / (time * sr)).exp()) * (a - self.voice_env);
            if self.grain_left == 0 {
                let r = self.rand();
                self.grain = r * r; // чаще тихие крупинки, иногда громкие
                self.grain_left = ((0.002 + self.rand() * 0.013) * sr) as u32;
            }
            self.grain_left -= 1;
            let g = self.gauss();
            let n = self.rustle_lp.run(self.rustle_hp.run(g));
            x += n * self.grain * self.voice_env * 3.0 * p[RUSTLE] / 100.0;
        }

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

        // Счётчик Гейгера: короткие щелчки через случайные промежутки,
        // в среднем GEIGER_RATE щелчков в секунду (как распад атомов)
        if p[GEIGER] > 0.0 {
            if self.rand() < p[GEIGER_RATE] / sr {
                self.click_on = true;
                self.click_n = 0;
            }
            if self.click_on {
                let tc = self.click_n as f32 / sr;            // время от начала щелчка, с
                let env = (-tc / 0.0012).exp();                // затухание за ~1 мс
                // Глухой щелчок: низкий тон 1000 Гц и шум без высоких частот
                let tone = (2.0 * std::f32::consts::PI * 1000.0 * tc).sin();
                let n = self.rand() * 2.0 - 1.0;
                self.click_lp += (1.0 - (-2.0 * std::f32::consts::PI * 1500.0 / sr).exp()) * (n - self.click_lp);
                let s = 0.7 * tone + 1.2 * self.click_lp;
                x += s * env * 0.8 * p[GEIGER] / 100.0;
                self.click_n += 1;
                if tc > 0.01 {
                    self.click_on = false;
                }
            }
        }

        // Эхо: задержка с обратной связью через кольцевой буфер
        let size = self.echo.len();
        let d = (p[ECHO_MS] / 1000.0 * sr) as usize;
        let delayed = self.echo[(self.echo_pos + size - d) % size];
        self.echo[self.echo_pos] = x + delayed * p[ECHO_FB] / 100.0;
        self.echo_pos = (self.echo_pos + 1) % size;
        x += delayed * p[ECHO_MIX] / 100.0;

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
        let mut clean = 0.0; // громкость речи в пресете "Чистый звук"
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
                let y = fx.process(&p, x) * TRIM;
                assert!(y.is_finite());
                peak = peak.max(y.abs());
                if on { sp += (y * y) as f64; ns += 1; } else { pa += (y * y) as f64; np += 1; }
            }
            let (speech, pause) = ((sp / ns as f64).sqrt(), (pa / np as f64).sqrt());
            println!("{:28} речь RMS={speech:.3} пауза RMS={pause:.3} пик={peak:.2}", name[1]);
            assert!(peak <= TRIM);
            if i == 0 {
                clean = speech;
            }
            if name[1] == "Всё сразу" {
                assert!(speech <= clean); // не громче чистого голоса
            }
        }
    }

    // Счётчик Гейгера: при 20 щелчках в секунду за 20 с должно быть около 400
    #[test]
    fn geiger() {
        let sr = 48000.0;
        let mut p = defaults();
        p[GEIGER] = 100.0;
        p[GEIGER_RATE] = 20.0;
        let mut fx = Effects::new(sr);
        let (mut clicks, mut peak) = (0, 0.0f32);
        for _ in 0..(20 * 48000) {
            let y = fx.process(&p, 0.0);
            peak = peak.max(y.abs());
            if fx.click_on && fx.click_n == 1 {
                clicks += 1; // щелчок только что начался
            }
        }
        println!("Гейгер: щелчков за 20 с = {clicks}, пик = {peak:.2}");
        assert!((340..460).contains(&clicks));
        assert!(peak > 0.3);
    }

    // Шуршание: должно быть слышно, пока говорят, и почти пропадать в паузах
    #[test]
    fn rustle() {
        let sr = 48000.0;
        let mut p = defaults();
        p[RUSTLE] = 100.0;
        let mut fx = Effects::new(sr);
        let (mut sp, mut ns, mut pa, mut np) = (0.0f64, 0, 0.0f64, 0);
        for k in 0..(4 * 48000) {
            let t = k as f32 / sr;
            let on = t % 1.0 < 0.5;
            let w = 2.0 * std::f32::consts::PI * 200.0 * t;
            let x = if on { 0.2 * (w.sin() + 0.5 * (2.0 * w).sin()) } else { 0.001 * fx.gauss() };
            let r = fx.process(&p, x) - x; // добавленное шуршание
            // первые 100 мс после конца слова не считаем: там огибающая спадает
            if on { sp += (r * r) as f64; ns += 1; } else if t % 1.0 > 0.6 { pa += (r * r) as f64; np += 1; }
        }
        let (rs, rp) = ((sp / ns as f64).sqrt(), (pa / np as f64).sqrt());
        println!("Шуршание: при речи RMS={rs:.4}, в паузе RMS={rp:.5}");
        assert!(rs > 0.03 && rp < rs / 20.0);
    }
}
