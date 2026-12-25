use crate::catalog::Catalog;
use crate::wizards::{finalize_kit, push_item, BomRow, Kit};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
pub struct SelReq {
    #[serde(default = "d_up_kind")]
    pub up_kind: String, // "mcb_b" | "mcb_c" | "mcb_d" | "mccb_tm" | "mccb_lsi"
    #[serde(default = "d_up_in")]
    pub up_in_a: f64,
    #[serde(default = "d_isd")]
    pub up_isd_mult: f64,
    #[serde(default = "d_tsd")]
    pub up_tsd_s: f64,
    #[serde(default = "d_dn_kind")]
    pub dn_kind: String, // "mcb_b" | "mcb_c" | "mcb_d"
    #[serde(default = "d_dn_in")]
    pub dn_in_a: f64,
    #[serde(default = "d_ik3")]
    pub ik3_ka: f64,
    #[serde(default = "d_ik1")]
    pub ik1_ka: f64,
    #[serde(default = "d_cs")]
    pub cable_cs: f64,
    #[serde(default = "d_mat")]
    pub cable_mat: String, // "cu_pvc" | "cu_xlpe" | "al_pvc"
}
fn d_up_kind() -> String { "mccb_lsi".into() }
fn d_up_in() -> f64 { 250.0 }
fn d_isd() -> f64 { 6.0 }
fn d_tsd() -> f64 { 0.2 }
fn d_dn_kind() -> String { "mcb_c".into() }
fn d_dn_in() -> f64 { 16.0 }
fn d_ik3() -> f64 { 3.5 }
fn d_ik1() -> f64 { 0.85 }
fn d_cs() -> f64 { 2.5 }
fn d_mat() -> String { "cu_pvc".into() }

#[derive(Debug, Clone, Serialize)]
pub struct SelResp {
    pub verdict: String, // "full" | "partial" | "none"
    pub verdict_title: String,
    pub verdict_detail: String,
    pub selectivity_limit_a: f64,
    pub up_mag_lo_a: f64,
    pub dn_mag_hi_a: f64,
    pub cable_k: f64,
    pub cable_t_at_ik3_s: f64,
    pub cable_thermal_ok: bool,
    pub ik1_trip_ok: bool,
    pub ik1_note: String,
    pub svg: String,
    pub kit: Kit,
}

#[derive(Debug, Clone)]
pub struct CurveModel {
    pub kind: String,
    pub in_a: f64,
    pub isd_mult: f64,
    pub tsd_s: f64,
}

impl CurveModel {
    /// Минимальное время срабатывания t_min(I), с (нижняя граница полосы ВТХ, горячее состояние)
    pub fn t_min(&self, i: f64) -> f64 {
        let m = i / self.in_a.max(1.0);
        match self.kind.as_str() {
            "mccb_lsi" => {
                if m >= 15.0 {
                    0.015
                } else if m >= self.isd_mult.max(2.0) * 0.9 {
                    (self.tsd_s * 0.85).max(0.04)
                } else if m <= 1.05 {
                    3600.0
                } else {
                    (28.0 / (m * m - 1.05 * 1.05)).clamp(self.tsd_s, 3600.0)
                }
            }
            "mccb_tm" => {
                if m >= 8.0 {
                    0.015
                } else if m <= 1.05 {
                    3600.0
                } else {
                    (40.0 / (m * m - 1.05 * 1.05)).clamp(0.02, 3600.0)
                }
            }
            _ => {
                let mag_lo = match self.kind.as_str() {
                    "mcb_b" => 3.0,
                    "mcb_d" => 10.0,
                    _ => 5.0,
                };
                if m >= mag_lo {
                    0.008
                } else if m <= 1.13 {
                    3600.0
                } else {
                    (16.0 / (m * m - 1.13 * 1.13)).clamp(0.02, 3600.0)
                }
            }
        }
    }

    /// Максимальное время срабатывания t_max(I), с (верхняя граница полосы ВТХ, холодное состояние)
    pub fn t_max(&self, i: f64) -> f64 {
        let m = i / self.in_a.max(1.0);
        match self.kind.as_str() {
            "mccb_lsi" => {
                if m >= 17.0 {
                    0.025
                } else if m >= self.isd_mult.max(2.0) * 1.1 {
                    (self.tsd_s * 1.15).max(0.06)
                } else if m <= 1.25 {
                    3600.0
                } else {
                    (85.0 / (m * m - 1.15 * 1.15)).clamp(self.tsd_s * 1.15, 3600.0)
                }
            }
            "mccb_tm" => {
                if m >= 12.0 {
                    0.025
                } else if m <= 1.30 {
                    3600.0
                } else {
                    (110.0 / (m * m - 1.20 * 1.20)).clamp(0.03, 3600.0)
                }
            }
            _ => {
                let mag_hi = match self.kind.as_str() {
                    "mcb_b" => 5.0,
                    "mcb_d" => 20.0,
                    _ => 10.0,
                };
                if m >= mag_hi {
                    0.015
                } else if m <= 1.45 {
                    3600.0
                } else {
                    (58.0 / (m * m - 1.30 * 1.30)).clamp(0.025, 3600.0)
                }
            }
        }
    }

    pub fn mag_lo(&self) -> f64 {
        let mult = match self.kind.as_str() {
            "mcb_b" => 3.0,
            "mcb_c" => 5.0,
            "mcb_d" => 10.0,
            "mccb_tm" => 8.0,
            "mccb_lsi" => 15.0,
            _ => 5.0,
        };
        self.in_a * mult
    }

    pub fn mag_hi(&self) -> f64 {
        let mult = match self.kind.as_str() {
            "mcb_b" => 5.0,
            "mcb_c" => 10.0,
            "mcb_d" => 20.0,
            "mccb_tm" => 12.0,
            "mccb_lsi" => 17.0,
            _ => 10.0,
        };
        self.in_a * mult
    }

    pub fn label(&self) -> String {
        match self.kind.as_str() {
            "mcb_b" => format!("MCB B{:.0}", self.in_a),
            "mcb_c" => format!("MCB C{:.0}", self.in_a),
            "mcb_d" => format!("MCB D{:.0}", self.in_a),
            "mccb_tm" => format!("MCCB TM {:.0} А", self.in_a),
            _ => format!("MCCB LSI {:.0} А (Isd={}In, tsd={}с)", self.in_a, self.isd_mult, self.tsd_s),
        }
    }
}

fn render_tcc_svg(
    up: &CurveModel,
    dn: &CurveModel,
    ik3_a: f64,
    ik1_a: f64,
    is_limit_a: f64,
    cable_k: f64,
    cable_cs: f64,
) -> String {
    let w = 880.0;
    let h = 480.0;
    let pl = 74.0;
    let pr = 34.0;
    let pt = 44.0;
    let pb = 62.0;
    let gw = w - pl - pr;
    let gh = h - pt - pb;

    // Log axes: I from 10 A (10^1) to 30000 A (10^4.477), t from 0.005 s (10^-2.3) to 1000 s (10^3)
    let log_i_min = 1.0_f64;
    let log_i_max = 4.5_f64;
    let log_t_min = -2.3_f64;
    let log_t_max = 3.0_f64;

    let x_of = |i: f64| -> f64 {
        let li = i.clamp(10.0, 31622.0).log10();
        pl + ((li - log_i_min) / (log_i_max - log_i_min)) * gw
    };
    let y_of = |t: f64| -> f64 {
        let lt = t.clamp(0.005, 1000.0).log10();
        pt + (1.0 - (lt - log_t_min) / (log_t_max - log_t_min)) * gh
    };

    let mut svg = String::with_capacity(14_000);
    svg.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w:.0} {h:.0}" width="100%" style="max-height:500px;background:#ffffff;border-radius:8px;font-family:Segoe UI,Arial,sans-serif">
        <rect x="0" y="0" width="{w:.0}" height="{h:.0}" fill="#ffffff"/>
        <rect x="{pl:.0}" y="{pt:.0}" width="{gw:.0}" height="{gh:.0}" fill="#f8fafc" stroke="#334155" stroke-width="1.4"/>
        <text x="{pl:.0}" y="26" font-size="14" font-weight="700" fill="#0f172a">Карта селективности (ВТХ IEC 60898 / 60947-2 + тепловая кривая кабеля I²t)</text>"##
    ));

    // Логарифмическая сетка по току I (А)
    for dec in 1..=4 {
        let base = 10.0_f64.powi(dec);
        for mult in 1..=9 {
            let val = base * (mult as f64);
            if val > 31622.0 { break; }
            let x = x_of(val);
            let major = mult == 1;
            svg.push_str(&format!(
                r##"<line x1="{x:.1}" y1="{pt:.0}" x2="{x:.1}" y2="{:.0}" stroke="{}" stroke-width="{}"/>"##,
                pt + gh,
                if major { "#cbd5e1" } else { "#e2e8f0" },
                if major { "1.0" } else { "0.55" }
            ));
            if major || mult == 2 || mult == 5 {
                let lbl = if val >= 1000.0 { format!("{:.0}к", val / 1000.0) } else { format!("{val:.0}") };
                svg.push_str(&format!(
                    r##"<text x="{x:.1}" y="{:.0}" text-anchor="middle" font-size="10" fill="#475569">{lbl}</text>"##,
                    pt + gh + 16.0
                ));
            }
        }
    }
    svg.push_str(&format!(
        r##"<text x="{:.0}" y="{:.0}" text-anchor="middle" font-size="11.5" font-weight="600" fill="#334155">Ток короткого замыкания / перегрузки I, А (лог. шкала)</text>"##,
        pl + gw / 2.0, h - 22.0
    ));

    // Логарифмическая сетка по времени t (с)
    for &(t, lbl) in &[(0.01, "0.01с"), (0.02, "0.02с"), (0.1, "0.1с"), (0.4, "0.4с"), (1.0, "1с"), (10.0, "10с"), (60.0, "1мин"), (100.0, "100с"), (1000.0, "1000с")] {
        let y = y_of(t);
        let is_ref = (t - 0.4).abs() < 0.01;
        svg.push_str(&format!(
            r##"<line x1="{pl:.0}" y1="{y:.1}" x2="{:.0}" y2="{y:.1}" stroke="{}" stroke-width="{}" {}/>
            <text x="{:.0}" y="{:.1}" text-anchor="end" font-size="10" fill="{}">{lbl}</text>"##,
            pl + gw,
            if is_ref { "#f59e0b" } else { "#cbd5e1" },
            if is_ref { "1.0" } else { "0.7" },
            if is_ref { "stroke-dasharray=\"5 3\"" } else { "" },
            pl - 8.0,
            y + 3.5,
            if is_ref { "#b45309" } else { "#475569" }
        ));
    }
    svg.push_str(&format!(
        r##"<text x="18" y="{:.0}" text-anchor="middle" font-size="11.5" font-weight="600" fill="#334155" transform="rotate(-90 18 {:.0})">Время отключения t, с</text>"##,
        pt + gh / 2.0, pt + gh / 2.0
    ));

    // Построение полигонов полос ВТХ (QF2 снизу — синий, QF1 сверху — фиолетово-синий/красный)
    let sample_n = 160usize;
    let build_band = |cm: &CurveModel, fill: &str, stroke: &str| -> String {
        let mut upper = Vec::with_capacity(sample_n);
        let mut lower = Vec::with_capacity(sample_n);
        for s in 0..=sample_n {
            let li = log_i_min + (log_i_max - log_i_min) * (s as f64) / (sample_n as f64);
            let i = 10.0_f64.powf(li);
            if i < cm.in_a * 1.04 { continue; }
            let t_hi = cm.t_max(i).min(1000.0);
            let t_lo = cm.t_min(i).min(1000.0);
            upper.push(format!("{:.1},{:.1}", x_of(i), y_of(t_hi)));
            lower.push(format!("{:.1},{:.1}", x_of(i), y_of(t_lo)));
        }
        if upper.is_empty() { return String::new(); }
        let mut pts = upper;
        lower.reverse();
        pts.extend(lower);
        format!(
            r##"<polygon points="{}" fill="{fill}" fill-opacity="0.34" stroke="{stroke}" stroke-width="1.6"/>"##,
            pts.join(" ")
        )
    };

    svg.push_str(&build_band(dn, "#3b82f6", "#1d4ed8"));
    svg.push_str(&build_band(up, "#dc2626", "#991b1b"));

    // Тепловая кривая кабеля t = (k*S / I)^2
    let mut cpts = Vec::new();
    for s in 0..=100 {
        let li = log_i_min + (log_i_max - log_i_min) * (s as f64) / 100.0;
        let i = 10.0_f64.powf(li);
        let tc = ((cable_k * cable_cs) / i).powi(2);
        if (0.005..=1000.0).contains(&tc) {
            cpts.push(format!("{:.1},{:.1}", x_of(i), y_of(tc)));
        }
    }
    if cpts.len() >= 2 {
        svg.push_str(&format!(
            r##"<polyline points="{}" fill="none" stroke="#ea580c" stroke-width="2.2" stroke-dasharray="8 4"/>"##,
            cpts.join(" ")
        ));
    }

    // Вертикальные линии Iк1, Iк3 и предела селективности Is
    let markers: &[(f64, &str, &str, f64)] = &[
        (ik1_a, "#0284c7", "Iк1", pt + 16.0),
        (ik3_a, "#b91c1c", "Iк3", pt + 32.0),
        (is_limit_a, "#059669", "Is (селект.)", pt + 48.0),
    ];
    for &(val, col, lbl, ty) in markers {
        if val >= 10.0 && val <= 31622.0 {
            let x = x_of(val);
            let txt = if val >= 1000.0 { format!("{lbl} = {:.2} кА", val / 1000.0) } else { format!("{lbl} = {:.0} А", val) };
            let anchor = if x > pl + gw - 115.0 { "end" } else { "start" };
            let dx = if anchor == "end" { -6.0 } else { 6.0 };
            svg.push_str(&format!(
                r##"<line x1="{x:.1}" y1="{pt:.0}" x2="{x:.1}" y2="{:.0}" stroke="{col}" stroke-width="1.6" stroke-dasharray="5 3"/>
                <text x="{:.1}" y="{ty:.0}" text-anchor="{anchor}" font-size="10.5" font-weight="700" fill="{col}">{txt}</text>"##,
                pt + gh, x + dx
            ));
        }
    }

    // Легенда в правом нижнем углу поля графика
    svg.push_str(&format!(
        r##"<rect x="{:.0}" y="{:.0}" width="295" height="68" rx="4" fill="#ffffff" fill-opacity="0.93" stroke="#cbd5e1"/>
        <rect x="{:.0}" y="{:.0}" width="14" height="10" fill="#3b82f6" fill-opacity="0.45" stroke="#1d4ed8"/>
        <text x="{:.0}" y="{:.0}" font-size="10.5" fill="#0f172a">QF2 (нижест.): {}</text>
        <rect x="{:.0}" y="{:.0}" width="14" height="10" fill="#dc2626" fill-opacity="0.45" stroke="#991b1b"/>
        <text x="{:.0}" y="{:.0}" font-size="10.5" fill="#0f172a">QF1 (вышест.): {}</text>
        <line x1="{:.0}" y1="{:.0}" x2="{:.0}" y2="{:.0}" stroke="#ea580c" stroke-width="2.2" stroke-dasharray="6 3"/>
        <text x="{:.0}" y="{:.0}" font-size="10.5" fill="#0f172a">Кабель {:.1} мм² (k={cable_k:.0}, I²t)</text>"##,
        pl + 12.0, pt + gh - 78.0,
        pl + 22.0, pt + gh - 66.0,
        pl + 42.0, pt + gh - 57.0, dn.label(),
        pl + 22.0, pt + gh - 46.0,
        pl + 42.0, pt + gh - 37.0, up.label(),
        pl + 22.0, pt + gh - 21.0, pl + 36.0, pt + gh - 21.0,
        pl + 42.0, pt + gh - 17.0, cable_cs
    ));

    svg.push_str("</svg>");
    svg
}

pub fn calc_selectivity(cat: &Catalog, req: &SelReq) -> SelResp {
    let up = CurveModel {
        kind: req.up_kind.clone(),
        in_a: req.up_in_a.clamp(10.0, 2500.0),
        isd_mult: req.up_isd_mult.clamp(2.0, 12.0),
        tsd_s: req.up_tsd_s.clamp(0.05, 0.5),
    };
    let dn = CurveModel {
        kind: req.dn_kind.clone(),
        in_a: req.dn_in_a.clamp(6.0, 125.0),
        isd_mult: 10.0,
        tsd_s: 0.02,
    };

    let ik3_a = (req.ik3_ka.clamp(0.2, 50.0)) * 1000.0;
    let ik1_a = (req.ik1_ka.clamp(0.05, 25.0)) * 1000.0;
    let cable_cs = req.cable_cs.clamp(1.0, 240.0);
    let cable_k = match req.cable_mat.as_str() {
        "cu_xlpe" => 143.0,
        "al_pvc" => 76.0,
        _ => 115.0,
    };

    // Поиск предела селективности Is: макс. ток, при котором t_min(QF1) > t_max(QF2) * 1.15
    let mut is_limit_a = 0.0_f64;
    let mut had_overlap_early = false;
    let start_i = (dn.in_a * 1.5).max(10.0);
    for step in 0..=400 {
        let li = start_i.log10() + ((30000.0_f64).log10() - start_i.log10()) * (step as f64) / 400.0;
        let i = 10.0_f64.powf(li);
        let t_up_lo = up.t_min(i);
        let t_dn_hi = dn.t_max(i);
        if t_up_lo <= t_dn_hi * 1.05 {
            if is_limit_a < 1.0 {
                had_overlap_early = true;
            }
            break;
        }
        is_limit_a = i;
    }
    if up.in_a <= dn.in_a * 1.25 {
        is_limit_a = 0.0;
        had_overlap_early = true;
    }
    is_limit_a = is_limit_a.round();

    let (verdict, verdict_title, verdict_detail) = if !had_overlap_early && is_limit_a >= ik3_a {
        (
            "full".to_string(),
            "Полная селективность".to_string(),
            format!(
                "ВТХ аппаратов не пересекаются во всём диапазоне до Iк3 = {:.2} кА (предел селективности Is = {:.2} кА). При КЗ на отходящей линии отключится только QF2.",
                ik3_a / 1000.0,
                is_limit_a / 1000.0
            ),
        )
    } else if !had_overlap_early && is_limit_a >= dn.mag_hi() {
        (
            "partial".to_string(),
            format!("Частичная селективность до {:.2} кА", is_limit_a / 1000.0),
            format!(
                "При токах КЗ выше {:.2} кА (а расчётный Iк3 = {:.2} кА) возможен одновременный вылет QF1 и QF2. Для полной селективности примените вводной MCCB с электронным расцепителем LSI (tsd ≥ 0.1 с) или увеличьте ступень In.",
                is_limit_a / 1000.0,
                ik3_a / 1000.0
            ),
        )
    } else {
        (
            "none".to_string(),
            "Неселективная пара (перехлёст ВТХ)".to_string(),
            "Полосы срабатывания QF1 и QF2 перекрываются. Увеличьте номинал вышестоящего QF1 (минимум на 2 ступени) либо перейдите на MCCB с уставкой Isd/tsd.".into(),
        )
    };

    // Проверка термической стойкости кабеля при Iк3 (с учётом токоограничения 3-го класса МЭК 60898-1 для MCB: t_eff ≈ 5 мс)
    // и срабатывания QF2 при 1Ф КЗ Iк1 (ПУЭ-7 п. 1.7.79: t <= 0.4 с)
    let cable_t_at_ik3_s = (((cable_k * cable_cs / ik3_a).powi(2)) * 1000.0).round() / 1000.0;
    let t_dn_ik3 = dn.t_max(ik3_a);
    let t_eff_clear = if dn.kind.starts_with("mcb") && ik3_a >= dn.mag_hi() * 2.0 {
        0.005
    } else {
        t_dn_ik3
    };
    let cable_thermal_ok = cable_t_at_ik3_s >= t_eff_clear;
    let t_dn_ik1 = dn.t_max(ik1_a);
    let ik1_trip_ok = t_dn_ik1 <= 0.4;
    let ik1_note = if ik1_trip_ok {
        format!("ПУЭ-7 п. 1.7.79 выполнен: при Iк1 = {:.0} А автомат QF2 отключится за {:.3} с (≤ 0.4 с).", ik1_a, t_dn_ik1)
    } else {
        format!("НАРУШЕНИЕ ПУЭ-7 п. 1.7.79: Iк1 = {:.0} А ниже порога ЭМР QF2 ({:.0} А), tоткл = {:.1} с > 0.4 с! Перейдите на кривую B или увеличьте сечение кабеля.", ik1_a, dn.mag_hi(), t_dn_ik1)
    };

    let svg = render_tcc_svg(&up, &dn, ik3_a, ik1_a, is_limit_a, cable_k, cable_cs);

    // Подбор реальной пары аппаратов QF1 + QF2 из каталога
    let mut bom: Vec<BomRow> = Vec::new();
    let up_cats: &[&str] = if up.kind.starts_with("mccb") {
        &["mccb", "k_power", "kn_pwr", "hy_pwr"]
    } else {
        &["mcb", "k_din", "i_modul", "sd_break"]
    };
    let is_real_cb = |x: &crate::models::Item| -> bool {
        let nl = x.n.to_lowercase();
        !nl.contains("привод")
            && !nl.contains("контакт дополн")
            && !nl.contains("вспомогат")
            && !nl.contains("рукоят")
            && !nl.contains("катуш")
            && !nl.contains("переходн")
            && !nl.contains("крышк")
            && (nl.contains("выключатель") || nl.contains("автомат") || nl.contains("ва50") || nl.contains("ва57") || nl.contains("optimat") || nl.contains("hgm") || nl.contains("dpx") || nl.contains("tmax"))
    };
    if let Some(q1) = cat
        .items
        .iter()
        .filter(|x| up_cats.contains(&x.c.as_str()) && x.p.is_some() && is_real_cb(x))
        .filter(|x| x.attr_f64("cur").map(|c| c >= up.in_a * 0.95 && c <= up.in_a * 1.3).unwrap_or(false))
        .filter(|x| {
            if up.kind == "mccb_lsi" {
                let nl = x.n.to_lowercase();
                nl.contains(" мп") || nl.contains("мрт") || nl.contains("lsi") || nl.contains("электрон") || x.attr_str("trip").as_deref() == Some("МП") || x.attr_str("trip").as_deref() == Some("ЭР")
            } else {
                true
            }
        })
        .min_by(|a, b| a.p.unwrap_or(1e9).total_cmp(&b.p.unwrap_or(1e9)))
        .or_else(|| {
            cat.items
                .iter()
                .filter(|x| up_cats.contains(&x.c.as_str()) && x.p.is_some() && is_real_cb(x))
                .filter(|x| x.attr_f64("cur").map(|c| c >= up.in_a * 0.95 && c <= up.in_a * 1.35).unwrap_or(false))
                .min_by(|a, b| a.p.unwrap_or(1e9).total_cmp(&b.p.unwrap_or(1e9)))
        })
    {
        push_item(&mut bom, q1, 1, &format!("Вышестоящий QF1 ({})", up.label()));
    }
    let dn_curve = match dn.kind.as_str() { "mcb_b" => "B", "mcb_d" => "D", _ => "C" };
    if let Some(q2) = cat
        .items
        .iter()
        .filter(|x| matches!(x.c.as_str(), "mcb" | "k_din" | "i_modul" | "sd_break") && x.p.is_some() && is_real_cb(x))
        .filter(|x| x.attr_f64("cur").map(|c| (c - dn.in_a).abs() < 0.5).unwrap_or(false))
        .filter(|x| x.attr_str("curve").as_deref() == Some(dn_curve))
        .min_by(|a, b| a.p.unwrap_or(1e9).total_cmp(&b.p.unwrap_or(1e9)))
    {
        push_item(&mut bom, q2, 1, &format!("Нижестоящий QF2 ({})", dn.label()));
    }

    let kit = finalize_kit(
        "sel_pair",
        "k",
        "power",
        &format!("Пара аппаратов: {} → {}", up.label(), dn.label()),
        &verdict_title,
        bom,
        vec![verdict_detail.clone(), ik1_note.clone()],
        None,
    );

    SelResp {
        verdict,
        verdict_title,
        verdict_detail,
        selectivity_limit_a: is_limit_a,
        up_mag_lo_a: up.mag_lo(),
        dn_mag_hi_a: dn.mag_hi(),
        cable_k,
        cable_t_at_ik3_s,
        cable_thermal_ok,
        ik1_trip_ok,
        ik1_note,
        svg,
        kit,
    }
}
