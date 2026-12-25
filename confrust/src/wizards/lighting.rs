use crate::catalog::Catalog;
use crate::wizards::{finalize_kit, push_item, BomRow, Kit};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
pub struct LightReq {
    #[serde(default = "d_room")]
    pub room_type: String, // "workshop" | "office" | "warehouse" | "switchgear" | "garage"
    #[serde(default = "d_len")]
    pub length_m: f64,
    #[serde(default = "d_wid")]
    pub width_m: f64,
    #[serde(default = "d_h")]
    pub mount_h_m: f64,
    #[serde(default = "d_wh")]
    pub work_h_m: f64,
    #[serde(default = "d_lux")]
    pub target_lux: f64,
    #[serde(default = "d_refl")]
    pub refl: String, // "70_50_20" | "50_30_10" | "30_10_10"
    #[serde(default = "d_kz")]
    pub kz: f64,
    #[serde(default = "d_fix")]
    pub fixture_kind: String, // "arctic50" | "arctic36" | "office36" | "insel70" | "insel120"
}
fn d_room() -> String { "workshop".into() }
fn d_len() -> f64 { 18.0 }
fn d_wid() -> f64 { 12.0 }
fn d_h() -> f64 { 4.2 }
fn d_wh() -> f64 { 0.8 }
fn d_lux() -> f64 { 300.0 }
fn d_refl() -> String { "50_30_10".into() }
fn d_kz() -> f64 { 1.3 }
fn d_fix() -> String { "arctic50".into() }

#[derive(Debug, Clone, Serialize)]
pub struct LightResp {
    pub area_m2: f64,
    pub room_index: f64,
    pub util_factor: f64,
    pub rows: u32,
    pub cols: u32,
    pub total_fixtures: u32,
    pub actual_lux: f64,
    pub total_power_w: f64,
    pub specific_w_m2: f64,
    pub rec_cb_groups: u32,
    pub svg: String,
    pub kits: Vec<Kit>,
}

fn util_factor_sp52(idx: f64, refl: &str) -> f64 {
    // Таблица коэффициентов использования светового потока η (СП 52.13330, кривая Д косинусная)
    let pts: &[(f64, f64)] = match refl {
        "70_50_20" => &[(0.5, 0.36), (0.8, 0.48), (1.0, 0.54), (1.5, 0.63), (2.0, 0.69), (3.0, 0.76), (5.0, 0.82)],
        "30_10_10" => &[(0.5, 0.24), (0.8, 0.34), (1.0, 0.40), (1.5, 0.49), (2.0, 0.55), (3.0, 0.63), (5.0, 0.70)],
        _ => &[(0.5, 0.30), (0.8, 0.41), (1.0, 0.47), (1.5, 0.56), (2.0, 0.62), (3.0, 0.70), (5.0, 0.76)],
    };
    if idx <= pts[0].0 { return pts[0].1; }
    for w in pts.windows(2) {
        if idx <= w[1].0 {
            let t = (idx - w[0].0) / (w[1].0 - w[0].0);
            return w[0].1 + t * (w[1].1 - w[0].1);
        }
    }
    pts[pts.len() - 1].1
}

fn render_light_svg(len_m: f64, wid_m: f64, rows: u32, cols: u32, room_lbl: &str, fix_lbl: &str, actual_lux: f64) -> String {
    let w = 860.0;
    let h = 420.0;
    let pad_l = 66.0;
    let pad_r = 40.0;
    let pad_t = 52.0;
    let pad_b = 52.0;
    let avail_w = w - pad_l - pad_r;
    let avail_h = h - pad_t - pad_b;
    let sc = (avail_w / len_m.max(1.0)).min(avail_h / wid_m.max(1.0));
    let rw = len_m * sc;
    let rh = wid_m * sc;
    let ox = pad_l + (avail_w - rw) / 2.0;
    let oy = pad_t + (avail_h - rh) / 2.0;

    let step_x = len_m / (cols.max(1) as f64);
    let step_y = wid_m / (rows.max(1) as f64);

    let mut svg = String::with_capacity(8192);
    svg.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w:.0} {h:.0}" width="100%" style="max-height:430px;background:#ffffff;border-radius:8px;font-family:Segoe UI,Arial,sans-serif">
        <rect x="0" y="0" width="{w:.0}" height="{h:.0}" fill="#ffffff"/>
        <text x="20" y="26" font-size="13.5" font-weight="700" fill="#0f172a">{room_lbl}: план светильников ({rows}×{cols} = {} шт.) · Eфакт ≈ {actual_lux:.0} лк</text>
        <text x="{:.0}" y="26" text-anchor="end" font-size="11" fill="#475569">СП 52.13330 · Шаг {step_x:.2} × {step_y:.2} м</text>
        <rect x="{ox:.1}" y="{oy:.1}" width="{rw:.1}" height="{rh:.1}" fill="#f8fafc" stroke="#1e293b" stroke-width="2.2"/>"##,
        rows * cols, w - 20.0
    ));

    // Размерные линии помещения
    svg.push_str(&format!(
        r##"<line x1="{ox:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#334155" stroke-width="1.2"/>
        <text x="{:.1}" y="{:.1}" text-anchor="middle" font-size="11.5" font-weight="700" fill="#0f172a">Длина {len_m:.1} м</text>
        <line x1="{:.1}" y1="{oy:.1}" x2="{:.1}" y2="{:.1}" stroke="#334155" stroke-width="1.2"/>
        <text x="{:.1}" y="{:.1}" text-anchor="middle" font-size="11.5" font-weight="700" fill="#0f172a" transform="rotate(-90 {:.1} {:.1})">Ширина {wid_m:.1} м</text>"##,
        oy - 10.0, ox + rw, oy - 10.0,
        ox + rw / 2.0, oy - 14.0,
        ox - 12.0, ox - 12.0, oy + rh,
        ox - 20.0, oy + rh / 2.0, ox - 20.0, oy + rh / 2.0
    ));

    // Магистральные линии по рядам + светильники с координатами
    for r in 0..rows {
        let ym = step_y * (r as f64 + 0.5);
        let py = oy + ym * sc;
        svg.push_str(&format!(
            r##"<line x1="{:.1}" y1="{py:.1}" x2="{:.1}" y2="{py:.1}" stroke="#cbd5e1" stroke-width="1.2" stroke-dasharray="5 3"/>"##,
            ox + 10.0, ox + rw - 10.0
        ));
        for c in 0..cols {
            let xm = step_x * (c as f64 + 0.5);
            let px = ox + xm * sc;
            let fw = (step_x * sc * 0.42).clamp(16.0, 44.0);
            let fh = 10.0;
            svg.push_str(&format!(
                r##"<ellipse cx="{px:.1}" cy="{py:.1}" rx="{:.1}" ry="{:.1}" fill="#fef08a" fill-opacity="0.28"/>
                <rect x="{:.1}" y="{:.1}" width="{fw:.1}" height="{fh:.1}" rx="2" fill="#facc15" stroke="#a16207" stroke-width="1.4"/>"##,
                (step_x * sc * 0.46).min(62.0), (step_y * sc * 0.46).min(48.0),
                px - fw / 2.0, py - fh / 2.0
            ));
            if rows * cols <= 36 {
                svg.push_str(&format!(
                    r##"<text x="{px:.1}" y="{:.1}" text-anchor="middle" font-size="8.5" fill="#475569">({xm:.1}; {ym:.1})</text>"##,
                    py + fh / 2.0 + 10.0
                ));
            }
        }
    }

    svg.push_str(&format!(
        r##"<text x="20" y="{:.1}" font-size="10.5" fill="#475569">Светильник: {fix_lbl} · Отступ от стен: X={:.2} м, Y={:.2} м · Центры (м)</text></svg>"##,
        oy + rh + 24.0, step_x / 2.0, step_y / 2.0
    ));
    svg
}

pub fn calc_lighting(cat: &Catalog, req: &LightReq) -> LightResp {
    let len_m = req.length_m.clamp(2.0, 120.0);
    let wid_m = req.width_m.clamp(2.0, 80.0);
    let h_calc = (req.mount_h_m.clamp(2.2, 18.0) - req.work_h_m.clamp(0.0, 1.5)).max(1.2);
    let target_lux = req.target_lux.clamp(30.0, 1500.0);
    let kz = req.kz.clamp(1.1, 1.8);
    let z_unif = 1.1; // коэффициент неравномерности СП 52.13330

    let (fix_sku, fix_lbl, fix_lm, fix_w) = match req.fixture_kind.as_str() {
        "arctic36" => ("1088000050", "ARCTIC.OPL ECO LED 1200 (36Вт, 4400 лм, IP65)", 4400.0, 36.0),
        "office36" => ("1027000200", "OPL/R 418 595×595 (36Вт, 3600 лм, IP20)", 3600.0, 36.0),
        "insel70" => ("1334000440", "INSEL LB/S LED 70 Ex (70Вт, 9100 лм, IP66)", 9100.0, 70.0),
        "insel120" => ("1334000580", "INSEL LED Ex 120W (120Вт, 15600 лм, IP66)", 15600.0, 120.0),
        _ => ("1070000010", "ARCTIC LED 1200 50W (50Вт, 5800 лм, IP65)", 5800.0, 50.0),
    };

    let area_m2 = len_m * wid_m;
    let room_index = area_m2 / (h_calc * (len_m + wid_m));
    let util = util_factor_sp52(room_index, &req.refl);

    // N = (E * S * Kz * z) / (F * eta)
    let n_raw = (target_lux * area_m2 * kz * z_unif) / (fix_lm * util);
    let n_min = n_raw.ceil().max(1.0) as u32;

    // Оптимальная прямоугольная сетка rows × cols, близкая к соотношению сторон помещения
    let ratio = len_m / wid_m;
    let mut best_rows = 1u32;
    let mut best_cols = n_min;
    let mut best_err = f64::MAX;
    for r in 1..=((n_min as f64).sqrt().ceil() as u32 + 2) {
        let c = ((n_min as f64) / (r as f64)).ceil().max(1.0) as u32;
        let tot = r * c;
        let grid_ratio = (c as f64) / (r as f64);
        let over = ((tot - n_min) as f64) / (n_min as f64);
        let err = (grid_ratio / ratio).ln().abs() + over * 1.6;
        if err < best_err {
            best_err = err;
            best_rows = r;
            best_cols = c;
        }
    }
    let total_fixtures = best_rows * best_cols;
    let actual_lux = (total_fixtures as f64) * fix_lm * util / (area_m2 * kz * z_unif);
    let total_power_w = (total_fixtures as f64) * fix_w;
    let specific_w_m2 = total_power_w / area_m2;
    let rec_cb_groups = ((total_power_w / 1500.0).ceil() as u32).max(1);

    let room_lbl = match req.room_type.as_str() {
        "office" => "Офис",
        "warehouse" => "Склад",
        "switchgear" => "Электрощитовая",
        "garage" => "Гараж / паркинг",
        _ => "Производственный цех",
    };
    let svg = render_light_svg(len_m, wid_m, best_rows, best_cols, room_lbl, fix_lbl, actual_lux);

    // 2 готовых комплекта: Световые Технологии (РФ) + Альтернатива IEK/LED
    let mut kits = Vec::new();
    let mut bom_sv: Vec<BomRow> = Vec::new();
    if let Some(fx) = cat.find_bs("sv", fix_sku) {
        push_item(&mut bom_sv, fx, total_fixtures, &format!("Светильники {best_rows}×{best_cols} ({actual_lux:.0} лк)"));
    }
    if let Some(cb) = cat.items.iter().find(|x| x.b == "i" && matches!(x.c.as_str(), "mcb" | "i_modul") && x.attr_str("poles").as_deref() == Some("1P") && x.attr_f64("cur") == Some(10.0) && x.p.is_some()) {
        push_item(&mut bom_sv, cb, rec_cb_groups, "Автоматы групп освещения 1P C10");
    }
    let cable_m = ((len_m * (best_rows as f64) + wid_m * 2.0) * 1.15).ceil() as u32;
    if let Some(cbl) = cat.cat_slice("c_power").iter().map(|&i| &cat.items[i]).find(|x| x.attr_f64("cs") == Some(1.5) && x.attr_f64("cores") == Some(3.0)) {
        push_item(&mut bom_sv, cbl, cable_m.max(15), "Кабель групповой сети 3×1.5 мм² (м)");
    }
    if !bom_sv.is_empty() {
        kits.push(finalize_kit(
            "light_sv",
            "sv",
            "light",
            "Световые Технологии (РФ) · Полный комплект освещения",
            format!("{total_fixtures} шт. · {:.0} Вт · Eфакт = {actual_lux:.0} лк", total_power_w),
            bom_sv,
            vec![format!("Индекс помещения i={room_index:.2}, η={util:.2}, удельная мощность {specific_w_m2:.1} Вт/м².")],
            None,
        ));
    }

    let mut bom_iek: Vec<BomRow> = Vec::new();
    let is_room_lum = |x: &&crate::models::Item| -> bool {
        let nl = x.n.to_lowercase();
        let bad = ["щитов", "магнит", "переносн", "прожектор", "лампа", "лента", "кронштейн",
            "рассеивател", "датчик", "выключател", "аварий", "знак", " 5вт", "5вт ", " 3вт", " 8вт", " 10вт", "патрон", "блок"];
        x.p.is_some()
            && nl.contains("светильник")
            && !bad.iter().any(|b| nl.contains(b))
            && (nl.contains("дсп") || nl.contains("дпо") || nl.contains("дво") || nl.contains("лсп")
                || nl.contains("36вт") || nl.contains("40вт") || nl.contains("45вт") || nl.contains("50вт") || nl.contains("ip65"))
    };
    let alt_fx = cat
        .cat_slice("i_light")
        .iter()
        .map(|&i| &cat.items[i])
        .find(|x| x.b == "i" && is_room_lum(x))
        .or_else(|| cat.cat_slice("i_light").iter().map(|&i| &cat.items[i]).find(|x| is_room_lum(x)))
        .or_else(|| cat.find_bs("sv", if fix_sku == "1088000050" { "1070000010" } else { "1088000050" }));
    let alt_brand = alt_fx.map(|x| x.b.as_str()).unwrap_or("i");
    let alt_title = if alt_brand == "i" {
        "IEK Lighting · Бюджетный комплект освещения"
    } else {
        "Эконом-вариант · ARCTIC ECO LED (РФ)"
    };
    if let Some(fx) = alt_fx {
        push_item(&mut bom_iek, fx, total_fixtures, "Светильники LED (альтернатива)");
    }
    if let Some(cb) = cat.items.iter().find(|x| x.b == "i" && matches!(x.c.as_str(), "mcb" | "i_modul") && x.attr_str("poles").as_deref() == Some("1P") && x.attr_f64("cur") == Some(10.0) && x.p.is_some()) {
        push_item(&mut bom_iek, cb, rec_cb_groups, "Автоматы групп освещения 1P C10");
    }
    if !bom_iek.is_empty() {
        kits.push(finalize_kit(
            "light_iek",
            alt_brand,
            "light",
            alt_title,
            format!("{total_fixtures} шт. · {rec_cb_groups} групп освещения"),
            bom_iek,
            vec!["Проверьте соответствие светового потока (лм) и степени защиты IP выбранного аналога условиям помещения.".into()],
            None,
        ));
    }

    LightResp {
        area_m2: (area_m2 * 10.0).round() / 10.0,
        room_index: (room_index * 100.0).round() / 100.0,
        util_factor: (util * 100.0).round() / 100.0,
        rows: best_rows,
        cols: best_cols,
        total_fixtures,
        actual_lux: actual_lux.round(),
        total_power_w: total_power_w.round(),
        specific_w_m2: (specific_w_m2 * 10.0).round() / 10.0,
        rec_cb_groups,
        svg,
        kits,
    }
}
