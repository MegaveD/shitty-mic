// Оформление в "аппаратном" стиле: цвета, шрифт и свои элементы окна
// (лампочки, кнопки-клавиши, индикаторы уровня, ручки-крутилки)

use crate::effects::{Param, GAIN, PARAMS};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, RichText, Rounding, Sense, Shape, Stroke, Ui};

pub const BG: Color32 = Color32::from_rgb(13, 13, 13);        // фон окна
pub const FIELD: Color32 = Color32::from_rgb(20, 20, 20);     // фон кнопок и полей
pub const LINE: Color32 = Color32::from_rgb(34, 34, 34);      // разделители
pub const LINE2: Color32 = Color32::from_rgb(52, 52, 52);     // рамки
pub const TEXT: Color32 = Color32::from_rgb(200, 200, 200);
pub const BRIGHT: Color32 = Color32::from_rgb(240, 240, 240);
pub const DIM: Color32 = Color32::from_rgb(125, 125, 125);    // подписи
pub const ORANGE: Color32 = Color32::from_rgb(255, 140, 26);  // акцент
pub const ORANGE_BG: Color32 = Color32::from_rgb(40, 24, 8);  // фон нажатой кнопки
pub const AMBER: Color32 = Color32::from_rgb(232, 170, 70);   // индикатор: тихо
pub const RED: Color32 = Color32::from_rgb(255, 70, 40);      // индикатор: перегруз

/// Цвета, шрифт и отступы для всего окна
pub fn setup(ctx: &egui::Context) {
    let mut v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = FIELD;
    v.extreme_bg_color = FIELD;
    v.window_rounding = Rounding::ZERO;
    v.menu_rounding = Rounding::ZERO;
    v.window_stroke = Stroke::new(1.0_f32, LINE2);
    v.selection.bg_fill = ORANGE;
    v.selection.stroke = Stroke::new(1.0_f32, ORANGE);
    v.override_text_color = Some(TEXT);
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered,
              &mut v.widgets.active, &mut v.widgets.open] {
        w.rounding = Rounding::ZERO;
        w.bg_fill = FIELD;
        w.weak_bg_fill = FIELD;
        w.bg_stroke = Stroke::new(1.0_f32, LINE2);
        w.expansion = 0.0;
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, LINE);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, DIM);
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, ORANGE);
    v.widgets.open.bg_stroke = Stroke::new(1.0_f32, ORANGE);
    ctx.set_visuals(v);

    // Везде моноширинный шрифт
    let mut st = (*ctx.style()).clone();
    st.text_styles = [
        (egui::TextStyle::Heading, FontId::monospace(16.0)),
        (egui::TextStyle::Body, FontId::monospace(13.0)),
        (egui::TextStyle::Button, FontId::monospace(13.0)),
        (egui::TextStyle::Small, FontId::monospace(11.0)),
        (egui::TextStyle::Monospace, FontId::monospace(13.0)),
    ]
    .into();
    st.spacing.item_spacing = vec2(8.0, 8.0);
    st.spacing.button_padding = vec2(10.0, 6.0);
    st.spacing.interact_size.y = 26.0;
    st.spacing.scroll = egui::style::ScrollStyle::solid(); // полоса прокрутки не перекрывает текст
    ctx.set_style(st);

    // Масштаб 85 %: всё окно мельче (размер окна задан с учётом этого)
    ctx.set_zoom_factor(0.85);
}

/// Серая подпись
pub fn caption(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).color(DIM));
}

/// Заголовок раздела: слева название, справа пояснение
pub fn section(ui: &mut Ui, left: &str, right: &str) {
    ui.horizontal(|ui| {
        caption(ui, left);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| caption(ui, right));
    });
}

/// Тонкая линия-разделитель на всю ширину
pub fn divider(ui: &mut Ui) {
    ui.add_space(2.0);
    let r = ui.available_rect_before_wrap();
    ui.painter().hline(r.x_range(), r.top(), Stroke::new(1.0_f32, LINE));
    ui.add_space(8.0);
}

/// Рисует лампочку: горит оранжевым или тёмная
fn paint_lamp(p: &egui::Painter, c: egui::Pos2, on: bool, r: f32) {
    if on {
        p.circle_filled(c, r * 1.9, ORANGE.gamma_multiply(0.18));
        p.circle_filled(c, r, ORANGE);
        p.circle_filled(c, r * 0.4, Color32::from_rgb(255, 210, 160));
    } else {
        p.circle_filled(c, r * 0.55, Color32::from_gray(48));
    }
}

/// Лампочка, на которую можно нажать
pub fn lamp(ui: &mut Ui, on: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
    paint_lamp(ui.painter(), rect.center(), on, 6.0);
    resp
}

/// Кнопка-клавиша. on = нажата (оранжевая рамка)
pub fn button(ui: &mut Ui, text: &str, on: bool) -> egui::Response {
    let font = FontId::monospace(13.0);
    let w = ui.painter().layout_no_wrap(text.to_string(), font.clone(), TEXT).size().x;
    let (rect, resp) = ui.allocate_exact_size(vec2(w + 26.0, 32.0), Sense::click());
    let (fill, stroke, col) = if on {
        (ORANGE_BG, ORANGE, BRIGHT)
    } else if resp.hovered() {
        (FIELD, DIM, BRIGHT)
    } else {
        (FIELD, LINE2, TEXT)
    };
    let p = ui.painter();
    p.rect(rect, Rounding::ZERO, fill, Stroke::new(1.0_f32, stroke));
    p.text(rect.center(), Align2::CENTER_CENTER, text, font, col);
    resp
}

/// Выпадающий список устройств на всю ширину
pub fn combo(ui: &mut Ui, id: &str, value: &mut String, list: &[String]) {
    // Длинное имя обрезаем, чтобы список не растягивал окно
    let w = ui.available_width();
    let max_chars = ((w - 40.0) / 8.0).max(8.0) as usize;
    let mut shown: String = value.chars().take(max_chars).collect();
    if value.chars().count() > max_chars {
        shown.pop();
        shown.push('…');
    }
    egui::ComboBox::from_id_salt(id)
        .width(w)
        .selected_text(RichText::new(shown).color(BRIGHT))
        .show_ui(ui, |ui| {
            for name in list {
                ui.selectable_value(value, name.clone(), name);
            }
        });
}

/// Выпадающий список языков в углу окна
pub fn lang_combo(ui: &mut Ui, lang: &mut usize) {
    let names = ["English", "Русский"];
    egui::ComboBox::from_id_salt("lang")
        .width(100.0)
        .selected_text(RichText::new(names[*lang]).color(BRIGHT))
        .show_ui(ui, |ui| {
            for (i, name) in names.iter().enumerate() {
                ui.selectable_value(lang, i, *name);
            }
        });
}

// Индикатор уровня: 20 сегментов от -40 до +3 дБ
const SEGS: usize = 20;
const SEG_W: f32 = 15.0;
const LABEL_W: f32 = 64.0;

fn db_to_x(db: f32, left: f32) -> f32 {
    left + (db + 40.0) / 43.0 * SEGS as f32 * SEG_W
}

/// Строка индикатора: подпись, сегменты, число в дБ
pub fn meter(ui: &mut Ui, label: &str, db: f32, lang: usize) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(LABEL_W, 20.0), Sense::hover());
        ui.painter().text(r.left_center(), Align2::LEFT_CENTER, label, FontId::monospace(13.0), DIM);
        let (rect, _) = ui.allocate_exact_size(vec2(SEGS as f32 * SEG_W, 20.0), Sense::hover());
        for i in 0..SEGS {
            let th = -40.0 + 43.0 * i as f32 / SEGS as f32; // порог сегмента, дБ
            let col = if db <= th {
                Color32::from_gray(32)
            } else if th >= 0.0 {
                RED
            } else if th >= -12.0 {
                ORANGE
            } else {
                AMBER
            };
            let x = rect.left() + i as f32 * SEG_W;
            let seg = egui::Rect::from_min_size(pos2(x, rect.top()), vec2(SEG_W - 3.0, 20.0));
            ui.painter().rect_filled(seg, Rounding::ZERO, col);
        }
        let unit = PARAMS[GAIN].unit[lang]; // DB или ДБ
        let text = if db < -60.0 { format!("  -∞ {unit}") } else { format!("{db:>4.0} {unit}") };
        ui.label(RichText::new(text).color(TEXT));
    });
}

/// Шкала под индикаторами
pub fn scale(ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.allocate_exact_size(vec2(LABEL_W, 14.0), Sense::hover());
        let (rect, _) = ui.allocate_exact_size(vec2(SEGS as f32 * SEG_W, 14.0), Sense::hover());
        for (db, t) in [(-40.0, "-40"), (-20.0, "-20"), (-12.0, "-12"), (-6.0, "-6"), (0.0, "0"), (3.0, "+3")] {
            let x = db_to_x(db, rect.left()).min(rect.right() - 8.0);
            ui.painter().text(pos2(x, rect.center().y), Align2::CENTER_CENTER, t, FontId::monospace(11.0), DIM);
        }
    });
}

/// Блок цепочки эффектов. Возвращает (выбран, нажата лампочка)
pub fn block(ui: &mut Ui, title: &str, on: bool, selected: bool) -> (bool, bool) {
    let font = FontId::monospace(13.0);
    let w = ui.painter().layout_no_wrap(title.to_string(), font.clone(), TEXT).size().x;
    let (rect, resp) = ui.allocate_exact_size(vec2((w + 26.0).max(64.0), 62.0), Sense::click());
    let stroke = if selected { ORANGE } else if resp.hovered() { DIM } else { LINE2 };
    let fill = if selected { ORANGE_BG } else { FIELD };
    let p = ui.painter();
    p.rect(rect, Rounding::ZERO, fill, Stroke::new(1.0_f32, stroke));
    p.text(pos2(rect.center().x, rect.top() + 18.0), Align2::CENTER_CENTER, title,
           font, if selected { BRIGHT } else { TEXT });
    let lamp_c = pos2(rect.center().x, rect.top() + 43.0);
    paint_lamp(p, lamp_c, on, 6.0);

    if resp.clicked() {
        // Нажатие на лампочку включает/выключает блок, на остальное - выбирает его
        let on_lamp = resp.interact_pointer_pos().map(|m| m.distance(lamp_c) < 13.0).unwrap_or(false);
        return (!on_lamp, on_lamp);
    }
    (false, false)
}

/// Ручка-крутилка. Тянуть мышью вверх-вниз, двойной клик - сброс.
/// Возвращает true, если значение изменили
pub fn knob(ui: &mut Ui, v: &mut f32, p: &Param, active: bool, lang: usize) -> bool {
    let mut changed = false;
    ui.allocate_ui_with_layout(vec2(100.0, 118.0), egui::Layout::top_down(egui::Align::Center), |ui| {
        let (rect, resp) = ui.allocate_exact_size(vec2(64.0, 64.0), Sense::click_and_drag());
        let range = p.max - p.min;
        if resp.dragged() {
            let d = resp.drag_delta();
            *v = (*v + (d.x - d.y) * range / 250.0).clamp(p.min, p.max);
            changed = true;
        }
        if resp.double_clicked() {
            *v = p.def;
            changed = true;
        }
        if resp.hovered() || resp.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
        }

        let c = rect.center();
        let r = 24.0;
        let t = (*v - p.min) / range;
        // точка на окружности радиуса rad для доли шкалы k (от -135° до +135°)
        let at = |k: f32, rad: f32| {
            let a = (-135.0 + 270.0 * k).to_radians();
            c + vec2(a.sin(), -a.cos()) * rad
        };
        let arc = |k0: f32, k1: f32| -> Vec<egui::Pos2> {
            (0..=40).map(|i| at(k0 + (k1 - k0) * i as f32 / 40.0, r + 6.0)).collect()
        };
        let painter = ui.painter();
        painter.add(Shape::line(arc(0.0, 1.0), Stroke::new(2.0_f32, Color32::from_gray(40))));
        painter.add(Shape::line(arc(0.0, t), Stroke::new(2.0_f32, if active { ORANGE } else { DIM })));
        painter.circle(c, r, Color32::from_gray(10), Stroke::new(1.5_f32, if resp.hovered() { DIM } else { LINE2 }));
        painter.line_segment([at(t, r * 0.25), at(t, r * 0.85)], Stroke::new(3.0_f32, BRIGHT));

        ui.label(RichText::new(p.short[lang]).color(DIM));
        ui.label(RichText::new(format!("{:.0} {}", *v, p.unit[lang])).color(if active { BRIGHT } else { DIM }));
    });
    changed
}
