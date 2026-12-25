use crate::catalog::Catalog;
use crate::wizards::{finalize_kit, push_item, BomRow, Kit};
use serde::{Deserialize, Serialize};

const STD_S: &[f64] = &[1.5, 2.5, 4.0, 6.0, 10.0, 16.0, 25.0, 35.0, 50.0, 70.0, 95.0, 120.0, 150.0, 185.0, 240.0];
const CU_AIR: &[f64] = &[19.0, 27.0, 38.0, 46.0, 70.0, 85.0, 115.0, 135.0, 175.0, 215.0, 260.0, 300.0, 340.0, 390.0, 450.0];
const AL_AIR: &[f64] = &[15.0, 21.0, 29.0, 36.0, 55.0, 70.0, 90.0, 105.0, 135.0, 165.0, 200.0, 230.0, 265.0, 300.0, 350.0];

#[derive(Debug, Deserialize)]
pub struct CableReq {
    #[serde(default = "d_3p")]
    pub phs: String,
    #[serde(default = "d_15")]
    pub kw: f64,
    #[serde(default = "d_400")]
    pub u: f64,
    #[serde(default = "d_085")]
    pub cosphi: f64,
    #[serde(default = "d_35")]
    pub len: f64,
    #[serde(default = "d_3")]
    pub du_max: f64,
    #[serde(default = "d_cu")]
    pub mat: String,
    #[serde(default = "d_25")]
    pub temp: f64,
    #[serde(default = "d_1")]
    pub grp: u32,
    #[serde(default = "d_ls")]
    pub fire: String,
}
fn d_3p() -> String { "3p".into() }
fn d_15() -> f64 { 15.0 }
fn d_400() -> f64 { 400.0 }
fn d_085() -> f64 { 0.85 }
fn d_35() -> f64 { 35.0 }
fn d_3() -> f64 { 3.0 }
fn d_cu() -> String { "cu".into() }
fn d_25() -> f64 { 25.0 }
fn d_1() -> u32 { 1 }
fn d_ls() -> String { "ls".into() }

#[derive(Debug, Serialize)]
pub struct CableResp {
    pub current_a: f64,
    pub i_adj_a: f64,
    pub s_heat: f64,
    pub s_du: f64,
    pub s_rec: f64,
    pub du_pct: f64,
    pub mark: String,
    pub kit: Kit,
}

pub fn calc_cable(cat: &Catalog, req: &CableReq) -> CableResp {
    let is_3p = req.phs == "3p";
    let u = req.u.max(12.0);
    let cos = req.cosphi.clamp(0.3, 1.0);
    let current = if is_3p {
        req.kw * 1000.0 / (1.732 * u * cos)
    } else {
        req.kw * 1000.0 / (u * cos)
    };
    let kt = if req.temp <= 25.0 { 1.0 } else if req.temp <= 30.0 { 0.94 } else if req.temp <= 35.0 { 0.88 } else { 0.81 };
    let kg = match req.grp { 1 => 1.0, 2 => 0.8, 3 => 0.7, _ => 0.65 };
    let i_adj = current / (kt * kg);

    let table = if req.mat == "al" { AL_AIR } else { CU_AIR };
    let mut s_heat = *STD_S.last().unwrap();
    for (&s, &i_lim) in STD_S.iter().zip(table.iter()) {
        if i_lim >= i_adj {
            s_heat = s;
            break;
        }
    }
    let rho = if req.mat == "al" { 0.029 } else { 0.0175 };
    let k_ph = if is_3p { 1.732 } else { 2.0 };
    let du_v_max = u * (req.du_max.max(0.5) / 100.0);
    let s_du_raw = k_ph * rho * current * req.len / du_v_max;
    let s_du = STD_S.iter().copied().find(|&s| s >= s_du_raw).unwrap_or(240.0);
    let s_rec = s_heat.max(s_du);
    let du_pct = (k_ph * rho * current * req.len / s_rec) / u * 100.0;

    let cores = if is_3p { 5 } else { 3 };
    let fire_suf = match req.fire.as_str() { "frls" => "FRLS", "hf" => "HF", _ => "LS" };
    let base = if req.mat == "al" { "АВВГнг(А)" } else { "ВВГнг(А)" };
    let mark = format!("{base}-{fire_suf} {cores}×{}", if s_rec.fract() == 0.0 { format!("{s_rec:.0}") } else { format!("{s_rec}") });

    let mut bom: Vec<BomRow> = Vec::new();
    let s_tag = format!("{}", s_rec).replace('.', ",");
    if let Some(cab) = cat.cat_slice("c_power").iter().map(|&i| &cat.items[i]).find(|x| {
        x.n.to_lowercase().contains(&base.to_lowercase()) && x.n.contains(&format!("{cores}х{s_tag}"))
    }).or_else(|| cat.cat_slice("c_power").iter().map(|&i| &cat.items[i]).find(|x| x.n.to_lowercase().contains(&base.to_lowercase()))) {
        push_item(&mut bom, cab, req.len.ceil() as u32, format!("Кабель {mark} ({} м)", req.len.ceil()));
    }
    if let Some(lug) = cat.cat_slice("c_lug").iter().map(|&i| &cat.items[i]).find(|x| {
        x.attr_f64("cs").map(|v| (v - s_rec).abs() < 0.2).unwrap_or(false)
    }) {
        push_item(&mut bom, lug, (cores * 2) as u32, "Наконечники (2 конца)");
    }
    if let Some(pipe) = cat.cat_slice("u_pipe").iter().map(|&i| &cat.items[i]).find(|x| x.p.is_some() && x.n.to_lowercase().contains("гофр")) {
        push_item(&mut bom, pipe, req.len.ceil() as u32, "Гофротруба защитная");
    }

    let kit = finalize_kit(
        "cable_kit", "y", "cable", mark.clone(),
        format!("I={current:.1} А · Iпопр={i_adj:.1} А · ΔU={du_pct:.2}%"),
        bom,
        vec![format!("Расчёт по ПУЭ-7 (Kt={kt:.2}, Kg={kg:.2}, ρ={rho}).")],
        None,
    );
    CableResp {
        current_a: (current * 10.0).round() / 10.0,
        i_adj_a: (i_adj * 10.0).round() / 10.0,
        s_heat,
        s_du,
        s_rec,
        du_pct: (du_pct * 100.0).round() / 100.0,
        mark,
        kit,
    }
}

#[derive(Debug, Deserialize)]
pub struct BusbarReq {
    #[serde(default = "d_630")]
    pub cur: f64,
    #[serde(default = "d_cu")]
    pub mat: String,
    #[serde(default = "d_1")]
    pub strips: u32,
    #[serde(default = "d_3")]
    pub len: f64,
}
fn d_630() -> f64 { 630.0 }

#[derive(Debug, Serialize)]
pub struct BusbarOption {
    pub mat: String,
    pub size: String,
    pub i_max: u32,
    pub mass_kg: f64,
    pub losses_w: f64,
}

#[derive(Debug, Serialize)]
pub struct BusbarResp {
    pub options: Vec<BusbarOption>,
    pub kit: Kit,
}

const BUS_CU: &[(&str, f64, u32)] = &[
    ("20×3", 60.0, 275), ("25×3", 75.0, 340), ("30×4", 120.0, 475), ("40×4", 160.0, 625),
    ("50×5", 250.0, 860), ("60×6", 360.0, 1140), ("80×8", 640.0, 1740), ("100×10", 1000.0, 2430),
];
const BUS_AL: &[(&str, f64, u32)] = &[
    ("20×3", 60.0, 215), ("25×3", 75.0, 265), ("30×4", 120.0, 370), ("40×4", 160.0, 485),
    ("50×5", 250.0, 670), ("60×6", 360.0, 890), ("80×8", 640.0, 1360), ("100×10", 1000.0, 1900),
];

pub fn calc_busbar(cat: &Catalog, req: &BusbarReq) -> BusbarResp {
    let strips = req.strips.clamp(1, 3);
    let factor = match strips { 1 => 1.0, 2 => 1.75, _ => 2.4 };
    let mut options = Vec::new();
    let pick = |lbl: &str, tbl: &[(&str, f64, u32)], dens: f64, rho: f64| -> Option<BusbarOption> {
        tbl.iter().find(|(_, _, im)| (*im as f64) * factor >= req.cur).map(|(sz, area, im)| {
            let mass = (area * 1e-6) * req.len * 4.0 * (strips as f64) * dens;
            let r = rho * req.len / (area * (strips as f64));
            let losses = 3.0 * req.cur * req.cur * r;
            BusbarOption {
                mat: lbl.into(),
                size: format!("{strips}×{sz} мм"),
                i_max: ((*im as f64) * factor) as u32,
                mass_kg: (mass * 10.0).round() / 10.0,
                losses_w: (losses * 10.0).round() / 10.0,
            }
        })
    };
    if req.mat != "al" {
        if let Some(o) = pick("Медь М1Т", BUS_CU, 8960.0, 0.0175) { options.push(o); }
    }
    if req.mat != "cu" {
        if let Some(o) = pick("Алюминий АД31Т", BUS_AL, 2700.0, 0.029) { options.push(o); }
    }

    let mut bom = Vec::new();
    if let Some(bus) = cat.cat_slice("i_mount").iter().map(|&i| &cat.items[i]).find(|x| {
        let nl = x.n.to_lowercase();
        nl.contains("шина") && (nl.contains("медн") || nl.contains("m1")) && x.p.is_some()
    }) {
        push_item(&mut bom, bus, (req.len.ceil() as u32) * 4, "Шина распределительная (4 полосы)");
    }
    if let Some(iso) = cat.cat_slice("i_mount").iter().map(|&i| &cat.items[i]).find(|x| {
        x.n.to_lowercase().contains("изолятор") && x.p.is_some()
    }) {
        push_item(&mut bom, iso, 8, "Шинные изоляторы SM");
    }
    let kit = finalize_kit(
        "bus_kit", "i", "busbar", "Комплект шинной сборки",
        format!("I={:.0} А · {} полос/фазу · {:.1} м", req.cur, strips, req.len),
        bom, vec!["Расчёт допустимых токов по ПУЭ-7 табл. 1.3.31 (ориентировочный).".into()], None,
    );
    BusbarResp { options, kit }
}
