// shitty-mic (плохой микрофон): берёт звук с настоящего микрофона, портит его эффектами
// и отправляет в виртуальный кабель VB-Cable. В игре выбирается микрофон
// "CABLE Output", а в Discord остаётся обычный микрофон без эффектов.

// Без чёрного окна консоли в готовом exe
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod effects;
mod ui;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, SizedSample};
use eframe::egui::{self, RichText};
use effects::*;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

const NAME: &str = "shitty-mic";
const FILE: &str = "настройки.txt";

// Язык интерфейса: номер надписи в паре [английский, русский]
const EN: usize = 0;
const RU: usize = 1;

// Функция Windows: язык системы
#[link(name = "kernel32")]
extern "system" {
    fn GetUserDefaultUILanguage() -> u16;
}

/// Язык при первом запуске: русский в русской Windows, иначе английский
fn system_lang() -> usize {
    // младшие 10 бит - код языка, 0x19 - русский
    if unsafe { GetUserDefaultUILanguage() } & 0x3FF == 0x19 { RU } else { EN }
}

// Очередь отсчётов между микрофоном и выходом
type Queue = Arc<Mutex<VecDeque<f32>>>;

/// Данные, общие для окна и звуковых потоков
struct Shared {
    params: Mutex<[f32; N]>,
    enabled: AtomicBool,
    monitor: AtomicBool,
    level_in: AtomicU32,  // пиковый уровень входа (число f32, записанное битами)
    level_out: AtomicU32, // пиковый уровень выхода
}

struct App {
    lang: usize, // EN или RU
    shared: Arc<Shared>,
    values: [f32; N],
    block_on: [bool; B], // какие блоки цепочки включены
    selected: usize,     // блок, ручки которого показаны внизу
    enabled: bool,
    monitor: bool,
    ins: Vec<String>,
    outs: Vec<String>,
    mic: String,
    cable: String,
    mon_dev: String,
    preset: Option<usize>,
    streams: Vec<cpal::Stream>,
    status: String,
}

/// Список имён устройств ввода или вывода
fn device_names(input: bool) -> Vec<String> {
    let host = cpal::default_host();
    let list = if input { host.input_devices() } else { host.output_devices() };
    match list {
        Ok(devs) => devs.filter_map(|d| d.name().ok()).collect(),
        Err(_) => Vec::new(),
    }
}

/// Поиск устройства по имени
fn find_device(host: &cpal::Host, name: &str, input: bool, lang: usize) -> Result<cpal::Device, String> {
    let list = if input { host.input_devices() } else { host.output_devices() };
    list.map_err(|e| e.to_string())?
        .find(|d| d.name().map(|n| n == name).unwrap_or(false))
        .ok_or(format!("{} «{name}»", ["device not found:", "не найдено устройство"][lang]))
}

/// Добавляет отсчёты в очередь, лишнее (старше 80 мс) выбрасывает
fn push(q: &Queue, data: &[f32], max: usize) {
    let mut q = q.lock().unwrap();
    q.extend(data);
    if q.len() > max {
        let extra = q.len() - max;
        q.drain(..extra);
    }
}

/// Запоминает пиковый уровень с плавным спадом
fn store_level(a: &AtomicU32, peak: f32) {
    let old = f32::from_bits(a.load(Relaxed));
    a.store((old * 0.9).max(peak).to_bits(), Relaxed);
}

/// Уровень в децибелах
fn to_db(a: &AtomicU32) -> f32 {
    20.0 * f32::from_bits(a.load(Relaxed)).max(1e-5).log10()
}

/// Поток с микрофона: обработка эффектами и отправка в очереди
fn build_input<T>(dev: &cpal::Device, cfg: &cpal::StreamConfig, shared: Arc<Shared>,
                  cable: Queue, mon: Queue) -> Result<cpal::Stream, String>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let ch = cfg.channels as usize;
    let sr = cfg.sample_rate.0 as f32;
    let max = (sr * 0.08) as usize;
    let mut fx = Effects::new(sr);
    dev.build_input_stream(
        cfg,
        move |data: &[T], _: &cpal::InputCallbackInfo| {
            let p = *shared.params.lock().unwrap();
            let on = shared.enabled.load(Relaxed);
            let mut out = Vec::with_capacity(data.len() / ch);
            let (mut peak_in, mut peak_out) = (0.0f32, 0.0f32);
            for frame in data.chunks(ch) {
                let x = f32::from_sample(frame[0]); // берём первый канал
                let y = if on { fx.process(&p, x) } else { x } * TRIM;
                peak_in = peak_in.max(x.abs());
                peak_out = peak_out.max(y.abs());
                out.push(y);
            }
            push(&cable, &out, max);
            if shared.monitor.load(Relaxed) {
                push(&mon, &out, max);
            }
            store_level(&shared.level_in, peak_in);
            store_level(&shared.level_out, peak_out);
        },
        |e| eprintln!("Ошибка микрофона: {e}"),
        None,
    )
    .map_err(|e| e.to_string())
}

/// Поток на выход: берёт отсчёты из очереди. Если частота дискретизации
/// выхода другая, промежуточные значения считаются линейной интерполяцией
fn build_output<T>(dev: &cpal::Device, cfg: &cpal::StreamConfig, in_sr: f32,
                   q: Queue) -> Result<cpal::Stream, String>
where
    T: SizedSample + FromSample<f32>,
{
    let ch = cfg.channels as usize;
    let ratio = in_sr as f64 / cfg.sample_rate.0 as f64;
    let (mut phase, mut prev, mut cur) = (0.0f64, 0.0f32, 0.0f32);
    dev.build_output_stream(
        cfg,
        move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
            let mut q = q.lock().unwrap();
            for frame in data.chunks_mut(ch) {
                phase += ratio;
                while phase >= 1.0 {
                    prev = cur;
                    cur = q.pop_front().unwrap_or(0.0);
                    phase -= 1.0;
                }
                let s = prev + (cur - prev) * phase as f32;
                for c in frame.iter_mut() {
                    *c = T::from_sample(s);
                }
            }
        },
        |e| eprintln!("Ошибка выхода: {e}"),
        None,
    )
    .map_err(|e| e.to_string())
}

fn bad_format(f: SampleFormat, lang: usize) -> String {
    format!("{} {f:?}", ["unsupported audio format:", "не поддерживается формат звука"][lang])
}

fn make_output(dev: &cpal::Device, in_sr: f32, q: Queue, lang: usize) -> Result<cpal::Stream, String> {
    let cfg = dev.default_output_config().map_err(|e| e.to_string())?;
    match cfg.sample_format() {
        SampleFormat::F32 => build_output::<f32>(dev, &cfg.config(), in_sr, q),
        SampleFormat::I16 => build_output::<i16>(dev, &cfg.config(), in_sr, q),
        SampleFormat::U16 => build_output::<u16>(dev, &cfg.config(), in_sr, q),
        f => Err(bad_format(f, lang)),
    }
}

impl App {
    fn new() -> Self {
        let host = cpal::default_host();
        let ins = device_names(true);
        let outs = device_names(false);
        let def_in = host.default_input_device().and_then(|d| d.name().ok()).unwrap_or_default();
        let def_out = host.default_output_device().and_then(|d| d.name().ok()).unwrap_or_default();
        let cable = outs.iter().find(|n| n.contains("CABLE Input")).cloned().unwrap_or_default();
        let mut app = App {
            lang: system_lang(),
            shared: Arc::new(Shared {
                params: Mutex::new(defaults()),
                enabled: AtomicBool::new(true),
                monitor: AtomicBool::new(false),
                level_in: AtomicU32::new(0),
                level_out: AtomicU32::new(0),
            }),
            values: defaults(),
            block_on: [false; B],
            selected: 0,
            enabled: true,
            monitor: false,
            ins,
            outs,
            mic: def_in,
            cable,
            mon_dev: def_out,
            preset: None,
            streams: Vec::new(),
            status: String::new(),
        };
        app.load_settings();
        app
    }

    fn start(&mut self) -> Result<(), String> {
        let l = self.lang;
        if self.cable.is_empty() {
            return Err(["CABLE Input not found. Install VB-Audio Virtual Cable",
                        "не найден выход CABLE Input. Установи VB-Audio Virtual Cable"][l].to_string());
        }
        let host = cpal::default_host();
        let mic = find_device(&host, &self.mic, true, l)?;
        let cable = find_device(&host, &self.cable, false, l)?;
        let mon = find_device(&host, &self.mon_dev, false, l)?;

        let cfg = mic.default_input_config().map_err(|e| e.to_string())?;
        let sr = cfg.sample_rate().0 as f32;
        let q_cable: Queue = Arc::new(Mutex::new(VecDeque::new()));
        let q_mon: Queue = Arc::new(Mutex::new(VecDeque::new()));
        let sh = self.shared.clone();
        let input = match cfg.sample_format() {
            SampleFormat::F32 => build_input::<f32>(&mic, &cfg.config(), sh, q_cable.clone(), q_mon.clone()),
            SampleFormat::I16 => build_input::<i16>(&mic, &cfg.config(), sh, q_cable.clone(), q_mon.clone()),
            SampleFormat::U16 => build_input::<u16>(&mic, &cfg.config(), sh, q_cable.clone(), q_mon.clone()),
            f => Err(bad_format(f, l)),
        }?;
        let streams = vec![input, make_output(&cable, sr, q_cable, l)?, make_output(&mon, sr, q_mon, l)?];
        for s in &streams {
            s.play().map_err(|e| e.to_string())?;
        }
        self.streams = streams;
        Ok(())
    }

    /// Запуск или остановка звука
    fn toggle_run(&mut self) {
        if !self.streams.is_empty() {
            self.streams.clear(); // потоки останавливаются при удалении
            return;
        }
        match self.start() {
            Ok(()) => self.status.clear(),
            Err(e) => {
                self.streams.clear();
                self.status = format!("{}: {e}", ["Error", "Ошибка"][self.lang]);
            }
        }
    }

    fn apply_preset(&mut self, i: usize) {
        self.preset = Some(i);
        self.values = preset(i);
        for b in 0..B {
            self.block_on[b] = block_used(&self.values, b);
        }
    }

    /// Значения для звукового потока: у выключенных блоков ручки по умолчанию
    fn effective(&self) -> [f32; N] {
        let mut p = self.values;
        for b in 0..B {
            if !self.block_on[b] {
                for &i in BLOCKS[b].2 {
                    p[i] = PARAMS[i].def;
                }
            }
        }
        p
    }

    /// Читает настройки.txt: строки вида ключ=значение
    fn load_settings(&mut self) {
        let Ok(text) = std::fs::read_to_string(FILE) else { return };
        let mut blocks = Vec::new();
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            if let Some(i) = PARAMS.iter().position(|p| p.key == k) {
                if let Ok(x) = v.parse::<f32>() {
                    self.values[i] = x.clamp(PARAMS[i].min, PARAMS[i].max);
                }
            } else if let Some(b) = BLOCKS.iter().position(|bl| format!("on_{}", bl.0) == k) {
                blocks.push((b, v == "1"));
            } else if k == "lang" {
                self.lang = if v == "ru" { RU } else { EN };
            } else if k == "mic" && self.ins.iter().any(|n| n == v) {
                self.mic = v.to_string();
            } else if k == "monitor" && self.outs.iter().any(|n| n == v) {
                self.mon_dev = v.to_string();
            }
        }
        for b in 0..B {
            self.block_on[b] = block_used(&self.values, b);
        }
        for (b, on) in blocks {
            self.block_on[b] = on;
        }
    }

    fn save_settings(&self) {
        let mut text = String::new();
        for i in 0..N {
            text += &format!("{}={}\n", PARAMS[i].key, self.values[i]);
        }
        for b in 0..B {
            text += &format!("on_{}={}\n", BLOCKS[b].0, self.block_on[b] as u8);
        }
        text += &format!("lang={}\n", ["en", "ru"][self.lang]);
        text += &format!("mic={}\nmonitor={}\n", self.mic, self.mon_dev);
        let _ = std::fs::write(FILE, text);
    }

    /// Всё содержимое окна сверху вниз
    fn draw(&mut self, ui: &mut egui::Ui) {
        let running = !self.streams.is_empty();
        let l = self.lang;

        // Шапка: лампочка работы, название, текущий микрофон, выбор языка
        ui.horizontal(|ui| {
            if ui::lamp(ui, running).clicked() {
                self.toggle_run();
            }
            ui.label(RichText::new(NAME.to_uppercase()).color(ui::BRIGHT).size(16.0));
            // Справа оставляем 130 точек под список языков. Он рисуется после имени
            // микрофона, иначе надпись накрывает его и нажатия не проходят
            let right = egui::Layout::right_to_left(egui::Align::Center);
            let size = egui::vec2(ui.available_width() - 130.0, 26.0);
            ui.allocate_ui_with_layout(size, right, |ui| {
                ui.add(egui::Label::new(RichText::new(self.mic.to_uppercase()).color(ui::DIM)).truncate().selectable(false));
            });
            ui.with_layout(right, |ui| ui::lang_combo(ui, &mut self.lang));
        });
        ui::divider(ui);

        // Устройства
        ui::caption(ui, ["INPUT / VIRTUAL OUTPUT", "ВХОД / ВИРТУАЛЬНЫЙ ВЫХОД"][l]);
        egui::Grid::new("devices").num_columns(2).spacing([14.0, 8.0]).show(ui, |ui| {
            ui::caption(ui, ["INPUT", "ВХОД"][l]);
            ui::combo(ui, "mic", &mut self.mic, &self.ins);
            ui.end_row();
            ui::caption(ui, ["OUTPUT", "ВЫХОД"][l]);
            ui::combo(ui, "cable", &mut self.cable, &self.outs);
            ui.end_row();
            ui::caption(ui, ["MONITOR", "МОНИТОР"][l]);
            ui::combo(ui, "mon", &mut self.mon_dev, &self.outs);
            ui.end_row();
        });
        ui::divider(ui);

        // Индикаторы уровня
        ui::meter(ui, ["INPUT", "ВХОД"][l], to_db(&self.shared.level_in), l);
        ui::meter(ui, ["OUTPUT", "ВЫХОД"][l], to_db(&self.shared.level_out), l);
        ui::scale(ui);
        ui::divider(ui);

        // Управление и общая громкость
        ui.horizontal(|ui| {
            if ui::button(ui, if running { ["STOP", "СТОП"][l] } else { ["START", "ЗАПУСК"][l] }, running).clicked() {
                self.toggle_run();
            }
            if ui::button(ui, ["BYPASS", "БЕЗ ЭФФЕКТОВ"][l], !self.enabled).clicked() {
                self.enabled = !self.enabled;
            }
            if ui::button(ui, ["MONITOR", "МОНИТОР"][l], self.monitor).clicked() {
                self.monitor = !self.monitor;
            }
        });
        ui.horizontal(|ui| {
            ui::caption(ui, ["VOLUME", "ГРОМКОСТЬ"][l]);
            let out = self.values[OUT];
            let text = if out < 1.0 { ["   OFF", "  ВЫКЛ"][l].to_string() } else { format!("{:+5.1} {}", 20.0 * (out / 100.0).log10(), PARAMS[GAIN].unit[l]) };
            ui.label(RichText::new(text).color(ui::BRIGHT));
            ui.spacing_mut().slider_width = ui.available_width() - 8.0;
            ui.add(egui::Slider::new(&mut self.values[OUT], 0.0..=200.0).show_value(false).trailing_fill(true));
        });
        ui::divider(ui);

        // Пресеты
        ui::section(ui, ["PRESETS", "ПРЕСЕТЫ"][l], ["SET ALL PARAMETERS AT ONCE", "ЗАДАЮТ ВСЕ ПАРАМЕТРЫ СРАЗУ"][l]);
        ui.horizontal_wrapped(|ui| {
            for (i, (name, _)) in PRESETS.iter().enumerate() {
                if ui::button(ui, &name[l].to_uppercase(), self.preset == Some(i)).clicked() {
                    self.apply_preset(i);
                }
            }
        });
        ui::divider(ui);

        // Цепочка эффектов
        let count = self.block_on.iter().filter(|&&b| b).count();
        ui::section(ui, ["EFFECT CHAIN", "ЦЕПОЧКА ЭФФЕКТОВ"][l], &format!("{}: {count}", ["ENABLED", "ВКЛЮЧЕНО"][l]));
        ui.horizontal_wrapped(|ui| {
            for b in 0..B {
                let (select, toggle) = ui::block(ui, BLOCKS[b].1[l], self.block_on[b], self.selected == b);
                if select {
                    self.selected = b;
                }
                if toggle {
                    self.block_on[b] = !self.block_on[b];
                    self.preset = None;
                }
            }
        });
        ui::divider(ui);

        // Ручки выбранного блока
        let b = self.selected;
        ui.horizontal(|ui| {
            ui.label(RichText::new(BLOCKS[b].1[l]).color(ui::BRIGHT).size(16.0));
            if ui::lamp(ui, self.block_on[b]).clicked() {
                self.block_on[b] = !self.block_on[b];
                self.preset = None;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui::button(ui, ">", false).clicked() {
                    self.selected = (b + 1) % B;
                }
                if ui::button(ui, "<", false).clicked() {
                    self.selected = (b + B - 1) % B;
                }
            });
        });
        ui.add_space(6.0);
        let ids = BLOCKS[b].2;
        ui.horizontal(|ui| {
            let total = ids.len() as f32 * 108.0;
            ui.add_space(((ui.available_width() - total) / 2.0).max(0.0));
            for &i in ids {
                if ui::knob(ui, &mut self.values[i], &PARAMS[i], self.block_on[b], l) {
                    self.block_on[b] = true; // повернул ручку - блок включается
                    self.preset = None;
                }
            }
        });
        ui::caption(ui, ["KNOBS: DRAG UP OR DOWN, DOUBLE-CLICK TO RESET", "РУЧКИ: ТЯНИ МЫШЬЮ ВВЕРХ-ВНИЗ, ДВОЙНОЙ КЛИК - СБРОС"][l]);

        if !self.status.is_empty() {
            ui::divider(ui);
            ui.label(RichText::new(self.status.to_uppercase()).color(ui::RED));
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let frame = egui::Frame::none().fill(ui::BG).inner_margin(16.0);
        egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                ui.set_max_width(ui.available_width());
                self.draw(ui);
            });
        });

        // Передаём значения звуковому потоку
        *self.shared.params.lock().unwrap() = self.effective();
        self.shared.enabled.store(self.enabled, Relaxed);
        self.shared.monitor.store(self.monitor, Relaxed);
        ctx.request_repaint_after(std::time::Duration::from_millis(40));
    }
}

// При закрытии окна сохраняем настройки
impl Drop for App {
    fn drop(&mut self) {
        self.save_settings();
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(NAME)
            .with_inner_size([620.0, 715.0]),
        centered: true, // окно по центру экрана
        ..Default::default()
    };
    eframe::run_native(NAME, options, Box::new(|cc| {
        ui::setup(&cc.egui_ctx);
        Ok(Box::new(App::new()))
    }))
}
