use crate::catalog::Catalog;
use crate::meta::{resolve_official_url, BRANDS};
use crate::models::ExportRow;
use crate::wizards::dev_cad::{
    door_cutout_depths, logical_sort_key, render_device_svg, resolve_device_cad, trunc_chars,
    xml_esc, VisualKind,
};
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
    pub kind: &'static str, // "hmi" | "meter" | "fan" | "grille" | "button" | "lamp"
    pub shape: &'static str, // "rect" | "circle"
    pub cx_mm: f64,          // от левого края двери
    pub cy_mm: f64,          // от верхнего края двери
    pub w_mm: f64,           // ширина выреза (или диаметр)
    pub h_mm: f64,           // высота выреза (или диаметр)
    pub inward_depth_mm: f64,
    pub outer_depth_mm: f64,
    pub fill: &'static str,
    pub stroke: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct Duct3D {
    pub kind: &'static str, // "left" | "right" | "top" | "row"
    pub x_mm: f64,
    pub y_mm: f64,
    pub w_mm: f64,
    pub h_mm: f64,
    pub d_mm: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Rail3D {
    pub row_idx: usize,
    pub x_mm: f64,
    pub y_mm: f64,
    pub w_mm: f64,
    pub h_mm: f64,
    pub d_mm: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Device3D {
    pub tag: String,
    pub short: String,
    pub sku: String,
    pub brand: String,
    pub brand_id: String,
    pub name: String,
    pub url: String,
    pub uk: String,
    pub visual: VisualKind,
    pub poles: u8,
    pub mount_type: &'static str, // "din" | "plate"
    pub x_mm: f64,
    pub y_mm: f64,
    pub z_mm: f64, // смещение от плоскости монтажной панели (0 для панели, 15 мм для DIN TH35)
    pub w_mm: f64,
    pub h_mm: f64,
    pub d_mm: f64,
    pub top_clear_mm: f64,
    pub bot_clear_mm: f64,
    pub heat_w: f64,
    pub cad_ref: String,
    pub fill: &'static str,
    pub stroke: &'static str,
    pub collision: bool,
    pub clearance_mm: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct DoorCutout3D {
    pub tag: String,
    pub label: String,
    pub kind: &'static str,
    pub shape: &'static str,
    pub cx_mm: f64,
    pub cy_mm: f64,
    pub w_mm: f64,
    pub h_mm: f64,
    pub inward_depth_mm: f64,
    pub outer_depth_mm: f64,
    pub fill: &'static str,
    pub stroke: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct TerminalStrip3D {
    pub x_mm: f64,
    pub y_mm: f64,
    pub w_mm: f64,
    pub h_mm: f64,
    pub d_mm: f64,
    pub count: usize,
    pub n_bus_x: f64,
    pub n_bus_y: f64,
    pub n_bus_w: f64,
    pub n_bus_h: f64,
    pub pe_bus_x: f64,
    pub pe_bus_y: f64,
    pub pe_bus_w: f64,
    pub pe_bus_h: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct CableGland3D {
    pub label: String,
    pub cx_mm: f64,
    pub cz_mm: f64,
    pub dia_mm: f64,
    pub kind: &'static str, // "power" | "ctrl" | "pe"
}

#[derive(Debug, Clone, Serialize)]
pub struct Wire3D {
    pub id: String,
    pub net: &'static str, // "L1" | "L2" | "L3" | "N" | "PE" | "DC24"
    pub from_tag: String,
    pub to_tag: String,
    pub section_mm2: f64,
    pub label: String,
    pub points: Vec<[f64; 3]>, // [x_mm, y_mm, z_from_plate_mm]
}

#[derive(Debug, Clone, Serialize)]
pub struct Scene3D {
    pub cab_h: f64,
    pub cab_w: f64,
    pub cab_d: f64,
    pub ip: String,
    pub is_demo: bool,
    pub plate_x: f64,
    pub plate_y: f64,
    pub plate_w: f64,
    pub plate_h: f64,
    pub plate_offset_mm: f64,
    pub door_protrusion_mm: f64,
    pub max_dev_depth_mm: f64,
    pub depth_clearance_mm: f64,
    pub depth_ok: bool,
    pub deepest_tag: String,
    pub needs_fan: bool,
    pub total_heat_w: f64,
    pub nat_cooling_w: f64,
    pub ducts: Vec<Duct3D>,
    pub rails_3d: Vec<Rail3D>,
    pub devices: Vec<Device3D>,
    pub door_cutouts: Vec<DoorCutout3D>,
    pub terminals: Option<TerminalStrip3D>,
    pub glands: Vec<CableGland3D>,
    pub wires: Vec<Wire3D>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LayoutLegendRow {
    pub tag: String,
    pub sku: String,
    pub brand: String,
    pub name: String,
    pub url: String,
    pub uk: String,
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
    pub scene_3d: Scene3D,
    pub kit: Kit,
}

#[derive(Clone)]
#[allow(dead_code)]
pub struct DevBlock {
    pub prefix: &'static str,
    pub tag: String,
    pub short: String,
    pub sku: String,
    pub full_sku: String,
    pub brand_id: String,
    pub brand: String,
    pub name: String,
    pub url: String,
    pub uk: String,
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

fn brand_name_and_site(brand_id: &str) -> (String, &'static str) {
    if let Some(info) = BRANDS.iter().find(|b| b.id == brand_id) {
        (info.name.to_string(), info.site)
    } else if brand_id.trim().is_empty() {
        ("НКУ".to_string(), "")
    } else {
        (brand_id.to_uppercase(), "")
    }
}

fn resolve_item_url(cat: &Catalog, brand_id: &str, sku: &str, row_u: &str, fallback: &str) -> (String, String) {
    if let Some(it) = cat.find_bs(brand_id, sku) {
        if let Some(u) = it
            .u
            .as_deref()
            .map(str::trim)
            .filter(|u| u.starts_with("http://") || u.starts_with("https://"))
        {
            let uk = it.uk.clone().unwrap_or_else(|| "direct".to_string());
            return (u.to_string(), uk);
        }
    }
    let raw = if !row_u.trim().is_empty() {
        Some(row_u.trim())
    } else if !fallback.trim().is_empty() {
        Some(fallback.trim())
    } else {
        None
    };
    let (url, uk) = resolve_official_url(brand_id, sku, raw);
    (url, uk.to_string())
}

fn classify_row(cat: &Catalog, row: &ExportRow) -> Vec<DevBlock> {
    let q = (row.q.max(1.0).ceil() as usize).min(48);
    let db = cat.find_bs(&row.b, &row.s);
    let Some(spec) = resolve_device_cad(db, row) else {
        return Vec::new();
    };
    let (brand_name, brand_site) = brand_name_and_site(&row.b);
    let (item_url, item_uk) = resolve_item_url(cat, &row.b, &row.s, &row.u, brand_site);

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
            full_sku: row.s.clone(),
            brand_id: row.b.clone(),
            brand: brand_name.clone(),
            name: row.n.clone(),
            url: item_url.clone(),
            uk: item_uk.clone(),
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

fn demo_blocks(cat: &Catalog) -> Vec<DevBlock> {
    let mk = |prefix: &'static str,
              tag: &str,
              short: &str,
              brand_id: &str,
              sku: &str,
              name: &str,
              w: f64,
              h: f64,
              d: f64,
              tc: f64,
              bc: f64,
              sc: f64,
              heat: f64,
              poles: u8,
              mount_type: &'static str,
              visual: VisualKind,
              zone: u8,
              fill: &'static str,
              stroke: &'static str,
              cad_ref: &str,
              fallback_url: &str|
     -> DevBlock {
        let (brand, _) = brand_name_and_site(brand_id);
        let (url, uk) = resolve_item_url(cat, brand_id, sku, "", fallback_url);
        DevBlock {
            prefix,
            tag: tag.into(),
            short: short.into(),
            sku: trunc_chars(sku, 16),
            full_sku: sku.into(),
            brand_id: brand_id.into(),
            brand,
            name: name.into(),
            url,
            uk,
            width_mm: w,
            height_mm: h,
            depth_mm: d,
            top_clear_mm: tc,
            bot_clear_mm: bc,
            side_clear_mm: sc,
            heat_w: heat,
            poles,
            mount_type,
            visual,
            zone,
            fill,
            stroke,
            cad_ref: cad_ref.into(),
        }
    };
    // Реалистичный промышленный шкаф автоматики и распределения с паспортными габаритами (мм)
    vec![
        mk("QF", "QF1", "3P 100А", "i", "ВА88-32 100А", "Вводной силовой автомат IEK ВА88-32 3P 100А", 76.0, 120.0, 92.0, 50.0, 35.0, 10.0, 9.0, 3, "plate", VisualKind::Mccb, 0, "#fee2e2", "#991b1b", "IEK ВА88-32 · 76×120×92 мм", "https://www.iek.ru/products/catalog/silovoe_oborudovanie_zashchity_i_kommutatsii/avtomaticheskie_vyklyuchateli_v_litom_korpuse/va88/"),
        mk("WH", "WH1", "3Ф учёт", "mr", "Меркурий 231", "Счётчик 3-фазный Меркурий 231 AM-01", 157.0, 142.0, 74.0, 25.0, 35.0, 10.0, 2.0, 3, "din", VisualKind::Meter, 0, "#f1f5f9", "#334155", "Меркурий 231 · 157×142×74 мм", "https://www.incotexcom.ru/catalogue/electric-meters/three-phase/merkurij-231-am-01"),
        mk("FV", "FV1", "3P II кл.", "i", "ОПС1-C 3P", "УЗИП IEK ОПС1-C 3P 40кА", 54.0, 90.0, 65.0, 25.0, 25.0, 0.0, 0.5, 3, "din", VisualKind::Spd, 0, "#fef9c3", "#a16207", "IEK ОПС1 3P (3M) · 54×90×65 мм", "https://www.iek.ru/products/catalog/modulnoe_oborudovanie/ustroystva_zashchity_ot_impulsnykh_perenapryazheniy/ops1/"),
        mk("QFD", "QFD1", "2P C16 30мА", "i", "АВДТ32 C16", "Дифавтомат IEK АВДТ32 C16 30мА", 36.0, 81.0, 74.0, 25.0, 25.0, 0.0, 3.2, 2, "din", VisualKind::Rcd, 1, "#ffedd5", "#c2410c", "IEK АВДТ32 2P (2M) · 36×81×74 мм", "https://www.iek.ru/products/catalog/modulnoe_oborudovanie/zashchitnye_ustroystva_modulnye/avdt32/"),
        mk("QF", "QF2", "3P C25", "i", "ВА47-29 3C25", "Автомат IEK ВА47-29 3P C25", 53.4, 81.0, 74.0, 25.0, 25.0, 0.0, 4.5, 3, "din", VisualKind::Mcb, 1, "#eff6ff", "#1d4ed8", "IEK ВА47-29 3P (3M) · 53.4×81×74 мм", "https://www.iek.ru/products/catalog/modulnoe_oborudovanie/zashchitnye_ustroystva_modulnye/va47_29/"),
        mk("QF", "QF3", "1P C16", "i", "ВА47-29 1C16", "Автомат IEK ВА47-29 1P C16", 17.8, 81.0, 74.0, 25.0, 25.0, 0.0, 1.5, 1, "din", VisualKind::Mcb, 1, "#eff6ff", "#1d4ed8", "IEK ВА47-29 1P (1M) · 17.8×81×74 мм", "https://www.iek.ru/products/catalog/modulnoe_oborudovanie/zashchitnye_ustroystva_modulnye/va47_29/"),
        mk("QF", "QF4", "1P C10", "i", "ВА47-29 1C10", "Автомат IEK ВА47-29 1P C10", 17.8, 81.0, 74.0, 25.0, 25.0, 0.0, 1.5, 1, "din", VisualKind::Mcb, 1, "#eff6ff", "#1d4ed8", "IEK ВА47-29 1P (1M) · 17.8×81×74 мм", "https://www.iek.ru/products/catalog/modulnoe_oborudovanie/zashchitnye_ustroystva_modulnye/va47_29/"),
        mk("KM", "KM1", "25А 230В", "i", "КМИ-22510", "Контактор IEK КМИ-22510 25А", 56.0, 84.0, 93.0, 30.0, 30.0, 2.0, 4.8, 3, "din", VisualKind::Contactor, 1, "#dbeafe", "#1d4ed8", "IEK КМИ-22510 · 56×84×93 мм", "https://www.iek.ru/products/catalog/oborudovanie_kommutatsii_i_upravleniya/kontaktory_malogabaritnye_kmi/"),
        mk("KV", "KV1", "УЗМ-51М", "z", "УЗМ-51М", "Реле напряжения Меандр УЗМ-51М", 35.0, 85.0, 66.0, 25.0, 25.0, 0.0, 1.5, 2, "din", VisualKind::RelaySlim, 1, "#f3e8ff", "#7e22ce", "Меандр УЗМ-51М · 35×85×66 мм", "https://meandr.ru/uzm51m"),
        mk("G", "G1", "24В 60Вт", "mw", "HDR-60-24", "Блок питания Mean Well HDR-60-24", 52.5, 90.0, 54.5, 40.0, 40.0, 5.0, 8.4, 1, "din", VisualKind::PsuHdr, 2, "#fef3c7", "#b45309", "Mean Well HDR-60 (3M) · 52.5×90×54.5 мм", "https://www.mean-well.ru/store/HDR-60-24/"),
        mk("A", "A1", "ПЛК210", "o", "ПЛК210-03-CS", "Контроллер ОВЕН ПЛК210-03-CS", 105.0, 124.0, 83.0, 50.0, 50.0, 0.0, 8.5, 1, "din", VisualKind::PlcCpu, 2, "#dcfce7", "#15803d", "ОВЕН ПЛК210 · 105×124×83 мм", "https://owen.ru/product/plk210"),
        mk("A", "A2", "МВ210", "o", "МВ210-214", "Модуль ввода ОВЕН МВ210-214 (DI)", 42.0, 124.0, 83.0, 50.0, 50.0, 0.0, 4.0, 1, "din", VisualKind::PlcIo, 2, "#d1fae5", "#047857", "ОВЕН МВ210 · 42×124×83 мм", "https://owen.ru/product/moduli_diskretnogo_vvoda_s_ethernet"),
        mk("A", "A3", "МУ210", "o", "МУ210-401", "Модуль вывода ОВЕН МУ210-401 (DO)", 42.0, 124.0, 83.0, 50.0, 50.0, 0.0, 4.0, 1, "din", VisualKind::PlcIo, 2, "#d1fae5", "#047857", "ОВЕН МУ210 · 42×124×83 мм", "https://owen.ru/product/moduli_diskretnogo_vivoda_s_ethernet"),
        mk("U", "U1", "8×RJ45", "mx", "EDS-208", "Коммутатор Moxa EDS-208 (8 портов)", 40.0, 100.0, 86.5, 35.0, 35.0, 5.0, 6.5, 1, "din", VisualKind::EthSwitch, 2, "#e0f2fe", "#0369a1", "Moxa EDS-208 · 40×100×86.5 мм", "https://moxa.ru.com/product/eds-208/"),
        mk("K", "K1", "24В 4CO", "fn", "55.34.9.024", "Реле промежуточное Finder 55.34 24VDC", 27.0, 78.0, 74.0, 20.0, 20.0, 0.0, 1.0, 1, "din", VisualKind::RelayPlug, 2, "#fae8ff", "#86198f", "Finder 55.34 на колодке · 27×78×74 мм", "https://www.findernet.com/ru/russia/series/seriya-55-rele-obshchego-naznacheniya-7-10-a/"),
        mk("UZ", "UZ1", "4 кВт", "in", "GD20-004G-4", "Преобразователь частоты INVT GD20 4 кВт", 126.0, 220.0, 166.0, 100.0, 100.0, 20.0, 128.0, 3, "plate", VisualKind::Vfd, 3, "#ede9fe", "#5b21b6", "INVT GD20 4 кВт · 126×220×166 мм", "https://www.invt.com/products/goodrive20-series-mini-general-vector-vfd"),
        mk("G", "G2", "24В 120Вт", "mw", "NDR-120-24", "Блок питания Mean Well NDR-120-24", 40.0, 125.2, 113.5, 50.0, 50.0, 10.0, 14.4, 1, "din", VisualKind::PsuNdr, 3, "#fef3c7", "#92400e", "Mean Well NDR-120 · 40×125.2×113.5 мм", "https://www.mean-well.ru/store/NDR-120-24/"),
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
        blocks = demo_blocks(cat);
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
                sku: b.full_sku.clone(),
                brand: b.brand.clone(),
                name: b.name.clone(),
                url: b.url.clone(),
                uk: b.uk.clone(),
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

    // === ПОСТРОЕНИЕ ТОЧНОЙ 1:1 ММ 3D-СЦЕНЫ ШКАФА (Scene3D) ===
    let plate_offset_mm = 22.0;
    let p_x_3d = 24.0;
    let p_y_3d = 24.0;
    let p_w_3d = cab_w - 48.0;
    let p_h_3d = cab_h - 48.0;
    let duct_w_3d = if req.add_ducts { 36.0 } else { 0.0 };
    let inner_x_3d = p_x_3d + duct_w_3d + 10.0;
    let inner_w_3d = (p_w_3d - duct_w_3d * 2.0 - 20.0).max(120.0);

    let mut ducts_3d: Vec<Duct3D> = Vec::new();
    if req.add_ducts {
        ducts_3d.push(Duct3D {
            kind: "left",
            x_mm: p_x_3d + 4.0,
            y_mm: p_y_3d + 10.0,
            w_mm: duct_w_3d,
            h_mm: p_h_3d - 20.0,
            d_mm: 60.0,
        });
        ducts_3d.push(Duct3D {
            kind: "right",
            x_mm: p_x_3d + p_w_3d - duct_w_3d - 4.0,
            y_mm: p_y_3d + 10.0,
            w_mm: duct_w_3d,
            h_mm: p_h_3d - 20.0,
            d_mm: 60.0,
        });
        ducts_3d.push(Duct3D {
            kind: "top",
            x_mm: inner_x_3d,
            y_mm: p_y_3d + 14.0,
            w_mm: inner_w_3d,
            h_mm: 28.0,
            d_mm: 60.0,
        });
    }

    let mut rails_3d: Vec<Rail3D> = Vec::new();
    let mut devices_3d: Vec<Device3D> = Vec::with_capacity(devices_count);
    for (ri, r) in rows.iter().enumerate() {
        let cy_3d = p_y_3d + r.center_y_mm;
        if let Some(dy_rel) = r.duct_above_y_mm {
            ducts_3d.push(Duct3D {
                kind: "row",
                x_mm: inner_x_3d,
                y_mm: p_y_3d + dy_rel,
                w_mm: inner_w_3d,
                h_mm: 28.0,
                d_mm: 60.0,
            });
        }
        if r.mount_type == "din" {
            rails_3d.push(Rail3D {
                row_idx: ri,
                x_mm: inner_x_3d,
                y_mm: cy_3d,
                w_mm: inner_w_3d,
                h_mm: 35.0,
                d_mm: 15.0,
            });
        }

        let mut x_cur_3d = inner_x_3d + 6.0;
        for (bi, b) in r.blocks.iter().enumerate() {
            if bi > 0 {
                let prev = &r.blocks[bi - 1];
                let base: f64 = if matches!(
                    b.visual,
                    VisualKind::Mcb
                        | VisualKind::Rcd
                        | VisualKind::Spd
                        | VisualKind::PlcIo
                        | VisualKind::ExiBarrier
                        | VisualKind::RelaySlim
                ) && prev.visual == b.visual
                {
                    1.5
                } else {
                    4.0
                };
                x_cur_3d += base.max(prev.side_clear_mm.max(b.side_clear_mm));
            }
            let by_3d = cy_3d - b.height_mm / 2.0;
            let z_mm = if b.mount_type == "din" { 15.0 } else { 0.0 };
            let clearance_mm =
                ((cab_d - (plate_offset_mm + z_mm + b.depth_mm + door_protrusion_mm)) * 10.0)
                    .round()
                    / 10.0;
            let collision = clearance_mm < 10.0;

            devices_3d.push(Device3D {
                tag: b.tag.clone(),
                short: b.short.clone(),
                sku: b.full_sku.clone(),
                brand: b.brand.clone(),
                brand_id: b.brand_id.clone(),
                name: b.name.clone(),
                url: b.url.clone(),
                uk: b.uk.clone(),
                visual: b.visual,
                poles: b.poles,
                mount_type: b.mount_type,
                x_mm: (x_cur_3d * 10.0).round() / 10.0,
                y_mm: (by_3d * 10.0).round() / 10.0,
                z_mm,
                w_mm: b.width_mm,
                h_mm: b.height_mm,
                d_mm: b.depth_mm,
                top_clear_mm: b.top_clear_mm,
                bot_clear_mm: b.bot_clear_mm,
                heat_w: b.heat_w,
                cad_ref: b.cad_ref.clone(),
                fill: b.fill,
                stroke: b.stroke,
                collision,
                clearance_mm,
            });
            x_cur_3d += b.width_mm;
        }
    }

    let terminals_3d = if req.add_terminals {
        let ty = p_y_3d + p_h_3d - 56.0;
        let xt_w = (inner_w_3d * 0.68).max(110.0);
        let n_t = ((xt_w - 14.0) / 6.8).clamp(8.0, 52.0) as usize;
        let bx = inner_x_3d + xt_w + 14.0;
        let bw = (inner_w_3d - xt_w - 14.0).max(40.0);
        Some(TerminalStrip3D {
            x_mm: inner_x_3d,
            y_mm: ty,
            w_mm: xt_w,
            h_mm: 32.0,
            d_mm: 52.0,
            count: n_t,
            n_bus_x: bx,
            n_bus_y: ty + 2.0,
            n_bus_w: bw,
            n_bus_h: 12.0,
            pe_bus_x: bx,
            pe_bus_y: ty + 18.0,
            pe_bus_w: bw,
            pe_bus_h: 12.0,
        })
    } else {
        None
    };

    // Кабельные вводы (сальники PG / M) в нижней панели ввода шкафа
    let mut glands: Vec<CableGland3D> = Vec::new();
    let gland_cz = (plate_offset_mm + 52.0).clamp(58.0, (cab_d - 52.0).max(60.0));
    let n_pwr: usize = if cab_w >= 500.0 { 2 } else { 1 };
    let n_ctrl: usize = ((cab_w - 220.0) / 58.0).clamp(2.0, 7.0) as usize;
    let total_g = n_pwr + n_ctrl + 1;
    let g_left = p_x_3d + 54.0;
    let g_right = (p_x_3d + p_w_3d - 54.0).max(g_left + 80.0);
    let g_step = if total_g > 1 {
        (g_right - g_left) / ((total_g - 1) as f64)
    } else {
        0.0
    };
    for gi in 0..total_g {
        let cx_mm = ((g_left + (gi as f64) * g_step) * 10.0).round() / 10.0;
        let (label, dia_mm, kind) = if gi < n_pwr {
            ("M32", 32.0, "power")
        } else if gi == total_g - 1 {
            ("PE M16", 16.0, "pe")
        } else {
            ("M20", 20.0, "ctrl")
        };
        glands.push(CableGland3D {
            label: label.into(),
            cx_mm,
            cz_mm: gland_cz,
            dia_mm,
            kind,
        });
    }

    let door_cutouts_3d: Vec<DoorCutout3D> = door_cutouts
        .iter()
        .map(|c| DoorCutout3D {
            tag: c.tag.clone(),
            label: c.label.clone(),
            kind: c.kind,
            shape: c.shape,
            cx_mm: c.cx_mm,
            cy_mm: c.cy_mm,
            w_mm: c.w_mm,
            h_mm: c.h_mm,
            inward_depth_mm: c.inward_depth_mm,
            outer_depth_mm: c.outer_depth_mm,
            fill: c.fill,
            stroke: c.stroke,
        })
        .collect();

    let total_heat_rounded = (total_heat_w * 10.0).round() / 10.0;
    let wires_3d = build_wires_3d(
        cab_h,
        plate_offset_mm,
        p_x_3d,
        p_y_3d,
        p_w_3d,
        p_h_3d,
        &ducts_3d,
        &devices_3d,
        terminals_3d.as_ref(),
        &glands,
    );
    let scene_3d = Scene3D {
        cab_h,
        cab_w,
        cab_d,
        ip: req.ip.clone(),
        is_demo,
        plate_x: p_x_3d,
        plate_y: p_y_3d,
        plate_w: p_w_3d,
        plate_h: p_h_3d,
        plate_offset_mm,
        door_protrusion_mm,
        max_dev_depth_mm,
        depth_clearance_mm,
        depth_ok,
        deepest_tag: deepest_tag.clone(),
        needs_fan,
        total_heat_w: total_heat_rounded,
        nat_cooling_w,
        ducts: ducts_3d,
        rails_3d,
        devices: devices_3d,
        door_cutouts: door_cutouts_3d,
        terminals: terminals_3d,
        glands,
        wires: wires_3d,
    };

    LayoutResp {
        cab_h,
        cab_w,
        cab_d,
        rails_count: rails.len() as u32,
        rail_fill_pct,
        total_heat_w: total_heat_rounded,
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
        scene_3d,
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
        if matches!(c, "wt_hmi" | "o_hmi" | "m_hmi")
            || nl.contains("панель оператора")
            || nl.contains("hmi")
            || r.s.to_lowercase().contains("etg-070")
            || r.s.to_lowercase().contains("etg-100")
            || r.s.to_lowercase().contains("etg-150-eps-")
        {
            if !nl.contains("сервер") && !nl.contains("шлюз") && !has_hmi {
                has_hmi = true;
                let sl = r.s.to_lowercase();
                let (w, h) = if nl.contains("15") {
                    (352.0_f64.min(cab_w - 110.0), 279.0)
                } else if nl.contains("10") || sl.contains("etg-100") || sl.contains("-101-") {
                    (260.0_f64.min(cab_w - 100.0), 202.0)
                } else {
                    (192.0_f64.min(cab_w - 90.0), 138.0)
                };
                let (in_d, out_d) = door_cutout_depths("hmi");
                out.push(DoorCutout {
                    tag: "PV1 (HMI)".into(),
                    label: trunc_chars(&r.s, 14),
                    kind: "hmi",
                    shape: "rect",
                    cx_mm: cab_w * 0.48,
                    cy_mm: (cab_h * 0.28).max(115.0),
                    w_mm: w.max(120.0),
                    h_mm: h,
                    inward_depth_mm: in_d,
                    outer_depth_mm: out_d,
                    fill: "#dbeafe",
                    stroke: "#1d4ed8",
                });
            }
        } else if nl.contains("выносной пульт") || r.s.contains("-RCP") || r.s.contains("-KP") {
            meter_n += 1;
            let (in_d, out_d) = door_cutout_depths("meter");
            out.push(DoorCutout {
                tag: format!("UZ-P{meter_n}"),
                label: trunc_chars(&r.s, 12),
                kind: "meter",
                shape: "rect",
                cx_mm: (cab_w * 0.25 + (meter_n as f64 - 1.0) * 110.0).min(cab_w - 90.0),
                cy_mm: (cab_h * 0.24).max(95.0),
                w_mm: 85.0,
                h_mm: 115.0,
                inward_depth_mm: in_d,
                outer_depth_mm: out_d,
                fill: "#ede9fe",
                stroke: "#6d28d9",
            });
        } else if nl.contains("индикатор")
            || nl.contains("энми")
            || nl.contains("amb-ld")
            || nl.contains("ecd110")
            || nl.contains("ecd2")
            || (nl.contains("регистратор") && (nl.contains("рмт 59") || nl.contains("рмт-59") || nl.contains("рмт 69") || nl.contains("рмт-69")))
        {
            meter_n += 1;
            let sz = if nl.contains("48×48") || nl.contains("ecd110") {
                45.0
            } else if nl.contains("рмт 59") || nl.contains("рмт-59") || nl.contains("рмт 69") || nl.contains("рмт-69") {
                138.0_f64.min(cab_w * 0.28)
            } else {
                92.0
            };
            let (in_d, out_d) = door_cutout_depths("meter");
            out.push(DoorCutout {
                tag: format!("PI{meter_n}"),
                label: trunc_chars(&r.s, 10),
                kind: "meter",
                shape: "rect",
                cx_mm: (cab_w * 0.28 + (meter_n as f64 - 1.0) * 115.0).min(cab_w - 95.0),
                cy_mm: (cab_h * 0.22).max(85.0),
                w_mm: sz,
                h_mm: sz,
                inward_depth_mm: in_d,
                outer_depth_mm: out_d,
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
                let kind = if nl.contains("ламп") { "lamp" } else { "button" };
                let (in_d, out_d) = door_cutout_depths(kind);
                out.push(DoorCutout {
                    tag: if kind == "lamp" { format!("HL{btn_n}") } else { format!("SB{btn_n}") },
                    label: "Ø22.5".into(),
                    kind,
                    shape: "circle",
                    cx_mm: col_x,
                    cy_mm: row_y + extra_y,
                    w_mm: 22.5,
                    h_mm: 22.5,
                    inward_depth_mm: in_d,
                    outer_depth_mm: out_d,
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
        let items: &[(&str, &str, &str, &str, &str)] = &[
            ("HL1", "Сеть", "lamp", "#fef9c3", "#a16207"),
            ("HL2", "Работа", "lamp", "#dcfce7", "#15803d"),
            ("HL3", "Авария", "lamp", "#fee2e2", "#dc2626"),
            ("SB1", "Пуск", "button", "#dcfce7", "#15803d"),
            ("SB2", "Стоп", "button", "#fee2e2", "#dc2626"),
        ];
        let step = ((cab_w - 140.0) / 4.0).clamp(44.0, 74.0);
        let start_x = (cab_w - step * 4.0) / 2.0;
        for (i, &(tag, lbl, kind, fill, stroke)) in items.iter().enumerate() {
            let (in_d, out_d) = door_cutout_depths(kind);
            out.push(DoorCutout {
                tag: tag.into(),
                label: lbl.into(),
                kind,
                shape: "circle",
                cx_mm: start_x + (i as f64) * step,
                cy_mm: base_y.min(cab_h - 170.0),
                w_mm: 22.5,
                h_mm: 22.5,
                inward_depth_mm: in_d,
                outer_depth_mm: out_d,
                fill,
                stroke,
            });
        }
    }

    // Принудительная вентиляция двери (фильтр-вентилятор снизу + выходная решётка сверху)
    if needs_fan || has_fan_cut {
        let (fan_in, fan_out) = door_cutout_depths("fan");
        let (gr_in, gr_out) = door_cutout_depths("grille");
        out.push(DoorCutout {
            tag: "M1 (Вент.)".into(),
            label: "125×125 IP54".into(),
            kind: "fan",
            shape: "rect",
            cx_mm: 105.0,
            cy_mm: cab_h - 105.0,
            w_mm: 125.0,
            h_mm: 125.0,
            inward_depth_mm: fan_in,
            outer_depth_mm: fan_out,
            fill: "#e0f2fe",
            stroke: "#0369a1",
        });
        out.push(DoorCutout {
            tag: "Решётка".into(),
            label: "125×125 IP54".into(),
            kind: "grille",
            shape: "rect",
            cx_mm: cab_w - 115.0,
            cy_mm: 95.0,
            w_mm: 125.0,
            h_mm: 125.0,
            inward_depth_mm: gr_in,
            outer_depth_mm: gr_out,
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

/// Строит 3D-трассы монтажных проводов по ГОСТ Р 50462 (`L1/L2/L3`, `N`, `PE`, `=24В`)
/// строго ортогонально через перфорированные кабель-каналы с разделением силовых и цепей управления.
#[allow(clippy::too_many_arguments)]
fn build_wires_3d(
    cab_h: f64,
    plate_offset_mm: f64,
    plate_x: f64,
    plate_y: f64,
    plate_w: f64,
    plate_h: f64,
    ducts: &[Duct3D],
    devices: &[Device3D],
    terminals: Option<&TerminalStrip3D>,
    glands: &[CableGland3D],
) -> Vec<Wire3D> {
    if devices.is_empty() {
        return Vec::new();
    }

    let left_x = ducts
        .iter()
        .find(|d| d.kind == "left")
        .map(|d| d.x_mm + d.w_mm * 0.5)
        .unwrap_or(plate_x + 18.0);
    let right_x = ducts
        .iter()
        .find(|d| d.kind == "right")
        .map(|d| d.x_mm + d.w_mm * 0.5)
        .unwrap_or(plate_x + plate_w - 18.0);

    let mut h_ducts: Vec<f64> = ducts
        .iter()
        .filter(|d| d.kind == "top" || d.kind == "row")
        .map(|d| d.y_mm + d.h_mm * 0.5)
        .collect();
    if h_ducts.is_empty() {
        h_ducts.push(plate_y + 22.0);
    }
    let xt_corridor_y = terminals
        .map(|t| (t.y_mm - 16.0).max(plate_y + 40.0))
        .unwrap_or(plate_y + plate_h - 40.0);
    h_ducts.push(xt_corridor_y);
    h_ducts.sort_by(|a, b| a.total_cmp(b));

    let nearest_above = |y: f64| -> f64 {
        h_ducts
            .iter()
            .copied()
            .filter(|&dy| dy <= y + 6.0)
            .last()
            .unwrap_or(h_ducts[0])
    };
    let nearest_below = |y: f64| -> f64 {
        h_ducts
            .iter()
            .copied()
            .find(|&dy| dy >= y - 6.0)
            .unwrap_or(*h_ducts.last().unwrap())
    };

    // Раздельные дорожки и глубины внутри короба по ГОСТ Р 50462, чтобы жгуты не сливались!
    let net_lane = |net: &str| -> (f64, f64, bool) {
        // (lane_offset_mm, z_inside_duct_mm, prefer_left_vertical_duct)
        match net {
            "L1" => (-6.5, 42.0, true),
            "L2" => (-2.0, 44.5, true),
            "L3" => (2.5, 47.0, true),
            "N" => (6.5, 36.0, false),
            "PE" => (9.5, 30.0, false),
            _ => (-8.5, 49.5, false), // DC24 (=24В) — правый короб (ЭМС-разделение!)
        }
    };

    let dev_term_z = |d: &Device3D| -> f64 {
        match d.visual {
            VisualKind::Mccb => d.z_mm + 20.0,
            VisualKind::Vfd => d.z_mm + (d.d_mm * 0.56).min(64.0),
            VisualKind::Mcb | VisualKind::Rcd | VisualKind::LoadSwitch | VisualKind::Spd => {
                d.z_mm + (d.d_mm * 0.55).min(48.0)
            }
            _ => d.z_mm + (d.d_mm * 0.62).min(56.0),
        }
    };

    let pole_x = |d: &Device3D, pole_idx: usize, total_poles: usize| -> f64 {
        let p = total_poles.max(1);
        let pad = (d.w_mm * 0.14).clamp(2.5, 14.0);
        let span = (d.w_mm - pad * 2.0).max(2.0);
        if p == 1 {
            d.x_mm + d.w_mm * 0.5
        } else {
            d.x_mm + pad + span * (pole_idx as f64) / ((p - 1) as f64)
        }
    };

    let r1 = |v: f64| (v * 10.0).round() / 10.0;

    let mut wires: Vec<Wire3D> = Vec::with_capacity(devices.len() * 3 + 12);
    let mut seq = 0usize;

    let mut push_wire = |net: &'static str,
                         from_tag: String,
                         to_tag: String,
                         section_mm2: f64,
                         label: String,
                         raw_pts: Vec<[f64; 3]>| {
        let mut pts: Vec<[f64; 3]> = Vec::with_capacity(raw_pts.len());
        for p in raw_pts {
            let rp = [r1(p[0]), r1(p[1]), r1(p[2])];
            if let Some(prev) = pts.last() {
                if (prev[0] - rp[0]).abs() + (prev[1] - rp[1]).abs() + (prev[2] - rp[2]).abs() < 0.8 {
                    continue;
                }
            }
            pts.push(rp);
        }
        if pts.len() >= 2 {
            seq += 1;
            wires.push(Wire3D {
                id: format!("W{seq:02}"),
                net,
                from_tag,
                to_tag,
                section_mm2,
                label,
                points: pts,
            });
        }
    };

    // Ортогональная трассировка между двумя точками через горизонтальные и вертикальные перфокороба
    let route_ortho = |p1: [f64; 3],
                       exit_up1: bool,
                       p2: [f64; 3],
                       enter_top2: bool,
                       net: &str,
                       force_side: Option<bool>|
     -> Vec<[f64; 3]> {
        let (lane, z_duct, pref_left) = net_lane(net);
        let y_d1 = (if exit_up1 { nearest_above(p1[1]) } else { nearest_below(p1[1]) }) + lane;
        let y_d2 = (if enter_top2 { nearest_above(p2[1]) } else { nearest_below(p2[1]) }) + lane;
        let use_left = force_side.unwrap_or(pref_left);
        let x_side = (if use_left { left_x } else { right_x }) + lane * 0.75;

        let mut pts = Vec::with_capacity(8);
        pts.push(p1);
        pts.push([p1[0], y_d1, p1[2]]);
        pts.push([p1[0], y_d1, z_duct]);
        if (y_d1 - y_d2).abs() < 10.0 {
            pts.push([p2[0], y_d1, z_duct]);
            pts.push([p2[0], y_d1, p2[2]]);
        } else {
            pts.push([x_side, y_d1, z_duct]);
            pts.push([x_side, y_d2, z_duct]);
            pts.push([p2[0], y_d2, z_duct]);
            pts.push([p2[0], y_d2, p2[2]]);
        }
        pts.push(p2);
        pts
    };

    // Ключевые узлы шкафа
    let incomer_idx = devices
        .iter()
        .position(|d| matches!(d.visual, VisualKind::Mccb | VisualKind::LoadSwitch))
        .or_else(|| devices.iter().position(|d| d.visual == VisualKind::Mcb))
        .unwrap_or(0);
    let incomer = &devices[incomer_idx];
    let meter_idx = devices.iter().position(|d| d.visual == VisualKind::Meter);
    let spd_idx = devices.iter().position(|d| d.visual == VisualKind::Spd);
    let psu_idx = devices
        .iter()
        .position(|d| matches!(d.visual, VisualKind::PsuHdr | VisualKind::PsuNdr));
    let plc_idx = devices.iter().position(|d| d.visual == VisualKind::PlcCpu);

    let pwr_glands: Vec<&CableGland3D> = glands.iter().filter(|g| g.kind == "power").collect();
    let ctrl_glands: Vec<&CableGland3D> = glands.iter().filter(|g| g.kind == "ctrl").collect();
    let pe_gland = glands.iter().find(|g| g.kind == "pe").or_else(|| glands.last());

    let gland_pt = |g: &CableGland3D, dx: f64| -> [f64; 3] {
        [
            g.cx_mm + dx,
            cab_h - 6.0,
            (g.cz_mm - plate_offset_mm).clamp(18.0, 52.0),
        ]
    };

    let n_bus_pt = |slot: usize| -> [f64; 3] {
        if let Some(t) = terminals {
            let fx = t.n_bus_x + 6.0 + ((slot % 6) as f64) * ((t.n_bus_w - 12.0).max(8.0) / 5.0);
            [fx, t.n_bus_y + t.n_bus_h * 0.5, 28.0]
        } else {
            [right_x - 24.0, plate_y + plate_h - 36.0, 28.0]
        }
    };
    let pe_bus_pt = |slot: usize| -> [f64; 3] {
        if let Some(t) = terminals {
            let fx = t.pe_bus_x + 6.0 + ((slot % 6) as f64) * ((t.pe_bus_w - 12.0).max(8.0) / 5.0);
            [fx, t.pe_bus_y + t.pe_bus_h * 0.5, 28.0]
        } else {
            [right_x - 24.0, plate_y + plate_h - 18.0, 28.0]
        }
    };

    let mut xt_cursor: usize = 0;
    let xt_total = terminals.map(|t| t.count.min(26)).unwrap_or(16).max(6);
    let mut next_xt_x = || -> f64 {
        let slot = xt_cursor % xt_total;
        xt_cursor += 1;
        if let Some(t) = terminals {
            let sw = (t.w_mm - 14.0) / (xt_total as f64);
            t.x_mm + 7.0 + (slot as f64 + 0.5) * sw
        } else {
            plate_x + 56.0 + (slot as f64) * 14.0
        }
    };
    let xt_top_y = terminals.map(|t| t.y_mm + 4.0).unwrap_or(plate_y + plate_h - 52.0);
    let xt_bot_y = terminals.map(|t| t.y_mm + t.h_mm - 4.0).unwrap_or(plate_y + plate_h - 24.0);
    let xt_z = 42.0;

    // 1. Вводной питающий кабель: нижний силовой сальник → левый короб → верхний ввод автомата QF1
    let main_sec = if incomer.visual == VisualKind::Mccb { 16.0 } else { 6.0 };
    let inc_poles = (incomer.poles as usize).clamp(1, 3);
    let phases: [&'static str; 3] = ["L1", "L2", "L3"];
    if let Some(g_in) = pwr_glands.first() {
        let inc_z = dev_term_z(incomer);
        for pi in 0..inc_poles {
            let net = phases[pi];
            let p_from = gland_pt(g_in, (pi as f64 - 1.0) * 5.0);
            let p_to = [pole_x(incomer, pi, inc_poles), incomer.y_mm + 4.0, inc_z];
            let (lane, z_duct, _) = net_lane(net);
            let y_top = nearest_above(incomer.y_mm) + lane;
            let x_l = left_x + lane * 0.75;
            let pts = vec![
                p_from,
                [p_from[0], xt_corridor_y + lane, p_from[2]],
                [p_from[0], xt_corridor_y + lane, z_duct],
                [x_l, xt_corridor_y + lane, z_duct],
                [x_l, y_top, z_duct],
                [p_to[0], y_top, z_duct],
                [p_to[0], y_top, p_to[2]],
                p_to,
            ];
            push_wire(
                net,
                format!("Ввод {}", g_in.label),
                incomer.tag.clone(),
                main_sec,
                format!("{net} (ПуГВ {main_sec:.0} мм²): Ввод → {}", incomer.tag),
                pts,
            );
        }
        // Вводной N → Шина N
        let p_n_in = gland_pt(g_in, 8.0);
        let p_n_bus = n_bus_pt(0);
        push_wire(
            "N",
            format!("Ввод {}", g_in.label),
            "N_BUS".into(),
            main_sec,
            format!("N (ПуГВ {main_sec:.0} мм²): Ввод → Шина N"),
            vec![
                p_n_in,
                [p_n_in[0], xt_bot_y + 12.0, 32.0],
                [p_n_bus[0], xt_bot_y + 12.0, 32.0],
                p_n_bus,
            ],
        );
    }
    // Вводной PE → Шина PE
    if let Some(g_pe) = pe_gland {
        let p_pe_in = gland_pt(g_pe, 0.0);
        let p_pe_bus = pe_bus_pt(0);
        push_wire(
            "PE",
            g_pe.label.clone(),
            "PE_BUS".into(),
            main_sec,
            format!("PE (ПуГВ {main_sec:.0} мм²): Ввод → Шина PE"),
            vec![
                p_pe_in,
                [p_pe_in[0], xt_bot_y + 14.0, 28.0],
                [p_pe_bus[0], xt_bot_y + 14.0, 28.0],
                p_pe_bus,
            ],
        );
    }

    // 2. Вводной автомат → Счётчик WH (если есть) и УЗИП FV (если есть)
    let inc_z = dev_term_z(incomer);
    let feed_src_idx = if let Some(mi) = meter_idx {
        let m = &devices[mi];
        let mz = dev_term_z(m);
        for pi in 0..inc_poles {
            let net = phases[pi];
            let p1 = [pole_x(incomer, pi, inc_poles), incomer.y_mm + incomer.h_mm - 4.0, inc_z];
            let p2 = [pole_x(m, pi, inc_poles), m.y_mm + m.h_mm - 8.0, mz];
            let pts = route_ortho(p1, false, p2, false, net, Some(true));
            push_wire(
                net,
                incomer.tag.clone(),
                m.tag.clone(),
                main_sec,
                format!("{net} (ПуГВ {main_sec:.0} мм²): {} → {}", incomer.tag, m.tag),
                pts,
            );
        }
        // Нейтраль счётчика
        let pn1 = [m.x_mm + m.w_mm - 14.0, m.y_mm + m.h_mm - 8.0, mz];
        let pn2 = n_bus_pt(1);
        let pts_n = route_ortho(pn1, false, pn2, true, "N", Some(false));
        push_wire("N", m.tag.clone(), "N_BUS".into(), 2.5, format!("N (ПуГВ 2.5 мм²): {} → Шина N", m.tag), pts_n);
        mi
    } else {
        incomer_idx
    };

    if let Some(si) = spd_idx {
        let sp = &devices[si];
        let spz = dev_term_z(sp);
        let sp_p = (sp.poles as usize).clamp(1, 3);
        for pi in 0..sp_p {
            let net = phases[pi];
            let p1 = [pole_x(incomer, pi % inc_poles, inc_poles), incomer.y_mm + incomer.h_mm - 4.0, inc_z];
            let p2 = [pole_x(sp, pi, sp_p), sp.y_mm + 4.0, spz];
            let pts = route_ortho(p1, false, p2, true, net, Some(true));
            push_wire(net, incomer.tag.clone(), sp.tag.clone(), 10.0, format!("{net} (ПуГВ 10 мм²): {} → {}", incomer.tag, sp.tag), pts);
        }
        // Заземление УЗИП → Шина PE
        let p_sp_pe = [sp.x_mm + sp.w_mm * 0.5, sp.y_mm + sp.h_mm - 4.0, spz];
        let pts_pe = route_ortho(p_sp_pe, false, pe_bus_pt(1), true, "PE", Some(false));
        push_wire("PE", sp.tag.clone(), "PE_BUS".into(), 10.0, format!("PE (ПуГВ 10 мм²): {} → Шина PE", sp.tag), pts_pe);
    }

    // 3. Распределение питания от вводного узла к группам (АВ, АВДТ, Контакторы, ПЧ, БП)
    let feed_src = &devices[feed_src_idx];
    let feed_z = dev_term_z(feed_src);
    let mut phase_rr = 0usize;
    let mut n_slot = 2usize;
    let mut pe_slot = 2usize;
    let mut ctrl_gland_rr = 0usize;

    for (di, dev) in devices.iter().enumerate() {
        if di == incomer_idx || Some(di) == meter_idx || Some(di) == spd_idx {
            continue;
        }
        let dz = dev_term_z(dev);
        match dev.visual {
            VisualKind::Mcb | VisualKind::Rcd | VisualKind::Contactor | VisualKind::Ssr | VisualKind::Vfd => {
                let is_3p = dev.poles >= 3 || matches!(dev.visual, VisualKind::Vfd | VisualKind::Contactor);
                let sec = if dev.visual == VisualKind::Vfd { 4.0 } else if is_3p { 4.0 } else { 2.5 };
                let p_cnt = if is_3p { 3 } else { 1 };
                for pi in 0..p_cnt {
                    let net = if is_3p {
                        phases[pi]
                    } else {
                        let p = phases[phase_rr % 3];
                        phase_rr += 1;
                        p
                    };
                    let p_src = [pole_x(feed_src, pi % inc_poles, inc_poles), feed_src.y_mm + feed_src.h_mm - 4.0, feed_z];
                    let p_dst = [pole_x(dev, pi, p_cnt), dev.y_mm + 4.0, dz];
                    let pts = route_ortho(p_src, false, p_dst, true, net, Some(true));
                    push_wire(
                        net,
                        feed_src.tag.clone(),
                        dev.tag.clone(),
                        sec,
                        format!("{net} (ПуГВ {sec} мм²): {} → {}", feed_src.tag, dev.tag),
                        pts,
                    );
                }
                // Нейтраль для УЗО/АВДТ
                if dev.visual == VisualKind::Rcd {
                    let p_n_dev = [dev.x_mm + dev.w_mm - 6.0, dev.y_mm + 4.0, dz];
                    let pts_n = route_ortho(n_bus_pt(n_slot), true, p_n_dev, true, "N", Some(false));
                    n_slot += 1;
                    push_wire("N", "N_BUS".into(), dev.tag.clone(), 2.5, format!("N (ПуГВ 2.5 мм²): Шина N → {}", dev.tag), pts_n);
                }
                // PE-заземление для ПЧ (ЭМС)
                if dev.visual == VisualKind::Vfd {
                    let p_vfd_pe = [dev.x_mm + dev.w_mm - 12.0, dev.y_mm + dev.h_mm - 10.0, dz];
                    let pts_pe = route_ortho(p_vfd_pe, false, pe_bus_pt(pe_slot), true, "PE", Some(false));
                    pe_slot += 1;
                    push_wire("PE", dev.tag.clone(), "PE_BUS".into(), 4.0, format!("PE (ПуГВ 4 мм²): {} → Шина PE", dev.tag), pts_pe);
                }

                // Отходящая линия с низа аппарата → клеммник XT1 → нижний кабельный ввод!
                let out_phases = if is_3p { 3 } else { 1 };
                for pi in 0..out_phases {
                    let net = if is_3p { phases[pi] } else { phases[(phase_rr.saturating_sub(1)) % 3] };
                    let xt_x = next_xt_x();
                    let p_dev_out = [pole_x(dev, pi, out_phases), dev.y_mm + dev.h_mm - 4.0, dz];
                    let p_xt_top = [xt_x, xt_top_y, xt_z];
                    let pts_xt = route_ortho(p_dev_out, false, p_xt_top, true, net, Some(true));
                    push_wire(
                        net,
                        dev.tag.clone(),
                        "XT1".into(),
                        sec,
                        format!("{net} (ПуГВ {sec} мм²): {} → XT1", dev.tag),
                        pts_xt,
                    );
                    // От клеммы XT1 к кабельному вводу (один жгут на линию для чистоты чертежа)
                    if pi == 0 {
                        let target_g = if dev.visual == VisualKind::Vfd || is_3p {
                            pwr_glands.last().copied().or_else(|| ctrl_glands.first().copied())
                        } else if !ctrl_glands.is_empty() {
                            let g = ctrl_glands[ctrl_gland_rr % ctrl_glands.len()];
                            ctrl_gland_rr += 1;
                            Some(g)
                        } else {
                            pwr_glands.last().copied()
                        };
                        if let Some(g) = target_g {
                            let p_xt_bot = [xt_x, xt_bot_y, xt_z];
                            let p_gl = gland_pt(g, 0.0);
                            push_wire(
                                net,
                                "XT1".into(),
                                g.label.clone(),
                                sec,
                                format!("{net} (отх. {}): XT1 → {}", dev.tag, g.label),
                                vec![p_xt_bot, [xt_x, xt_bot_y + 12.0, p_gl[2]], [p_gl[0], xt_bot_y + 12.0, p_gl[2]], p_gl],
                            );
                        }
                    }
                }
            }
            VisualKind::PsuHdr | VisualKind::PsuNdr => {
                // Питание AC 230В (L1 + N + PE) на БП =24В
                let p_l = [dev.x_mm + dev.w_mm * 0.28, dev.y_mm + dev.h_mm - 5.0, dz];
                let p_src = [pole_x(feed_src, 0, inc_poles), feed_src.y_mm + feed_src.h_mm - 4.0, feed_z];
                push_wire(
                    "L1",
                    feed_src.tag.clone(),
                    dev.tag.clone(),
                    1.5,
                    format!("L1 (ПуГВ 1.5 мм²): {} → {} (AC)", feed_src.tag, dev.tag),
                    route_ortho(p_src, false, p_l, false, "L1", Some(true)),
                );
                let p_n = [dev.x_mm + dev.w_mm * 0.56, dev.y_mm + dev.h_mm - 5.0, dz];
                push_wire(
                    "N",
                    "N_BUS".into(),
                    dev.tag.clone(),
                    1.5,
                    format!("N (ПуГВ 1.5 мм²): Шина N → {}", dev.tag),
                    route_ortho(n_bus_pt(n_slot), true, p_n, false, "N", Some(false)),
                );
                n_slot += 1;
                let p_pe = [dev.x_mm + dev.w_mm * 0.80, dev.y_mm + dev.h_mm - 5.0, dz];
                push_wire(
                    "PE",
                    "PE_BUS".into(),
                    dev.tag.clone(),
                    1.5,
                    format!("PE (ПуГВ 1.5 мм²): Шина PE → {}", dev.tag),
                    route_ortho(pe_bus_pt(pe_slot), true, p_pe, false, "PE", Some(false)),
                );
                pe_slot += 1;
                // Выход шины =24В DC на клеммник XT1 (питание датчиков/приводов поля)
                let xt_x = next_xt_x();
                let p_dc_out = [dev.x_mm + dev.w_mm * 0.50, dev.y_mm + 5.0, dz];
                let p_xt = [xt_x, xt_top_y, xt_z];
                push_wire(
                    "DC24",
                    dev.tag.clone(),
                    "XT1".into(),
                    1.5,
                    format!("=24В DC (ПуГВ 1.5 мм²): {} → XT1", dev.tag),
                    route_ortho(p_dc_out, true, p_xt, true, "DC24", Some(false)),
                );
            }
            VisualKind::PlcCpu | VisualKind::PlcIo | VisualKind::EthSwitch | VisualKind::ExiBarrier | VisualKind::RelayPlug | VisualKind::RelaySlim => {
                // Реле контроля напряжения KV питается от сети L1 + N; остальная автоматика — от шины =24В!
                if dev.tag.starts_with("KV") {
                    let p_src = [pole_x(feed_src, 0, inc_poles), feed_src.y_mm + feed_src.h_mm - 4.0, feed_z];
                    let p_kv = [dev.x_mm + dev.w_mm * 0.35, dev.y_mm + 4.0, dz];
                    push_wire("L1", feed_src.tag.clone(), dev.tag.clone(), 2.5, format!("L1 (ПуГВ 2.5 мм²): {} → {}", feed_src.tag, dev.tag), route_ortho(p_src, false, p_kv, true, "L1", Some(true)));
                    let p_kvn = [dev.x_mm + dev.w_mm * 0.72, dev.y_mm + 4.0, dz];
                    push_wire("N", "N_BUS".into(), dev.tag.clone(), 1.5, format!("N (ПуГВ 1.5 мм²): Шина N → {}", dev.tag), route_ortho(n_bus_pt(n_slot), true, p_kvn, true, "N", Some(false)));
                    n_slot += 1;
                } else {
                    // Питание шины =24В DC от БП → ПЛК / I/O / Коммутатор / Exi / Реле
                    if let Some(pi_psu) = psu_idx {
                        let psu = &devices[pi_psu];
                        let p_dc_src = [psu.x_mm + psu.w_mm * 0.5, psu.y_mm + 5.0, dev_term_z(psu)];
                        let p_dc_dst = [dev.x_mm + dev.w_mm * 0.35, dev.y_mm + 5.0, dz];
                        push_wire(
                            "DC24",
                            psu.tag.clone(),
                            dev.tag.clone(),
                            1.0,
                            format!("=24В (ПуГВ 1.0 мм²): {} → {}", psu.tag, dev.tag),
                            route_ortho(p_dc_src, true, p_dc_dst, true, "DC24", Some(false)),
                        );
                    }
                    // Сигнальная линия DI/DO/AI с низа модуля/реле → правый короб → клеммы XT1 → сальник M20
                    if !matches!(dev.visual, VisualKind::EthSwitch) {
                        let xt_x = next_xt_x();
                        let p_sig = [dev.x_mm + dev.w_mm * 0.65, dev.y_mm + dev.h_mm - 5.0, dz];
                        let p_xt = [xt_x, xt_top_y, xt_z];
                        push_wire(
                            "DC24",
                            dev.tag.clone(),
                            "XT1".into(),
                            0.75,
                            format!("=24В сигнал (ПуГВ 0.75 мм²): {} → XT1", dev.tag),
                            route_ortho(p_sig, false, p_xt, true, "DC24", Some(false)),
                        );
                        if !ctrl_glands.is_empty() {
                            let g = ctrl_glands[ctrl_gland_rr % ctrl_glands.len()];
                            ctrl_gland_rr += 1;
                            let p_gl = gland_pt(g, 0.0);
                            push_wire(
                                "DC24",
                                "XT1".into(),
                                g.label.clone(),
                                0.75,
                                format!("=24В (датчики/упр. {}): XT1 → {}", dev.tag, g.label),
                                vec![[xt_x, xt_bot_y, xt_z], [xt_x, xt_bot_y + 10.0, p_gl[2]], [p_gl[0], xt_bot_y + 10.0, p_gl[2]], p_gl],
                            );
                        }
                    }
                }
            }
            _ => {}
        }
    }

    // 4. Цепь управления ПЛК → ПЧ (Пуск/Стоп/RS-485 =24В)
    if let Some(pi_plc) = plc_idx {
        let plc = &devices[pi_plc];
        for vfd in devices.iter().filter(|d| d.visual == VisualKind::Vfd) {
            let p1 = [plc.x_mm + plc.w_mm * 0.72, plc.y_mm + plc.h_mm - 5.0, dev_term_z(plc)];
            let p2 = [vfd.x_mm + vfd.w_mm * 0.30, vfd.y_mm + vfd.h_mm - 12.0, dev_term_z(vfd)];
            push_wire(
                "DC24",
                plc.tag.clone(),
                vfd.tag.clone(),
                0.75,
                format!("=24В упр./Modbus: {} → {}", plc.tag, vfd.tag),
                route_ortho(p1, false, p2, false, "DC24", Some(false)),
            );
        }
    }

    wires
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene3d_geometry_urls_and_collision_integrity() {
        let cat = crate::catalog::Catalog::load_embedded().expect("catalog load");
        // 1. Demo cabinet auto-sized
        let resp = calc_layout(
            &cat,
            &LayoutReq {
                rows: vec![],
                cab_h: 800.0,
                cab_w: 600.0,
                cab_d: 250.0,
                auto_size: true,
                ip: "IP54".into(),
                spare_pct: 25,
                add_ducts: true,
                add_terminals: true,
            },
        );
        let s3 = &resp.scene_3d;
        assert_eq!(s3.plate_offset_mm, 22.0);
        assert!(s3.depth_ok);
        assert!(s3.ducts.len() >= 3);
        assert!(!s3.rails_3d.is_empty());
        assert_eq!(s3.devices.len(), resp.devices_count);
        assert!(s3.terminals.is_some());
        assert!(!s3.glands.is_empty());
        assert!(s3.wires.len() >= 20, "expected >=20 3D routed wires, got {}", s3.wires.len());
        for net in ["L1", "L2", "L3", "N", "PE", "DC24"] {
            assert!(
                s3.wires.iter().any(|w| w.net == net && w.points.len() >= 4),
                "missing ГОСТ Р 50462 net {net} in scene_3d.wires"
            );
        }
        for w in &s3.wires {
            assert!(!w.from_tag.is_empty() && !w.to_tag.is_empty() && w.points.len() >= 2);
            for pt in &w.points {
                assert!(pt[0].is_finite() && pt[1].is_finite() && pt[2].is_finite());
            }
        }
        assert!(s3.door_cutouts.iter().any(|c| c.kind == "fan" && (c.inward_depth_mm - 55.0).abs() < 0.1));
        assert!(s3.door_cutouts.iter().any(|c| (c.kind == "button" || c.kind == "lamp") && (c.inward_depth_mm - 35.0).abs() < 0.1));
        for d in &s3.devices {
            assert!(d.url.starts_with("https://"), "device {} missing https url: {}", d.tag, d.url);
            assert!(!d.brand.is_empty());
            assert!(!d.collision, "auto-sized cabinet should not collide on {}", d.tag);
        }

        // 2. Shallow manual cabinet (200mm) must flag 3D depth collision!
        let shallow = calc_layout(
            &cat,
            &LayoutReq {
                rows: vec![],
                cab_h: 1000.0,
                cab_w: 600.0,
                cab_d: 200.0,
                auto_size: false,
                ip: "IP54".into(),
                spare_pct: 25,
                add_ducts: true,
                add_terminals: true,
            },
        );
        assert!(!shallow.scene_3d.depth_ok);
        assert!(shallow.scene_3d.devices.iter().any(|d| d.collision && d.tag == "UZ1"));
    }

    #[test]
    fn v140_new_brands_cad_dimensions_and_door_hmi() {
        let cat = crate::catalog::Catalog::load_embedded().expect("catalog load");
        let rows = vec![
            ExportRow { b: "m".into(), s: "PLR-S-CPU-1004R-AC-BE".into(), n: "Программируемое реле ONI PLR-S".into(), role: "ПЛК".into(), q: 1.0, p: Some(12000.0), u: String::new() },
            ExportRow { b: "m".into(), s: "PLC-M-CPU-1410R-DC".into(), n: "Контроллер ONI PLC-M".into(), role: "ПЛК".into(), q: 1.0, p: Some(28000.0), u: String::new() },
            ExportRow { b: "m".into(), s: "A650-33E040TM".into(), n: "Преобразователь частоты ONI A650 4 кВт".into(), role: "ПЧ".into(), q: 1.0, p: Some(25000.0), u: String::new() },
            ExportRow { b: "m".into(), s: "ETG-150-EPS-101-0000".into(), n: "Панель оператора HMI ONI 10.1\"".into(), role: "HMI".into(), q: 1.0, p: Some(42000.0), u: String::new() },
            ExportRow { b: "iv".into(), s: "IBD402M43B".into(), n: "Преобразователь частоты INNOVERT IBD 4 кВт".into(), role: "Насос".into(), q: 1.0, p: Some(21000.0), u: String::new() },
            ExportRow { b: "sl".into(), s: "IS1000".into(), n: "Стабилизатор напряжения Штиль ИнСтаб IS1000".into(), role: "Стаб".into(), q: 1.0, p: Some(18500.0), u: String::new() },
            ExportRow { b: "el".into(), s: "ЭЛЕМЕР-БРИЗ-ДИ".into(), n: "Барьер искрозащиты ЭЛЕМЕР-БРИЗ-ДИ".into(), role: "Exi".into(), q: 1.0, p: Some(8900.0), u: String::new() },
            ExportRow { b: "el".into(), s: "РМТ-59М-6".into(), n: "Регистратор многоканальный ЭЛЕМЕР РМТ-59М-6".into(), role: "Рег.".into(), q: 1.0, p: Some(64000.0), u: String::new() },
            ExportRow { b: "pm".into(), s: "БЗК-М-220".into(), n: "Блок защиты котла ПРОМА БЗК-М-220".into(), role: "Котёл".into(), q: 1.0, p: Some(14500.0), u: String::new() },
            ExportRow { b: "vz".into(), s: "ТСРВ-024М".into(), n: "Тепловычислитель Взлёт ТСРВ-024М".into(), role: "Учёт".into(), q: 1.0, p: Some(36000.0), u: String::new() },
            ExportRow { b: "mz".into(), s: "MC8.32".into(), n: "Контроллер МЗТА Контар MC8.32".into(), role: "ИТП".into(), q: 1.0, p: Some(24000.0), u: String::new() },
            // Field sensors & accessories must NOT become DIN devices inside the panel:
            ExportRow { b: "el".into(), s: "АИР-10H-ДИ-1.6".into(), n: "Датчик давления ЭЛЕМЕР АИР-10H".into(), role: "Поле".into(), q: 2.0, p: Some(11500.0), u: String::new() },
            ExportRow { b: "pm".into(), s: "ДДМ-03-160-ДИ".into(), n: "Датчик-реле давления ПРОМА ДДМ-03".into(), role: "Поле".into(), q: 1.0, p: Some(4900.0), u: String::new() },
            ExportRow { b: "t".into(), s: "PG21-IP68-КВТ".into(), n: "Кабельный ввод PG21 IP68 КВТ".into(), role: "Ввод".into(), q: 4.0, p: Some(120.0), u: String::new() },
            ExportRow { b: "vt".into(), s: "V1-I0-70072-01000-6503650".into(), n: "Светильник VARTON Айсберг 36W IP65".into(), role: "Свет".into(), q: 2.0, p: Some(3200.0), u: String::new() },
        ];
        let resp = calc_layout(
            &cat,
            &LayoutReq {
                rows,
                cab_h: 1000.0,
                cab_w: 800.0,
                cab_d: 300.0,
                auto_size: true,
                ip: "IP54".into(),
                spare_pct: 25,
                add_ducts: true,
                add_terminals: true,
            },
        );
        // 10 panel/DIN devices (ETG HMI goes to door; 4 field sensors/accessories skipped!)
        assert_eq!(resp.devices_count, 10, "expected 10 internal CAD devices, got {}", resp.devices_count);
        assert!(resp.door_cutouts.iter().any(|c| c.kind == "hmi" && c.w_mm >= 250.0), "ONI 10.1\" HMI should appear on door");
        assert!(resp.device_legend.iter().any(|d| d.cad_ref.contains("ONI PLR-S") && (d.width_mm - 71.2).abs() < 0.2));
        assert!(resp.device_legend.iter().any(|d| d.cad_ref.contains("ONI PLC-M") && (d.width_mm - 70.0).abs() < 0.2));
        assert!(resp.device_legend.iter().any(|d| d.cad_ref.contains("ONI A650") && (d.top_clear_mm - 100.0).abs() < 0.1));
        assert!(resp.device_legend.iter().any(|d| d.cad_ref.contains("INNOVERT IBD") && (d.top_clear_mm - 100.0).abs() < 0.1));
        assert!(resp.device_legend.iter().any(|d| d.cad_ref.contains("Штиль ИнСтаб IS1000") && (d.width_mm - 165.0).abs() < 0.2));
        assert!(resp.device_legend.iter().any(|d| d.cad_ref.contains("ЭЛЕМЕР-БРИЗ") && (d.width_mm - 17.5).abs() < 0.2));
        assert!(resp.device_legend.iter().any(|d| d.cad_ref.contains("ЭЛЕМЕР РМТ-59М") && (d.width_mm - 144.0).abs() < 0.2));
        assert!(resp.device_legend.iter().any(|d| d.cad_ref.contains("ПРОМА БЗК-М") && (d.width_mm - 105.0).abs() < 0.2));
        assert!(resp.device_legend.iter().any(|d| d.cad_ref.contains("Взлёт ТСРВ-024М") && (d.width_mm - 205.0).abs() < 0.2));
        assert!(resp.device_legend.iter().any(|d| d.cad_ref.contains("МЗТА Контар") && (d.width_mm - 140.0).abs() < 0.2));
        assert!(!resp.scene_3d.wires.is_empty(), "expected 3D wires on custom v1.4.0 cabinet");
    }
}
