use crate::catalog::Catalog;
use crate::models::ExportRow;
use crate::wizards::{finalize_kit, push_item, BomRow, Kit};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
pub struct LayoutReq {
    #[serde(default)]
    pub rows: Vec<ExportRow>,
    #[serde(default = "d_h")]
    pub cab_h: f64,
    #[serde(default = "d_w")]
    pub cab_w: f64,
    #[serde(default = "d_d")]
    pub cab_d: f64,
    #[serde(default = "d_true")]
    pub auto_size: bool,
    #[serde(default = "d_ip")]
    pub ip: String,
    #[serde(default = "d_25")]
    pub spare_pct: u32,
    #[serde(default = "d_true")]
    pub add_ducts: bool,
    #[serde(default = "d_true")]
    pub add_terminals: bool,
}
fn d_h() -> f64 { 800.0 }
fn d_w() -> f64 { 600.0 }
fn d_d() -> f64 { 250.0 }
fn d_true() -> bool { true }
fn d_ip() -> String { "IP54".into() }
fn d_25() -> u32 { 25 }

#[derive(Debug, Serialize)]
pub struct LayoutResp {
    pub cab_h: f64,
    pub cab_w: f64,
    pub cab_d: f64,
    pub rails_count: u32,
    pub rail_fill_pct: f64,
    pub total_heat_w: f64,
    pub nat_cooling_w: f64,
    pub needs_fan: bool,
    pub is_demo: bool,
    pub devices_count: usize,
    pub svg: String,
    pub kit: Kit,
}

#[derive(Clone)]
pub struct DevBlock {
    pub prefix: &'static str,
    pub tag: String,
    pub short: String,
    pub sku: String,
    pub width_mm: f64,
    pub height_mm: f64,
    pub heat_w: f64,
    pub fill: &'static str,
    pub stroke: &'static str,
    pub order: u8,
}

pub struct LayoutPlan {
    pub cab_h: f64,
    pub cab_w: f64,
    pub cab_d: f64,
    pub rails: Vec<Vec<DevBlock>>,
    pub rail_fill_pct: f64,
    pub total_heat_w: f64,
    pub nat_cooling_w: f64,
    pub needs_fan: bool,
    pub is_demo: bool,
    pub devices_count: usize,
}

fn xml_esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn trunc_chars(s: &str, max_c: usize) -> String {
    if s.chars().count() <= max_c {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_c.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

fn classify_row(cat: &Catalog, row: &ExportRow) -> Vec<DevBlock> {
    let q = (row.q.max(1.0).ceil() as usize).min(48);
    let nl = row.n.to_lowercase();
    let db = cat.find_bs(&row.b, &row.s);
    let cid = db.map(|x| x.c.as_str()).unwrap_or("");

    // Пропускаем сами шкафы, кабели, наконечники и крепёж
    if matches!(cid, "p_cab" | "dk_enc" | "sd_cab" | "enc" | "x_cab" | "fn_clim" | "c_power" | "c_ctrl" | "c_lug" | "u_pipe" | "u_tray" | "u_chan" | "o_term" | "cw_term" | "st_term" | "kl_term" | "dg_term" | "mt_term" | "px_term" | "wg_term" | "wm_term" | "tk_sens")
        || nl.contains("шкаф")
        || nl.contains("кабель")
        || nl.contains("наконеч")
        || nl.contains("гофротруб")
        || nl.contains("лоток")
        || nl.contains("термопаст")
        || nl.contains("крышка")
        || nl.contains("перемычк")
        || nl.contains("маркиров")
    {
        return Vec::new();
    }

    let poles: f64 = db
        .and_then(|x| x.attr_str("poles"))
        .map(|p| if p.contains('4') { 4.0 } else if p.contains('3') { 3.0 } else if p.contains('2') || p.contains("+N") { 2.0 } else { 1.0 })
        .unwrap_or(1.0);

    let (prefix, width, height, heat, fill, stroke, order) = if matches!(cid, "mccb" | "acb" | "k_power") || nl.contains("литом корпусе") {
        ("QF", 105.0, 155.0, 9.0, "#fee2e2", "#b91c1c", 1)
    } else if matches!(cid, "v_vfd" | "v_mcd" | "o_drive" | "m_drive" | "eh_drv" | "si_drv" | "dl_drv") || nl.contains("преобразователь частоты") || nl.contains("пчв") {
        let kw = db.and_then(|x| x.attr_f64("kw")).unwrap_or(2.2);
        ("UZ", if kw >= 11.0 { 160.0 } else { 118.0 }, 190.0, kw * 35.0, "#ede9fe", "#6d28d9", 2)
    } else if matches!(cid, "o_io" | "r_io" | "b_io" | "w_io")
        || nl.contains("модуль ввода")
        || nl.contains("модуль вывода")
        || nl.contains("модуль дискрет")
        || nl.contains("модуль аналог")
        || nl.contains("мв210")
        || nl.contains("му210")
        || nl.contains("мк210")
        || nl.contains("sm 12")
        || nl.contains("cm 12")
        || nl.contains("wbio")
    {
        ("A", 42.0, 100.0, 4.5, "#d1fae5", "#059669", 4)
    } else if matches!(cid, "o_plc" | "r_plc" | "b_plc" | "m_plc" | "w_plc" | "g_plc" | "si_plc" | "dl_plc") || nl.contains("плк") || nl.contains("cpu 12") || nl.contains("smh4") {
        ("A", 92.0, 108.0, 8.0, "#dcfce7", "#047857", 3)
    } else if matches!(cid, "mw_din" | "mw_psu" | "psu" | "o_comm" | "ar_psu") || nl.contains("блок питания") || nl.contains("hdr-") || nl.contains("ndr-") || nl.contains("бп") {
        ("G", 54.0, 98.0, 8.0, "#fef3c7", "#b45309", 2)
    } else if matches!(cid, "mx_eth" | "ky_eth" | "qt_eth" | "mx_com") || nl.contains("коммутатор") || nl.contains("eds-") || nl.contains("sicom") || nl.contains("qsw-") || nl.contains("mgate") {
        ("U", 54.0, 102.0, 7.0, "#e0f2fe", "#0369a1", 5)
    } else if cid == "kp_ssr" && nl.contains("твердотельн") {
        ("K", 45.0, 92.0, 18.0, "#ffe4e6", "#be123c", 6)
    } else if cid == "td_auto" && nl.contains("буэп") {
        ("A", 92.0, 106.0, 7.0, "#fee2e2", "#991b1b", 3)
    } else if matches!(cid, "uzo" | "avdt" | "sd_uzo") || nl.contains("узо") || nl.contains("авдт") {
        ("QFD", poles * 18.0, 86.0, poles * 1.6, "#ffedd5", "#c2410c", 1)
    } else if cid == "surge" || nl.contains("узип") {
        ("FV", poles.max(2.0) * 18.0, 86.0, 0.5, "#fef9c3", "#a16207", 1)
    } else if matches!(cid, "vn" | "k_switch") {
        ("QS", poles * 18.0, 86.0, poles * 1.2, "#e2e8f0", "#334155", 0)
    } else if cid == "km" || nl.contains("контактор") {
        ("KM", 45.0, 88.0, 4.0, "#dbeafe", "#1d4ed8", 6)
    } else if matches!(cid, "q_meter" | "mr_meter") || nl.contains("счетчик") || nl.contains("счётчик") {
        ("PV", 120.0, 105.0, 2.0, "#f1f5f9", "#475569", 0)
    } else if matches!(cid, "relay" | "sh_rel" | "st_rel" | "fn_rel" | "k_rel" | "z_prot" | "nv_rel") || nl.contains("реле") || nl.contains("узм") || nl.contains("рнл-") {
        ("KV", 18.0, 84.0, 1.5, "#fae8ff", "#86198f", 7)
    } else {
        ("QF", poles * 18.0, 86.0, poles * 1.5, "#dbeafe", "#1e40af", 1)
    };

    let short = db
        .and_then(|x| x.attr_f64("cur").map(|c| format!("{c:.0}А")).or_else(|| x.attr_f64("kw").map(|k| format!("{k}кВт"))))
        .unwrap_or_else(|| trunc_chars(&row.n, 10));

    let mut blocks = Vec::with_capacity(q);
    for _ in 0..q {
        blocks.push(DevBlock {
            prefix,
            tag: String::new(),
            short: short.clone(),
            sku: trunc_chars(&row.s, 11),
            width_mm: width,
            height_mm: height,
            heat_w: heat,
            fill,
            stroke,
            order,
        });
    }
    blocks
}

const STD_ENCLOSURES: &[(f64, f64, f64)] = &[
    (400.0, 300.0, 200.0),
    (500.0, 400.0, 200.0),
    (600.0, 400.0, 250.0),
    (700.0, 500.0, 250.0),
    (800.0, 600.0, 250.0),
    (1000.0, 600.0, 300.0),
    (1000.0, 800.0, 300.0),
    (1200.0, 800.0, 300.0),
    (1600.0, 800.0, 400.0),
    (1800.0, 800.0, 400.0),
    (2000.0, 1000.0, 500.0),
];

pub fn compute_layout_plan(cat: &Catalog, req: &LayoutReq) -> LayoutPlan {
    let mut blocks: Vec<DevBlock> = Vec::new();
    let mut is_demo = false;

    for r in &req.rows {
        blocks.extend(classify_row(cat, r));
    }
    if blocks.is_empty() {
        is_demo = true;
        // Пример щита автоматики (18+ мод.) когда спецификация пуста
        blocks = vec![
            DevBlock { prefix: "QF", tag: "QF1".into(), short: "3P C32".into(), sku: "Вводной".into(), width_mm: 54.0, height_mm: 86.0, heat_w: 4.5, fill: "#dbeafe", stroke: "#1d4ed8", order: 0 },
            DevBlock { prefix: "QFD", tag: "QFD1".into(), short: "4P 30мА".into(), sku: "УЗО".into(), width_mm: 72.0, height_mm: 86.0, heat_w: 4.0, fill: "#ffedd5", stroke: "#c2410c", order: 1 },
            DevBlock { prefix: "QF", tag: "QF2".into(), short: "1P C16".into(), sku: "Розетки".into(), width_mm: 18.0, height_mm: 86.0, heat_w: 1.5, fill: "#dbeafe", stroke: "#1e40af", order: 1 },
            DevBlock { prefix: "QF", tag: "QF3".into(), short: "1P C16".into(), sku: "Линия 2".into(), width_mm: 18.0, height_mm: 86.0, heat_w: 1.5, fill: "#dbeafe", stroke: "#1e40af", order: 1 },
            DevBlock { prefix: "QF", tag: "QF4".into(), short: "1P C10".into(), sku: "Свет".into(), width_mm: 18.0, height_mm: 86.0, heat_w: 1.2, fill: "#dbeafe", stroke: "#1e40af", order: 1 },
            DevBlock { prefix: "G", tag: "G1".into(), short: "24В 60Вт".into(), sku: "HDR-60-24".into(), width_mm: 54.0, height_mm: 98.0, heat_w: 8.0, fill: "#fef3c7", stroke: "#b45309", order: 2 },
            DevBlock { prefix: "A", tag: "A1".into(), short: "ПЛК210".into(), sku: "CPU".into(), width_mm: 92.0, height_mm: 108.0, heat_w: 8.0, fill: "#dcfce7", stroke: "#047857", order: 3 },
            DevBlock { prefix: "A", tag: "A2".into(), short: "МВ210".into(), sku: "20 DI".into(), width_mm: 42.0, height_mm: 100.0, heat_w: 4.5, fill: "#d1fae5", stroke: "#059669", order: 4 },
            DevBlock { prefix: "A", tag: "A3".into(), short: "МУ210".into(), sku: "16 DO".into(), width_mm: 42.0, height_mm: 100.0, heat_w: 4.5, fill: "#d1fae5", stroke: "#059669", order: 4 },
            DevBlock { prefix: "U", tag: "U1".into(), short: "Switch".into(), sku: "5×RJ45".into(), width_mm: 54.0, height_mm: 102.0, heat_w: 6.0, fill: "#e0f2fe", stroke: "#0369a1", order: 5 },
            DevBlock { prefix: "KM", tag: "KM1".into(), short: "25А".into(), sku: "Пуск".into(), width_mm: 45.0, height_mm: 88.0, heat_w: 4.0, fill: "#dbeafe", stroke: "#1d4ed8", order: 6 },
            DevBlock { prefix: "KV", tag: "KV1".into(), short: "24В".into(), sku: "Реле".into(), width_mm: 18.0, height_mm: 84.0, heat_w: 1.5, fill: "#fae8ff", stroke: "#86198f", order: 7 },
            DevBlock { prefix: "KV", tag: "KV2".into(), short: "24В".into(), sku: "Реле".into(), width_mm: 18.0, height_mm: 84.0, heat_w: 1.5, fill: "#fae8ff", stroke: "#86198f", order: 7 },
        ];
    }

    blocks.sort_by_key(|b| b.order);
    let total_heat_w: f64 = blocks.iter().map(|b| b.heat_w).sum();
    let max_dev_h = blocks.iter().map(|b| b.height_mm).fold(90.0_f64, f64::max);

    let pack = |cw: f64, ch: f64| -> (Vec<Vec<DevBlock>>, f64) {
        let usable_w = (cw - 110.0).max(160.0);
        let mut rails: Vec<Vec<DevBlock>> = Vec::new();
        let mut cur: Vec<DevBlock> = Vec::new();
        let mut cur_w = 0.0;
        let gap = 5.0;
        for b in &blocks {
            if !cur.is_empty() && cur_w + gap + b.width_mm > usable_w {
                rails.push(cur);
                cur = Vec::new();
                cur_w = 0.0;
            }
            cur_w += if cur.is_empty() { 0.0 } else { gap } + b.width_mm;
            cur.push(b.clone());
        }
        if !cur.is_empty() {
            rails.push(cur);
        }
        let duct_h = if req.add_ducts { 38.0 } else { 14.0 };
        let term_h = if req.add_terminals { 70.0 } else { 0.0 };
        let need_h = 80.0 + (rails.len() as f64) * (max_dev_h.min(125.0) + duct_h) + term_h;
        let total_used_w: f64 = rails.iter().map(|r| r.iter().map(|b| b.width_mm).sum::<f64>()).sum();
        let cap_w = (rails.len().max(1) as f64) * usable_w;
        let _ = ch;
        let fill = ((total_used_w / cap_w) * 1000.0).round() / 10.0;
        let _ = need_h;
        (rails, fill)
    };

    let (cab_h, cab_w, cab_d, mut rails, rail_fill_pct) = if req.auto_size {
        let spare_k = 1.0 + (req.spare_pct.min(100) as f64) / 100.0;
        let mut chosen = *STD_ENCLOSURES.last().unwrap();
        let mut chosen_rails = Vec::new();
        let mut chosen_fill = 0.0;
        for &(eh, ew, ed) in STD_ENCLOSURES {
            let has_vfd = blocks.iter().any(|b| b.prefix == "UZ");
            let has_mccb = blocks.iter().any(|b| b.width_mm >= 100.0);
            if has_vfd && ed < 300.0 { continue; }
            if has_mccb && ed < 250.0 { continue; }
            let (rs, fl) = pack(ew, eh);
            let duct_h = if req.add_ducts { 40.0 } else { 16.0 };
            let term_h = if req.add_terminals { 72.0 } else { 0.0 };
            let req_h = (80.0 + (rs.len() as f64) * (120.0 + duct_h) + term_h) * spare_k;
            if req_h <= eh && fl <= 88.0 {
                chosen = (eh, ew, ed);
                chosen_rails = rs;
                chosen_fill = fl;
                break;
            }
        }
        if chosen_rails.is_empty() {
            let (rs, fl) = pack(chosen.1, chosen.0);
            chosen_rails = rs;
            chosen_fill = fl;
        }
        (chosen.0, chosen.1, chosen.2, chosen_rails, chosen_fill)
    } else {
        let ch = req.cab_h.max(300.0);
        let cw = req.cab_w.max(250.0);
        let cd = req.cab_d.max(150.0);
        let (rs, fl) = pack(cw, ch);
        (ch, cw, cd, rs, fl)
    };

    if !is_demo {
        let mut counters: HashMap<&'static str, u32> = HashMap::new();
        for rail in &mut rails {
            for b in rail.iter_mut() {
                let idx = counters.entry(b.prefix).or_insert(0);
                *idx += 1;
                b.tag = format!("{}{}", b.prefix, *idx);
            }
        }
    }

    let area_m2 = 2.0 * (cab_h * cab_w + cab_h * cab_d + cab_w * cab_d) * 1e-6;
    let nat_cooling_w = (5.5 * area_m2 * 10.0 * 10.0).round() / 10.0;
    let needs_fan = total_heat_w > nat_cooling_w;

    LayoutPlan {
        cab_h,
        cab_w,
        cab_d,
        rails,
        rail_fill_pct,
        total_heat_w,
        nat_cooling_w,
        needs_fan,
        is_demo,
        devices_count: blocks.len(),
    }
}

pub fn calc_layout(cat: &Catalog, req: &LayoutReq) -> LayoutResp {
    let plan = compute_layout_plan(cat, req);
    let LayoutPlan {
        cab_h,
        cab_w,
        cab_d,
        rails,
        rail_fill_pct,
        total_heat_w,
        nat_cooling_w,
        needs_fan,
        is_demo,
        devices_count,
    } = plan;

    // Генерация чистого векторного SVG-чертежа компоновки монтажной панели
    let pad_l = 64.0;
    let pad_t = 48.0;
    let pad_r = 44.0;
    let pad_b = 76.0;
    let vb_w = cab_w + pad_l + pad_r;
    let vb_h = cab_h + pad_t + pad_b;
    let plate_x = pad_l + 24.0;
    let plate_y = pad_t + 24.0;
    let plate_w = cab_w - 48.0;
    let plate_h = cab_h - 48.0;
    let duct_w = if req.add_ducts { 28.0 } else { 0.0 };
    let inner_x = plate_x + duct_w + 10.0;
    let inner_w = plate_w - duct_w * 2.0 - 20.0;

    let mut svg = String::with_capacity(8192);
    svg.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {vb_w:.0} {vb_h:.0}" width="100%" style="max-height:560px;background:#f8fafc;border-radius:8px;font-family:Segoe UI,Arial,sans-serif">"##
    ));
    svg.push_str(r##"<defs><pattern id="grid" width="20" height="20" patternUnits="userSpaceOnUse"><path d="M 20 0 L 0 0 0 20" fill="none" stroke="#e2e8f0" stroke-width="0.6"/></pattern></defs>"##);
    svg.push_str(&format!(r##"<rect x="0" y="0" width="{vb_w:.0}" height="{vb_h:.0}" fill="url(#grid)"/>"##));

    // Размерные линии (Ш и В)
    svg.push_str(&format!(
        r##"<line x1="{pad_l:.0}" y1="22" x2="{:.0}" y2="22" stroke="#334155" stroke-width="1.2"/>
        <line x1="{pad_l:.0}" y1="14" x2="{pad_l:.0}" y2="34" stroke="#334155" stroke-width="1"/>
        <line x1="{:.0}" y1="14" x2="{:.0}" y2="34" stroke="#334155" stroke-width="1"/>
        <text x="{:.0}" y="17" text-anchor="middle" font-size="14" font-weight="700" fill="#0f172a">Ш {cab_w:.0} мм</text>"##,
        pad_l + cab_w,
        pad_l + cab_w,
        pad_l + cab_w,
        pad_l + cab_w / 2.0
    ));
    svg.push_str(&format!(
        r##"<line x1="26" y1="{pad_t:.0}" x2="26" y2="{:.0}" stroke="#334155" stroke-width="1.2"/>
        <line x1="18" y1="{pad_t:.0}" x2="38" y2="{pad_t:.0}" stroke="#334155" stroke-width="1"/>
        <line x1="18" y1="{:.0}" x2="38" y2="{:.0}" stroke="#334155" stroke-width="1"/>
        <text x="16" y="{:.0}" text-anchor="middle" font-size="14" font-weight="700" fill="#0f172a" transform="rotate(-90 16 {:.0})">В {cab_h:.0} мм</text>"##,
        pad_t + cab_h,
        pad_t + cab_h,
        pad_t + cab_h,
        pad_t + cab_h / 2.0,
        pad_t + cab_h / 2.0
    ));

    // Корпус шкафа и монтажная панель
    svg.push_str(&format!(
        r##"<rect x="{pad_l:.0}" y="{pad_t:.0}" width="{cab_w:.0}" height="{cab_h:.0}" rx="4" fill="#cbd5e1" stroke="#1e293b" stroke-width="2.5"/>
        <rect x="{plate_x:.0}" y="{plate_y:.0}" width="{plate_w:.0}" height="{plate_h:.0}" fill="#f1f5f9" stroke="#64748b" stroke-width="1.2"/>"##
    ));

    // Боковые перфорированные кабель-каналы
    if req.add_ducts {
        svg.push_str(&format!(
            r##"<rect x="{:.0}" y="{:.0}" width="{duct_w:.0}" height="{:.0}" fill="#e2e8f0" stroke="#94a3b8" stroke-dasharray="4 3"/>
            <rect x="{:.0}" y="{:.0}" width="{duct_w:.0}" height="{:.0}" fill="#e2e8f0" stroke="#94a3b8" stroke-dasharray="4 3"/>"##,
            plate_x + 4.0, plate_y + 8.0, plate_h - 16.0,
            plate_x + plate_w - duct_w - 4.0, plate_y + 8.0, plate_h - 16.0
        ));
    }

    // Расстановка DIN-реек и аппаратов
    let rows_n = rails.len().max(1) as f64;
    let term_zone = if req.add_terminals { 76.0 } else { 16.0 };
    let avail_h = (plate_h - term_zone - 24.0).max(120.0);
    let step_y = avail_h / rows_n;

    for (ri, rail) in rails.iter().enumerate() {
        let cy = plate_y + 18.0 + (ri as f64 + 0.5) * step_y;
        // Межрядный перфокороб
        if req.add_ducts && ri > 0 {
            let dy = cy - step_y * 0.5 - 12.0;
            svg.push_str(&format!(
                r##"<rect x="{inner_x:.0}" y="{dy:.0}" width="{inner_w:.0}" height="24" fill="#e2e8f0" stroke="#94a3b8" stroke-dasharray="4 3"/>"##
            ));
        }
        // DIN-рейка TH35
        svg.push_str(&format!(
            r##"<rect x="{inner_x:.0}" y="{:.0}" width="{inner_w:.0}" height="35" fill="#94a3b8" stroke="#475569" stroke-width="0.8"/>
            <rect x="{inner_x:.0}" y="{:.0}" width="{inner_w:.0}" height="18" fill="#cbd5e1"/>"##,
            cy - 17.5, cy - 9.0
        ));

        let mut x_cur = inner_x + 6.0;
        for (bi, b) in rail.iter().enumerate() {
            let bh = b.height_mm.min(step_y - 24.0).max(52.0);
            let by = cy - bh / 2.0;
            let clip_w = (b.width_mm - 4.0).max(8.0);
            let (fs_short, fs_sku, max_short, max_sku) = if b.width_mm < 48.0 {
                (7.4, 6.6, (b.width_mm / 5.8) as usize + 1, (b.width_mm / 5.8) as usize + 1)
            } else {
                (8.2, 7.2, (b.width_mm / 5.2) as usize + 2, (b.width_mm / 4.8) as usize + 2)
            };
            svg.push_str(&format!(
                r##"<g>
                <clipPath id="bclip_{ri}_{bi}"><rect x="{:.1}" y="{:.1}" width="{clip_w:.1}" height="{:.1}"/></clipPath>
                <rect x="{x_cur:.1}" y="{by:.1}" width="{:.1}" height="{bh:.1}" rx="3" fill="{}" stroke="{}" stroke-width="1.4"/>
                <g clip-path="url(#bclip_{ri}_{bi})">
                <text x="{:.1}" y="{:.1}" text-anchor="middle" font-size="10" font-weight="700" fill="{}">{}</text>
                <text x="{:.1}" y="{:.1}" text-anchor="middle" font-size="{fs_short:.1}" fill="#1e293b">{}</text>
                <text x="{:.1}" y="{:.1}" text-anchor="middle" font-size="{fs_sku:.1}" fill="#475569">{}</text>
                </g>
                </g>"##,
                x_cur + 2.0,
                by + 2.0,
                bh - 4.0,
                b.width_mm,
                b.fill,
                b.stroke,
                x_cur + b.width_mm / 2.0,
                by + 15.0,
                b.stroke,
                xml_esc(&b.tag),
                x_cur + b.width_mm / 2.0,
                by + bh / 2.0 + 3.0,
                xml_esc(&trunc_chars(&b.short, max_short)),
                x_cur + b.width_mm / 2.0,
                by + bh - 8.0,
                xml_esc(&trunc_chars(&b.sku, max_sku))
            ));
            x_cur += b.width_mm + 5.0;
        }
    }

    // Клеммный ряд XT1
    if req.add_terminals {
        let ty = plate_y + plate_h - 52.0;
        svg.push_str(&format!(
            r##"<rect x="{inner_x:.0}" y="{ty:.0}" width="{inner_w:.0}" height="32" fill="#cbd5e1" stroke="#475569"/>"##
        ));
        let n_t = ((inner_w - 16.0) / 8.0).min(48.0).max(8.0) as usize;
        for i in 0..n_t {
            let tx = inner_x + 8.0 + (i as f64) * 8.0;
            let fill = if i == n_t - 1 || i == n_t - 2 { "#bbf7d0" } else if i == n_t - 3 || i == n_t - 4 { "#bfdbfe" } else { "#f8fafc" };
            svg.push_str(&format!(
                r##"<rect x="{tx:.0}" y="{:.0}" width="6.5" height="28" fill="{fill}" stroke="#64748b" stroke-width="0.6"/>"##,
                ty + 2.0
            ));
        }
        svg.push_str(&format!(
            r##"<text x="{:.0}" y="{:.0}" text-anchor="middle" font-size="11" font-weight="700" fill="#0f172a">Клеммный ряд XT1 (PE/N/L/сигналы)</text>"##,
            inner_x + inner_w / 2.0,
            ty + 46.0
        ));
    }

    // Штамп / подпись внизу
    svg.push_str(&format!(
        r##"<rect x="{pad_l:.0}" y="{:.0}" width="{cab_w:.0}" height="44" fill="#ffffff" stroke="#334155" stroke-width="1.2"/>
        <text x="{:.0}" y="{:.0}" font-size="13" font-weight="700" fill="#0f172a">ConfRust · Эскиз монтажной панели НКУ ({cab_h:.0}×{cab_w:.0}×{cab_d:.0} мм, {})</text>
        <text x="{:.0}" y="{:.0}" font-size="11" fill="#475569">Реек DIN: {} · Заполнение: {rail_fill_pct:.1}% · Потери: {total_heat_w:.0} Вт (естеств. отвод {nat_cooling_w:.0} Вт){}</text></svg>"##,
        pad_t + cab_h + 14.0,
        pad_l + 12.0,
        pad_t + cab_h + 33.0,
        xml_esc(&req.ip),
        pad_l + 12.0,
        pad_t + cab_h + 50.0,
        rails.len(),
        if is_demo { " · ДЕМО-ПРИМЕР" } else { "" }
    ));

    // Комплект сопутствующей фурнитуры
    let mut bom: Vec<BomRow> = Vec::new();
    let mut notes = Vec::new();
    if is_demo {
        notes.push("Спецификация пуста — показан типовой пример щита автоматики. Добавьте свои позиции для точной компоновки.".into());
    }
    if let Some(cab) = ["p_cab", "dk_enc", "sd_cab", "enc", "x_cab"]
        .iter()
        .flat_map(|c| cat.cat_slice(c).iter().map(|&i| &cat.items[i]))
        .find(|x| {
            let ok_ip = req.ip == "all" || x.attr_str("ip").as_deref() == Some(req.ip.as_str());
            ok_ip
                && x.attr_f64("h").map(|h| h >= cab_h && h <= cab_h * 1.25).unwrap_or(false)
                && x.attr_f64("w").map(|w| w >= cab_w && w <= cab_w * 1.25).unwrap_or(false)
                && x.attr_f64("d").map(|d| d >= cab_d * 0.95).unwrap_or(false)
        })
    {
        push_item(&mut bom, cab, 1, format!("Шкаф НКУ ({cab_h:.0}×{cab_w:.0}×{cab_d:.0} мм, {})", req.ip));
    }
    if req.add_ducts {
        if let Some(ch) = cat
            .cat_slice("u_chan")
            .iter()
            .map(|&i| &cat.items[i])
            .find(|x| x.n.to_lowercase().contains("перфор") && x.p.is_some())
            .or_else(|| cat.cat_slice("u_chan").first().map(|&i| &cat.items[i]))
        {
            push_item(&mut bom, ch, ((rails.len() + 2) as u32).max(2), "Перфорированный кабель-канал (2 м)");
        }
    }
    if req.add_terminals {
        if let Some(tm) = cat
            .find_bs("cw", "CTS2.5UN")
            .or_else(|| cat.cat_slice("o_term").first().map(|&i| &cat.items[i]))
        {
            push_item(&mut bom, tm, (devices_count * 2).max(16) as u32, "Клеммы проходные на DIN-рейку");
        }
        if let Some(ep) = cat.find_bs("cw", "EP2.5/4UN") {
            push_item(&mut bom, ep, 2, "Торцевые крышки клеммного ряда");
        }
        if let Some(es) = cat.find_bs("cw", "CA702") {
            push_item(&mut bom, es, 2, "Концевые стопоры DIN TH35");
        }
    }
    if needs_fan {
        let high_heat = total_heat_w > 220.0;
        if let Some(fan) = cat
            .find_bs("fn", if high_heat { "7F.50.8.230.3100" } else { "7F.50.8.230.2055" })
            .or_else(|| {
                ["p_acc", "dk_enc", "sd_cab", "x_acc"]
                    .iter()
                    .flat_map(|c| cat.cat_slice(c).iter().map(|&i| &cat.items[i]))
                    .find(|x| x.n.to_lowercase().contains("вентилятор") && x.p.is_some())
            })
        {
            push_item(&mut bom, fan, 1, "Фильтр-вентилятор шкафа IP54 (охлаждение)");
        }
        if let Some(gr) = cat.find_bs("fn", if high_heat { "7F.02.0.000.3000" } else { "7F.02.0.000.2000" }) {
            push_item(&mut bom, gr, 1, "Выходная решётка с фильтром IP54");
        }
        if let Some(th) = cat.find_bs("fn", "7T.81.0.000.2303") {
            push_item(&mut bom, th, 1, "Термостат вентиляции NO (0…+60 °C)");
        }
        notes.push(format!("Тепловыделение {total_heat_w:.0} Вт превышает естественный отвод {nat_cooling_w:.0} Вт — добавлен комплект обдува Finder 7F/7T."));
    }

    let kit = finalize_kit(
        "layout_kit",
        "p",
        "layout",
        format!("Комплект шкафа {cab_h:.0}×{cab_w:.0}×{cab_d:.0} мм"),
        format!("{} реек DIN · {} апп. · {}", rails.len(), devices_count, req.ip),
        bom,
        notes,
        None,
    );

    LayoutResp {
        cab_h,
        cab_w,
        cab_d,
        rails_count: rails.len() as u32,
        rail_fill_pct,
        total_heat_w: (total_heat_w * 10.0).round() / 10.0,
        nat_cooling_w,
        needs_fan,
        is_demo,
        devices_count,
        svg,
        kit,
    }
}
