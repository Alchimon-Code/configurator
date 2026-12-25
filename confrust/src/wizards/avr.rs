use crate::catalog::Catalog;
use crate::wizards::{finalize_kit, push_item, BomRow, Kit};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
pub struct AvrReq {
    #[serde(default = "d_scheme")]
    pub scheme: String, // "2to1" | "2to2" | "grid_gen"
    #[serde(default = "d_cur")]
    pub current_a: f64,
    #[serde(default = "d_poles")]
    pub poles: String, // "3P" | "4P"
    #[serde(default = "d_arch")]
    pub arch: String, // "auto" | "contactor" | "ats" | "mccb"
    #[serde(default = "d_ctrl")]
    pub ctrl: String, // "plc" | "relay"
    #[serde(default = "d_true")]
    pub ups_ctrl: bool,
    #[serde(default = "d_true")]
    pub add_cab: bool,
}
fn d_scheme() -> String { "2to1".into() }
fn d_cur() -> f64 { 63.0 }
fn d_poles() -> String { "3P".into() }
fn d_arch() -> String { "auto".into() }
fn d_ctrl() -> String { "plc".into() }
fn d_true() -> bool { true }

#[derive(Debug, Clone, Serialize)]
pub struct AvrResp {
    pub scheme: String,
    pub scheme_title: String,
    pub current_a: f64,
    pub poles: String,
    pub arch_used: String,
    pub arch_label: String,
    pub p_max_kw: f64,
    pub switch_time_ms: u32,
    pub incomer_bus: String,
    pub neutral_note: String,
    pub neutral_warn: bool,
    pub svg: String,
    pub kits: Vec<Kit>,
}

fn xml_esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn pick_std_current(i: f64) -> f64 {
    for s in [16.0, 25.0, 32.0, 40.0, 50.0, 63.0, 80.0, 100.0, 125.0, 160.0, 200.0, 250.0, 315.0, 400.0, 500.0, 630.0, 800.0, 1000.0, 1250.0, 1600.0] {
        if s >= i - 0.01 { return s; }
    }
    1600.0
}

fn recommend_bus(i: f64, poles: &str) -> String {
    let n = if poles == "4P" { 5 } else { 4 };
    if i <= 25.0 { format!("ВВГнг(А)-LS {n}×4 мм²") }
    else if i <= 40.0 { format!("ВВГнг(А)-LS {n}×10 мм²") }
    else if i <= 63.0 { format!("ВВГнг(А)-LS {n}×16 мм²") }
    else if i <= 100.0 { format!("ВВГнг(А)-LS {n}×25 мм²") }
    else if i <= 160.0 { format!("ВВГнг(А)-LS {n}×50 мм² / шина Cu 15×3") }
    else if i <= 250.0 { format!("Шина Cu М1Т 25×4 мм (100 мм²)") }
    else if i <= 400.0 { format!("Шина Cu М1Т 40×5 мм (200 мм²)") }
    else if i <= 630.0 { format!("Шина Cu М1Т 50×6 мм (300 мм²)") }
    else { format!("Шина Cu М1Т 2×(50×8) мм") }
}

fn render_avr_svg(
    scheme: &str,
    in_a: f64,
    poles: &str,
    arch: &str,
    ctrl: &str,
    ups_ctrl: bool,
    p_max_kw: f64,
) -> String {
    let w = 900.0;
    let h = 470.0;
    let is_sec = scheme == "2to2";
    let is_gen = scheme == "grid_gen";
    let x1 = 230.0;
    let x2 = 670.0;
    let xm = 450.0;
    let sw_pfx = match arch {
        "contactor" => "KM",
        "ats" => "QS",
        _ => "QF-M",
    };

    let mut svg = String::with_capacity(8192);
    svg.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w:.0} {h:.0}" width="100%" style="max-height:480px;background:#ffffff;border-radius:8px;font-family:Segoe UI,Arial,sans-serif">
        <defs><pattern id="agrid" width="20" height="20" patternUnits="userSpaceOnUse"><path d="M 20 0 L 0 0 0 20" fill="none" stroke="#f1f5f9" stroke-width="0.7"/></pattern></defs>
        <rect x="0" y="0" width="{w:.0}" height="{h:.0}" fill="url(#agrid)"/>
        <rect x="8" y="8" width="{:.0}" height="{:.0}" rx="4" fill="none" stroke="#0f172a" stroke-width="1.6"/>
        <text x="24" y="32" font-size="14" font-weight="700" fill="#0f172a">Однолинейная схема АВР · {} · ~400 В {} · Iн = {in_a:.0} А (до {p_max_kw:.1} кВт)</text>
        <text x="{:.0}" y="32" text-anchor="end" font-size="11.5" fill="#475569">ГОСТ 2.702 / ЕСКД</text>"##,
        w - 16.0,
        h - 16.0,
        match scheme {
            "2to2" => "2 ввода + секционный (2 из 3)",
            "grid_gen" => "Сеть + ДГУ (автозапуск)",
            _ => "2 ввода → 1 шина",
        },
        xml_esc(poles),
        w - 22.0
    ));

    // Источники питания (Ввод 1 и Ввод 2 / ДГУ)
    svg.push_str(&format!(
        r##"<rect x="{:.0}" y="48" width="168" height="32" rx="4" fill="#dbeafe" stroke="#1d4ed8" stroke-width="1.6"/>
        <text x="{x1:.0}" y="68" text-anchor="middle" font-size="12" font-weight="700" fill="#1e3a8a">ВВОД №1 (Основной)</text>"##,
        x1 - 84.0
    ));
    if is_gen {
        svg.push_str(&format!(
            r##"<rect x="{:.0}" y="48" width="184" height="32" rx="4" fill="#fef3c7" stroke="#d97706" stroke-width="1.6"/>
            <circle cx="{:.0}" cy="64" r="11" fill="#ffffff" stroke="#b45309" stroke-width="1.6"/>
            <text x="{:.0}" y="68" text-anchor="middle" font-size="11" font-weight="700" fill="#b45309">G</text>
            <text x="{:.0}" y="68" text-anchor="middle" font-size="12" font-weight="700" fill="#92400e">ДГУ ~400 В (Резерв)</text>"##,
            x2 - 92.0, x2 - 72.0, x2 - 72.0, x2 + 12.0
        ));
    } else {
        svg.push_str(&format!(
            r##"<rect x="{:.0}" y="48" width="168" height="32" rx="4" fill="#e0f2fe" stroke="#0369a1" stroke-width="1.6"/>
            <text x="{x2:.0}" y="68" text-anchor="middle" font-size="12" font-weight="700" fill="#0c4a6e">ВВОД №2 (Резервный)</text>"##,
            x2 - 84.0
        ));
    }

    // Две вертикальные силовые линии + Вводные QF1/QF2 + РКФ KV1/KV2 + Коммутация KM1/KM2
    for (idx, &x) in [x1, x2].iter().enumerate() {
        let n = idx + 1;
        // Линия от источника до QF
        svg.push_str(&format!(
            r##"<line x1="{x:.0}" y1="80" x2="{x:.0}" y2="112" stroke="#0f172a" stroke-width="2.2"/>
            <line x1="{x:.0}" y1="146" x2="{x:.0}" y2="210" stroke="#0f172a" stroke-width="2.2"/>
            <line x1="{x:.0}" y1="252" x2="{x:.0}" y2="338" stroke="#0f172a" stroke-width="2.4"/>"##
        ));
        // УГО вводного автомата QF1 / QF2
        svg.push_str(&format!(
            r##"<line x1="{x:.0}" y1="112" x2="{:.0}" y2="144" stroke="#0f172a" stroke-width="2.4"/>
            <line x1="{:.0}" y1="108" x2="{:.0}" y2="116" stroke="#0f172a" stroke-width="1.8"/>
            <line x1="{:.0}" y1="116" x2="{:.0}" y2="108" stroke="#0f172a" stroke-width="1.8"/>
            <text x="{:.0}" y="126" font-size="12" font-weight="700" fill="#0f172a">QF{n}</text>
            <text x="{:.0}" y="140" font-size="10.5" fill="#475569">{poles} {in_a:.0} А</text>"##,
            x - 13.0,
            x - 4.0, x + 4.0,
            x - 4.0, x + 4.0,
            x + 14.0,
            x + 14.0
        ));
        // РКФ (KV1 / KV2) сбоку до силового переключателя
        let kx = if idx == 0 { x - 115.0 } else { x + 55.0 };
        let tx = if idx == 0 { kx + 60.0 } else { kx };
        svg.push_str(&format!(
            r##"<line x1="{x:.0}" y1="176" x2="{tx:.0}" y2="176" stroke="#64748b" stroke-width="1.2" stroke-dasharray="4 3"/>
            <circle cx="{x:.0}" cy="176" r="3" fill="#0f172a"/>
            <rect x="{kx:.0}" y="160" width="60" height="32" rx="3" fill="#f8fafc" stroke="#475569" stroke-width="1.4"/>
            <text x="{:.0}" y="175" text-anchor="middle" font-size="10.5" font-weight="700" fill="#0f172a">KV{n}</text>
            <text x="{:.0}" y="187" text-anchor="middle" font-size="9" fill="#475569">РКФ 3Ф</text>"##,
            kx + 30.0, kx + 30.0
        ));
        // Силовой коммутационный аппарат KM1/KM2 или QS1/QS2 или QF-M
        svg.push_str(&format!(
            r##"<rect x="{:.0}" y="210" width="36" height="42" rx="4" fill="#eff6ff" stroke="#1d4ed8" stroke-width="1.8"/>
            <line x1="{x:.0}" y1="214" x2="{:.0}" y2="246" stroke="#1d4ed8" stroke-width="2.4"/>
            <text x="{:.0}" y="229" font-size="12" font-weight="700" fill="#1d4ed8">{sw_pfx}{n}</text>
            <text x="{:.0}" y="244" font-size="10" fill="#475569">{poles} {in_a:.0} А</text>"##,
            x - 18.0, x - 10.0,
            x + 25.0, x + 25.0
        ));
    }

    // Механическая + электрическая блокировка между KM1 и KM2
    svg.push_str(&format!(
        r##"<line x1="{:.0}" y1="231" x2="{:.0}" y2="231" stroke="#dc2626" stroke-width="1.4" stroke-dasharray="6 4"/>
        <polygon points="{xm:.0},219 {:.0},241 {:.0},241" fill="#fee2e2" stroke="#dc2626" stroke-width="1.5"/>
        <text x="{xm:.0}" y="237" text-anchor="middle" font-size="10" font-weight="700" fill="#991b1b">M</text>
        <text x="{xm:.0}" y="212" text-anchor="middle" font-size="10" fill="#991b1b">Мех. + эл. блокировка</text>"##,
        x1 + 18.0, x2 - 18.0, xm - 12.0, xm + 12.0
    ));

    // Контроллер АВР (A1) + опциональный ИБП цепей управления (UZ1)
    let ctrl_txt = if ctrl == "plc" { "ОВЕН ПР200 / АВР" } else { "Логика РКФ + реле" };
    svg.push_str(&format!(
        r##"<rect x="{:.0}" y="114" width="152" height="58" rx="5" fill="#ecfdf5" stroke="#059669" stroke-width="1.7"/>
        <text x="{xm:.0}" y="135" text-anchor="middle" font-size="12" font-weight="700" fill="#065f46">A1 · Контроллер АВР</text>
        <text x="{xm:.0}" y="151" text-anchor="middle" font-size="10" fill="#047857">{ctrl_txt}</text>
        <text x="{xm:.0}" y="164" text-anchor="middle" font-size="9.5" fill="#475569">{}</text>
        <line x1="{:.0}" y1="143" x2="{:.0}" y2="210" stroke="#059669" stroke-width="1.1" stroke-dasharray="4 3"/>
        <line x1="{:.0}" y1="143" x2="{:.0}" y2="210" stroke="#059669" stroke-width="1.1" stroke-dasharray="4 3"/>"##,
        xm - 76.0,
        if is_gen { "Пуск/Стоп ДГУ + прогрев" } else if is_sec { "Логика «2 из 3» (секц.)" } else { "Приоритет Ввод 1 / автовозврат" },
        xm - 76.0, x1 + 12.0,
        xm + 76.0, x2 - 12.0
    ));
    if ups_ctrl {
        svg.push_str(&format!(
            r##"<rect x="{:.0}" y="264" width="152" height="36" rx="4" fill="#fef9c3" stroke="#ca8a04" stroke-width="1.4"/>
            <text x="{xm:.0}" y="280" text-anchor="middle" font-size="10.5" font-weight="700" fill="#854d0e">UZ1 · ИБП цепей упр.</text>
            <text x="{xm:.0}" y="293" text-anchor="middle" font-size="9.5" fill="#a16207">СКАТ-2400 DIN (=24В + АКБ)</text>
            <line x1="{xm:.0}" y1="264" x2="{xm:.0}" y2="172" stroke="#ca8a04" stroke-width="1.1" stroke-dasharray="3 3"/>"##,
            xm - 76.0
        ));
    }

    // Шины нагрузки: 1 общая шина (2to1 / grid_gen) ИЛИ 2 секции + секционник (2to2)
    if is_sec {
        svg.push_str(&format!(
            r##"<line x1="110" y1="338" x2="390" y2="338" stroke="#0f172a" stroke-width="4"/>
            <line x1="510" y1="338" x2="790" y2="338" stroke="#0f172a" stroke-width="4"/>
            <rect x="406" y="320" width="88" height="36" rx="4" fill="#fff7ed" stroke="#ea580c" stroke-width="1.8"/>
            <line x1="390" y1="338" x2="406" y2="338" stroke="#0f172a" stroke-width="2.4"/>
            <line x1="494" y1="338" x2="510" y2="338" stroke="#0f172a" stroke-width="2.4"/>
            <text x="{xm:.0}" y="336" text-anchor="middle" font-size="11.5" font-weight="700" fill="#c2410c">{sw_pfx}3 (Секц.)</text>
            <text x="{xm:.0}" y="350" text-anchor="middle" font-size="9.5" fill="#9a3412">{poles} {in_a:.0} А</text>
            <text x="115" y="328" font-size="11" font-weight="700" fill="#334155">СЕКЦИЯ ШИН 1</text>
            <text x="785" y="328" text-anchor="end" font-size="11" font-weight="700" fill="#334155">СЕКЦИЯ ШИН 2</text>"##
        ));
        for &fx in &[150.0, 230.0, 310.0, 590.0, 670.0, 750.0] {
            svg.push_str(&format!(
                r##"<line x1="{fx:.0}" y1="338" x2="{fx:.0}" y2="410" stroke="#0f172a" stroke-width="1.8"/>
                <polygon points="{fx:.0},414 {:.0},402 {:.0},402" fill="#0f172a"/>"##,
                fx - 4.0, fx + 4.0
            ));
        }
        svg.push_str(r##"<text x="230" y="432" text-anchor="middle" font-size="11" fill="#475569">Отходящие линии Секции 1</text>
        <text x="670" y="432" text-anchor="middle" font-size="11" fill="#475569">Отходящие линии Секции 2</text>"##);
    } else {
        svg.push_str(r##"<line x1="120" y1="338" x2="780" y2="338" stroke="#0f172a" stroke-width="4.2"/>
        <text x="125" y="328" font-size="11.5" font-weight="700" fill="#334155">СБОРНАЯ ШИНА НАГРУЗКИ (L1, L2, L3, N, PE)</text>"##);
        for (i, &fx) in [180.0, 315.0, 450.0, 585.0, 720.0].iter().enumerate() {
            svg.push_str(&format!(
                r##"<line x1="{fx:.0}" y1="338" x2="{fx:.0}" y2="406" stroke="#0f172a" stroke-width="1.8"/>
                <polygon points="{fx:.0},412 {:.0},400 {:.0},400" fill="#0f172a"/>
                <text x="{fx:.0}" y="429" text-anchor="middle" font-size="10.5" fill="#475569">Гр. {}</text>"##,
                fx - 4.0, fx + 4.0, i + 1
            ));
        }
    }

    svg.push_str("</svg>");
    svg
}

pub fn calc_avr(cat: &Catalog, req: &AvrReq) -> AvrResp {
    let in_a = pick_std_current(req.current_a.clamp(16.0, 1600.0));
    let poles = if req.poles == "4P" { "4P" } else { "3P" };
    let scheme = match req.scheme.as_str() {
        "2to2" => "2to2",
        "grid_gen" => "grid_gen",
        _ => "2to1",
    };
    let arch_used = match req.arch.as_str() {
        "contactor" => "contactor",
        "ats" => "ats",
        "mccb" => "mccb",
        _ => {
            if in_a <= 63.0 {
                "contactor"
            } else if in_a <= 250.0 {
                "ats"
            } else {
                "mccb"
            }
        }
    };
    let arch_label = match arch_used {
        "contactor" => "На контакторах с мех. блокировкой",
        "ats" => "Моноблок АВР (PC-класс / ATS)",
        _ => "На силовых MCCB с мотор-приводами",
    };
    let scheme_title = match scheme {
        "2to2" => "2 ввода + секционный выключатель (логика 2 из 3)",
        "grid_gen" => "Основная сеть + ДГУ (автозапуск генератора)",
        _ => "2 независимых ввода → 1 общая шина (2 в 1)",
    };
    let switch_time_ms = if scheme == "grid_gen" {
        15_000
    } else {
        match arch_used {
            "contactor" => 120,
            "ats" => 650,
            _ => 1400,
        }
    };
    let p_max_kw = ((3.0_f64.sqrt() * 0.4 * in_a * 0.90) * 10.0).round() / 10.0;
    let incomer_bus = recommend_bus(in_a, poles);
    let (neutral_warn, neutral_note) = if scheme == "grid_gen" && poles == "3P" {
        (
            true,
            "ВНИМАНИЕ (ПУЭ-7 / ГОСТ Р 50571): для схемы «Сеть + ДГУ» рекомендуется 4-полюсное (4P) переключение с разрывом нейтрали N для исключения уравнительных токов между нейтралью сети и генератора.".into(),
        )
    } else if poles == "4P" {
        (false, "4-полюсное переключение (L1, L2, L3 + N) обеспечивает гальваническое разделение нейтралей двух источников.".into())
    } else {
        (false, "3-полюсное переключение (L1, L2, L3) допустимо при общей глухозаземлённой нейтрали от одной ТП (TN-S / TN-C-S).".into())
    };

    let sw_qty: u32 = if scheme == "2to2" { 3 } else { 2 };
    let svg = render_avr_svg(scheme, in_a, poles, arch_used, &req.ctrl, req.ups_ctrl, p_max_kw);

    // Сборка 3 готовых комплектов: КЭАЗ/ОВЕН (РФ), IEK/EKF (бюджет), HYUNDAI/CHINT (промышленный)
    let mut kits = Vec::new();
    let specs: &[(&str, &str, &str, &[&str])] = &[
        ("avr_rf", "АВР Промышленный РФ (КЭАЗ + ОВЕН + Бастион)", "k", &["k", "kn"]),
        ("avr_eco", "АВР Оптимальный (IEK / EKF + Меандр)", "i", &["i", "e"]),
        ("avr_ind", "АВР Высокой мощности (HYUNDAI / CHINT)", "hy", &["hy", "n"]),
    ];

    for &(kid, title, brand_id, pref_brands) in specs {
        let mut bom: Vec<BomRow> = Vec::new();
        // 1. Вводные автоматы QF1, QF2
        let cb_cats: &[&str] = if in_a <= 63.0 {
            &["mcb", "k_din", "i_modul", "sd_break", "tdm_mod"]
        } else {
            &["mccb", "k_power", "hy_pwr", "kn_pwr", "acb"]
        };
        let is_cb = |x: &crate::models::Item| -> bool {
            let nl = x.n.to_lowercase();
            !nl.contains("привод") && !nl.contains("контакт") && !nl.contains("расцепит") && !nl.contains("рукоят") && !nl.contains("катуш") && !nl.contains("переходн")
        };
        let qf = cat
            .items
            .iter()
            .filter(|x| pref_brands.contains(&x.b.as_str()) && cb_cats.contains(&x.c.as_str()) && is_cb(x))
            .filter(|x| x.attr_str("poles").as_deref() == Some(poles) || x.attr_str("poles").as_deref() == Some("3P"))
            .filter(|x| x.attr_f64("cur").map(|c| c >= in_a * 0.98 && c <= in_a * 1.35).unwrap_or(false))
            .min_by(|a, b| a.p.unwrap_or(1e9).total_cmp(&b.p.unwrap_or(1e9)))
            .or_else(|| {
                cat.items
                    .iter()
                    .filter(|x| cb_cats.contains(&x.c.as_str()) && is_cb(x))
                    .filter(|x| x.attr_f64("cur").map(|c| c >= in_a * 0.98 && c <= in_a * 1.35).unwrap_or(false))
                    .min_by(|a, b| a.p.unwrap_or(1e9).total_cmp(&b.p.unwrap_or(1e9)))
            });
        if let Some(it) = qf {
            push_item(&mut bom, it, 2, "Вводные автоматы QF1, QF2");
        }

        // 2. Коммутационные аппараты KM1..KM3 / ATS / MCCB-M
        if arch_used == "contactor" {
            let km = cat
                .items
                .iter()
                .filter(|x| pref_brands.contains(&x.b.as_str()) && matches!(x.c.as_str(), "km" | "k_ctrl" | "sd_ctrl" | "i_switch"))
                .filter(|x| x.attr_f64("cur").map(|c| c >= in_a * 0.95 && c <= in_a * 1.5).unwrap_or(false))
                .min_by(|a, b| a.p.unwrap_or(1e9).total_cmp(&b.p.unwrap_or(1e9)))
                .or_else(|| {
                    cat.items
                        .iter()
                        .filter(|x| matches!(x.c.as_str(), "km" | "k_ctrl"))
                        .filter(|x| x.attr_f64("cur").map(|c| c >= in_a * 0.95 && c <= in_a * 1.6).unwrap_or(false))
                        .min_by(|a, b| a.p.unwrap_or(1e9).total_cmp(&b.p.unwrap_or(1e9)))
                });
            if let Some(it) = km {
                push_item(&mut bom, it, sw_qty, "Силовые контакторы АВР (с мех. блокировкой)");
            }
        } else {
            // Моноблок АВР или силовые MCCB с мотор-приводом
            let ats = cat
                .items
                .iter()
                .filter(|x| {
                    let nl = x.n.to_lowercase();
                    nl.contains("авр") || nl.contains("nz7") || nl.contains("tsr") || nl.contains("переключатель")
                })
                .filter(|x| x.attr_f64("cur").map(|c| c >= in_a * 0.95 && c <= in_a * 1.6).unwrap_or(true))
                .min_by(|a, b| a.p.unwrap_or(1e9).total_cmp(&b.p.unwrap_or(1e9)));
            if let Some(it) = ats {
                let q = if arch_used == "ats" && scheme != "2to2" { 1 } else { sw_qty };
                push_item(&mut bom, it, q, if arch_used == "ats" { "Моноблок АВР / переключатель" } else { "Силовые выключатели с приводом" });
            } else if let Some(it) = qf {
                push_item(&mut bom, it, sw_qty, "Силовые выключатели АВР под мотор-привод");
            }
        }

        // 3. Контроль фаз РКФ KV1, KV2 (Меандр / Новатек / EKF)
        if let Some(rkf) = cat
            .items
            .iter()
            .filter(|x| matches!(x.c.as_str(), "z_prot" | "z_relay" | "nv_rel" | "relay"))
            .filter(|x| {
                let nl = x.n.to_lowercase();
                nl.contains("ркф") || nl.contains("контроля фаз") || nl.contains("рнпп")
            })
            .min_by(|a, b| a.p.unwrap_or(1e9).total_cmp(&b.p.unwrap_or(1e9)))
        {
            push_item(&mut bom, rkf, 2, "Реле контроля фаз KV1, KV2");
        }

        // 4. Контроллер АВР (ОВЕН ПР200 / ТДС-Прибор) или реле времени/промежуточные
        if req.ctrl == "plc" {
            if let Some(pr) = cat.find_bs("o", "ПР200-24.2.2.0").or_else(|| {
                cat.items.iter().find(|x| x.b == "o" && x.c == "o_pr" && x.n.contains("ПР200"))
            }) {
                push_item(&mut bom, pr, 1, "Контроллер логики АВР (экран + RS-485)");
            }
        } else if let Some(rel) = cat.find_bs("st", "РПМ-2-24DC").or_else(|| {
            cat.items.iter().find(|x| matches!(x.c.as_str(), "st_rel" | "sh_rel" | "relay") && x.p.is_some())
        }) {
            push_item(&mut bom, rel, 4, "Реле логики и блокировки цепей АВР");
        }

        // 5. ИБП цепей управления (Бастион СКАТ-2400 DIN)
        if req.ups_ctrl {
            if let Some(ups) = cat.find_bs("ba", "СКАТ-2400 DIN").or_else(|| cat.find_bs("mw", "HDR-60-24")) {
                push_item(&mut bom, ups, 1, "Бесперебойное питание цепей упр. =24В");
            }
        }

        // 6. Корпус шкафа НКУ IP54
        if req.add_cab {
            let min_h = if in_a >= 250.0 { 1200.0 } else if in_a >= 100.0 { 800.0 } else { 600.0 };
            let min_w = if in_a >= 250.0 { 800.0 } else { 600.0 };
            if let Some(cab) = cat
                .items
                .iter()
                .filter(|x| matches!(x.c.as_str(), "p_cab" | "enc" | "dk_enc"))
                .filter(|x| {
                    x.attr_f64("h").unwrap_or(0.0) >= min_h
                        && x.attr_f64("w").unwrap_or(0.0) >= min_w
                        && x.p.is_some()
                })
                .min_by(|a, b| a.p.unwrap_or(1e9).total_cmp(&b.p.unwrap_or(1e9)))
            {
                push_item(&mut bom, cab, 1, "Шкаф НКУ для сборки АВР");
            }
        }

        if !bom.is_empty() {
            let notes = vec![
                format!("Схема: {scheme_title} · Номинал {in_a:.0} А ({poles}) · Время переключения ~{switch_time_ms} мс."),
                format!("Ошиновка / ввод: {incomer_bus}."),
            ];
            kits.push(finalize_kit(kid, brand_id, "power", title, arch_label, bom, notes, None));
        }
    }

    AvrResp {
        scheme: scheme.into(),
        scheme_title: scheme_title.into(),
        current_a: in_a,
        poles: poles.into(),
        arch_used: arch_used.into(),
        arch_label: arch_label.into(),
        p_max_kw,
        switch_time_ms,
        incomer_bus,
        neutral_note,
        neutral_warn,
        svg,
        kits,
    }
}
