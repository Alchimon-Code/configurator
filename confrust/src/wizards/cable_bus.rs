use crate::catalog::Catalog;
use crate::wizards::{finalize_kit, push_item, BomRow, Kit};
use serde::{Deserialize, Serialize};

const STD_S: &[f64] = &[1.5, 2.5, 4.0, 6.0, 10.0, 16.0, 25.0, 35.0, 50.0, 70.0, 95.0, 120.0, 150.0, 185.0, 240.0];
const CU_AIR: &[f64] = &[19.0, 27.0, 38.0, 46.0, 70.0, 85.0, 115.0, 135.0, 175.0, 215.0, 260.0, 300.0, 340.0, 390.0, 450.0];
const AL_AIR: &[f64] = &[15.0, 21.0, 29.0, 36.0, 55.0, 70.0, 90.0, 105.0, 135.0, 165.0, 200.0, 230.0, 265.0, 300.0, 350.0];

#[derive(Debug, Deserialize)]
pub struct CableReq {
    #[serde(default = "d_power")]
    pub purpose: String,
    #[serde(default = "d_kw")]
    pub mode: String,
    #[serde(default = "d_3p")]
    pub phs: String,
    #[serde(default = "d_15")]
    pub kw: f64,
    #[serde(default = "d_32")]
    pub amp: f64,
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
    #[serde(default = "d_air")]
    pub lay: String,
    #[serde(default = "d_25")]
    pub temp: f64,
    #[serde(default = "d_1")]
    pub grp: u32,
    #[serde(default = "d_ls")]
    pub fire: String,
    #[serde(default)]
    pub armor: bool,
    #[serde(default)]
    pub flex: bool,
    #[serde(default = "d_7")]
    pub ctrl_cores: u32,
    #[serde(default = "d_1_5")]
    pub ctrl_s: f64,
    #[serde(default = "d_true")]
    pub screen: bool,
}
fn d_power() -> String { "power".into() }
fn d_kw() -> String { "kw".into() }
fn d_3p() -> String { "3p".into() }
fn d_15() -> f64 { 15.0 }
fn d_32() -> f64 { 32.0 }
fn d_400() -> f64 { 400.0 }
fn d_085() -> f64 { 0.85 }
fn d_35() -> f64 { 35.0 }
fn d_3() -> f64 { 3.0 }
fn d_cu() -> String { "cu".into() }
fn d_air() -> String { "air".into() }
fn d_25() -> f64 { 25.0 }
fn d_1() -> u32 { 1 }
fn d_ls() -> String { "ls".into() }
fn d_7() -> u32 { 7 }
fn d_1_5() -> f64 { 1.5 }
fn d_true() -> bool { true }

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

fn fmt_s(s: f64) -> String {
    if (s.fract()).abs() < 1e-6 { format!("{s:.0}") } else { format!("{s}") }
}

pub fn calc_cable(cat: &Catalog, req: &CableReq) -> CableResp {
    let len_m = req.len.max(1.0);
    let len_u = len_m.ceil() as u32;
    let fire_suf = match req.fire.as_str() { "frls" => "FRLS", "hf" => "HF", _ => "LS" };

    // Контрольный КИП / RS-485 / Пожарный FRLS
    if req.purpose != "power" {
        let mut bom: Vec<BomRow> = Vec::new();
        let mut notes: Vec<String> = Vec::new();
        let (mark, s_rec, du_pct, cur, search_kw, ferr_qty) = match req.purpose.as_str() {
            "rs485" => {
                let pairs = if req.ctrl_cores >= 4 { 2 } else { 1 };
                let mk = format!("КИПэВ {pairs}×2×0.60");
                notes.push("Витая пара с экраном (120 Ом) для RS-485 / Modbus RTU. На концах линии установите терминирующий резистор 120 Ом.".into());
                if len_m > 800.0 {
                    notes.push("Внимание: длина сегмента RS-485 > 800 м — рекомендуется повторитель интерфейса.".into());
                }
                (mk, 0.28, (0.0175 * 2.0 * 0.05 * len_m / 0.28) / 5.0 * 100.0, 0.05, "кипэв", pairs * 4)
            }
            "fire" => {
                let pairs = if req.ctrl_cores >= 4 { 2 } else { 1 };
                let cs = req.ctrl_s.clamp(0.5, 2.5);
                let mk = format!("КПС{}нг(А)-FRLS {pairs}×2×{}", if req.screen { "Э" } else { "" }, fmt_s(cs));
                let du = (0.0175 * 2.0 * 0.25 * len_m / cs) / 24.0 * 100.0;
                notes.push("Огнестойкий кабель для линий АПС/СОУЭ по СП 6.13130 (сохранение работоспособности при пожаре ≥ 180 мин).".into());
                (mk, cs, du, 0.25, "кпс", pairs * 4)
            }
            _ => {
                let cores = req.ctrl_cores.clamp(2, 37);
                let cs = req.ctrl_s.clamp(0.5, 6.0);
                let mk = format!("КВВГ{}нг(А)-{fire_suf} {cores}×{}", if req.screen { "Э" } else { "" }, fmt_s(cs));
                let u_ctrl = if req.u <= 48.0 { 24.0 } else { req.u };
                let i_ctrl = if req.mode == "amp" { req.amp.max(0.05) } else { 0.5 };
                let du = (0.0175 * 2.0 * i_ctrl * len_m / cs) / u_ctrl * 100.0;
                notes.push(format!("Контрольный кабель {cores} жилы (расчётная проверка для {u_ctrl:.0} В, ΔU = {du:.2}%)."));
                (mk, cs, du, i_ctrl, if req.screen { "кввгэ" } else { "кввг" }, cores * 2)
            }
        };

        if let Some(cab) = cat.cat_slice("c_ctrl").iter().map(|&i| &cat.items[i]).find(|x| {
            let nl = x.n.to_lowercase();
            nl.contains(search_kw)
        }).or_else(|| cat.cat_slice("c_ctrl").first().map(|&i| &cat.items[i])) {
            push_item(&mut bom, cab, len_u, format!("Кабель {mark} ({len_u} м)"));
        }
        if let Some(lug) = cat.cat_slice("c_lug").iter().map(|&i| &cat.items[i]).find(|x| {
            let nl = x.n.to_lowercase();
            nl.contains("ншви") && x.attr_f64("cs").map(|v| (v - s_rec).abs() < 0.3).unwrap_or(false)
        }) {
            push_item(&mut bom, lug, ferr_qty, "Наконечники НШВИ (2 конца)");
        }
        if let Some(pipe) = cat.cat_slice("u_pipe").iter().map(|&i| &cat.items[i]).find(|x| x.p.is_some() && x.n.to_lowercase().contains("гофр")) {
            push_item(&mut bom, pipe, len_u, "Гофротруба защитная");
        }
        let kit = finalize_kit(
            "cable_kit", "f", "cable", mark.clone(),
            format!("Длина {len_u} м · ΔU={du_pct:.2}%"),
            bom, notes, None,
        );
        return CableResp {
            current_a: (cur * 100.0).round() / 100.0,
            i_adj_a: (cur * 100.0).round() / 100.0,
            s_heat: s_rec,
            s_du: s_rec,
            s_rec,
            du_pct: (du_pct * 100.0).round() / 100.0,
            mark,
            kit,
        };
    }

    // Силовой кабель
    let sqrt3 = 3.0_f64.sqrt();
    let is_3p = req.phs == "3p";
    let u = req.u.max(12.0);
    let cos = req.cosphi.clamp(0.3, 1.0);
    let sin_p = (1.0 - cos * cos).max(0.0).sqrt();
    let current = if req.mode == "amp" {
        req.amp.max(0.5)
    } else if is_3p {
        req.kw * 1000.0 / (sqrt3 * u * cos)
    } else {
        req.kw * 1000.0 / (u * cos)
    };
    let kt = if req.temp <= 25.0 { 1.0 } else if req.temp <= 30.0 { 0.94 } else if req.temp <= 35.0 { 0.88 } else { 0.81 };
    let kg = match req.grp { 1 => 1.0, 2 => 0.8, 3 => 0.7, _ => 0.65 };
    let k_lay = match req.lay.as_str() { "pipe" => 0.85, "ground" => 1.08, _ => 1.0 };
    let i_adj = current / (kt * kg * k_lay);

    let table = if req.mat == "al" { AL_AIR } else { CU_AIR };
    let mut s_heat = *STD_S.last().unwrap();
    for (&s, &i_lim) in STD_S.iter().zip(table.iter()) {
        if i_lim >= i_adj {
            s_heat = s;
            break;
        }
    }
    let rho = if req.mat == "al" { 0.0285 } else { 0.0175 };
    let k_ph = if is_3p { sqrt3 } else { 2.0 };
    let du_pct_for = |sec: f64| -> f64 {
        let r0 = rho / sec.max(0.5);
        (k_ph * current * len_m * (r0 * cos + 0.00008 * sin_p)) / u * 100.0
    };
    let s_du = STD_S.iter().copied().find(|&s| du_pct_for(s) <= req.du_max.max(0.5)).unwrap_or(240.0);
    let s_rec = s_heat.max(s_du);
    let du_pct = du_pct_for(s_rec);

    let cores = if is_3p { 5 } else { 3 };
    let base = if req.armor {
        if req.mat == "al" { "АВБШвнг(А)" } else { "ВБШвнг(А)" }
    } else if req.flex {
        if req.mat == "al" { "АВВГнг(А)" } else { "КГВВнг(А)" }
    } else if req.mat == "al" {
        "АВВГнг(А)"
    } else {
        "ВВГнг(А)"
    };
    let mark = format!("{base}-{fire_suf} {cores}×{}", fmt_s(s_rec));

    let mut bom: Vec<BomRow> = Vec::new();
    let s_tag = fmt_s(s_rec).replace('.', ",");
    let search_base = if req.armor { "бшв" } else if req.flex { "кгвв" } else { base };
    if let Some(cab) = cat.cat_slice("c_power").iter().map(|&i| &cat.items[i]).find(|x| {
        let nl = x.n.to_lowercase();
        nl.contains(&search_base.to_lowercase()) && (nl.contains(&format!("{cores}х{s_tag}")) || nl.contains(&format!("{cores}x{s_tag}")))
    }).or_else(|| cat.cat_slice("c_power").iter().map(|&i| &cat.items[i]).find(|x| x.n.to_lowercase().contains(&base.to_lowercase()))) {
        push_item(&mut bom, cab, len_u, format!("Кабель {mark} ({len_u} м)"));
    }
    if let Some(lug) = cat.cat_slice("c_lug").iter().map(|&i| &cat.items[i]).find(|x| {
        x.attr_f64("cs").map(|v| (v - s_rec).abs() < 0.2).unwrap_or(false)
    }) {
        push_item(&mut bom, lug, (cores * 2) as u32, "Наконечники (2 конца)");
    }
    if req.lay == "pipe" {
        if let Some(pipe) = cat.cat_slice("u_pipe").iter().map(|&i| &cat.items[i]).find(|x| x.p.is_some() && x.n.to_lowercase().contains("гофр")) {
            push_item(&mut bom, pipe, len_u, "Гофротруба защитная");
        }
    } else if req.lay == "air" {
        if let Some(tray) = cat.cat_slice("u_tray").iter().map(|&i| &cat.items[i]).find(|x| x.p.is_some() && x.n.to_lowercase().contains("лоток")) {
            push_item(&mut bom, tray, len_u.div_ceil(2).max(1), "Кабельный лоток (секц. 2–3 м)");
        }
    }
    if let Some(gland) = ["i_cable", "i_mount", "u_box"].iter().flat_map(|c| cat.cat_slice(c).iter().map(|&i| &cat.items[i])).find(|x| {
        x.n.to_lowercase().contains("сальник") && x.p.is_some()
    }) {
        push_item(&mut bom, gland, 2, "Кабельные вводы / сальники (PG/MG)");
    }

    let lay_lbl = match req.lay.as_str() { "pipe" => "в трубе/коробе", "ground" => "в земле", _ => "на воздухе/лотке" };
    let kit = finalize_kit(
        "cable_kit", "y", "cable", mark.clone(),
        format!("I={current:.1} А · Iпопр={i_adj:.1} А · ΔU={du_pct:.2}%"),
        bom,
        vec![format!("Расчёт по ПУЭ-7 ({lay_lbl}, Kt={kt:.2}, Kg={kg:.2}, Kпр={k_lay:.2}, ρ={rho}).")],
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
    #[serde(default = "d_ac")]
    pub kind: String,
    #[serde(default = "d_edge")]
    pub orient: String,
    #[serde(default = "d_painted")]
    pub paint: String,
    #[serde(default = "d_35")]
    pub temp: f64,
    #[serde(default = "d_4")]
    pub phases: u32,
    #[serde(default = "d_25")]
    pub ik_ka: f64,
}
fn d_630() -> f64 { 630.0 }
fn d_ac() -> String { "ac".into() }
fn d_edge() -> String { "edge".into() }
fn d_painted() -> String { "painted".into() }
fn d_4() -> u32 { 4 }

#[derive(Debug, Serialize)]
pub struct BusbarOption {
    pub mat: String,
    pub size: String,
    pub area_mm2: f64,
    pub i_max: u32,
    pub mass_kg: f64,
    pub losses_w: f64,
    pub therm_ok: bool,
    pub s_therm_min: f64,
}

#[derive(Debug, Serialize)]
pub struct BusbarResp {
    pub s_therm_cu_mm2: f64,
    pub s_therm_al_mm2: f64,
    pub options: Vec<BusbarOption>,
    pub kit: Kit,
}

const BUS_CU: &[(&str, f64, u32)] = &[
    ("20×3", 60.0, 275), ("25×3", 75.0, 340), ("30×4", 120.0, 475), ("40×4", 160.0, 625),
    ("50×5", 250.0, 860), ("60×6", 360.0, 1140), ("60×8", 480.0, 1380), ("80×8", 640.0, 1740),
    ("100×10", 1000.0, 2430), ("120×10", 1200.0, 2860),
];
const BUS_AL: &[(&str, f64, u32)] = &[
    ("20×3", 60.0, 215), ("25×3", 75.0, 265), ("30×4", 120.0, 370), ("40×4", 160.0, 485),
    ("50×5", 250.0, 670), ("60×6", 360.0, 890), ("60×8", 480.0, 1080), ("80×8", 640.0, 1360),
    ("100×10", 1000.0, 1900), ("120×10", 1200.0, 2240),
];

pub fn calc_busbar(cat: &Catalog, req: &BusbarReq) -> BusbarResp {
    let strips = req.strips.clamp(1, 3);
    let phases = req.phases.clamp(3, 5);
    let k_strips = match strips { 1 => 1.0, 2 => 1.75, _ => 2.4 };
    let k_orient = if req.orient == "flat" { 0.88 } else { 1.0 };
    let k_paint = if req.paint == "bare" { 0.90 } else { 1.0 };
    let k_kind = if req.kind == "dc" { 1.08 } else { 1.0 };
    let k_temp = if req.temp <= 25.0 { 1.12 } else if req.temp <= 35.0 { 1.0 } else if req.temp <= 40.0 { 0.92 } else if req.temp <= 45.0 { 0.84 } else { 0.76 };
    let factor = k_strips * k_orient * k_paint * k_kind * k_temp;

    // Термическая стойкость к току КЗ (ПУЭ / МЭК 60865, t = 1 с)
    let ik = req.ik_ka.max(0.0);
    let s_therm_cu = (ik * 1000.0 / 176.0).round();
    let s_therm_al = (ik * 1000.0 / 116.0).round();

    let mut options = Vec::new();
    let pick = |lbl: &str, tbl: &[(&str, f64, u32)], dens: f64, rho: f64, s_th: f64| -> Option<BusbarOption> {
        tbl.iter()
            .find(|(_, area, im)| (*im as f64) * factor >= req.cur && (*area * (strips as f64)) >= s_th)
            .or_else(|| tbl.last())
            .map(|(sz, area, im)| {
                let tot_area = *area * (strips as f64);
                let mass = (area * 1e-6) * req.len * (phases as f64) * (strips as f64) * dens;
                let r = rho * req.len / tot_area;
                let n_load = if req.kind == "dc" { 2.0 } else { 3.0 };
                let losses = n_load * req.cur * req.cur * r;
                BusbarOption {
                    mat: lbl.into(),
                    size: format!("{strips}×{sz} мм"),
                    area_mm2: tot_area,
                    i_max: ((*im as f64) * factor) as u32,
                    mass_kg: (mass * 10.0).round() / 10.0,
                    losses_w: (losses * 10.0).round() / 10.0,
                    therm_ok: tot_area >= s_th,
                    s_therm_min: s_th,
                }
            })
    };
    if req.mat != "al" {
        if let Some(o) = pick("Медь М1Т", BUS_CU, 8960.0, 0.0175, s_therm_cu) { options.push(o); }
    }
    if req.mat != "cu" {
        if let Some(o) = pick("Алюминий АД31Т", BUS_AL, 2700.0, 0.029, s_therm_al) { options.push(o); }
    }

    let mut bom = Vec::new();
    if let Some(bus) = cat.cat_slice("i_mount").iter().map(|&i| &cat.items[i]).find(|x| {
        let nl = x.n.to_lowercase();
        nl.contains("шина") && (nl.contains("медн") || nl.contains("m1")) && x.p.is_some()
    }) {
        push_item(&mut bom, bus, (req.len.ceil() as u32) * phases * strips, format!("Шина распределительная ({phases} шин × {strips} пол.)"));
    }
    if let Some(iso) = cat.cat_slice("i_mount").iter().map(|&i| &cat.items[i]).find(|x| {
        x.n.to_lowercase().contains("изолятор") && x.p.is_some()
    }) {
        push_item(&mut bom, iso, ((req.len / 0.5).ceil() as u32).max(2) * phases, "Шинные изоляторы SM");
    }
    let kit = finalize_kit(
        "bus_kit", "i", "busbar", "Комплект шинной сборки",
        format!("I={:.0} А · {phases} шин · {strips} пол./фазу · {:.1} м · Iкз={ik:.0} кА", req.cur, req.len),
        bom,
        vec![format!("Поправочные коэф.: k_ориент={k_orient:.2}, k_окрас={k_paint:.2}, k_род={k_kind:.2}, k_t={k_temp:.2}. Проверка терм. стойкости при t=1 с (ПУЭ-7).")],
        None,
    );
    BusbarResp {
        s_therm_cu_mm2: s_therm_cu,
        s_therm_al_mm2: s_therm_al,
        options,
        kit,
    }
}
