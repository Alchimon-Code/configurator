use crate::catalog::Catalog;
use crate::models::{ExportRow, ProjectMeta};
use crate::wizards::sld::{calc_sld, SldReq};
use crate::wizards::{finalize_kit, push_item, BomRow, Kit};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

#[derive(Debug, Clone, Deserialize)]
pub struct WiringReq {
    #[serde(default)]
    pub rows: Vec<ExportRow>,
    #[serde(default = "d_title")]
    pub title: String,
    #[serde(default = "d_supply")]
    pub supply: String, // "3P400" | "1P230"
    #[serde(default = "d_ip")]
    pub ip: String,
    #[serde(default = "d_ctrl_v")]
    pub ctrl_v: String, // "24DC" | "230AC"
}
fn d_title() -> String { "ШУН-1 / ЩР-1".into() }
fn d_supply() -> String { "3P400".into() }
fn d_ip() -> String { "IP54".into() }
fn d_ctrl_v() -> String { "24DC".into() }

#[derive(Debug, Clone, Serialize)]
pub struct WireRow {
    pub wire_tag: String,
    pub from_pt: String,
    pub to_pt: String,
    pub wire_type: String,
    pub cs_mm2: f64,
    pub color: String,
    pub color_hex: String,
    pub ferrule: String,
    pub len_m: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct WireSummary {
    pub wire_desc: String,
    pub color: String,
    pub cs_mm2: f64,
    pub wires_count: usize,
    pub total_m: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PsiItem {
    pub code: String,
    pub check: String,
    pub norm: String,
    pub criterion: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct WiringResp {
    pub title: String,
    pub supply: String,
    pub ip: String,
    pub i_rated_a: f64,
    pub is_demo: bool,
    pub wires: Vec<WireRow>,
    pub summary: Vec<WireSummary>,
    pub total_wire_m: f64,
    pub total_ferrules: usize,
    pub labels_svg: String,
    pub psi_checks: Vec<PsiItem>,
    pub kit: Kit,
}

fn xml_esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn wire_cs_for_cur(cur_a: f64) -> f64 {
    if cur_a <= 10.0 { 1.5 }
    else if cur_a <= 20.0 { 2.5 }
    else if cur_a <= 32.0 { 4.0 }
    else if cur_a <= 50.0 { 6.0 }
    else if cur_a <= 80.0 { 10.0 }
    else if cur_a <= 100.0 { 16.0 }
    else if cur_a <= 160.0 { 25.0 }
    else { 35.0 }
}

fn render_labels_svg(title: &str, supply: &str, ip: &str, i_rated: f64, dev_tags: &[String], wire_tags: &[String]) -> String {
    let w = 880.0;
    let h = 390.0;
    let mut svg = String::with_capacity(8192);
    svg.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w:.0} {h:.0}" width="100%" style="max-height:400px;background:#ffffff;border-radius:8px;font-family:Segoe UI,Arial,sans-serif">
        <rect x="0" y="0" width="{w:.0}" height="{h:.0}" fill="#ffffff"/>
        <text x="18" y="24" font-size="13.5" font-weight="700" fill="#0f172a">Лист маркировки и шильдиков (готово к печати на термопринтере / гравировке)</text>"##
    ));

    // 1. Паспортный шильдик шкафа (чёрный фон / белая гравировка)
    svg.push_str(&format!(
        r##"<rect x="18" y="38" width="286" height="92" rx="5" fill="#0f172a" stroke="#334155" stroke-width="2"/>
        <circle cx="30" cy="50" r="3" fill="#94a3b8"/><circle cx="292" cy="50" r="3" fill="#94a3b8"/>
        <circle cx="30" cy="118" r="3" fill="#94a3b8"/><circle cx="292" cy="118" r="3" fill="#94a3b8"/>
        <text x="161" y="64" text-anchor="middle" font-size="16" font-weight="700" fill="#ffffff">{}</text>
        <text x="161" y="84" text-anchor="middle" font-size="11" fill="#e2e8f0">{} · 50 Гц · Iн = {i_rated:.0} А · {}</text>
        <text x="161" y="102" text-anchor="middle" font-size="10" fill="#cbd5e1">ГОСТ IEC 61439-1 · Собрано по проекту ConfRust</text>
        <text x="161" y="118" text-anchor="middle" font-size="9.5" fill="#94a3b8">ВНИМАНИЕ! Перед вскрытием снять напряжение</text>"##,
        xml_esc(title),
        if supply == "1P230" { "~230 В (1Ф)" } else { "~400/230 В (3Ф)" },
        xml_esc(ip)
    ));

    // 2. Дверные таблички арматуры (гравировка 27×18 мм)
    svg.push_str(r##"<text x="324" y="48" font-size="11.5" font-weight="700" fill="#334155">Шильдики на дверь шкафа (под арматуру Ø22.5)</text>"##);
    let door_plates: &[(&str, &str, &str)] = &[
        ("HL1 · СЕТЬ", "#fef9c3", "#854d0e"),
        ("HL2 · РАБОТА", "#dcfce7", "#166534"),
        ("HL3 · АВАРИЯ", "#fee2e2", "#991b1b"),
        ("SB1 · ПУСК", "#dcfce7", "#166534"),
        ("SB2 · СТОП", "#fee2e2", "#991b1b"),
        ("SA1 · АВТО/РУЧН", "#e0f2fe", "#075985"),
    ];
    for (i, &(txt, bg, fg)) in door_plates.iter().enumerate() {
        let col = (i % 3) as f64;
        let row = (i / 3) as f64;
        let x = 324.0 + col * 180.0;
        let y = 58.0 + row * 38.0;
        svg.push_str(&format!(
            r##"<rect x="{x:.0}" y="{y:.0}" width="170" height="30" rx="3" fill="{bg}" stroke="{fg}" stroke-width="1.2"/>
            <text x="{:.0}" y="{:.0}" text-anchor="middle" font-size="11.5" font-weight="700" fill="{fg}">{txt}</text>"##,
            x + 85.0, y + 19.0
        ));
    }

    // 3. Бирки аппаратов (15×8 мм)
    svg.push_str(r##"<text x="18" y="156" font-size="11.5" font-weight="700" fill="#334155">Бирки аппаратов на DIN-рейках и монтажной панели</text>"##);
    for (i, tag) in dev_tags.iter().take(18).enumerate() {
        let col = (i % 9) as f64;
        let row = (i / 9) as f64;
        let x = 18.0 + col * 94.0;
        let y = 166.0 + row * 32.0;
        svg.push_str(&format!(
            r##"<rect x="{x:.0}" y="{y:.0}" width="86" height="24" rx="2" fill="#f8fafc" stroke="#475569" stroke-width="1.1"/>
            <text x="{:.0}" y="{:.0}" text-anchor="middle" font-size="11" font-weight="700" fill="#0f172a">{}</text>"##,
            x + 43.0, y + 16.0, xml_esc(tag)
        ));
    }

    // 4. Кембрики / маркировка жил (жёлтые гильзы ПВХ)
    svg.push_str(r##"<text x="18" y="252" font-size="11.5" font-weight="700" fill="#334155">Кембрики маркировки проводников (ПВХ трубка / термоусадка)</text>"##);
    for (i, wt) in wire_tags.iter().take(24).enumerate() {
        let col = (i % 8) as f64;
        let row = (i / 8) as f64;
        let x = 18.0 + col * 106.0;
        let y = 264.0 + row * 36.0;
        let bg = if wt.starts_with("PE") { "#bef264" } else if wt.starts_with('N') { "#dbeafe" } else if wt.starts_with("24") || wt.starts_with("0V") { "#e0e7ff" } else { "#fef08a" };
        svg.push_str(&format!(
            r##"<rect x="{x:.0}" y="{y:.0}" width="98" height="26" rx="4" fill="{bg}" stroke="#64748b" stroke-width="1"/>
            <text x="{:.0}" y="{:.0}" text-anchor="middle" font-size="10.5" font-weight="700" fill="#0f172a">{}</text>"##,
            x + 49.0, y + 17.0, xml_esc(wt)
        ));
    }

    svg.push_str("</svg>");
    svg
}

pub fn calc_wiring(cat: &Catalog, req: &WiringReq) -> WiringResp {
    let title = if req.title.trim().is_empty() { "ШУН-1 / ЩР-1" } else { req.title.trim() };
    let ip = if req.ip.trim().is_empty() { "IP54" } else { req.ip.trim() };
    let sld = calc_sld(
        cat,
        &SldReq {
            rows: req.rows.clone(),
            title: title.into(),
            supply: req.supply.clone(),
            earthing: "TN-S".into(),
            ks: 0.75,
            cos_phi: 0.90,
        },
    );

    let mut wires: Vec<WireRow> = Vec::new();
    let mut dev_tags: Vec<String> = vec![sld.incomer.tag.clone(), "XT1".into(), "PE".into(), "N".into()];

    // 1. Вводные силовые соединения: Вводной QF1 -> распредшина / кросс-модуль
    let inc_cs = wire_cs_for_cur(sld.incomer.cur_a);
    let phases: &[(&str, &str, &str)] = if req.supply == "1P230" {
        &[("L1", "Коричневый (L1)", "#78350f")]
    } else {
        &[
            ("L1", "Коричневый (L1)", "#78350f"),
            ("L2", "Чёрный (L2)", "#0f172a"),
            ("L3", "Серый (L3)", "#64748b"),
        ]
    };
    for (idx, &(ph, col, hex)) in phases.iter().enumerate() {
        let term = (idx + 1) * 2;
        wires.push(WireRow {
            wire_tag: format!("{ph}-0"),
            from_pt: format!("{}:{term}", sld.incomer.tag),
            to_pt: format!("Кросс-модуль ({ph})"),
            wire_type: format!("ПуГВ 1×{inc_cs}"),
            cs_mm2: inc_cs,
            color: col.into(),
            color_hex: hex.into(),
            ferrule: if inc_cs <= 10.0 { format!("НШВИ {inc_cs} ×2") } else { format!("ТМЛ {inc_cs:.0} ×2") },
            len_m: 0.7,
        });
    }
    wires.push(WireRow {
        wire_tag: "N-0".into(),
        from_pt: "Ввод N (XT0:N)".into(),
        to_pt: "Шина N (синяя)".into(),
        wire_type: format!("ПуГВ 1×{inc_cs}"),
        cs_mm2: inc_cs,
        color: "Синий (N)".into(),
        color_hex: "#2563eb".into(),
        ferrule: format!("НШВИ {inc_cs} ×2"),
        len_m: 0.8,
    });
    wires.push(WireRow {
        wire_tag: "PE-0".into(),
        from_pt: "Ввод PE (Шина PE)".into(),
        to_pt: "Дверь шкафа / панель (шпилька M6)".into(),
        wire_type: "ПуГВ 1×6".into(),
        cs_mm2: 6.0,
        color: "Жёлто-зелёный (PE)".into(),
        color_hex: "#65a30d".into(),
        ferrule: "НКИ 6-6 ×2".into(),
        len_m: 0.9,
    });

    // 2. Отходящие фидеры из SLD: Кросс-модуль -> QFi -> XTi
    for (fi, f) in sld.feeders.iter().enumerate() {
        dev_tags.push(f.tag.clone());
        let cs = wire_cs_for_cur(f.cur_a);
        let n_idx = fi + 1;
        if f.poles >= 3 {
            for (pi, &(ph, col, hex)) in [
                ("L1", "Коричневый (L1)", "#78350f"),
                ("L2", "Чёрный (L2)", "#0f172a"),
                ("L3", "Серый (L3)", "#64748b"),
            ].iter().enumerate() {
                let t_in = pi * 2 + 1;
                let t_out = pi * 2 + 2;
                wires.push(WireRow {
                    wire_tag: format!("{ph}-{n_idx}"),
                    from_pt: format!("Кросс ({ph})"),
                    to_pt: format!("{}:{t_in}", f.tag),
                    wire_type: format!("ПуГВ 1×{cs}"),
                    cs_mm2: cs,
                    color: col.into(),
                    color_hex: hex.into(),
                    ferrule: format!("НШВИ {cs} ×2"),
                    len_m: 0.6,
                });
                wires.push(WireRow {
                    wire_tag: format!("{ph}-{n_idx}A"),
                    from_pt: format!("{}:{t_out}", f.tag),
                    to_pt: format!("XT1:{n_idx}.{}", pi + 1),
                    wire_type: format!("ПуГВ 1×{cs}"),
                    cs_mm2: cs,
                    color: col.into(),
                    color_hex: hex.into(),
                    ferrule: format!("НШВИ {cs} ×2"),
                    len_m: 0.85,
                });
            }
        } else {
            let (col, hex) = match f.phase.as_str() {
                "L2" => ("Чёрный (L2)", "#0f172a"),
                "L3" => ("Серый (L3)", "#64748b"),
                _ => ("Коричневый (L1)", "#78350f"),
            };
            wires.push(WireRow {
                wire_tag: format!("{}-{n_idx}", f.phase),
                from_pt: format!("{}:2", f.tag),
                to_pt: format!("XT1:{n_idx}"),
                wire_type: format!("ПуГВ 1×{cs}"),
                cs_mm2: cs,
                color: col.into(),
                color_hex: hex.into(),
                ferrule: format!("НШВИ {cs} ×2"),
                len_m: 0.75,
            });
            wires.push(WireRow {
                wire_tag: format!("N-{n_idx}"),
                from_pt: "Шина N".into(),
                to_pt: format!("XT1:{n_idx}N"),
                wire_type: format!("ПуГВ 1×{cs}"),
                cs_mm2: cs,
                color: "Синий (N)".into(),
                color_hex: "#2563eb".into(),
                ferrule: format!("НШВИ {cs} ×2"),
                len_m: 0.75,
            });
        }
    }

    // 3. Цепи управления (=24 В DC или ~230 В AC) и RS-485
    let is_24 = req.ctrl_v != "230AC";
    let (ctrl_col, ctrl_hex, ctrl_tag_p, ctrl_tag_n) = if is_24 {
        ("Тёмно-синий (+24В DC)", "#1e3a8a", "24V-1", "0V-1")
    } else {
        ("Красный (~230В упр.)", "#dc2626", "L-U1", "N-U1")
    };
    dev_tags.push("G1 (БП)".into());
    dev_tags.push("A1 (ПЛК)".into());
    dev_tags.push("K1..K4".into());
    for (wt, fr, to, cs, col, hex, lm) in [
        (ctrl_tag_p, "G1:+24V (или QF_U)", "XT2:+24V / A1:PWR+", 1.5, ctrl_col, ctrl_hex, 0.8),
        (ctrl_tag_n, "G1:0V (или Шина N)", "XT2:0V / A1:PWR-", 1.5, "Голубой с бел. (0В)", "#0284c7", 0.8),
        ("DI-1..8", "XT2:DI (кнопки/датч.)", "A1:DI1..DI8 (шлейф 8 жил)", 0.75, ctrl_col, ctrl_hex, 3.6),
        ("DO-1..4", "A1:DO1..DO4", "K1..K4:A1 (катушки реле)", 0.75, ctrl_col, ctrl_hex, 2.2),
        ("HL-1..3", "K1..K3:14", "Дверь HL1..HL3 (гибкий жгут)", 0.75, "Красный (~230В/сигн.)", "#dc2626", 3.2),
        ("RS485-A/B", "A1:RS485 (A/B)", "XT3:RS485 / ПЧ UZ1 (витая пара)", 0.5, "Экран. пара (RS-485)", "#0f766e", 1.5),
    ] {
        wires.push(WireRow {
            wire_tag: wt.into(),
            from_pt: fr.into(),
            to_pt: to.into(),
            wire_type: if cs <= 0.5 { "КИПЭВ 1×2×0.60".into() } else { format!("ПуГВ 1×{cs}") },
            cs_mm2: cs,
            color: col.into(),
            color_hex: hex.into(),
            ferrule: format!("НШВИ {cs} ×2"),
            len_m: lm,
        });
    }

    // Сводная ведомость монтажного провода (+25% технологический запас на жгутирование)
    let mut sum_map: BTreeMap<(String, String), (f64, usize, f64)> = BTreeMap::new();
    for w in &wires {
        let e = sum_map
            .entry((w.wire_type.clone(), w.color.clone()))
            .or_insert((w.cs_mm2, 0, 0.0));
        e.1 += 1;
        e.2 += w.len_m;
    }
    let summary: Vec<WireSummary> = sum_map
        .into_iter()
        .map(|((wd, col), (cs, cnt, lm))| WireSummary {
            wire_desc: wd,
            color: col,
            cs_mm2: cs,
            wires_count: cnt,
            total_m: (lm * 1.25).ceil().max(2.0),
        })
        .collect();
    let total_wire_m: f64 = summary.iter().map(|s| s.total_m).sum();
    let total_ferrules = wires.len() * 2 + 12;

    let wire_tags: Vec<String> = wires.iter().map(|w| w.wire_tag.clone()).collect();
    let labels_svg = render_labels_svg(title, &req.supply, ip, sld.incomer.cur_a, &dev_tags, &wire_tags);

    let psi_checks = vec![
        PsiItem { code: "ПСИ-01".into(), check: "Визуальный осмотр и соответствие схеме Э3 / Э4".into(), norm: "ГОСТ IEC 61439-1 п. 11.2".into(), criterion: "Степень защиты IP, маркировка жил/аппаратов, моменты затяжки клемм".into() },
        PsiItem { code: "ПСИ-02".into(), check: "Непрерывность цепи защитного заземления PE".into(), norm: "ГОСТ IEC 61439-1 п. 11.4".into(), criterion: "R(PE — дверь / корпус / панель) ≤ 0.1 Ом".into() },
        PsiItem { code: "ПСИ-03".into(), check: "Измерение сопротивления изоляции мегаомметром 1000 В".into(), norm: "ПУЭ-7 гл. 1.8 / п. 1.8.37".into(), criterion: "Rиз ≥ 1.0 МОм (цепи управления ≥ 0.5 МОм)".into() },
        PsiItem { code: "ПСИ-04".into(), check: "Испытание электрической прочности изоляции (~2000 В, 1 мин)".into(), norm: "ГОСТ IEC 61439-1 п. 11.9".into(), criterion: "Отсутствие пробоя и поверхностного перекрытия (при отключенной электронике)".into() },
        PsiItem { code: "ПСИ-05".into(), check: "Проверка работы автоматики, АВР, блокировок и сигнализации".into(), norm: "Программа ПСИ / Э3".into(), criterion: "Корректное срабатывание защит, пуск/стоп, лампы HL1–HL3, связь RS-485/Eth".into() },
        PsiItem { code: "ПСИ-06".into(), check: "Тепловизионный контроль контактных соединений под нагрузкой".into(), norm: "ПУЭ / ГОСТ Р 50571".into(), criterion: "Отсутствие локального перегрева шин и зажимов (ΔT ≤ 20 °C)".into() },
    ];

    // Подбор комплекта монтажных материалов (ПуГВ + НШВИ + маркеры)
    let mut bom: Vec<BomRow> = Vec::new();
    if let Some(lug) = cat.cat_slice("c_lug").iter().map(|&i| &cat.items[i]).find(|x| x.n.to_lowercase().contains("ншви") && x.p.is_some()) {
        push_item(&mut bom, lug, (total_ferrules as u32).max(50), "Наконечники НШВИ для жгутов Э4");
    }
    if let Some(wire) = cat.cat_slice("c_power").iter().map(|&i| &cat.items[i]).find(|x| {
        let nl = x.n.to_lowercase();
        nl.contains("пугв") || nl.contains("пв3") || nl.contains("ввг")
    }) {
        push_item(&mut bom, wire, (total_wire_m as u32).max(10), "Монтажный провод ПуГВ (суммарно с запасом 25%)");
    }
    if let Some(mrk) = cat.cat_slice("st_term").iter().chain(cat.cat_slice("cw_term").iter()).map(|&i| &cat.items[i]).find(|x| x.n.to_lowercase().contains("маркир")) {
        push_item(&mut bom, mrk, 2, "Маркировка клемм и аппаратов");
    }

    let kit = finalize_kit(
        "wiring_e4_kit",
        "t",
        "mount",
        format!("Монтажный комплект Э4 ({title})"),
        format!("{} проводов · {:.0} м ПуГВ · {} наконечников", wires.len(), total_wire_m, total_ferrules),
        bom,
        vec!["Цветовая маркировка жил соответствует ГОСТ Р 50462-2009 и ПУЭ-7 (L1 кор / L2 чёрн / L3 сер / N син / PE ж-з / +24В т-син).".into()],
        None,
    );

    WiringResp {
        title: title.into(),
        supply: req.supply.clone(),
        ip: ip.into(),
        i_rated_a: sld.incomer.cur_a,
        is_demo: sld.is_demo,
        wires,
        summary,
        total_wire_m,
        total_ferrules,
        labels_svg,
        psi_checks,
        kit,
    }
}

/// 2-листовый Excel `.xlsx`: Лист 1 — Таблица соединений Э4, Лист 2 — Сводка провода ПуГВ и ПСИ.
pub fn build_wiring_xlsx(w: &WiringResp, meta: &ProjectMeta) -> Result<Vec<u8>, String> {
    let cell_s = |r: usize, col: &str, txt: &str, st: u32| {
        format!(r#"<c r="{col}{r}" t="inlineStr" s="{st}"><is><t>{}</t></is></c>"#, xml_esc(txt))
    };
    let cell_n = |r: usize, col: &str, v: f64, st: u32| {
        format!(r#"<c r="{col}{r}" s="{st}"><v>{v}</v></c>"#)
    };

    let mut buf = Cursor::new(Vec::new());
    {
        let mut zw = ZipWriter::new(&mut buf);
        let opt = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        let ct = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/worksheets/sheet2.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>"#;
        let rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;
        let wb = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Таблица соединений Э4" sheetId="1" r:id="rId1"/><sheet name="Сводка ПуГВ и ПСИ" sheetId="2" r:id="rId2"/></sheets></workbook>"#;
        let wb_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet2.xml"/><Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/></Relationships>"#;
        let styles = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><fonts count="2"><font><sz val="10"/><name val="Arial"/></font><font><b/><sz val="10"/><name val="Arial"/></font></fonts><fills count="3"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill><fill><patternFill patternType="solid"><fgColor rgb="FFE2E8F0"/></patternFill></fill></fills><borders count="2"><border/><border><left style="thin"/><right style="thin"/><top style="thin"/><bottom style="thin"/></border></borders><cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs><cellXfs count="3"><xf numFmtId="0" fontId="0" fillId="0" borderId="1" xfId="0"/><xf numFmtId="0" fontId="1" fillId="2" borderId="1" xfId="0"/><xf numFmtId="0" fontId="1" fillId="0" borderId="1" xfId="0"/></cellXfs></styleSheet>"#;

        let mut s1 = String::new();
        s1.push_str(&format!("<row r=\"1\">{}</row>", cell_s(1, "A", &format!("Таблица внутренних соединений Э4 — {} ({})", w.title, meta.project), 2)));
        s1.push_str("<row r=\"2\">");
        for (c, h) in ["A", "B", "C", "D", "E", "F", "G", "H"].iter().zip(["Маркировка", "Откуда (клемма)", "Куда (клемма)", "Провод", "Сечение, мм²", "Цвет ГОСТ", "Наконечник", "Длина, м"].iter()) {
            s1.push_str(&cell_s(2, c, h, 1));
        }
        s1.push_str("</row>");
        for (i, wr) in w.wires.iter().enumerate() {
            let r = i + 3;
            s1.push_str(&format!(
                "<row r=\"{r}\">{}{}{}{}{}{}{}{}</row>",
                cell_s(r, "A", &wr.wire_tag, 0),
                cell_s(r, "B", &wr.from_pt, 0),
                cell_s(r, "C", &wr.to_pt, 0),
                cell_s(r, "D", &wr.wire_type, 0),
                cell_n(r, "E", wr.cs_mm2, 0),
                cell_s(r, "F", &wr.color, 0),
                cell_s(r, "G", &wr.ferrule, 0),
                cell_n(r, "H", wr.len_m, 0),
            ));
        }
        let sh1 = format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><cols><col min="1" max="1" width="14" customWidth="1"/><col min="2" max="3" width="28" customWidth="1"/><col min="4" max="4" width="18" customWidth="1"/><col min="5" max="5" width="13" customWidth="1"/><col min="6" max="7" width="22" customWidth="1"/><col min="8" max="8" width="11" customWidth="1"/></cols><sheetData>{s1}</sheetData></worksheet>"#);

        let mut s2 = String::new();
        s2.push_str("<row r=\"1\">");
        for (c, h) in ["A", "B", "C", "D"].iter().zip(["Провод ПуГВ", "Цвет ГОСТ Р 50462", "Проводов, шт.", "Итого с запасом 25%, м"].iter()) {
            s2.push_str(&cell_s(1, c, h, 1));
        }
        s2.push_str("</row>");
        for (i, sm) in w.summary.iter().enumerate() {
            let r = i + 2;
            s2.push_str(&format!(
                "<row r=\"{r}\">{}{}{}{}</row>",
                cell_s(r, "A", &sm.wire_desc, 0),
                cell_s(r, "B", &sm.color, 0),
                cell_n(r, "C", sm.wires_count as f64, 0),
                cell_n(r, "D", sm.total_m, 0),
            ));
        }
        let tr = w.summary.len() + 2;
        s2.push_str(&format!(
            r#"<row r="{tr}">{}<c r="D{tr}" s="2"><f>SUM(D2:D{})</f><v>{}</v></c></row>"#,
            cell_s(tr, "A", "ИТОГО провода, м:", 2),
            tr - 1,
            w.total_wire_m
        ));
        let sh2 = format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><cols><col min="1" max="2" width="26" customWidth="1"/><col min="3" max="4" width="22" customWidth="1"/></cols><sheetData>{s2}</sheetData></worksheet>"#);

        for (name, data) in [
            ("[Content_Types].xml", ct.as_bytes()),
            ("_rels/.rels", rels.as_bytes()),
            ("xl/workbook.xml", wb.as_bytes()),
            ("xl/_rels/workbook.xml.rels", wb_rels.as_bytes()),
            ("xl/styles.xml", styles.as_bytes()),
            ("xl/worksheets/sheet1.xml", sh1.as_bytes()),
            ("xl/worksheets/sheet2.xml", sh2.as_bytes()),
        ] {
            zw.start_file(name, opt).map_err(|e| e.to_string())?;
            zw.write_all(data).map_err(|e| e.to_string())?;
        }
        zw.finish().map_err(|e| e.to_string())?;
    }
    Ok(buf.into_inner())
}
