use crate::catalog::Catalog;
use crate::models::ExportRow;
use crate::wizards::dev_cad::{logical_sort_key, render_device_svg, resolve_device_cad, trunc_chars, xml_esc, VisualKind};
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

#[derive(Debug, Clone, Serialize)]
pub struct DoorCutout {
    pub tag: String,
    pub label: String,
    pub shape: &'static str, // "rect" | "circle"
    pub cx_mm: f64,          // от левого края двери
    pub cy_mm: f64,          // от верхнего края двери
    pub w_mm: f64,           // ширина выреза (или диаметр)
    pub h_mm: f64,           // высота выреза (или диаметр)
    pub fill: &'static str,
    pub stroke: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct LayoutLegendRow {
    pub tag: String,
    pub sku: String,
    pub name: String,
    pub width_mm: f64,
    pub height_mm: f64,
    pub depth_mm: f64,
    pub top_clear_mm: f64,
    pub mount_type: &'static str,
    pub cad_ref: String,
    pub heat_w: f64,
}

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
    pub max_dev_depth_mm: f64,
    pub deepest_tag: String,
    pub depth_clearance_mm: f64,
    pub depth_ok: bool,
    pub is_demo: bool,
    pub devices_count: usize,
    pub device_legend: Vec<LayoutLegendRow>,
    pub svg: String,
    pub door_svg: String,
    pub door_cutouts: Vec<DoorCutout>,
    pub kit: Kit,
}

#[derive(Clone)]
#[allow(dead_code)]
pub struct DevBlock {
    pub prefix: &'static str,
    pub tag: String,
    pub short: String,
    pub sku: String,
    pub name: String,
    pub width_mm: f64,
    pub height_mm: f64,
    pub depth_mm: f64,
    pub top_clear_mm: f64,
    pub bot_clear_mm: f64,
    pub side_clear_mm: f64,
    pub heat_w: f64,
    pub poles: u8,
    pub mount_type: &'static str, // "din" | "plate"
    pub visual: VisualKind,
    pub zone: u8,
    pub fill: &'static str,
    pub stroke: &'static str,
    pub cad_ref: String,
}

#[derive(Clone)]
#[allow(dead_code)]
pub struct RailRow {
    pub zone: u8,
    pub mount_type: &'static str,
    pub max_h: f64,
    pub top_clear: f64,
    pub bot_clear: f64,
    pub center_y_mm: f64,       // координата центра ряда от верхнего края монтажной панели (мм)
    pub duct_above_y_mm: Option<f64>,
    pub blocks: Vec<DevBlock>,
}

pub struct LayoutPlan {
    pub cab_h: f64,
    pub cab_w: f64,
    pub cab_d: f64,
    pub rows: Vec<RailRow>,
    pub rails: Vec<Vec<DevBlock>>, // совместимость
    pub rail_fill_pct: f64,
    pub total_heat_w: f64,
    pub nat_cooling_w: f64,
    pub needs_fan: bool,
    pub max_dev_depth_mm: f64,
    pub deepest_tag: String,
    pub door_protrusion_mm: f64,
    pub depth_clearance_mm: f64,
    pub depth_ok: bool,
    pub is_demo: bool,
    pub devices_count: usize,
}

fn classify_row(cat: &Catalog, row: &ExportRow) -> Vec<DevBlock> {
    let q = (row.q.max(1.0).ceil() as usize).min(48);
    let db = cat.find_bs(&row.b, &row.s);
    let Some(spec) = resolve_device_cad(db, row) else {
        return Vec::new();
    };

    let short = db
        .and_then(|x| {
            x.attr_f64("cur")
                .map(|c| {
                    if let Some(crv) = x.attr_str("curve") {
                        format!("{}P {}{:.0}А", spec.poles, crv, c)
                    } else {
                        format!("{:.0}А", c)
                    }
                })
                .or_else(|| x.attr_f64("kw").map(|k| format!("{k}кВт")))
                .or_else(|| x.attr_f64("pw").map(|w| format!("{w:.0}Вт")))
        })
        .unwrap_or_else(|| trunc_chars(&row.s, 11));

    let mut blocks = Vec::with_capacity(q);
    for _ in 0..q {
        blocks.push(DevBlock {
            prefix: spec.prefix,
            tag: String::new(),
            short: short.clone(),
            sku: trunc_chars(&row.s, 16),
            name: row.n.clone(),
            width_mm: spec.width_mm,
            height_mm: spec.height_mm,
            depth_mm: spec.depth_mm,
            top_clear_mm: spec.top_clear_mm,
            bot_clear_mm: spec.bot_clear_mm,
            side_clear_mm: spec.side_clear_mm,
            heat_w: spec.heat_w,
            poles: spec.poles,
            mount_type: spec.mount_type,
            visual: spec.visual,
            zone: spec.zone,
            fill: spec.fill,
            stroke: spec.stroke,
            cad_ref: spec.cad_ref.clone(),
        });
    }
    blocks
}

fn demo_blocks() -> Vec<DevBlock> {
    // Реалистичный промышленный шкаф автоматики и распределения с паспортными габаритами (мм)
    vec![
        DevBlock { prefix: "QF", tag: "QF1".into(), short: "3P 100А".into(), sku: "ВА88-32 100А".into(), name: "Вводной силовой автомат IEK ВА88-32 3P 100А".into(), width_mm: 76.0, height_mm: 120.0, depth_mm: 92.0, top_clear_mm: 50.0, bot_clear_mm: 35.0, side_clear_mm: 10.0, heat_w: 9.0, poles: 3, mount_type: "plate", visual: VisualKind::Mccb, zone: 0, fill: "#fee2e2", stroke: "#991b1b", cad_ref: "IEK ВА88-32 · 76×120×92 мм".into() },
        DevBlock { prefix: "WH", tag: "WH1".into(), short: "3Ф учёт".into(), sku: "Меркурий 231".into(), name: "Счётчик 3-фазный Меркурий 231 AM-01".into(), width_mm: 157.0, height_mm: 142.0, depth_mm: 74.0, top_clear_mm: 25.0, bot_clear_mm: 35.0, side_clear_mm: 10.0, heat_w: 2.0, poles: 3, mount_type: "din", visual: VisualKind::Meter, zone: 0, fill: "#f1f5f9", stroke: "#334155", cad_ref: "Меркурий 231 · 157×142×74 мм".into() },
        DevBlock { prefix: "FV", tag: "FV1".into(), short: "3P II кл.".into(), sku: "ОПС1-C 3P".into(), name: "УЗИП IEK ОПС1-C 3P 40кА".into(), width_mm: 54.0, height_mm: 90.0, depth_mm: 65.0, top_clear_mm: 25.0, bot_clear_mm: 25.0, side_clear_mm: 0.0, heat_w: 0.5, poles: 3, mount_type: "din", visual: VisualKind::Spd, zone: 0, fill: "#fef9c3", stroke: "#a16207", cad_ref: "IEK ОПС1 3P (3M) · 54×90×65 мм".into() },
        DevBlock { prefix: "QFD", tag: "QFD1".into(), short: "2P C16 30мА".into(), sku: "АВДТ32 C16".into(), name: "Дифавтомат IEK АВДТ32 C16 30мА".into(), width_mm: 36.0, height_mm: 81.0, depth_mm: 74.0, top_clear_mm: 25.0, bot_clear_mm: 25.0, side_clear_mm: 0.0, heat_w: 3.2, poles: 2, mount_type: "din", visual: VisualKind::Rcd, zone: 1, fill: "#ffedd5", stroke: "#c2410c", cad_ref: "IEK АВДТ32 2P (2M) · 36×81×74 мм".into() },
        DevBlock { prefix: "QF", tag: "QF2".into(), short: "3P C25".into(), sku: "ВА47-29 3C25".into(), name: "Автомат IEK ВА47-29 3P C25".into(), width_mm: 53.4, height_mm: 81.0, depth_mm: 74.0, top_clear_mm: 25.0, bot_clear_mm: 25.0, side_clear_mm: 0.0, heat_w: 4.5, poles: 3, mount_type: "din", visual: VisualKind::Mcb, zone: 1, fill: "#eff6ff", stroke: "#1d4ed8", cad_ref: "IEK ВА47-29 3P (3M) · 53.4×81×74 мм".into() },
        DevBlock { prefix: "QF", tag: "QF3".into(), short: "1P C16".into(), sku: "ВА47-29 1C16".into(), name: "Автомат IEK ВА47-29 1P C16".into(), width_mm: 17.8, height_mm: 81.0, depth_mm: 74.0, top_clear_mm: 25.0, bot_clear_mm: 25.0, side_clear_mm: 0.0, heat_w: 1.5, poles: 1, mount_type: "din", visual: VisualKind::Mcb, zone: 1, fill: "#eff6ff", stroke: "#1d4ed8", cad_ref: "IEK ВА47-29 1P (1M) · 17.8×81×74 мм".into() },
        DevBlock { prefix: "QF", tag: "QF4".into(), short: "1P C10".into(), sku: "ВА47-29 1C10".into(), name: "Автомат IEK ВА47-29 1P C10".into(), width_mm: 17.8, height_mm: 81.0, depth_mm: 74.0, top_clear_mm: 25.0, bot_clear_mm: 25.0, side_clear_mm: 0.0, heat_w: 1.5, poles: 1, mount_type: "din", visual: VisualKind::Mcb, zone: 1, fill: "#eff6ff", stroke: "#1d4ed8", cad_ref: "IEK ВА47-29 1P (1M) · 17.8×81×74 мм".into() },
        DevBlock { prefix: "KM", tag: "KM1".into(), short: "25А 230В".into(), sku: "КМИ-22510".into(), name: "Контактор IEK КМИ-22510 25А".into(), width_mm: 56.0, height_mm: 84.0, depth_mm: 93.0, top_clear_mm: 30.0, bot_clear_mm: 30.0, side_clear_mm: 2.0, heat_w: 4.8, poles: 3, mount_type: "din", visual: VisualKind::Contactor, zone: 1, fill: "#dbeafe", stroke: "#1d4ed8", cad_ref: "IEK КМИ-22510 · 56×84×93 мм".into() },
        DevBlock { prefix: "KV", tag: "KV1".into(), short: "УЗМ-51М".into(), sku: "УЗМ-51М".into(), name: "Реле напряжения Меандр УЗМ-51М".into(), width_mm: 35.0, height_mm: 85.0, depth_mm: 66.0, top_clear_mm: 25.0, bot_clear_mm: 25.0, side_clear_mm: 0.0, heat_w: 1.5, poles: 2, mount_type: "din", visual: VisualKind::RelaySlim, zone: 1, fill: "#f3e8ff", stroke: "#7e22ce", cad_ref: "Меандр УЗМ-51М · 35×85×66 мм".into() },
        DevBlock { prefix: "G", tag: "G1".into(), short: "24В 60Вт".into(), sku: "HDR-60-24".into(), name: "Блок питания Mean Well HDR-60-24".into(), width_mm: 52.5, height_mm: 90.0, depth_mm: 54.5, top_clear_mm: 40.0, bot_clear_mm: 40.0, side_clear_mm: 5.0, heat_w: 8.4, poles: 1, mount_type: "din", visual: VisualKind::PsuHdr, zone: 2, fill: "#fef3c7", stroke: "#b45309", cad_ref: "Mean Well HDR-60 (3M) · 52.5×90×54.5 мм".into() },
        DevBlock { prefix: "A", tag: "A1".into(), short: "ПЛК210".into(), sku: "ПЛК210-03-CS".into(), name: "Контроллер ОВЕН ПЛК210-03-CS".into(), width_mm: 105.0, height_mm: 124.0, depth_mm: 83.0, top_clear_mm: 50.0, bot_clear_mm: 50.0, side_clear_mm: 0.0, heat_w: 8.5, poles: 1, mount_type: "din", visual: VisualKind::PlcCpu, zone: 2, fill: "#dcfce7", stroke: "#15803d", cad_ref: "ОВЕН ПЛК210 · 105×124×83 мм".into() },
        DevBlock { prefix: "A", tag: "A2".into(), short: "МВ210".into(), sku: "МВ210-214".into(), name: "Модуль ввода ОВЕН МВ210-214 (DI)".into(), width_mm: 42.0, height_mm: 124.0, depth_mm: 83.0, top_clear_mm: 50.0, bot_clear_mm: 50.0, side_clear_mm: 0.0, heat_w: 4.0, poles: 1, mount_type: "din", visual: VisualKind::PlcIo, zone: 2, fill: "#d1fae5", stroke: "#047857", cad_ref: "ОВЕН МВ210 · 42×124×83 мм".into() },
        DevBlock { prefix: "A", tag: "A3".into(), short: "МУ210".into(), sku: "МУ210-401".into(), name: "Модуль вывода ОВЕН МУ210-401 (DO)".into(), width_mm: 42.0, height_mm: 124.0, depth_mm: 83.0, top_clear_mm: 50.0, bot_clear_mm: 50.0, side_clear_mm: 0.0, heat_w: 4.0, poles: 1, mount_type: "din", visual: VisualKind::PlcIo, zone: 2, fill: "#d1fae5", stroke: "#047857", cad_ref: "ОВЕН МУ210 · 42×124×83 мм".into() },
        DevBlock { prefix: "U", tag: "U1".into(), short: "8×RJ45".into(), sku: "EDS-208".into(), name: "Коммутатор Moxa EDS-208 (8 портов)".into(), width_mm: 40.0, height_mm: 100.0, depth_mm: 86.5, top_clear_mm: 35.0, bot_clear_mm: 35.0, side_clear_mm: 5.0, heat_w: 6.5, poles: 1, mount_type: "din", visual: VisualKind::EthSwitch, zone: 2, fill: "#e0f2fe", stroke: "#0369a1", cad_ref: "Moxa EDS-208 · 40×100×86.5 мм".into() },
        DevBlock { prefix: "K", tag: "K1".into(), short: "24В 4CO".into(), sku: "55.34.9.024".into(), name: "Реле промежуточное Finder 55.34 24VDC".into(), width_mm: 27.0, height_mm: 78.0, depth_mm: 74.0, top_clear_mm: 20.0, bot_clear_mm: 20.0, side_clear_mm: 0.0, heat_w: 1.0, poles: 1, mount_type: "din", visual: VisualKind::RelayPlug, zone: 2, fill: "#fae8ff", stroke: "#86198f", cad_ref: "Finder 55.34 на колодке · 27×78×74 мм".into() },
        DevBlock { prefix: "UZ", tag: "UZ1".into(), short: "4 кВт".into(), sku: "GD20-004G-4".into(), name: "Преобразователь частоты INVT GD20 4 кВт".into(), width_mm: 126.0, height_mm: 220.0, depth_mm: 166.0, top_clear_mm: 100.0, bot_clear_mm: 100.0, side_clear_mm: 20.0, heat_w: 128.0, poles: 3, mount_type: "plate", visual: VisualKind::Vfd, zone: 3, fill: "#ede9fe", stroke: "#5b21b6", cad_ref: "INVT GD20 4 кВт · 126×220×166 мм".into() },
        DevBlock { prefix: "G", tag: "G2".into(), short: "24В 120Вт".into(), sku: "NDR-120-24".into(), name: "Блок питания Mean Well NDR-120-24".into(), width_mm: 40.0, height_mm: 125.2, depth_mm: 113.5, top_clear_mm: 50.0, bot_clear_mm: 50.0, side_clear_mm: 10.0, heat_w: 14.4, poles: 1, mount_type: "din", visual: VisualKind::PsuNdr, zone: 3, fill: "#fef3c7", stroke: "#92400e", cad_ref: "Mean Well NDR-120 · 40×125.2×113.5 мм".into() },
    ]
}

const STD_ENCLOSURES: &[(f64, f64, f64)] = &[
    (400.0, 300.0, 200.0),
    (500.0, 400.0, 200.0),
    (600.0, 400.0, 250.0),
    (600.0, 500.0, 250.0),
    (700.0, 500.0, 250.0),
    (800.0, 600.0, 250.0),
    (800.0, 600.0, 300.0),
    (1000.0, 600.0, 300.0),
    (1000.0, 800.0, 300.0),
    (1200.0, 800.0, 300.0),
    (1200.0, 800.0, 400.0),
    (1400.0, 800.0, 400.0),
    (1600.0, 800.0, 400.0),
    (1800.0, 800.0, 400.0),
    (2000.0, 800.0, 500.0),
    (2000.0, 1000.0, 500.0),
    (2000.0, 1000.0, 600.0),
];

fn pack_rows(blocks: &[DevBlock], cw: f64, add_ducts: bool, add_terminals: bool) -> (Vec<RailRow>, f64, f64) {
    let duct_w = if add_ducts { 36.0 } else { 0.0 };
    let usable_w = (cw - 50.0 - duct_w * 2.0 - 24.0).max(160.0);

    let mut raw_rows: Vec<Vec<DevBlock>> = Vec::new();
    let mut cur: Vec<DevBlock> = Vec::new();
    let mut cur_w = 0.0;

    for b in blocks {
        let gap = if cur.is_empty() {
            b.side_clear_mm.min(12.0)
        } else {
            let prev = cur.last().unwrap();
            let base: f64 = if matches!(b.visual, VisualKind::Mcb | VisualKind::Rcd | VisualKind::Spd | VisualKind::PlcIo | VisualKind::ExiBarrier | VisualKind::RelaySlim)
                && prev.visual == b.visual
            {
                1.5 // модульные аппараты и модули в/в ставятся вплотную!
            } else {
                4.0
            };
            base.max(prev.side_clear_mm.max(b.side_clear_mm))
        };

        let zone_break = if let Some(prev) = cur.last() {
            b.zone != prev.zone
                && (b.visual == VisualKind::Vfd
                    || prev.visual == VisualKind::Vfd
                    || b.mount_type != prev.mount_type
                    || (b.height_mm - prev.height_mm).abs() > 55.0
                    || cur_w > usable_w * 0.42)
        } else {
            false
        };

        if !cur.is_empty() && (zone_break || cur_w + gap + b.width_mm > usable_w) {
            raw_rows.push(cur);
            cur = Vec::new();
            cur_w = 0.0;
        }
        let add_g = if cur.is_empty() { 0.0 } else { gap };
        cur_w += add_g + b.width_mm;
        cur.push(b.clone());
    }
    if !cur.is_empty() {
        raw_rows.push(cur);
    }

    // Расчёт точных высот и вертикальных координат каждого ряда с учётом паспортных зазоров и коробов
    let duct_h = if add_ducts { 30.0 } else { 0.0 };
    let mut y_cursor = 18.0 + if add_ducts { duct_h + 12.0 } else { 8.0 };
    let mut rows = Vec::with_capacity(raw_rows.len());
    let mut total_used_w = 0.0;

    for (ri, r_blocks) in raw_rows.into_iter().enumerate() {
        let max_h = r_blocks.iter().map(|b| b.height_mm).fold(75.0_f64, f64::max);
        let top_c = r_blocks.iter().map(|b| b.top_clear_mm).fold(20.0_f64, f64::max);
        let bot_c = r_blocks.iter().map(|b| b.bot_clear_mm).fold(20.0_f64, f64::max);
        let zone = r_blocks.first().map(|b| b.zone).unwrap_or(1);
        let all_plate = r_blocks.iter().all(|b| b.mount_type == "plate");
        let mount_type = if all_plate { "plate" } else { "din" };

        let duct_above_y = if add_ducts && ri > 0 {
            let dy = y_cursor;
            y_cursor += duct_h;
            Some(dy)
        } else {
            None
        };

        // Зазор сверху от короба/верхней кромки (для MCCB и ПЧ строго выше пунктирной зоны дуги/охлаждения!)
        let eff_top = if top_c >= 50.0 {
            top_c.min(60.0) + 12.0
        } else {
            (top_c * 0.45).max(16.0)
        };
        let eff_bot = if bot_c >= 60.0 {
            bot_c.min(54.0) + 14.0
        } else {
            (bot_c * 0.45).max(16.0)
        };

        let cy = y_cursor + eff_top + max_h / 2.0;
        y_cursor = cy + max_h / 2.0 + eff_bot;

        total_used_w += r_blocks.iter().map(|b| b.width_mm).sum::<f64>();
        rows.push(RailRow {
            zone,
            mount_type,
            max_h,
            top_clear: top_c,
            bot_clear: bot_c,
            center_y_mm: cy,
            duct_above_y_mm: duct_above_y,
            blocks: r_blocks,
        });
    }

    let term_h = if add_terminals { 84.0 } else { 22.0 };
    let req_cab_h = y_cursor + term_h + 48.0; // +48 мм поля шкафа (24 сверху + 24 снизу)
    let cap_w = (rows.len().max(1) as f64) * usable_w;
    let fill = ((total_used_w / cap_w) * 1000.0).round() / 10.0;
    (rows, fill, req_cab_h)
}

pub fn compute_layout_plan(cat: &Catalog, req: &LayoutReq) -> LayoutPlan {
    let mut blocks: Vec<DevBlock> = Vec::new();
    let mut is_demo = false;

    for r in &req.rows {
        blocks.extend(classify_row(cat, r));
    }
    if blocks.is_empty() {
        is_demo = true;
        blocks = demo_blocks();
    }

    blocks.sort_by_key(|b| (b.zone, logical_sort_key(b.visual, b.prefix)));
    let total_heat_w: f64 = blocks.iter().map(|b| b.heat_w).sum();

    // Определение самого глубокого аппарата на панели (с учётом DIN-рейки +15 мм!)
    let mut max_dev_depth_mm = 74.0_f64;
    let mut max_panel_proj_mm = 89.0_f64;
    let mut deepest_tag = String::from("QF1");
    for b in &blocks {
        let din_add = if b.mount_type == "din" { 15.0 } else { 0.0 };
        let proj = b.depth_mm + din_add;
        if proj > max_panel_proj_mm {
            max_panel_proj_mm = proj;
            max_dev_depth_mm = b.depth_mm;
            deepest_tag = if b.tag.is_empty() { b.sku.clone() } else { b.tag.clone() };
        }
    }

    // Проверка выступа оборудования на двери (HMI 42 мм / кнопки 35 мм)
    let has_door_hmi = req.rows.iter().any(|r| {
        let nl = r.n.to_lowercase();
        nl.contains("панель оператора") || nl.contains("hmi") || r.b == "wt"
    });
    let door_protrusion_mm = if has_door_hmi { 44.0 } else { 32.0 };
    // Стенка + крепление монтажной панели (22 мм) + проекция аппарата + зазор от двери (30 мм) + дверь (32..44 мм)
    let min_req_depth = 22.0 + max_panel_proj_mm + door_protrusion_mm + 20.0;

    let (cab_h, cab_w, cab_d, mut rows, rail_fill_pct) = if req.auto_size {
        let spare_k = 1.0 + (req.spare_pct.min(100) as f64) / 100.0;
        let mut chosen = *STD_ENCLOSURES.last().unwrap();
        let mut chosen_rows = Vec::new();
        let mut chosen_fill = 0.0;
        for &(eh, ew, ed) in STD_ENCLOSURES {
            if ed < min_req_depth {
                continue;
            }
            let (rs, fl, req_h) = pack_rows(&blocks, ew, req.add_ducts, req.add_terminals);
            if req_h * (1.0 + (spare_k - 1.0) * 0.55) <= eh && fl <= 86.0 {
                chosen = (eh, ew, ed);
                chosen_rows = rs;
                chosen_fill = fl;
                break;
            }
        }
        if chosen_rows.is_empty() {
            let (rs, fl, _) = pack_rows(&blocks, chosen.1, req.add_ducts, req.add_terminals);
            chosen_rows = rs;
            chosen_fill = fl;
        }
        (chosen.0, chosen.1, chosen.2, chosen_rows, chosen_fill)
    } else {
        let ch = req.cab_h.max(300.0);
        let cw = req.cab_w.max(250.0);
        let cd = req.cab_d.max(150.0);
        let (rs, fl, _) = pack_rows(&blocks, cw, req.add_ducts, req.add_terminals);
        (ch, cw, cd, rs, fl)
    };

    // Нумерация позиционных обозначений по ГОСТ 2.710 и обновление deepest_tag
    if !is_demo {
        let mut counters: HashMap<&'static str, u32> = HashMap::new();
        let mut best_proj = 0.0_f64;
        for r in &mut rows {
            for b in &mut r.blocks {
                let idx = counters.entry(b.prefix).or_insert(0);
                *idx += 1;
                b.tag = format!("{}{}", b.prefix, *idx);
                let proj = b.depth_mm + if b.mount_type == "din" { 15.0 } else { 0.0 };
                if proj > best_proj {
                    best_proj = proj;
                    deepest_tag = b.tag.clone();
                    max_dev_depth_mm = b.depth_mm;
                }
            }
        }
    }

    // Если фактическая высота панели больше требуемой — аккуратно центрируем вертикальные интервалы в доступной зоне!
    let plate_h = cab_h - 48.0;
    let term_zone = if req.add_terminals { 84.0 } else { 20.0 };
    let avail_h = (plate_h - term_zone - 16.0).max(120.0);
    if let Some(last) = rows.last() {
        let used_bottom = last.center_y_mm + last.max_h / 2.0 + 16.0;
        if used_bottom > avail_h && used_bottom > 1.0 {
            let k = avail_h / used_bottom;
            for r in &mut rows {
                r.center_y_mm *= k;
                if let Some(dy) = r.duct_above_y_mm.as_mut() {
                    *dy *= k;
                }
            }
        }
    }

    let area_m2 = 2.0 * (cab_h * cab_w + cab_h * cab_d + cab_w * cab_d) * 1e-6;
    let nat_cooling_w = (5.5 * area_m2 * 10.0 * 10.0).round() / 10.0;
    let needs_fan = total_heat_w > nat_cooling_w;

    let depth_clearance_mm = ((cab_d - (22.0 + max_panel_proj_mm + door_protrusion_mm)) * 10.0).round() / 10.0;
    let depth_ok = depth_clearance_mm >= 10.0;

    let rails: Vec<Vec<DevBlock>> = rows.iter().map(|r| r.blocks.clone()).collect();
    LayoutPlan {
        cab_h,
        cab_w,
        cab_d,
        rows,
        rails,
        rail_fill_pct,
        total_heat_w,
        nat_cooling_w,
        needs_fan,
        max_dev_depth_mm,
        deepest_tag,
        door_protrusion_mm,
        depth_clearance_mm,
        depth_ok,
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
        rows,
        rails,
        rail_fill_pct,
        total_heat_w,
        nat_cooling_w,
        needs_fan,
        max_dev_depth_mm,
        deepest_tag,
        door_protrusion_mm,
        depth_clearance_mm,
        depth_ok,
        is_demo,
        devices_count,
    } = plan;

    // Сводная таблица паспортных габаритов устройств
    let mut device_legend: Vec<LayoutLegendRow> = Vec::with_capacity(devices_count);
    for r in &rows {
        for b in &r.blocks {
            device_legend.push(LayoutLegendRow {
                tag: b.tag.clone(),
                sku: b.sku.clone(),
                name: b.name.clone(),
                width_mm: b.width_mm,
                height_mm: b.height_mm,
                depth_mm: b.depth_mm,
                top_clear_mm: b.top_clear_mm,
                mount_type: b.mount_type,
                cad_ref: b.cad_ref.clone(),
                heat_w: b.heat_w,
            });
        }
    }

    // Генерация 1:1 мм инженерного SVG-чертежа: ВИД СПЕРЕДИ (монтажная панель) + ВИД СБОКУ (контроль глубины)
    let pad_l = 66.0;
    let pad_t = 50.0;
    let gap_side = 56.0;
    let side_w = cab_d.max(200.0);
    let pad_r = 46.0;
    let pad_b = 76.0;
    let vb_w = pad_l + cab_w + gap_side + side_w + pad_r;
    let vb_h = cab_h + pad_t + pad_b;
    let plate_x = pad_l + 24.0;
    let plate_y = pad_t + 24.0;
    let plate_w = cab_w - 48.0;
    let plate_h = cab_h - 48.0;
    let duct_w = if req.add_ducts { 36.0 } else { 0.0 };
    let inner_x = plate_x + duct_w + 10.0;
    let inner_w = (plate_w - duct_w * 2.0 - 20.0).max(120.0);

    let mut svg = String::with_capacity(28_000);
    svg.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {vb_w:.0} {vb_h:.0}" width="100%" style="max-height:600px;background:#f8fafc;border-radius:8px;font-family:Segoe UI,Arial,sans-serif">"##
    ));
    svg.push_str(r##"<defs><pattern id="grid" width="25" height="25" patternUnits="userSpaceOnUse"><path d="M 25 0 L 0 0 0 25" fill="none" stroke="#e2e8f0" stroke-width="0.65"/></pattern></defs>"##);
    svg.push_str(&format!(r##"<rect x="0" y="0" width="{vb_w:.0}" height="{vb_h:.0}" fill="url(#grid)"/>"##));

    // Размерные линии главного вида (Ш и В)
    svg.push_str(&format!(
        r##"<line x1="{pad_l:.0}" y1="22" x2="{:.0}" y2="22" stroke="#1e293b" stroke-width="1.3"/>
        <line x1="{pad_l:.0}" y1="14" x2="{pad_l:.0}" y2="36" stroke="#1e293b" stroke-width="1"/>
        <line x1="{:.0}" y1="14" x2="{:.0}" y2="36" stroke="#1e293b" stroke-width="1"/>
        <text x="{:.0}" y="17" text-anchor="middle" font-size="14" font-weight="700" fill="#0f172a">Вид спереди · Ш {cab_w:.0} мм (М 1:1)</text>
        <line x1="26" y1="{pad_t:.0}" x2="26" y2="{:.0}" stroke="#1e293b" stroke-width="1.3"/>
        <line x1="18" y1="{pad_t:.0}" x2="40" y2="{pad_t:.0}" stroke="#1e293b" stroke-width="1"/>
        <line x1="18" y1="{:.0}" x2="40" y2="{:.0}" stroke="#1e293b" stroke-width="1"/>
        <text x="16" y="{:.0}" text-anchor="middle" font-size="14" font-weight="700" fill="#0f172a" transform="rotate(-90 16 {:.0})">В {cab_h:.0} мм</text>"##,
        pad_l + cab_w, pad_l + cab_w, pad_l + cab_w, pad_l + cab_w / 2.0,
        pad_t + cab_h, pad_t + cab_h, pad_t + cab_h, pad_t + cab_h / 2.0, pad_t + cab_h / 2.0
    ));

    // Корпус шкафа (RAL 7035) и оцинкованная монтажная панель с болтами по углам
    svg.push_str(&format!(
        r##"<rect x="{pad_l:.0}" y="{pad_t:.0}" width="{cab_w:.0}" height="{cab_h:.0}" rx="5" fill="#cbd5e1" stroke="#0f172a" stroke-width="2.6"/>
        <rect x="{plate_x:.0}" y="{plate_y:.0}" width="{plate_w:.0}" height="{plate_h:.0}" fill="#f1f5f9" stroke="#475569" stroke-width="1.3"/>
        <circle cx="{:.0}" cy="{:.0}" r="4" fill="#94a3b8" stroke="#334155"/>
        <circle cx="{:.0}" cy="{:.0}" r="4" fill="#94a3b8" stroke="#334155"/>
        <circle cx="{:.0}" cy="{:.0}" r="4" fill="#94a3b8" stroke="#334155"/>
        <circle cx="{:.0}" cy="{:.0}" r="4" fill="#94a3b8" stroke="#334155"/>"##,
        plate_x + 9.0, plate_y + 9.0,
        plate_x + plate_w - 9.0, plate_y + 9.0,
        plate_x + 9.0, plate_y + plate_h - 9.0,
        plate_x + plate_w - 9.0, plate_y + plate_h - 9.0
    ));

    // Боковые и верхний перфорированные кабель-каналы с зубцами перфорации
    if req.add_ducts {
        let dlx = plate_x + 4.0;
        let drx = plate_x + plate_w - duct_w - 4.0;
        svg.push_str(&format!(
            r##"<rect x="{dlx:.0}" y="{:.0}" width="{duct_w:.0}" height="{:.0}" fill="#e2e8f0" stroke="#64748b" stroke-width="1"/>
            <rect x="{drx:.0}" y="{:.0}" width="{duct_w:.0}" height="{:.0}" fill="#e2e8f0" stroke="#64748b" stroke-width="1"/>
            <rect x="{inner_x:.0}" y="{:.0}" width="{inner_w:.0}" height="28" fill="#e2e8f0" stroke="#64748b" stroke-width="1"/>"##,
            plate_y + 10.0, plate_h - 20.0,
            plate_y + 10.0, plate_h - 20.0,
            plate_y + 14.0
        ));
        // Перфорационные прорези на боковых коробах
        let mut sy = plate_y + 20.0;
        while sy < plate_y + plate_h - 18.0 {
            svg.push_str(&format!(
                r##"<line x1="{:.0}" y1="{sy:.0}" x2="{:.0}" y2="{sy:.0}" stroke="#94a3b8" stroke-width="1.4"/>
                <line x1="{:.0}" y1="{sy:.0}" x2="{:.0}" y2="{sy:.0}" stroke="#94a3b8" stroke-width="1.4"/>"##,
                dlx + duct_w - 7.0, dlx + duct_w - 1.0,
                drx + 1.0, drx + 7.0
            ));
            sy += 14.0;
        }
    }

    // Отрисовка рядов (DIN-рейки TH35 + монтажные ряды ПЧ/MCCB + реальные чертежи устройств)
    for (ri, r) in rows.iter().enumerate() {
        let cy = plate_y + r.center_y_mm;
        if let Some(dy_rel) = r.duct_above_y_mm {
            let dy = plate_y + dy_rel;
            svg.push_str(&format!(
                r##"<rect x="{inner_x:.0}" y="{dy:.0}" width="{inner_w:.0}" height="28" fill="#e2e8f0" stroke="#64748b" stroke-width="1"/>"##
            ));
            let mut sx = inner_x + 8.0;
            while sx < inner_x + inner_w - 8.0 {
                svg.push_str(&format!(
                    r##"<line x1="{sx:.0}" y1="{:.0}" x2="{sx:.0}" y2="{:.0}" stroke="#94a3b8" stroke-width="1.2"/>"##,
                    dy + 1.0, dy + 7.0
                ));
                svg.push_str(&format!(
                    r##"<line x1="{sx:.0}" y1="{:.0}" x2="{sx:.0}" y2="{:.0}" stroke="#94a3b8" stroke-width="1.2"/>"##,
                    dy + 21.0, dy + 27.0
                ));
                sx += 14.0;
            }
        }

        // DIN-рейка TH35 (если ряд содержит DIN-аппараты)
        if r.mount_type == "din" {
            svg.push_str(&format!(
                r##"<rect x="{inner_x:.0}" y="{:.1}" width="{inner_w:.0}" height="35" fill="#94a3b8" stroke="#475569" stroke-width="0.9"/>
                <rect x="{inner_x:.0}" y="{:.1}" width="{inner_w:.0}" height="19" fill="#cbd5e1"/>"##,
                cy - 17.5, cy - 9.5
            ));
            let mut hx = inner_x + 14.0;
            while hx < inner_x + inner_w - 14.0 {
                svg.push_str(&format!(
                    r##"<rect x="{hx:.0}" y="{:.1}" width="11" height="5" rx="2.5" fill="#64748b"/>"##,
                    cy - 2.5
                ));
                hx += 28.0;
            }
        } else {
            // Осевая линия монтажного ряда на плату (MCCB / ПЧ)
            svg.push_str(&format!(
                r##"<line x1="{inner_x:.0}" y1="{cy:.1}" x2="{:.0}" y2="{cy:.1}" stroke="#94a3b8" stroke-width="0.8" stroke-dasharray="8 4 2 4"/>"##,
                inner_x + inner_w
            ));
        }

        // Отрисовка устройств в масштабе 1:1 мм!
        let mut x_cur = inner_x + 6.0;
        for (bi, b) in r.blocks.iter().enumerate() {
            if bi > 0 {
                let prev = &r.blocks[bi - 1];
                let base: f64 = if matches!(b.visual, VisualKind::Mcb | VisualKind::Rcd | VisualKind::Spd | VisualKind::PlcIo | VisualKind::ExiBarrier | VisualKind::RelaySlim)
                    && prev.visual == b.visual
                {
                    1.5
                } else {
                    4.0
                };
                x_cur += base.max(prev.side_clear_mm.max(b.side_clear_mm));
            }
            let by = cy - b.height_mm / 2.0;
            let id_key = format!("{ri}_{bi}");
            render_device_svg(
                &mut svg,
                &id_key,
                x_cur,
                by,
                b.width_mm,
                b.height_mm,
                b.visual,
                b.poles,
                &b.tag,
                &b.short,
                &b.sku,
                b.stroke,
                b.top_clear_mm,
                b.bot_clear_mm,
            );
            x_cur += b.width_mm;
        }
    }

    // Клеммный ряд XT1 + шины PE (жёлто-зелёная) и N (синяя)
    if req.add_terminals {
        let ty = plate_y + plate_h - 56.0;
        let xt_w = (inner_w * 0.68).max(110.0);
        svg.push_str(&format!(
            r##"<rect x="{inner_x:.0}" y="{ty:.0}" width="{xt_w:.0}" height="32" fill="#cbd5e1" stroke="#475569"/>"##
        ));
        let n_t = ((xt_w - 14.0) / 6.8).clamp(8.0, 52.0) as usize;
        for i in 0..n_t {
            let tx = inner_x + 7.0 + (i as f64) * 6.8;
            let fill = if i >= n_t - 3 { "#bbf7d0" } else if i >= n_t - 6 { "#bfdbfe" } else { "#f8fafc" };
            svg.push_str(&format!(
                r##"<rect x="{tx:.1}" y="{:.0}" width="5.4" height="28" fill="{fill}" stroke="#64748b" stroke-width="0.5"/>"##,
                ty + 2.0
            ));
        }
        // Шины N и PE справа от клеммника
        let bx = inner_x + xt_w + 14.0;
        let bw = (inner_w - xt_w - 14.0).max(40.0);
        svg.push_str(&format!(
            r##"<rect x="{bx:.0}" y="{:.0}" width="{bw:.0}" height="12" rx="2" fill="#3b82f6" stroke="#1d4ed8" stroke-width="0.9"/>
            <text x="{:.0}" y="{:.0}" text-anchor="middle" font-size="8.5" font-weight="700" fill="#ffffff">Шина N</text>
            <rect x="{bx:.0}" y="{:.0}" width="{bw:.0}" height="12" rx="2" fill="#22c55e" stroke="#15803d" stroke-width="0.9"/>
            <text x="{:.0}" y="{:.0}" text-anchor="middle" font-size="8.5" font-weight="700" fill="#ffffff">Шина PE</text>
            <text x="{:.0}" y="{:.0}" text-anchor="middle" font-size="10.5" font-weight="700" fill="#0f172a">Клеммный ряд XT1 (DIN TH35) · Шины N / PE</text>"##,
            ty + 2.0, bx + bw / 2.0, ty + 11.0,
            ty + 18.0, bx + bw / 2.0, ty + 27.0,
            inner_x + inner_w / 2.0, ty + 46.0
        ));
    }

    // === ВИД СБОКУ (КОНТРОЛЬ ГЛУБИНЫ Г и ЗАЗОРА ДО ДВЕРИ) ===
    let sx = pad_l + cab_w + gap_side;
    let sy = pad_t;
    let gap_col = if depth_ok { "#15803d" } else { "#dc2626" };
    let gap_bg = if depth_ok { "#dcfce7" } else { "#fee2e2" };
    let back_plate_x = sx + 22.0;
    let max_proj_x = (back_plate_x + max_dev_depth_mm + 12.0).min(sx + side_w - 8.0);
    let door_inner_x = (sx + side_w - 14.0 - door_protrusion_mm).max(sx + 40.0);
    svg.push_str(&format!(
        r##"<line x1="{sx:.0}" y1="22" x2="{:.0}" y2="22" stroke="#1e293b" stroke-width="1.3"/>
        <line x1="{sx:.0}" y1="14" x2="{sx:.0}" y2="36" stroke="#1e293b" stroke-width="1"/>
        <line x1="{:.0}" y1="14" x2="{:.0}" y2="36" stroke="#1e293b" stroke-width="1"/>
        <text x="{:.0}" y="17" text-anchor="middle" font-size="13.5" font-weight="700" fill="#0f172a">Сбоку · Г {cab_d:.0} мм</text>
        <rect x="{sx:.0}" y="{sy:.0}" width="{side_w:.0}" height="{cab_h:.0}" rx="4" fill="#e2e8f0" stroke="#0f172a" stroke-width="2.4"/>
        <rect x="{:.0}" y="{:.0}" width="6" height="{plate_h:.0}" fill="#64748b"/>
        <rect x="{:.0}" y="{sy:.0}" width="12" height="{cab_h:.0}" fill="#94a3b8" stroke="#1e293b" stroke-width="1.2"/>"##,
        sx + side_w, sx + side_w, sx + side_w, sx + side_w / 2.0,
        back_plate_x - 6.0, plate_y,
        sx + side_w - 12.0
    ));
    // Силуэты аппаратов сбоку по рядам!
    for r in &rows {
        let rcy = plate_y + r.center_y_mm;
        let max_d_row = r.blocks.iter().map(|b| b.depth_mm + if b.mount_type == "din" { 15.0 } else { 0.0 }).fold(70.0_f64, f64::max);
        let draw_d = max_d_row.min(side_w - 38.0);
        let is_deepest = r.blocks.iter().any(|b| b.tag == deepest_tag);
        let fill = if is_deepest { "#dbeafe" } else { "#f8fafc" };
        let strk = if is_deepest { "#1d4ed8" } else { "#475569" };
        svg.push_str(&format!(
            r##"<rect x="{back_plate_x:.0}" y="{:.0}" width="{draw_d:.0}" height="{:.0}" rx="2" fill="{fill}" stroke="{strk}" stroke-width="1.3"/>
            <text x="{:.0}" y="{:.0}" text-anchor="middle" font-size="9" font-weight="700" fill="{strk}">{:.0} мм</text>"##,
            rcy - r.max_h / 2.0, r.max_h,
            back_plate_x + draw_d / 2.0, rcy + 3.0, max_d_row
        ));
    }
    // Выступ HMI / кнопок внутрь двери
    svg.push_str(&format!(
        r##"<rect x="{door_inner_x:.0}" y="{:.0}" width="{door_protrusion_mm:.0}" height="120" rx="2" fill="#fef3c7" stroke="#b45309" stroke-width="1.2" stroke-dasharray="3 2"/>
        <text x="{:.0}" y="{:.0}" text-anchor="middle" font-size="8.5" font-weight="700" fill="#92400e" transform="rotate(-90 {:.0} {:.0})">Дверь {door_protrusion_mm:.0}мм</text>
        <rect x="{:.0}" y="{:.0}" width="{:.0}" height="48" rx="4" fill="{gap_bg}" stroke="{gap_col}" stroke-width="1.3"/>
        <text x="{:.0}" y="{:.0}" text-anchor="middle" font-size="10.5" font-weight="700" fill="{gap_col}">Зазор Δ = {depth_clearance_mm:.0} мм</text>
        <text x="{:.0}" y="{:.0}" text-anchor="middle" font-size="9" fill="{gap_col}">Макс: {} ({max_dev_depth_mm:.0} мм)</text>"##,
        sy + cab_h * 0.24,
        door_inner_x + door_protrusion_mm / 2.0, sy + cab_h * 0.24 + 60.0,
        door_inner_x + door_protrusion_mm / 2.0, sy + cab_h * 0.24 + 60.0,
        sx + 10.0, sy + cab_h - 62.0, side_w - 20.0,
        sx + side_w / 2.0, sy + cab_h - 42.0,
        sx + side_w / 2.0, sy + cab_h - 24.0, xml_esc(&deepest_tag)
    ));
    let _ = max_proj_x;

    // Нижний штамп
    let total_draw_w = cab_w + gap_side + side_w;
    svg.push_str(&format!(
        r##"<rect x="{pad_l:.0}" y="{:.0}" width="{total_draw_w:.0}" height="46" fill="#ffffff" stroke="#334155" stroke-width="1.2"/>
        <text x="{:.0}" y="{:.0}" font-size="13" font-weight="700" fill="#0f172a">ConfRust · Компоновка монтажной панели по паспортным габаритам ({cab_h:.0}×{cab_w:.0}×{cab_d:.0} мм, {})</text>
        <text x="{:.0}" y="{:.0}" font-size="11" fill="#475569">Рядов: {} · Аппаратов: {} · Заполнение: {rail_fill_pct:.1}% · Макс. глубина: {max_dev_depth_mm:.0} мм ({}) · Зазор до двери: {depth_clearance_mm:.0} мм · Потери: {total_heat_w:.0} Вт (отвод {nat_cooling_w:.0} Вт){}</text></svg>"##,
        pad_t + cab_h + 14.0,
        pad_l + 12.0, pad_t + cab_h + 33.0, xml_esc(&req.ip),
        pad_l + 12.0, pad_t + cab_h + 51.0,
        rows.len(), devices_count, xml_esc(&deepest_tag),
        if is_demo { " · ДЕМО-ПРИМЕР" } else { "" }
    ));

    // Комплект сопутствующей фурнитуры (подбор реального шкафа по В×Ш×Г!)
    let mut bom: Vec<BomRow> = Vec::new();
    let mut notes = Vec::new();
    if is_demo {
        notes.push("Спецификация пуста — показан типовой промышленный шкаф НКУ (ВА88-32, Меркурий 231, ПЛК210, INVT GD20 4 кВт, Mean Well HDR/NDR) в масштабе 1:1 мм по паспортным чертежам.".into());
    }
    if !depth_ok {
        notes.push(format!(
            "ВНИМАНИЕ: Глубина шкафа {cab_d:.0} мм недостаточна для аппарата {deepest_tag} (Г={max_dev_depth_mm:.0} мм) с учётом двери ({door_protrusion_mm:.0} мм) — увеличьте глубину минимум на {:.0} мм!",
            (15.0 - depth_clearance_mm).max(50.0)
        ));
    }
    if let Some(cab) = ["p_cab", "dk_enc", "sd_cab", "enc", "x_cab", "rt_cab"]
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
            push_item(&mut bom, ch, ((rows.len() + 2) as u32).max(2), "Перфорированный кабель-канал (2 м)");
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
        format!("{} рядов · {} апп. · макс. Г={} мм · {}", rows.len(), devices_count, max_dev_depth_mm.round(), req.ip),
        bom,
        notes,
        None,
    );

    let door_cutouts = compute_door_cutouts(cat, req, cab_w, cab_h, needs_fan);
    let door_svg = render_door_svg(cab_w, cab_h, &door_cutouts);

    LayoutResp {
        cab_h,
        cab_w,
        cab_d,
        rails_count: rails.len() as u32,
        rail_fill_pct,
        total_heat_w: (total_heat_w * 10.0).round() / 10.0,
        nat_cooling_w,
        needs_fan,
        max_dev_depth_mm,
        deepest_tag,
        depth_clearance_mm,
        depth_ok,
        is_demo,
        devices_count,
        device_legend,
        svg,
        door_svg,
        door_cutouts,
        kit,
    }
}

pub fn compute_door_cutouts(cat: &Catalog, req: &LayoutReq, cab_w: f64, cab_h: f64, needs_fan: bool) -> Vec<DoorCutout> {
    let mut out = Vec::new();
    let mut has_hmi = false;
    let mut has_btn = false;
    let mut has_fan_cut = false;
    let mut meter_n = 0u32;
    let mut btn_n = 0u32;

    for r in &req.rows {
        let nl = r.n.to_lowercase();
        let db = cat.find_bs(&r.b, &r.s);
        let c = db.map(|x| x.c.as_str()).unwrap_or("");
        if matches!(c, "wt_hmi" | "o_hmi" | "m_hmi") || nl.contains("панель оператора") || nl.contains("hmi") {
            if !nl.contains("сервер") && !nl.contains("шлюз") && !has_hmi {
                has_hmi = true;
                let (w, h) = if nl.contains("15") {
                    (352.0_f64.min(cab_w - 110.0), 279.0)
                } else if nl.contains("10") {
                    (260.0_f64.min(cab_w - 100.0), 202.0)
                } else {
                    (192.0_f64.min(cab_w - 90.0), 138.0)
                };
                out.push(DoorCutout {
                    tag: "PV1 (HMI)".into(),
                    label: trunc_chars(&r.s, 14),
                    shape: "rect",
                    cx_mm: cab_w * 0.48,
                    cy_mm: (cab_h * 0.28).max(115.0),
                    w_mm: w.max(120.0),
                    h_mm: h,
                    fill: "#dbeafe",
                    stroke: "#1d4ed8",
                });
            }
        } else if nl.contains("выносной пульт") || r.s.contains("-RCP") || r.s.contains("-KP") {
            meter_n += 1;
            out.push(DoorCutout {
                tag: format!("UZ-P{meter_n}"),
                label: trunc_chars(&r.s, 12),
                shape: "rect",
                cx_mm: (cab_w * 0.25 + (meter_n as f64 - 1.0) * 110.0).min(cab_w - 90.0),
                cy_mm: (cab_h * 0.24).max(95.0),
                w_mm: 85.0,
                h_mm: 115.0,
                fill: "#ede9fe",
                stroke: "#6d28d9",
            });
        } else if nl.contains("индикатор") || nl.contains("энми") || nl.contains("amb-ld") || nl.contains("ecd110") || nl.contains("ecd2") {
            meter_n += 1;
            let sz = if nl.contains("48×48") || nl.contains("ecd110") { 45.0 } else { 92.0 };
            out.push(DoorCutout {
                tag: format!("PI{meter_n}"),
                label: trunc_chars(&r.s, 10),
                shape: "rect",
                cx_mm: (cab_w * 0.28 + (meter_n as f64 - 1.0) * 115.0).min(cab_w - 95.0),
                cy_mm: (cab_h * 0.22).max(85.0),
                w_mm: sz,
                h_mm: sz,
                fill: "#fef3c7",
                stroke: "#b45309",
            });
        } else if nl.contains("кнопка") || nl.contains("лампа") || nl.contains("переключатель") || nl.contains("mtb2") {
            has_btn = true;
            let cnt = (r.q.max(1.0).ceil() as u32).min(6);
            for _ in 0..cnt {
                btn_n += 1;
                if btn_n > 8 { break; }
                let row_y = cab_h * 0.54;
                let step = ((cab_w - 130.0) / 5.0).clamp(44.0, 68.0);
                let col_x = 76.0 + ((btn_n - 1) % 5) as f64 * step;
                let extra_y = ((btn_n - 1) / 5) as f64 * 54.0;
                out.push(DoorCutout {
                    tag: if nl.contains("ламп") { format!("HL{btn_n}") } else { format!("SB{btn_n}") },
                    label: "Ø22.5".into(),
                    shape: "circle",
                    cx_mm: col_x,
                    cy_mm: row_y + extra_y,
                    w_mm: 22.5,
                    h_mm: 22.5,
                    fill: if nl.contains("красн") || nl.contains("стоп") { "#fee2e2" } else if nl.contains("зелен") || nl.contains("пуск") { "#dcfce7" } else { "#fef9c3" },
                    stroke: if nl.contains("красн") || nl.contains("стоп") { "#dc2626" } else if nl.contains("зелен") || nl.contains("пуск") { "#15803d" } else { "#a16207" },
                });
            }
        } else if (c == "fn_clim" || nl.contains("вентилятор")) && nl.contains("вентилятор") {
            has_fan_cut = true;
        }
    }

    // Базовый комплект светосигнальной арматуры двери ШУ (если не задан явно)
    if !has_btn {
        let base_y = if has_hmi { (cab_h * 0.56).max(cab_h * 0.28 + 135.0) } else { cab_h * 0.42 };
        let items: &[(&str, &str, &str, &str)] = &[
            ("HL1", "Сеть", "#fef9c3", "#a16207"),
            ("HL2", "Работа", "#dcfce7", "#15803d"),
            ("HL3", "Авария", "#fee2e2", "#dc2626"),
            ("SB1", "Пуск", "#dcfce7", "#15803d"),
            ("SB2", "Стоп", "#fee2e2", "#dc2626"),
        ];
        let step = ((cab_w - 140.0) / 4.0).clamp(44.0, 74.0);
        let start_x = (cab_w - step * 4.0) / 2.0;
        for (i, &(tag, lbl, fill, stroke)) in items.iter().enumerate() {
            out.push(DoorCutout {
                tag: tag.into(),
                label: lbl.into(),
                shape: "circle",
                cx_mm: start_x + (i as f64) * step,
                cy_mm: base_y.min(cab_h - 170.0),
                w_mm: 22.5,
                h_mm: 22.5,
                fill,
                stroke,
            });
        }
    }

    // Принудительная вентиляция двери (фильтр-вентилятор снизу + выходная решётка сверху)
    if needs_fan || has_fan_cut {
        out.push(DoorCutout {
            tag: "M1 (Вент.)".into(),
            label: "125×125 IP54".into(),
            shape: "rect",
            cx_mm: 105.0,
            cy_mm: cab_h - 105.0,
            w_mm: 125.0,
            h_mm: 125.0,
            fill: "#e0f2fe",
            stroke: "#0369a1",
        });
        out.push(DoorCutout {
            tag: "Решётка".into(),
            label: "125×125 IP54".into(),
            shape: "rect",
            cx_mm: cab_w - 115.0,
            cy_mm: 95.0,
            w_mm: 125.0,
            h_mm: 125.0,
            fill: "#f1f5f9",
            stroke: "#475569",
        });
    }

    out
}

fn render_door_svg(cab_w: f64, cab_h: f64, cutouts: &[DoorCutout]) -> String {
    let pad_l = 64.0;
    let pad_t = 48.0;
    let pad_r = 44.0;
    let pad_b = 58.0;
    let vb_w = cab_w + pad_l + pad_r;
    let vb_h = cab_h + pad_t + pad_b;
    let mut svg = String::with_capacity(6144);
    svg.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {vb_w:.0} {vb_h:.0}" width="100%" style="max-height:560px;background:#f8fafc;border-radius:8px;font-family:Segoe UI,Arial,sans-serif">
        <defs><pattern id="dgrid" width="20" height="20" patternUnits="userSpaceOnUse"><path d="M 20 0 L 0 0 0 20" fill="none" stroke="#e2e8f0" stroke-width="0.6"/></pattern></defs>
        <rect x="0" y="0" width="{vb_w:.0}" height="{vb_h:.0}" fill="url(#dgrid)"/>"##
    ));

    // Размерные линии Ш и В
    svg.push_str(&format!(
        r##"<line x1="{pad_l:.0}" y1="22" x2="{:.0}" y2="22" stroke="#334155" stroke-width="1.2"/>
        <line x1="{pad_l:.0}" y1="14" x2="{pad_l:.0}" y2="32" stroke="#334155"/>
        <line x1="{:.0}" y1="14" x2="{:.0}" y2="32" stroke="#334155"/>
        <text x="{:.0}" y="17" text-anchor="middle" font-size="14" font-weight="700" fill="#0f172a">Фасад двери · Ш {cab_w:.0} мм</text>
        <line x1="26" y1="{pad_t:.0}" x2="26" y2="{:.0}" stroke="#334155" stroke-width="1.2"/>
        <line x1="18" y1="{pad_t:.0}" x2="36" y2="{pad_t:.0}" stroke="#334155"/>
        <line x1="18" y1="{:.0}" x2="36" y2="{:.0}" stroke="#334155"/>
        <text x="16" y="{:.0}" text-anchor="middle" font-size="14" font-weight="700" fill="#0f172a" transform="rotate(-90 16 {:.0})">В {cab_h:.0} мм</text>"##,
        pad_l + cab_w, pad_l + cab_w, pad_l + cab_w, pad_l + cab_w / 2.0,
        pad_t + cab_h, pad_t + cab_h, pad_t + cab_h, pad_t + cab_h / 2.0, pad_t + cab_h / 2.0
    ));

    // Корпус, полотно двери (RAL 7035), петли слева, замок справа, карман для схем А4
    svg.push_str(&format!(
        r##"<rect x="{pad_l:.0}" y="{pad_t:.0}" width="{cab_w:.0}" height="{cab_h:.0}" rx="4" fill="#cbd5e1" stroke="#1e293b" stroke-width="2.4"/>
        <rect x="{:.0}" y="{:.0}" width="{:.0}" height="{:.0}" rx="2" fill="#e2e8f0" stroke="#475569" stroke-width="1.4"/>
        <rect x="{:.0}" y="{:.0}" width="10" height="42" rx="2" fill="#475569"/>
        <rect x="{:.0}" y="{:.0}" width="10" height="42" rx="2" fill="#475569"/>
        <rect x="{:.0}" y="{:.0}" width="16" height="58" rx="3" fill="#334155" stroke="#0f172a"/>
        <rect x="{:.0}" y="{:.0}" width="{:.0}" height="110" rx="2" fill="none" stroke="#94a3b8" stroke-dasharray="6 4" stroke-width="1.1"/>
        <text x="{:.0}" y="{:.0}" text-anchor="middle" font-size="11" fill="#64748b">Карман схем А4 (внутри двери)</text>"##,
        pad_l + 14.0, pad_t + 14.0, cab_w - 28.0, cab_h - 28.0,
        pad_l + 4.0, pad_t + 70.0,
        pad_l + 4.0, pad_t + cab_h - 112.0,
        pad_l + cab_w - 34.0, pad_t + cab_h * 0.48 - 29.0,
        pad_l + cab_w - 220.0, pad_t + cab_h - 140.0, (190.0_f64).min(cab_w * 0.45),
        pad_l + cab_w - 220.0 + (190.0_f64).min(cab_w * 0.45) / 2.0, pad_t + cab_h - 80.0
    ));

    // Вырезы двери с осевыми линиями и размерами
    for c in cutouts {
        let x = pad_l + c.cx_mm;
        let y = pad_t + c.cy_mm;
        if c.shape == "circle" {
            let r = c.w_mm / 2.0;
            svg.push_str(&format!(
                r##"<circle cx="{x:.1}" cy="{y:.1}" r="{r:.1}" fill="{}" stroke="{}" stroke-width="1.8"/>
                <line x1="{:.1}" y1="{y:.1}" x2="{:.1}" y2="{y:.1}" stroke="{}" stroke-width="0.7" opacity="0.6"/>
                <line x1="{x:.1}" y1="{:.1}" x2="{x:.1}" y2="{:.1}" stroke="{}" stroke-width="0.7" opacity="0.6"/>
                <text x="{x:.1}" y="{:.1}" text-anchor="middle" font-size="10.5" font-weight="700" fill="#0f172a">{}</text>
                <text x="{x:.1}" y="{:.1}" text-anchor="middle" font-size="9" fill="#475569">{}</text>"##,
                c.fill, c.stroke,
                x - r - 4.0, x + r + 4.0, c.stroke,
                y - r - 4.0, y + r + 4.0, c.stroke,
                y - r - 6.0, xml_esc(&c.tag),
                y + r + 13.0, xml_esc(&c.label)
            ));
        } else {
            let rx = x - c.w_mm / 2.0;
            let ry = y - c.h_mm / 2.0;
            svg.push_str(&format!(
                r##"<rect x="{rx:.1}" y="{ry:.1}" width="{:.1}" height="{:.1}" rx="3" fill="{}" stroke="{}" stroke-width="1.8"/>
                <rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" fill="none" stroke="{}" stroke-dasharray="4 3" stroke-width="0.9"/>
                <text x="{x:.1}" y="{:.1}" text-anchor="middle" font-size="12" font-weight="700" fill="#0f172a">{}</text>
                <text x="{x:.1}" y="{:.1}" text-anchor="middle" font-size="10" fill="#334155">{}</text>
                <text x="{x:.1}" y="{:.1}" text-anchor="middle" font-size="9.5" fill="#475569">вырез {:.0}×{:.0} мм</text>"##,
                c.w_mm, c.h_mm, c.fill, c.stroke,
                rx + 6.0, ry + 6.0, (c.w_mm - 12.0).max(8.0), (c.h_mm - 12.0).max(8.0), c.stroke,
                y - 10.0, xml_esc(&c.tag),
                y + 6.0, xml_esc(&c.label),
                y + 21.0, c.w_mm, c.h_mm
            ));
        }
    }

    svg.push_str(&format!(
        r##"<text x="{pad_l:.0}" y="{:.0}" font-size="11.5" fill="#475569">Вырезов на двери: {} · Отверстия арматуры Ø22.5 мм · Петли слева, замок справа</text></svg>"##,
        pad_t + cab_h + 32.0, cutouts.len()
    ));
    svg
}
