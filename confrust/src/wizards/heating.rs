use crate::catalog::Catalog;
use crate::wizards::{finalize_kit, push_item, BomRow, Kit};
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

fn d_dn() -> f64 { 89.0 }
fn d_len() -> f64 { 35.0 }
fn d_insul() -> f64 { 40.0 }
fn d_insul_t() -> String { "mineral".into() }
fn d_tmaint() -> f64 { 5.0 }
fn d_tamb() -> f64 { -30.0 }
fn d_kz() -> f64 { 1.25 }
fn d_valves() -> u32 { 3 }
fn d_flanges() -> u32 { 4 }
fn d_supports() -> u32 { 8 }
fn d_zone() -> String { "ind".into() }

#[derive(Debug, Clone, Deserialize)]
pub struct HeatingReq {
    #[serde(default = "d_dn")]
    pub dn_mm: f64,
    #[serde(default = "d_len")]
    pub length_m: f64,
    #[serde(default = "d_insul")]
    pub insul_mm: f64,
    #[serde(default = "d_insul_t")]
    pub insul_type: String, // "mineral" | "ppu" | "rubber" | "pe"
    #[serde(default = "d_tmaint")]
    pub t_maint_c: f64,
    #[serde(default = "d_tamb")]
    pub t_amb_c: f64,
    #[serde(default = "d_kz")]
    pub kz: f64,
    #[serde(default = "d_valves")]
    pub valves: u32,
    #[serde(default = "d_flanges")]
    pub flanges: u32,
    #[serde(default = "d_supports")]
    pub supports: u32,
    #[serde(default = "d_zone")]
    pub zone: String, // "ind" | "comm"
}

#[derive(Debug, Clone, Serialize)]
pub struct HeatingResp {
    pub q_loss_w_m: f64,
    pub total_loss_w: f64,
    pub cable_w_m: f64,
    pub runs_parallel: u32,
    pub cable_len_m: u32,
    pub installed_power_w: f64,
    pub i_oper_a: f64,
    pub i_start_a: f64,
    pub circuits_count: u32,
    pub rec_mcb_a: u32,
    pub lambda_w_mk: f64,
    pub note: String,
    pub svg: String,
    pub kits: Vec<Kit>,
}

fn render_heating_svg(
    dn_mm: f64,
    insul_mm: f64,
    runs: u32,
    cable_w_m: f64,
    q_loss: f64,
    cable_len_m: u32,
    circuits: u32,
    rec_mcb_a: u32,
    t_maint: f64,
    t_amb: f64,
) -> String {
    let w = 880.0;
    let h = 370.0;
    let cx = 205.0;
    let cy = 195.0;
    let r_pipe = 52.0;
    let r_ins = (r_pipe + (insul_mm / 100.0 * 44.0).clamp(22.0, 48.0)).min(104.0);

    let mut svg = String::with_capacity(6144);
    svg.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w:.0} {h:.0}" width="100%" style="max-height:380px;background:#ffffff;border-radius:8px;font-family:Segoe UI,Arial,sans-serif">
        <rect x="0" y="0" width="{w:.0}" height="{h:.0}" fill="#ffffff"/>
        <text x="20" y="26" font-size="14" font-weight="700" fill="#0f172a">Электрообогрев трубопровода Ø{dn_mm:.0} мм · Теплопотери {q_loss:.1} Вт/м</text>
        <text x="{:.0}" y="26" text-anchor="end" font-size="11.5" fill="#475569">Tподд={t_maint:+.0} °C · Tмин={t_amb:+.0} °C · ГОСТ Р МЭК 62395</text>
        <rect x="20" y="42" width="375" height="295" rx="6" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.2"/>
        <rect x="410" y="42" width="450" height="295" rx="6" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.2"/>
        <text x="34" y="62" font-size="12" font-weight="700" fill="#334155">1. Сечение трубы с изоляцией (δ={insul_mm:.0} мм)</text>
        <text x="424" y="62" font-size="12" font-weight="700" fill="#334155">2. Схема питания и терморегулирования</text>"##,
        w - 20.0
    ));

    // Left: Pipe cross-section
    svg.push_str(&format!(
        r##"<circle cx="{cx:.1}" cy="{cy:.1}" r="{r_ins:.1}" fill="#fef3c7" stroke="#d97706" stroke-width="2.4" stroke-dasharray="6 3"/>
        <circle cx="{cx:.1}" cy="{cy:.1}" r="{r_pipe:.1}" fill="#cbd5e1" stroke="#334155" stroke-width="2.8"/>
        <circle cx="{cx:.1}" cy="{cy:.1}" r="{:.1}" fill="#e0f2fe" stroke="#0284c7" stroke-width="1.4"/>
        <text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-size="11" font-weight="700" fill="#0c4a6e">Ø{dn_mm:.0} мм</text>
        <text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-size="9.5" fill="#0369a1">Среда {t_maint:+.0} °C</text>"##,
        r_pipe - 8.0, cy - 2.0, cy + 12.0
    ));

    // Heating cable(s) at bottom (4 o'clock and 8 o'clock if 2 runs, or 5 o'clock if 1 run)
    let angles: &[f64] = if runs >= 2 { &[1.05, 2.09] } else { &[1.57] };
    for &ang in angles {
        let kx = cx + (r_pipe + 4.5) * ang.cos();
        let ky = cy + (r_pipe + 4.5) * ang.sin();
        svg.push_str(&format!(
            r##"<rect x="{:.1}" y="{:.1}" width="14" height="7" rx="3" fill="#dc2626" stroke="#7f1d1d" stroke-width="1.2"/>"##,
            kx - 7.0, ky - 3.5
        ));
    }
    // Temperature sensor at top (12 o'clock) with clean callout above insulation
    let sens_y = cy - r_pipe - 4.0;
    let lbl_y = (cy - r_ins - 12.0).max(80.0);
    svg.push_str(&format!(
        r##"<circle cx="{cx:.1}" cy="{sens_y:.1}" r="5.5" fill="#2563eb" stroke="#1e3a8a" stroke-width="1.4"/>
        <line x1="{cx:.1}" y1="{:.1}" x2="{cx:.1}" y2="{:.1}" stroke="#2563eb" stroke-width="1.3" stroke-dasharray="3 2"/>
        <text x="{cx:.1}" y="{lbl_y:.1}" text-anchor="middle" font-size="10" font-weight="700" fill="#1d4ed8">Датчик температуры (Pt100 / NTC)</text>
        <text x="{cx:.1}" y="324" text-anchor="middle" font-size="10.5" fill="#7f1d1d" font-weight="700">Кабель {cable_w_m:.0} Вт/м × {runs} нит. (алюм. скотч)</text>"##,
        sens_y - 6.0, lbl_y + 4.0
    ));

    // Right: Electrical & Control block diagram
    svg.push_str(&format!(
        r##"<rect x="434" y="88" width="92" height="52" rx="5" fill="#eff6ff" stroke="#2563eb" stroke-width="1.6"/>
        <text x="480" y="110" text-anchor="middle" font-size="11" font-weight="700" fill="#1e3a8a">QF (АВ C{rec_mcb_a})</text>
        <text x="480" y="126" text-anchor="middle" font-size="9.5" fill="#475569">~230 В · {circuits} цеп.</text>
        <line x1="526" y1="114" x2="554" y2="114" stroke="#1e293b" stroke-width="2"/>

        <rect x="554" y="88" width="112" height="52" rx="5" fill="#fef2f2" stroke="#dc2626" stroke-width="1.6"/>
        <text x="610" y="110" text-anchor="middle" font-size="11" font-weight="700" fill="#991b1b">УЗО 30 мА (A)</text>
        <text x="610" y="126" text-anchor="middle" font-size="9.5" fill="#7f1d1d">Обязательно ПУЭ</text>
        <line x1="666" y1="114" x2="694" y2="114" stroke="#1e293b" stroke-width="2"/>

        <rect x="694" y="88" width="144" height="52" rx="5" fill="#ecfdf5" stroke="#059669" stroke-width="1.6"/>
        <text x="766" y="110" text-anchor="middle" font-size="11" font-weight="700" fill="#065f46">РТМ-2000 / ТР-510</text>
        <text x="766" y="126" text-anchor="middle" font-size="9.5" fill="#047857">Терморегулятор DIN</text>

        <line x1="766" y1="140" x2="766" y2="188" stroke="#dc2626" stroke-width="2.2"/>
        <rect x="444" y="188" width="394" height="44" rx="5" fill="#fee2e2" stroke="#dc2626" stroke-width="1.8"/>
        <text x="641" y="208" text-anchor="middle" font-size="11.5" font-weight="700" fill="#991b1b">Саморегулирующийся кабель {cable_w_m:.0} Вт/м · L = {cable_len_m} м</text>
        <text x="641" y="224" text-anchor="middle" font-size="9.5" fill="#7f1d1d">Медная лужёная оплётка подключена к шине PE!</text>

        <line x1="720" y1="140" x2="720" y2="165" stroke="#2563eb" stroke-width="1.5" stroke-dasharray="4 3"/>
        <line x1="720" y1="165" x2="540" y2="165" stroke="#2563eb" stroke-width="1.5" stroke-dasharray="4 3"/>
        <line x1="540" y1="165" x2="540" y2="188" stroke="#2563eb" stroke-width="1.5" stroke-dasharray="4 3"/>
        <text x="630" y="160" text-anchor="middle" font-size="9.5" fill="#1d4ed8">Датчик температуры поверхности трубы</text>

        <rect x="444" y="252" width="394" height="68" rx="5" fill="#ffffff" stroke="#e2e8f0" stroke-width="1.2"/>
        <text x="458" y="272" font-size="10.5" font-weight="700" fill="#0f172a">Требования монтажа и защиты:</text>
        <text x="458" y="289" font-size="10" fill="#475569">• Холодный пуск при {t_amb:+.0} °C учтён в выборе автомата C{rec_mcb_a} (Iпуск ≈ 2.2×Iраб)</text>
        <text x="458" y="305" font-size="10" fill="#475569">• Запрещено перекрещивать греющий кабель на трубе; на арматуре делать петли</text>
        <text x="20" y="356" font-size="10.5" fill="#64748b">Формула теплопотерь: q = 2π·λ·(Tподд − Tмин) / ln(Dиз/Dтр) · Kz (IEEE 515 / СП 61.13330)</text></svg>"##
    ));
    svg
}

pub fn calc_heating(cat: &Catalog, req: &HeatingReq) -> HeatingResp {
    let dn = req.dn_mm.clamp(15.0, 500.0);
    let len = req.length_m.clamp(2.0, 500.0);
    let ins = req.insul_mm.clamp(10.0, 150.0);
    let kz = req.kz.clamp(1.1, 1.5);
    let lambda = match req.insul_type.as_str() {
        "ppu" => 0.030,
        "rubber" => 0.038,
        "pe" => 0.040,
        _ => 0.042, // минеральная вата
    };
    let dt = (req.t_maint_c - req.t_amb_c).max(5.0);
    let d_out = dn + 2.0 * ins;
    let q_loss = (2.0 * PI * lambda * dt) / (d_out / dn).ln() * kz;
    let total_loss_w = q_loss * len;

    // Выбор удельной мощности кабеля и числа параллельных ниток
    let (cable_w_m, runs, ind_sku, comm_sku, max_circuit_m) = if q_loss <= 14.0 {
        (15.0, 1u32, "15НТМ2-БТ", "Freezstop-16", 100.0)
    } else if q_loss <= 23.0 {
        (25.0, 1u32, "25НТМ2-БТ", "Freezstop-25", 75.0)
    } else if q_loss <= 29.0 {
        (30.0, 1u32, "30НТМ2-БТ", "Freezstop-30", 60.0)
    } else if q_loss <= 48.0 {
        (25.0, 2u32, "25НТМ2-БТ", "Freezstop-25", 75.0)
    } else {
        (30.0, 2u32, "30НТМ2-БТ", "Freezstop-30", 60.0)
    };

    let allowance = (req.valves as f64) * 1.2 + (req.flanges as f64) * 0.5 + (req.supports as f64) * 0.6 + 2.0;
    let cable_len_m = (len * (runs as f64) + allowance).ceil().max(5.0) as u32;
    let installed_power_w = (cable_len_m as f64) * cable_w_m;
    let circuits_count = (((cable_len_m as f64) / max_circuit_m).ceil() as u32).max(1);
    let i_oper_a = installed_power_w / 230.0;
    let cold_mult = (1.7 + (-req.t_amb_c).max(0.0) * 0.018).clamp(1.7, 2.5);
    let i_start_a = i_oper_a * cold_mult;

    // Автомат C-кривой на 1 цепь (с учётом холодного пуска)
    let i_per_c = i_oper_a / (circuits_count as f64);
    let i_start_per_c = i_start_a / (circuits_count as f64);
    let rec_mcb_a = [10u32, 16, 20, 25, 32]
        .into_iter()
        .find(|&n| (n as f64) >= i_per_c * 1.25 && (n as f64) * 2.5 >= i_start_per_c)
        .unwrap_or(25);

    let note = format!(
        "Удельные теплопотери q = {q_loss:.1} Вт/м → подобран кабель {cable_w_m:.0} Вт/м ({runs} нит., итого {cable_len_m} м с учётом арматуры). Защита: {circuits_count}× АВ 1P C{rec_mcb_a} + УЗО 30 мА (тип A)."
    );

    let svg = render_heating_svg(
        dn, ins, runs, cable_w_m, q_loss, cable_len_m, circuits_count, rec_mcb_a, req.t_maint_c, req.t_amb_c,
    );

    // Хелперы для УЗО 30 мА и автомата 1P C
    let find_mcb = || {
        cat.items.iter().find(|x| {
            matches!(x.c.as_str(), "mcb" | "i_modul" | "k_din")
                && x.attr_str("poles").as_deref() == Some("1P")
                && x.attr_f64("cur") == Some(rec_mcb_a as f64)
                && x.attr_str("curve").as_deref() == Some("C")
                && x.p.is_some()
        })
    };
    let find_rcd = || {
        cat.items.iter().find(|x| {
            matches!(x.c.as_str(), "uzo" | "sd_uzo")
                && x.attr_str("poles").as_deref() == Some("2P")
                && x.attr_f64("leak") == Some(30.0)
                && x.attr_f64("cur").map(|v| v >= (rec_mcb_a as f64)).unwrap_or(false)
                && x.p.is_some()
        })
    };

    let mut kits = Vec::new();
    // 1. Промышленный комплект ССТ (НТМ2-БТ + РТМ-2000 + УЗО + АВ)
    let mut bom_sst: Vec<BomRow> = Vec::new();
    if let Some(it) = cat.find_bs("tl", ind_sku) {
        push_item(&mut bom_sst, it, cable_len_m, &format!("Пром. греющий кабель {cable_w_m:.0} Вт/м ({runs} нит., м)"));
    }
    if let Some(it) = cat.find_bs("tl", "2214069") {
        push_item(&mut bom_sst, it, 1, "Терморегулятор DIN ССТ РТМ-2000 (4 кан., RS-485)");
    }
    if let Some(rcd) = find_rcd() {
        push_item(&mut bom_sst, rcd, circuits_count, "УЗО 30 мА (обязательно по ПУЭ-7)");
    }
    if let Some(cb) = find_mcb() {
        push_item(&mut bom_sst, cb, circuits_count, &format!("Автомат защиты цепи 1P C{rec_mcb_a}"));
    }
    if !bom_sst.is_empty() {
        kits.push(finalize_kit(
            "heat_sst_ind",
            "tl",
            "heating",
            "ГК ССТ (РФ) · Промышленный обогрев труб НТМ2-БТ + РТМ-2000",
            format!("{cable_len_m} м · {:.2} кВт · {circuits_count} цеп. C{rec_mcb_a} + УЗО 30 мА", installed_power_w / 1000.0),
            bom_sst,
            vec![note.clone()],
            None,
        ));
    }

    // 2. Бюджетный комплект Теплолюкс Freezstop + ТР-510 (или ОВЕН)
    let mut bom_tl: Vec<BomRow> = Vec::new();
    if let Some(it) = cat.find_bs("tl", comm_sku) {
        push_item(&mut bom_tl, it, cable_len_m, &format!("Греющий кабель Freezstop ({runs} нит., м)"));
    }
    if let Some(it) = cat.find_bs("tl", "ТР-510") {
        push_item(&mut bom_tl, it, circuits_count.min(2), "Терморегулятор Теплолюкс ТР-510 с датчиком");
    }
    if let Some(rcd) = find_rcd() {
        push_item(&mut bom_tl, rcd, circuits_count, "УЗО 30 мА");
    }
    if let Some(cb) = find_mcb() {
        push_item(&mut bom_tl, cb, circuits_count, &format!("Автомат 1P C{rec_mcb_a}"));
    }
    if !bom_tl.is_empty() {
        kits.push(finalize_kit(
            "heat_teploluxe",
            "tl",
            "heating",
            "Теплолюкс (РФ) · Стандартный комплект Freezstop",
            format!("{cable_len_m} м · пусковой ток {i_start_a:.1} А"),
            bom_tl,
            vec![if req.zone == "ind" {
                "Для промышленных/взрывоопасных объектов используйте комплект ССТ НТМ2-БТ с защитной оплёткой.".into()
            } else {
                "Оптимальный комплект для инженерных сетей, водопроводов и ЖКХ.".into()
            }],
            None,
        ));
    }

    HeatingResp {
        q_loss_w_m: (q_loss * 10.0).round() / 10.0,
        total_loss_w: total_loss_w.round(),
        cable_w_m,
        runs_parallel: runs,
        cable_len_m,
        installed_power_w: installed_power_w.round(),
        i_oper_a: (i_oper_a * 10.0).round() / 10.0,
        i_start_a: (i_start_a * 10.0).round() / 10.0,
        circuits_count,
        rec_mcb_a,
        lambda_w_mk: lambda,
        note,
        svg,
        kits,
    }
}
