use crate::catalog::Catalog;
use crate::models::Item;
use crate::wizards::{finalize_kit, push_item, BomRow, Kit};
use serde::{Deserialize, Serialize};

fn d_mode() -> String { "ups_online".into() }
fn d_phases() -> String { "1P".into() }
fn d_load_w() -> f64 { 1500.0 }
fn d_cos() -> f64 { 0.85 }
fn d_surge() -> f64 { 1.25 }
fn d_auton() -> f64 { 30.0 }
fn d_res() -> f64 { 25.0 }
fn d_true() -> bool { true }

#[derive(Debug, Clone, Deserialize)]
pub struct UpsReq {
    #[serde(default = "d_mode")]
    pub mode: String, // "ups_online" | "ups_line" | "stab"
    #[serde(default = "d_phases")]
    pub phases: String, // "1P" | "3P"
    #[serde(default = "d_load_w")]
    pub load_w: f64,
    #[serde(default = "d_cos")]
    pub cos_phi: f64,
    #[serde(default = "d_surge")]
    pub surge_k: f64,
    #[serde(default = "d_auton")]
    pub autonomy_min: f64,
    #[serde(default = "d_res")]
    pub reserve_pct: f64,
    #[serde(default)]
    pub dc_bus_v: u32, // 0 = auto, or 24/36/48/72/96/192
    #[serde(default)]
    pub redundancy_n1: bool,
    #[serde(default = "d_true")]
    pub add_bypass: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct AutonomyPoint {
    pub load_pct: u32,
    pub load_w: f64,
    pub minutes: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpsResp {
    pub mode: String,
    pub mode_label: String,
    pub phases: String,
    pub load_w: f64,
    pub s_calc_kva: f64,
    pub s_peak_kva: f64,
    pub rec_kva: f64,
    pub load_pct: f64,
    pub units_qty: u32,
    pub i_in_a: f64,
    pub rec_cb_a: u32,
    pub eta_pct: f64,
    pub heat_loss_w: f64,
    pub dc_bus_v: u32,
    pub k_peukert: f64,
    pub bat_req_ah: f64,
    pub bat_std_ah: u32,
    pub bat_per_string: u32,
    pub bat_strings: u32,
    pub bat_total_qty: u32,
    pub recharge_h: f64,
    pub actual_autonomy_min: f64,
    pub autonomy_curve: Vec<AutonomyPoint>,
    pub note: String,
    pub svg: String,
    pub kits: Vec<Kit>,
}

const STD_KVA: &[f64] = &[0.5, 1.0, 1.5, 2.0, 3.0, 5.0, 6.0, 10.0, 15.0, 20.0, 30.0];
const STD_AGM_AH: &[u32] = &[7, 12, 17, 26, 40, 65, 100, 150, 200];
const STD_CB: &[u32] = &[6, 10, 16, 20, 25, 32, 40, 50, 63, 80, 100, 125, 160, 200, 250];
const STD_DC_BUS: &[u32] = &[24, 36, 48, 72, 96, 192];

fn rnd1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}
fn rnd2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn auto_dc_bus(rec_kva: f64) -> u32 {
    if rec_kva <= 0.5 {
        24
    } else if rec_kva <= 1.5 {
        36
    } else if rec_kva <= 2.0 {
        72
    } else if rec_kva <= 3.0 {
        96
    } else {
        192
    }
}

fn snap_dc_bus(v: u32, rec_kva: f64) -> u32 {
    if v == 0 {
        return auto_dc_bus(rec_kva);
    }
    STD_DC_BUS
        .iter()
        .copied()
        .min_by_key(|&std_v| std_v.abs_diff(v))
        .unwrap_or(72)
}

fn format_kva(kva: f64) -> String {
    if (kva - kva.round()).abs() < 0.05 {
        format!("{:.0}", kva)
    } else {
        format!("{:.1}", kva)
    }
}

#[allow(clippy::too_many_arguments)]
fn render_ups_svg(
    mode: &str,
    phases: &str,
    load_w: f64,
    rec_kva: f64,
    rec_cb_a: u32,
    units_qty: u32,
    add_bypass: bool,
    dc_bus_v: u32,
    bat_std_ah: u32,
    bat_per_string: u32,
    bat_strings: u32,
    autonomy_target_min: f64,
    heat_loss_w: f64,
    eta_pct: f64,
    recharge_h: f64,
    curve: &[AutonomyPoint],
) -> String {
    let w = 880.0;
    let h = 380.0;
    let is_stab = mode == "stab";
    let kva_s = format_kva(rec_kva);
    let dev_title = match mode {
        "stab" => format!("ИнСтаб {kva_s} кВА"),
        "ups_line" => format!("ИБП Line-Int {kva_s} кВА"),
        _ => format!("ИБП On-Line {kva_s} кВА"),
    };
    let net_lbl = if phases == "3P" { "~400 В 3Ф" } else { "~230 В 1Ф" };
    let cb_poles = if phases == "3P" { "3P" } else { "2P" };

    let mut svg = String::with_capacity(8192);
    svg.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w:.0} {h:.0}" width="100%" style="max-height:390px;background:#ffffff;border-radius:8px;font-family:Segoe UI,Arial,sans-serif">
        <rect x="0" y="0" width="{w:.0}" height="{h:.0}" fill="#ffffff"/>
        <text x="20" y="26" font-size="14" font-weight="700" fill="#0f172a">Схема гарантированного питания · {dev_title} ({net_lbl}){}</text>
        <text x="{:.0}" y="26" text-anchor="end" font-size="11" fill="#475569">КПД {eta_pct:.0}% · Теплопотери {heat_loss_w:.0} Вт · IEEE 485</text>
        <rect x="20" y="42" width="430" height="304" rx="6" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.2"/>
        <rect x="466" y="42" width="394" height="304" rx="6" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.2"/>
        <text x="34" y="62" font-size="12" font-weight="700" fill="#334155">1. Структурная схема подключения</text>"##,
        if units_qty > 1 { " · N+1" } else { "" },
        w - 20.0
    ));

    // --- LEFT PANEL: Block diagram (Сеть -> АВ -> ИБП/ИнСтаб -> Байпас -> Нагрузка + АКБ) ---
    let y_mid = if is_stab { 176.0 } else { 148.0 };

    // Bypass upper bus if add_bypass
    if add_bypass {
        let byp_y = y_mid - 56.0;
        svg.push_str(&format!(
            r##"<path d="M 164 {y_mid:.0} L 164 {byp_y:.0} L 348 {byp_y:.0} L 348 {y_mid:.0}" fill="none" stroke="#d97706" stroke-width="1.8" stroke-dasharray="5 3"/>
            <rect x="208" y="{:.0}" width="102" height="24" rx="4" fill="#fef3c7" stroke="#d97706" stroke-width="1.3"/>
            <text x="259" y="{:.0}" text-anchor="middle" font-size="9.5" font-weight="700" fill="#92400e">Серв. байпас QS</text>"##,
            byp_y - 12.0, byp_y + 3.0
        ));
    }

    // Main horizontal power lines
    svg.push_str(&format!(
        r##"<line x1="78" y1="{y_mid:.0}" x2="104" y2="{y_mid:.0}" stroke="#1e293b" stroke-width="2.2"/>
        <line x1="162" y1="{y_mid:.0}" x2="188" y2="{y_mid:.0}" stroke="#1e293b" stroke-width="2.2"/>
        <line x1="322" y1="{y_mid:.0}" x2="358" y2="{y_mid:.0}" stroke="#059669" stroke-width="2.4"/>"##
    ));

    // Block 1: Сеть
    svg.push_str(&format!(
        r##"<rect x="30" y="{:.0}" width="50" height="46" rx="5" fill="#e2e8f0" stroke="#475569" stroke-width="1.5"/>
        <text x="55" y="{:.0}" text-anchor="middle" font-size="10.5" font-weight="700" fill="#0f172a">Сеть</text>
        <text x="55" y="{:.0}" text-anchor="middle" font-size="8.5" fill="#475569">{phases}</text>"##,
        y_mid - 23.0, y_mid - 3.0, y_mid + 11.0
    ));

    // Block 2: АВ + УЗИП
    svg.push_str(&format!(
        r##"<rect x="104" y="{:.0}" width="58" height="46" rx="5" fill="#eff6ff" stroke="#2563eb" stroke-width="1.5"/>
        <text x="133" y="{:.0}" text-anchor="middle" font-size="10" font-weight="700" fill="#1e3a8a">QF1 C{rec_cb_a}</text>
        <text x="133" y="{:.0}" text-anchor="middle" font-size="8.5" fill="#1d4ed8">{cb_poles}{}</text>"##,
        y_mid - 23.0, y_mid - 3.0, y_mid + 11.0,
        if add_bypass { "+УЗИП" } else { "" }
    ));

    // Block 3: UPS / Stabilizer (with N+1 stacked shadow if units_qty > 1)
    if units_qty > 1 {
        svg.push_str(&format!(
            r##"<rect x="195" y="{:.0}" width="134" height="58" rx="6" fill="#dbeafe" stroke="#2563eb" stroke-width="1.3" stroke-dasharray="4 2"/>"##,
            y_mid - 21.0
        ));
    }
    let (u_fill, u_stroke, u_txt) = if is_stab {
        ("#ecfdf5", "#059669", "#065f46")
    } else {
        ("#eff6ff", "#1d4ed8", "#1e3a8a")
    };
    let sub_dev = match mode {
        "stab" => "Инвертор ±2% · 0 мс",
        "ups_line" => "AVR + Инвертор · 4 мс",
        _ => "Двойное преобр. · 0 мс",
    };
    svg.push_str(&format!(
        r##"<rect x="188" y="{:.0}" width="134" height="58" rx="6" fill="{u_fill}" stroke="{u_stroke}" stroke-width="2"/>
        <text x="255" y="{:.0}" text-anchor="middle" font-size="11" font-weight="700" fill="{u_txt}">{dev_title}</text>
        <text x="255" y="{:.0}" text-anchor="middle" font-size="9" fill="#334155">{sub_dev}</text>
        <text x="255" y="{:.0}" text-anchor="middle" font-size="8.5" font-weight="700" fill="{u_stroke}">{}</text>"##,
        y_mid - 29.0, y_mid - 9.0, y_mid + 6.0, y_mid + 20.0,
        if units_qty > 1 { "2× параллельно (N+1)" } else { "Основной канал (N)" }
    ));

    // Block 4: Нагрузка
    svg.push_str(&format!(
        r##"<rect x="358" y="{:.0}" width="80" height="46" rx="5" fill="#ecfdf5" stroke="#059669" stroke-width="1.6"/>
        <text x="398" y="{:.0}" text-anchor="middle" font-size="10" font-weight="700" fill="#065f46">Нагрузка</text>
        <text x="398" y="{:.0}" text-anchor="middle" font-size="9.5" font-weight="700" fill="#047857">{load_w:.0} Вт</text>"##,
        y_mid - 23.0, y_mid - 3.0, y_mid + 12.0
    ));

    // Battery bank branch for UPS modes
    if !is_stab {
        let bat_y = 248.0;
        svg.push_str(&format!(
            r##"<line x1="255" y1="{:.0}" x2="255" y2="{bat_y:.0}" stroke="#b45309" stroke-width="2.2"/>
            <rect x="116" y="{bat_y:.0}" width="278" height="52" rx="6" fill="#fffbeb" stroke="#d97706" stroke-width="1.8"/>
            <text x="255" y="{:.0}" text-anchor="middle" font-size="11" font-weight="700" fill="#92400e">Блок АКБ = {dc_bus_v} В DC ({bat_strings}×{bat_per_string} шт. × 12 В {bat_std_ah} А·ч)</text>
            <text x="255" y="{:.0}" text-anchor="middle" font-size="9.5" fill="#b45309">AGM VRLA · Заряд до 90%: ~{recharge_h:.1} ч · {units_qty}× компл.</text>"##,
            y_mid + 29.0, bat_y + 21.0, bat_y + 39.0
        ));
    } else {
        svg.push_str(
            r##"<rect x="44" y="248" width="382" height="54" rx="5" fill="#ffffff" stroke="#e2e8f0" stroke-width="1.2"/>
            <text x="58" y="268" font-size="10.5" font-weight="700" fill="#0f172a">Особенности инверторного стабилизатора:</text>
            <text x="58" y="285" font-size="9.5" fill="#475569">• Двойное преобразование (AC→DC→AC): чистый синус без реле и ступеней</text>
            <text x="58" y="298" font-size="9.5" fill="#475569">• АКБ не требуются; защита от провалов до 90 В и перенапряжений до 310 В</text>"##
        );
    }

    // --- RIGHT PANEL: Autonomy-vs-Load chart OR Stabilization curve ---
    let gx0 = 516.0;
    let gy0 = 84.0;
    let gw = 324.0;
    let gh = 196.0;

    if !is_stab && !curve.is_empty() {
        svg.push_str(
            r##"<text x="480" y="62" font-size="12" font-weight="700" fill="#334155">2. Кривая автономности (мин от % нагрузки)</text>"##
        );
        let max_min = curve
            .iter()
            .map(|p| p.minutes)
            .fold(autonomy_target_min * 1.25, f64::max)
            .max(15.0);
        // Nice upper Y axis bound
        let y_max = if max_min <= 30.0 {
            30.0
        } else if max_min <= 60.0 {
            60.0
        } else if max_min <= 120.0 {
            120.0
        } else if max_min <= 240.0 {
            240.0
        } else if max_min <= 480.0 {
            480.0
        } else {
            (max_min / 60.0).ceil() * 60.0
        };

        // Chart background + horizontal gridlines
        svg.push_str(&format!(
            r##"<rect x="{gx0:.0}" y="{gy0:.0}" width="{gw:.0}" height="{gh:.0}" fill="#ffffff" stroke="#cbd5e1" stroke-width="1"/>"##
        ));
        for step in 0..=4 {
            let frac = (step as f64) / 4.0;
            let yy = gy0 + gh * (1.0 - frac);
            let val = y_max * frac;
            svg.push_str(&format!(
                r##"<line x1="{gx0:.0}" y1="{yy:.1}" x2="{:.0}" y2="{yy:.1}" stroke="#e2e8f0" stroke-width="1"/>
                <text x="{:.0}" y="{:.1}" text-anchor="end" font-size="9" fill="#64748b">{val:.0} м</text>"##,
                gx0 + gw, gx0 - 6.0, yy + 3.0
            ));
        }

        // Target autonomy horizontal dashed line
        let yt = gy0 + gh * (1.0 - (autonomy_target_min / y_max).clamp(0.0, 1.0));
        svg.push_str(&format!(
            r##"<line x1="{gx0:.0}" y1="{yt:.1}" x2="{:.0}" y2="{yt:.1}" stroke="#dc2626" stroke-width="1.4" stroke-dasharray="5 3"/>
            <text x="{:.0}" y="{:.1}" text-anchor="end" font-size="9" font-weight="700" fill="#dc2626">Цель: {autonomy_target_min:.0} мин</text>"##,
            gx0 + gw, gx0 + gw - 4.0, (yt - 4.0).max(gy0 + 11.0)
        ));

        // Curve polygon + polyline
        let pts: Vec<(f64, f64, &AutonomyPoint)> = curve
            .iter()
            .enumerate()
            .map(|(idx, pt)| {
                let frac_x = if curve.len() <= 1 {
                    0.5
                } else {
                    0.08 + 0.84 * (idx as f64) / ((curve.len() - 1) as f64)
                };
                let px = gx0 + gw * frac_x;
                let py = gy0 + gh * (1.0 - (pt.minutes / y_max).clamp(0.0, 1.0));
                (px, py, pt)
            })
            .collect();

        let mut poly_pts = String::new();
        let mut area_pts = format!("{:.1},{:.1} ", pts[0].0, gy0 + gh);
        for &(px, py, _) in &pts {
            poly_pts.push_str(&format!("{px:.1},{py:.1} "));
            area_pts.push_str(&format!("{px:.1},{py:.1} "));
        }
        area_pts.push_str(&format!("{:.1},{:.1}", pts[pts.len() - 1].0, gy0 + gh));

        svg.push_str(&format!(
            r##"<polygon points="{area_pts}" fill="#3b82f6" fill-opacity="0.14"/>
            <polyline points="{poly_pts}" fill="none" stroke="#1d4ed8" stroke-width="2.5"/>"##
        ));

        for &(px, py, pt) in &pts {
            let lbl_y = if py < gy0 + 18.0 { py + 14.0 } else { py - 8.0 };
            svg.push_str(&format!(
                r##"<circle cx="{px:.1}" cy="{py:.1}" r="4.5" fill="#1d4ed8" stroke="#ffffff" stroke-width="1.5"/>
                <text x="{px:.1}" y="{lbl_y:.1}" text-anchor="middle" font-size="9.5" font-weight="700" fill="#1e3a8a">{:.0} мин</text>
                <text x="{px:.1}" y="{:.0}" text-anchor="middle" font-size="9.5" font-weight="700" fill="#334155">{}%</text>
                <text x="{px:.1}" y="{:.0}" text-anchor="middle" font-size="8.5" fill="#64748b">{:.0} Вт</text>"##,
                pt.minutes, gy0 + gh + 15.0, pt.load_pct, gy0 + gh + 27.0, pt.load_w
            ));
        }
        svg.push_str(&format!(
            r##"<text x="663" y="330" text-anchor="middle" font-size="9.5" fill="#475569">Закон Пейкерта (AGM n=1.15, DoD=80%, запас старения ×1.25)</text>"##
        ));
    } else {
        // Stabilizer voltage transfer curve (90–310V -> 220V ±2%)
        svg.push_str(
            r##"<text x="480" y="62" font-size="12" font-weight="700" fill="#334155">2. Характеристика стабилизации (Uвых от Uвх)</text>"##
        );
        svg.push_str(&format!(
            r##"<rect x="{gx0:.0}" y="{gy0:.0}" width="{gw:.0}" height="{gh:.0}" fill="#ffffff" stroke="#cbd5e1" stroke-width="1"/>
            <rect x="{:.0}" y="{:.0}" width="{:.0}" height="{gh:.0}" fill="#ecfdf5" fill-opacity="0.7"/>
            <line x1="{gx0:.0}" y1="{:.0}" x2="{:.0}" y2="{:.0}" stroke="#e2e8f0" stroke-width="1"/>
            <line x1="{gx0:.0}" y1="{:.0}" x2="{:.0}" y2="{:.0}" stroke="#059669" stroke-width="3"/>
            <line x1="{gx0:.0}" y1="{:.0}" x2="{:.0}" y2="{:.0}" stroke="#94a3b8" stroke-width="1.3" stroke-dasharray="4 3"/>
            <text x="{:.0}" y="{:.0}" text-anchor="end" font-size="9" font-weight="700" fill="#065f46">230 В</text>
            <text x="{:.0}" y="{:.0}" text-anchor="middle" font-size="10.5" font-weight="700" fill="#065f46">Выход 220/230 В ±2% (чистый синус)</text>
            <text x="{:.0}" y="{:.0}" text-anchor="middle" font-size="9.5" fill="#475569">90 В</text>
            <text x="{:.0}" y="{:.0}" text-anchor="middle" font-size="9.5" fill="#475569">220 В</text>
            <text x="{:.0}" y="{:.0}" text-anchor="middle" font-size="9.5" fill="#475569">310 В</text>
            <text x="663" y="330" text-anchor="middle" font-size="9.5" fill="#475569">Рабочий входной диапазон: 90–310 В AC (без переключений)</text>"##,
            gx0 + 28.0, gy0, gw - 56.0,
            gy0 + gh * 0.5, gx0 + gw, gy0 + gh * 0.5,
            gy0 + gh * 0.36, gx0 + gw, gy0 + gh * 0.36,
            gy0 + gh * 0.85, gx0 + gw, gy0 + gh * 0.15,
            gx0 - 6.0, gy0 + gh * 0.36 + 3.0,
            gx0 + gw * 0.5, gy0 + gh * 0.36 - 12.0,
            gx0 + 28.0, gy0 + gh + 16.0,
            gx0 + gw * 0.5, gy0 + gh + 16.0,
            gx0 + gw - 28.0, gy0 + gh + 16.0
        ));
    }

    svg.push_str(
        r##"<text x="20" y="366" font-size="10.5" fill="#64748b">Расчёт: S = P·(1+запас)/(1000·cosφ) · C_АКБ = P·t/(Udc·η·DoD)·k_Пейк·k_стар (ГОСТ Р МЭК 62040 / IEEE 485)</text></svg>"##
    );
    svg
}

fn find_input_breaker<'a>(cat: &'a Catalog, phases: &str, rec_cb_a: u32) -> Option<&'a Item> {
    let want_poles = if phases == "3P" { "3P" } else { "2P" };
    let cats = if rec_cb_a <= 63 {
        &["mcb", "k_din", "i_modul", "sd_break"][..]
    } else {
        &["mccb", "k_power", "hy_pwr", "kn_pwr"][..]
    };
    cats.iter()
        .flat_map(|c| cat.cat_slice(c).iter().map(|&i| &cat.items[i]))
        .filter(|x| {
            let nl = x.n.to_lowercase();
            x.p.is_some()
                && !nl.contains("контакт")
                && !nl.contains("привод")
                && !nl.contains("расцепит")
                && !nl.contains("рукоят")
                && (x.attr_str("poles").as_deref() == Some(want_poles)
                    || (phases == "1P" && x.attr_str("poles").as_deref() == Some("1P")))
                && x.attr_f64("cur")
                    .map(|v| (v - rec_cb_a as f64).abs() < 0.5 || (v >= rec_cb_a as f64 && v <= rec_cb_a as f64 * 1.35))
                    .unwrap_or(false)
        })
        .min_by(|a, b| {
            let a_p_ok = a.attr_str("poles").as_deref() == Some(want_poles);
            let b_p_ok = b.attr_str("poles").as_deref() == Some(want_poles);
            b_p_ok
                .cmp(&a_p_ok)
                .then_with(|| a.attr_f64("cur").unwrap_or(999.0).total_cmp(&b.attr_f64("cur").unwrap_or(999.0)))
                .then_with(|| a.p.unwrap_or(1e12).total_cmp(&b.p.unwrap_or(1e12)))
        })
}

fn find_spd<'a>(cat: &'a Catalog, phases: &str) -> Option<&'a Item> {
    let want_p = if phases == "3P" { "3P" } else { "2P" };
    cat.cat_slice("surge")
        .iter()
        .map(|&i| &cat.items[i])
        .filter(|x| x.p.is_some())
        .min_by(|a, b| {
            let a_ok = a.attr_str("poles").as_deref() == Some(want_p);
            let b_ok = b.attr_str("poles").as_deref() == Some(want_p);
            b_ok.cmp(&a_ok)
                .then_with(|| a.p.unwrap_or(1e12).total_cmp(&b.p.unwrap_or(1e12)))
        })
}

/// Извлекает номинальную мощность в кВА или ВА из атрибутов `kva`/`watts` либо текста наименования.
fn extract_ups_kva(x: &Item) -> Option<f64> {
    if let Some(kva) = x.attr_f64("kva") {
        if kva > 0.0 {
            return Some(kva);
        }
    }
    if let Some(kva) = crate::wizards::parse_num_before_units(&x.n, &["ква", "kva"]) {
        return Some(kva);
    }
    if let Some(va) = crate::wizards::parse_num_before_units(&x.n, &["ва", "va"]) {
        if va >= 300.0 {
            return Some(va / 1000.0);
        }
    }
    if let Some(w) = x.attr_f64("watts") {
        if w >= 300.0 {
            return Some(w / 1000.0);
        }
    }
    None
}

/// Подбирает ИБП/стабилизатор бренда (например, ГК Штиль) динамически по каталогу.
fn pick_brand_power_unit<'a>(
    cat: &'a Catalog,
    brand_pred: impl Fn(&Item) -> bool,
    mode: &str,
    phases: &str,
    rec_kva: f64,
) -> Option<&'a Item> {
    let mut cands: Vec<(&Item, f64)> = cat
        .items
        .iter()
        .filter(|x| brand_pred(x))
        .filter(|x| {
            let nl = x.n.to_lowercase();
            let is_bat = nl.contains("батар") || nl.contains("акб") || nl.contains("модуль бм");
            if is_bat {
                return false;
            }
            match mode {
                "stab" => nl.contains("стабилизатор") || nl.contains("инстаб"),
                "ups_line" => nl.contains("ибп") || nl.contains("ups") || nl.contains("слим") || nl.contains("skat-ups"),
                _ => nl.contains("ибп") || nl.contains("ups") || nl.contains("on-line") || nl.contains("онлайн"),
            }
        })
        .filter_map(|x| {
            let kva = extract_ups_kva(x)?;
            Some((x, kva))
        })
        .collect();

    if cands.is_empty() {
        return None;
    }

    let want_3p = phases == "3P";
    cands.sort_by(|(a, ka), (b, kb)| {
        let a_3p = a.n.contains("3Ф") || a.n.contains("380") || a.n.contains("400") || a.s.starts_with("ST3");
        let b_3p = b.n.contains("3Ф") || b.n.contains("380") || b.n.contains("400") || b.s.starts_with("ST3");
        let a_ph_miss = a_3p != want_3p;
        let b_ph_miss = b_3p != want_3p;
        let a_under = *ka < rec_kva * 0.95;
        let b_under = *kb < rec_kva * 0.95;
        let a_diff = (*ka - rec_kva).abs();
        let b_diff = (*kb - rec_kva).abs();
        a_ph_miss
            .cmp(&b_ph_miss)
            .then_with(|| a_under.cmp(&b_under))
            .then_with(|| a_diff.total_cmp(&b_diff))
            .then_with(|| a.p.unwrap_or(1e12).total_cmp(&b.p.unwrap_or(1e12)))
    });
    Some(cands[0].0)
}

pub fn calc_ups(cat: &Catalog, req: &UpsReq) -> UpsResp {
    let sqrt3 = 3.0_f64.sqrt();
    let mode = match req.mode.as_str() {
        "ups_line" => "ups_line",
        "stab" => "stab",
        _ => "ups_online",
    };
    let phases = if req.phases == "3P" { "3P" } else { "1P" };
    let load_w = req.load_w.clamp(50.0, 500_000.0);
    let cos_phi = req.cos_phi.clamp(0.5, 0.99);
    let surge_k = req.surge_k.clamp(1.0, 4.0);
    let autonomy_min = req.autonomy_min.clamp(5.0, 1440.0);
    let reserve_pct = req.reserve_pct.clamp(0.0, 100.0);
    let units_qty = if req.redundancy_n1 { 2u32 } else { 1u32 };

    // 1. Apparent power & peak startup power
    let s_nom_kva = load_w / (1000.0 * cos_phi);
    let s_calc_kva = load_w * (1.0 + reserve_pct / 100.0) / (1000.0 * cos_phi);
    let s_peak_kva = load_w * surge_k / (1000.0 * cos_phi);
    let overload_allow = if mode == "stab" { 1.20 } else { 1.35 };
    let s_design_kva = s_calc_kva.max(s_peak_kva / overload_allow);
    let min_kva = if phases == "3P" { 6.0 } else { 0.5 };
    let rec_kva = STD_KVA
        .iter()
        .copied()
        .find(|&k| k >= s_design_kva.max(min_kva) - 1e-6)
        .unwrap_or(30.0);

    let load_pct = (s_nom_kva / rec_kva) * 100.0;

    // 2. Efficiency, heat dissipation & input breaker
    let eta = match mode {
        "stab" => 0.97,
        "ups_line" => 0.94,
        _ => 0.91,
    };
    let eta_pct = eta * 100.0;
    let standby_loss = if req.redundancy_n1 {
        0.04 * rec_kva * 1000.0
    } else {
        0.0
    };
    let heat_loss_w = load_w * (1.0 / eta - 1.0) + standby_loss;

    let i_in_a = if phases == "3P" {
        (rec_kva * 1000.0) / (sqrt3 * 400.0 * eta)
    } else {
        (rec_kva * 1000.0) / (230.0 * eta)
    };
    let rec_cb_a = STD_CB
        .iter()
        .copied()
        .find(|&c| (c as f64) >= i_in_a * 1.25)
        .unwrap_or(250);

    // 3. Peukert-corrected battery sizing (AGM VRLA, n = 1.15, DoD = 0.80, k_aging = 1.25)
    let is_stab = mode == "stab";
    let (
        dc_bus_v,
        k_peukert,
        bat_req_ah,
        bat_std_ah,
        bat_per_string,
        bat_strings,
        bat_total_qty,
        recharge_h,
        actual_autonomy_min,
        autonomy_curve,
    ) = if is_stab {
        (0, 1.0, 0.0, 0, 0, 0, 0, 0.0, 0.0, Vec::new())
    } else {
        let u_dc = snap_dc_bus(req.dc_bus_v, rec_kva);
        let eta_inv = if mode == "ups_online" { 0.89 } else { 0.86 };
        let dod = 0.80;
        let k_aging = 1.25;
        let n_peukert = 1.15;
        let p_exp = (n_peukert - 1.0) / n_peukert;
        let t_h = autonomy_min / 60.0;
        let k_p = (20.0 / t_h).powf(p_exp).clamp(1.0, 2.2);
        let c_req = (load_w * t_h) / ((u_dc as f64) * eta_inv * dod) * k_p * k_aging;

        let strings = if c_req <= 200.0 {
            1u32
        } else {
            ((c_req / 200.0).ceil() as u32).clamp(1, 6)
        };
        let per_str_req = c_req / (strings as f64);
        let std_ah = STD_AGM_AH
            .iter()
            .copied()
            .find(|&a| (a as f64) >= per_str_req - 0.01)
            .unwrap_or(200);
        let per_string = (u_dc / 12).max(1);
        let total_qty = per_string * strings * units_qty;

        let c_bank = (std_ah * strings) as f64;
        let ups_chg_a = if rec_kva <= 1.5 {
            4.0
        } else if rec_kva <= 3.0 {
            6.0
        } else if rec_kva <= 6.0 {
            8.0
        } else {
            12.0
        };
        let i_chg = (0.12 * c_bank).min(ups_chg_a).max(1.0);
        let t_rech = (c_bank * dod * 1.15) / i_chg;

        // Exact inverse Peukert runtime for given load p_w
        let runtime_min = |p_w: f64| -> f64 {
            let denom = p_w.max(10.0) * k_aging * 20.0_f64.powf(p_exp);
            let base = (c_bank * (u_dc as f64) * eta_inv * dod) / denom;
            (base.powf(n_peukert) * 60.0).clamp(1.0, 9999.0)
        };
        let actual_min = runtime_min(load_w);
        let curve = [25u32, 50, 75, 100]
            .into_iter()
            .map(|pct| {
                let lw = load_w * (pct as f64) / 100.0;
                AutonomyPoint {
                    load_pct: pct,
                    load_w: lw.round(),
                    minutes: rnd1(runtime_min(lw)),
                }
            })
            .collect();

        (u_dc, k_p, c_req, std_ah, per_string, strings, total_qty, t_rech, actual_min, curve)
    };

    let mode_label = match mode {
        "stab" => "Инверторный стабилизатор (без АКБ)",
        "ups_line" => "ИБП Line-Interactive (чистый синус + AVR)",
        _ => "ИБП On-Line (двойное преобразование, 0 мс)",
    }
    .to_string();

    let note = if is_stab {
        format!(
            "Расчётная полная мощность S = {:.2} кВА (пик {:.2} кВА) → рекомендован инверторный стабилизатор {} кВА ({phases}, {units_qty} шт.). Вводной АВ {rec_cb_a} А.",
            s_calc_kva, s_peak_kva, format_kva(rec_kva)
        )
    } else {
        format!(
            "Расчёт S = {:.2} кВА → рекомендован ИБП {} кВА ({phases}, загрузка {:.0}%). Шина ={} В DC: {}×{} шт. АКБ 12 В {} А·ч (факт. автономия ~{:.0} мин при 100% нагрузки, заряд ~{:.1} ч).",
            s_calc_kva, format_kva(rec_kva), load_pct, dc_bus_v, bat_strings, bat_per_string, bat_std_ah, actual_autonomy_min, recharge_h
        )
    };

    let svg = render_ups_svg(
        mode,
        phases,
        load_w,
        rec_kva,
        rec_cb_a,
        units_qty,
        req.add_bypass,
        dc_bus_v,
        bat_std_ah,
        bat_per_string,
        bat_strings,
        autonomy_min,
        heat_loss_w,
        eta_pct,
        recharge_h,
        &autonomy_curve,
    );

    // 4. Build 2-3 real catalog BOM Kits: ГК «Штиль», ИМПУЛЬС, Бастион SKAT (+ bypass CB/SPD)
    let cb_item = if req.add_bypass {
        find_input_breaker(cat, phases, rec_cb_a)
    } else {
        None
    };
    let spd_item = if req.add_bypass {
        find_spd(cat, phases)
    } else {
        None
    };

    let mut kits: Vec<Kit> = Vec::new();

    // Kit 1: ГК «Штиль» (`sl` / `sl_ups`: ИнСтаб IS550..IS10000/IS3310RT и Онлайн-ИБП ST1101L..ST3310L + BMT)
    {
        let shtil_sku = if is_stab {
            if phases == "3P" {
                "IS3310RT"
            } else if rec_kva <= 0.55 {
                "IS550"
            } else if rec_kva <= 1.0 {
                "IS1000"
            } else if rec_kva <= 1.5 {
                "IS1500"
            } else if rec_kva <= 3.5 {
                "IS3500"
            } else if rec_kva <= 5.0 {
                "IS5000"
            } else {
                "IS10000"
            }
        } else if phases == "3P" {
            "ST3310L"
        } else if rec_kva <= 1.0 {
            "ST1101L"
        } else if rec_kva <= 2.0 {
            "ST1102L"
        } else if rec_kva <= 3.0 {
            "ST1103L"
        } else if rec_kva <= 6.0 {
            "ST1106L"
        } else {
            "ST3310L"
        };

        let sh_item = cat.find_bs("sl", shtil_sku).or_else(|| {
            pick_brand_power_unit(cat, |x| x.b == "sl", mode, phases, rec_kva)
        });

        if let Some(it) = sh_item {
            let mut bom: Vec<BomRow> = Vec::new();
            let unit_kva = extract_ups_kva(it).unwrap_or(rec_kva).max(0.5);
            let mult = if rec_kva > unit_kva * 1.15 {
                ((rec_kva / unit_kva).ceil() as u32).max(1) * units_qty
            } else {
                units_qty
            };
            let role = if is_stab {
                format!("Инверторный стабилизатор ГК «Штиль» ({} кВА, {phases})", format_kva(rec_kva))
            } else {
                format!("Онлайн-ИБП ГК «Штиль» ({} кВА, {phases})", format_kva(rec_kva))
            };
            push_item(&mut bom, it, mult, role);
            if !is_stab {
                let bm_sku = if dc_bus_v >= 72 { "BMT-96-9" } else { "BMT-36-9" };
                if let Some(bm) = cat.find_bs("sl", bm_sku) {
                    let bm_qty = ((bat_req_ah / 9.0).ceil() as u32).clamp(1, 6) * units_qty;
                    push_item(
                        &mut bom,
                        bm,
                        bm_qty,
                        format!("Батарейный модуль ГК «Штиль» (шина ={dc_bus_v} В DC)"),
                    );
                }
            }
            if let Some(cb) = cb_item {
                push_item(&mut bom, cb, 2, format!("Вводной + байпасный АВ C{rec_cb_a}"));
            }
            if let Some(sp) = spd_item {
                push_item(&mut bom, sp, 1, "УЗИП класса II на вводе питания");
            }
            let mut notes = vec![note.clone()];
            if is_stab {
                notes.push("Инверторная топология ИнСтаб (Тула, РФ): двойное преобразование, чистый синус ±2%, без переключений реле.".into());
            } else {
                notes.push("Онлайн-ИБП ГК «Штиль» серии ST (РФ): 0 мс переход на АКБ, совместим с внешними батарейными модулями BMT и AGM 12 В.".into());
            }
            kits.push(finalize_kit(
                "ups_shtil",
                "sl",
                "ups",
                format!(
                    "ГК «Штиль» (РФ) · {}",
                    if is_stab { "ИнСтаб (инверторный)" } else { "Онлайн-ИБП серии ST" }
                ),
                format!(
                    "{} кВА · {phases} · {}",
                    format_kva(rec_kva),
                    if is_stab { "стабилизация ±2%" } else { "двойное преобразование 0 мс" }
                ),
                bom,
                notes,
                None,
            ));
        }
    }

    // Kit 2: ИМПУЛЬС (im: Фристайл / Спринтер On-line или Слим Line-Interactive)
    if !is_stab || kits.is_empty() {
        let mut bom_im: Vec<BomRow> = Vec::new();
        let im_sku = if mode == "ups_line" {
            if rec_kva <= 1.0 { "SL10201" } else if rec_kva <= 2.0 { "SL20201" } else { "SL30201" }
        } else if rec_kva <= 1.0 {
            "FR10201"
        } else if rec_kva <= 2.0 {
            "FR20201"
        } else {
            "FR30201"
        };
        let im_item = cat.find_bs("im", im_sku).or_else(|| {
            pick_brand_power_unit(cat, |x| x.b == "im", mode, phases, rec_kva)
        });
        if let Some(it) = im_item {
            let need_parallel = if rec_kva > 3.0 {
                ((rec_kva / 3.0).ceil() as u32).max(1) * units_qty
            } else {
                units_qty
            };
            push_item(
                &mut bom_im,
                it,
                need_parallel,
                if mode == "ups_line" {
                    "ИБП Line-Interactive ИМПУЛЬС Слим"
                } else {
                    "ИБП On-line ИМПУЛЬС Фристайл (чистый синус)"
                },
            );
            if let Some(cb) = cb_item {
                push_item(&mut bom_im, cb, 2, format!("Вводной + байпасный АВ C{rec_cb_a}"));
            }
            if let Some(sp) = spd_item {
                push_item(&mut bom_im, sp, 1, "УЗИП класса II на вводе");
            }
            let mut notes = vec![format!(
                "Комплект на базе ИБП ИМПУЛЬС (РФ, чистый синус). Автономия {autonomy_min:.0} мин обеспечивается внешним/встроенным банком АКБ ={dc_bus_v} В DC ({bat_std_ah} А·ч)."
            )];
            if rec_kva > 3.0 {
                notes.push(format!("Для мощности {} кВА учтено {need_parallel}× блока по 3 кВА или рассмотрите 3Ф серию ГК «Штиль» ST33.", format_kva(rec_kva)));
            }
            kits.push(finalize_kit(
                "ups_impuls",
                "im",
                "ups",
                "ИМПУЛЬС (РФ) · ИБП Фристайл / Слим + защита ввода",
                format!("{} кВА · {phases} · АВ C{rec_cb_a}{}", format_kva(rec_kva), if req.add_bypass { " + байпас" } else { "" }),
                bom_im,
                notes,
                None,
            ));
        }
    }

    // Kit 3: Бастион SKAT (ba: SKAT-UPS 1000 / 2000 / 3000)
    if !is_stab || kits.len() < 2 {
        let mut bom_ba: Vec<BomRow> = Vec::new();
        let ba_sku = if rec_kva <= 1.0 {
            "SKAT-UPS 1000"
        } else if rec_kva <= 2.0 {
            "SKAT-UPS 2000"
        } else {
            "SKAT-UPS 3000"
        };
        if let Some(it) = cat.find_bs("ba", ba_sku) {
            let qty_ba = if rec_kva > 3.0 {
                ((rec_kva / 3.0).ceil() as u32).max(1) * units_qty
            } else {
                units_qty
            };
            push_item(&mut bom_ba, it, qty_ba, "ИБП Бастион SKAT-UPS (РФ)");
            if let Some(cb) = cb_item {
                push_item(&mut bom_ba, cb, 2, format!("Вводной + байпасный АВ C{rec_cb_a}"));
            }
            if let Some(sp) = spd_item {
                push_item(&mut bom_ba, sp, 1, "УЗИП на вводе питания");
            }
            let ba_note = if is_stab {
                "Альтернатива стабилизатору: ИБП Бастион SKAT-UPS со встроенным стабилизатором AVR и защитой от пропадания сети.".into()
            } else {
                format!(
                    "АКБ 12 В {} А·ч ({} шт.) подбираются по требуемой автономии {autonomy_min:.0} мин.",
                    bat_std_ah,
                    bat_total_qty.max(2)
                )
            };
            kits.push(finalize_kit(
                "ups_bastion",
                "ba",
                "ups",
                "Бастион (РФ) · SKAT-UPS для шкафов АСУ/АВР",
                format!("{} кВА · {phases} · РРЦ с НДС bast.ru", format_kva(rec_kva)),
                bom_ba,
                vec![ba_note],
                None,
            ));
        }
    }

    UpsResp {
        mode: mode.into(),
        mode_label,
        phases: phases.into(),
        load_w: load_w.round(),
        s_calc_kva: rnd2(s_calc_kva),
        s_peak_kva: rnd2(s_peak_kva),
        rec_kva,
        load_pct: rnd1(load_pct),
        units_qty,
        i_in_a: rnd1(i_in_a),
        rec_cb_a,
        eta_pct: rnd1(eta_pct),
        heat_loss_w: heat_loss_w.round(),
        dc_bus_v,
        k_peukert: rnd2(k_peukert),
        bat_req_ah: rnd1(bat_req_ah),
        bat_std_ah,
        bat_per_string,
        bat_strings,
        bat_total_qty,
        recharge_h: rnd1(recharge_h),
        actual_autonomy_min: rnd1(actual_autonomy_min),
        autonomy_curve,
        note,
        svg,
        kits,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ups_online_math_and_peukert_curve() {
        let cat = Catalog::load_embedded().expect("embedded catalog");
        let req: UpsReq = serde_json::from_str("{}").expect("defaults");
        let res = calc_ups(&cat, &req);
        assert_eq!(res.mode, "ups_online");
        assert_eq!(res.phases, "1P");
        assert_eq!(res.rec_kva, 3.0);
        assert_eq!(res.dc_bus_v, 96);
        assert_eq!(res.bat_per_string, 8);
        assert!(res.bat_std_ah >= 26);
        assert!(res.actual_autonomy_min >= req.autonomy_min);
        assert_eq!(res.autonomy_curve.len(), 4);
        assert!(res.autonomy_curve[0].minutes > res.autonomy_curve[1].minutes);
        assert!(res.autonomy_curve[1].minutes > res.autonomy_curve[2].minutes);
        assert!(res.autonomy_curve[2].minutes > res.autonomy_curve[3].minutes);
        assert!(res.svg.starts_with("<svg") && res.svg.ends_with("</svg>"));
        assert!(res.kits.len() >= 2, "expected >=2 UPS kits, got {}", res.kits.len());
        assert!(res.kits.iter().all(|k| !k.bom.is_empty() && k.sum > 0.0));
    }

    #[test]
    fn ups_stab_3p_and_n1_mode() {
        let cat = Catalog::load_embedded().expect("embedded catalog");
        let req: UpsReq = serde_json::from_str(
            r#"{"mode":"stab","phases":"3P","load_w":6500,"redundancy_n1":true,"add_bypass":true}"#,
        )
        .unwrap();
        let res = calc_ups(&cat, &req);
        assert_eq!(res.mode, "stab");
        assert_eq!(res.phases, "3P");
        assert_eq!(res.units_qty, 2);
        assert_eq!(res.bat_total_qty, 0);
        assert!(res.autonomy_curve.is_empty());
        assert!(res.rec_kva >= 10.0);
        assert!(res.svg.contains("90–310 В"));
        assert!(!res.kits.is_empty());
    }
}
