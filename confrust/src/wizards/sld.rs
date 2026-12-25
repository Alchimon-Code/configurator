use crate::catalog::Catalog;
use crate::meta::brand_name;
use crate::models::ExportRow;
use serde::{Deserialize, Serialize};

const STD_BREAKERS: &[u32] = &[6, 10, 16, 20, 25, 32, 40, 50, 63, 80, 100, 125, 160, 200, 250, 315, 400, 630, 800, 1000, 1250, 1600];

#[derive(Debug, Clone, Deserialize)]
pub struct SldReq {
    #[serde(default)]
    pub rows: Vec<ExportRow>,
    #[serde(default = "d_title")]
    pub title: String,
    #[serde(default = "d_supply")]
    pub supply: String, // "3P400" | "1P230"
    #[serde(default = "d_earthing")]
    pub earthing: String, // "TN-S" | "TN-C-S"
    #[serde(default = "d_ks")]
    pub ks: f64,
    #[serde(default = "d_cos")]
    pub cos_phi: f64,
}
fn d_title() -> String { "ЩР-1 / ШУ-1".into() }
fn d_supply() -> String { "3P400".into() }
fn d_earthing() -> String { "TN-S".into() }
fn d_ks() -> f64 { 0.75 }
fn d_cos() -> f64 { 0.90 }

#[derive(Debug, Clone, Serialize)]
pub struct SldFeeder {
    pub tag: String,
    pub kind: String, // "mcb" | "rcd" | "km" | "vfd" | "psu" | "plc" | "mccb"
    pub brand: String,
    pub sku: String,
    pub name: String,
    pub role: String,
    pub poles: u32,
    pub cur_a: f64,
    pub curve: String,
    pub leak_ma: Option<u32>,
    pub kw: f64,
    pub ir_a: f64,
    pub phase: String, // "3Ф" | "L1" | "L2" | "L3"
    pub cable: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SldIncomer {
    pub tag: String,
    pub brand: String,
    pub sku: String,
    pub name: String,
    pub poles: u32,
    pub cur_a: f64,
    pub curve: String,
    pub is_auto: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct SldResp {
    pub title: String,
    pub supply: String,
    pub earthing: String,
    pub ks: f64,
    pub cos_phi: f64,
    pub is_demo: bool,
    pub p_inst_kw: f64,
    pub p_calc_kw: f64,
    pub i_calc_a: f64,
    pub rec_incomer_a: u32,
    pub incomer_cable: String,
    pub phase_l1_kw: f64,
    pub phase_l2_kw: f64,
    pub phase_l3_kw: f64,
    pub imbalance_pct: f64,
    pub has_meter: bool,
    pub has_spd: bool,
    pub incomer: SldIncomer,
    pub feeders: Vec<SldFeeder>,
    pub svg: String,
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

fn cable_for_feeder(poles: u32, cur_a: f64, kind: &str) -> String {
    if kind == "plc" {
        return "КИПЭВ 2×2×0.6".into();
    }
    let cs = if cur_a <= 10.0 {
        "1.5"
    } else if cur_a <= 16.0 {
        "2.5"
    } else if cur_a <= 25.0 {
        "4"
    } else if cur_a <= 32.0 {
        "6"
    } else if cur_a <= 50.0 {
        "10"
    } else if cur_a <= 63.0 {
        "16"
    } else if cur_a <= 100.0 {
        "25"
    } else if cur_a <= 125.0 {
        "35"
    } else if cur_a <= 160.0 {
        "50"
    } else if cur_a <= 250.0 {
        "95"
    } else {
        "150"
    };
    let cores = if poles >= 3 { 5 } else { 3 };
    format!("ВВГнг(А)-LS {cores}×{cs}")
}

fn demo_feeders(is_3p: bool) -> (SldIncomer, bool, bool, Vec<SldFeeder>) {
    let inc = SldIncomer {
        tag: "QF1".into(),
        brand: "КЭАЗ".into(),
        sku: if is_3p { "OptiDin BM63-3C32" } else { "OptiDin BM63-2C40" }.into(),
        name: if is_3p { "Вводной автомат 3P C32 6кА" } else { "Вводной автомат 2P C40 6кА" }.into(),
        poles: if is_3p { 3 } else { 2 },
        cur_a: if is_3p { 32.0 } else { 40.0 },
        curve: "C".into(),
        is_auto: false,
    };
    let feeders = vec![
        SldFeeder { tag: "QF2".into(), kind: "mcb".into(), brand: "КЭАЗ".into(), sku: "BM63-1C10".into(), name: "Освещение цеха".into(), role: "Освещение".into(), poles: 1, cur_a: 10.0, curve: "C".into(), leak_ma: None, kw: 1.5, ir_a: 7.2, phase: "L1".into(), cable: "ВВГнг(А)-LS 3×1.5".into() },
        SldFeeder { tag: "QFD1".into(), kind: "rcd".into(), brand: "IEK".into(), sku: "АВДТ32 C16 30мА".into(), name: "Розеточная группа 1".into(), role: "Розетки IP44".into(), poles: 2, cur_a: 16.0, curve: "C".into(), leak_ma: Some(30), kw: 2.8, ir_a: 13.5, phase: "L2".into(), cable: "ВВГнг(А)-LS 3×2.5".into() },
        SldFeeder { tag: "QFD2".into(), kind: "rcd".into(), brand: "IEK".into(), sku: "АВДТ32 C16 30мА".into(), name: "Розеточная группа 2".into(), role: "Щит КИП".into(), poles: 2, cur_a: 16.0, curve: "C".into(), leak_ma: Some(30), kw: 2.5, ir_a: 12.1, phase: "L3".into(), cable: "ВВГнг(А)-LS 3×2.5".into() },
        SldFeeder { tag: "UZ1".into(), kind: "vfd".into(), brand: "ELHART".into(), sku: "EMD-MINI-040 T".into(), name: "Насос подачи 4 кВт (ПЧ)".into(), role: "Насос М1".into(), poles: if is_3p { 3 } else { 1 }, cur_a: 16.0, curve: "C".into(), leak_ma: None, kw: 4.0, ir_a: 8.6, phase: if is_3p { "3Ф".into() } else { "L1".into() }, cable: if is_3p { "ВВГнг(А)-LS 5×2.5".into() } else { "ВВГнг(А)-LS 3×2.5".into() } },
        SldFeeder { tag: "KM1".into(), kind: "km".into(), brand: "EKF".into(), sku: "КМЭ-2510".into(), name: "Вентилятор притока 5.5 кВт".into(), role: "Приток М2".into(), poles: if is_3p { 3 } else { 1 }, cur_a: 25.0, curve: "D".into(), leak_ma: None, kw: 5.5, ir_a: 11.4, phase: if is_3p { "3Ф".into() } else { "L1".into() }, cable: if is_3p { "ВВГнг(А)-LS 5×4".into() } else { "ВВГнг(А)-LS 3×4".into() } },
        SldFeeder { tag: "G1".into(), kind: "psu".into(), brand: "Mean Well".into(), sku: "HDR-60-24".into(), name: "БП =24 В цепей управления".into(), role: "Питание 24В".into(), poles: 1, cur_a: 6.0, curve: "C".into(), leak_ma: None, kw: 0.1, ir_a: 0.5, phase: "L1".into(), cable: "ВВГнг(А)-LS 3×1.5".into() },
        SldFeeder { tag: "A1".into(), kind: "plc".into(), brand: "ОВЕН".into(), sku: "ПЛК210-03-CS".into(), name: "Контроллер автоматики".into(), role: "АСУ ТП".into(), poles: 1, cur_a: 2.0, curve: "".into(), leak_ma: None, kw: 0.05, ir_a: 0.2, phase: "L1".into(), cable: "КИПЭВ 2×2×0.6".into() },
    ];
    (inc, true, true, feeders)
}

pub fn calc_sld(cat: &Catalog, req: &SldReq) -> SldResp {
    let is_3p = req.supply != "1P230";
    let ks = req.ks.clamp(0.3, 1.0);
    let cos_phi = req.cos_phi.clamp(0.6, 1.0);
    let earthing = if req.earthing == "TN-C-S" { "TN-C-S" } else { "TN-S" };
    let title = if req.title.trim().is_empty() { "ЩР-1 / ШУ-1" } else { req.title.trim() };

    let mut has_meter = false;
    let mut has_spd = false;
    let mut raw_feeders: Vec<SldFeeder> = Vec::new();
    let mut incomer_cand: Option<SldIncomer> = None;

    for row in &req.rows {
        let q = (row.q.max(1.0).ceil() as usize).min(24);
        let db = cat.find_bs(&row.b, &row.s);
        let cid = db.map(|x| x.c.as_str()).unwrap_or("");
        let nl = row.n.to_lowercase();

        if matches!(cid, "q_meter" | "mr_meter") || nl.contains("счётчик") || nl.contains("счетчик") {
            has_meter = true;
            continue;
        }
        if cid == "surge" || nl.contains("узип") {
            has_spd = true;
            continue;
        }
        // Пропускаем шкафы, клеммы, кабель, аксессуары, датчики, климат
        if matches!(
            cid,
            "p_cab" | "dk_enc" | "sd_cab" | "enc" | "x_cab" | "fn_clim"
                | "cw_term" | "st_term" | "kl_term" | "dg_term" | "mt_term" | "px_term" | "wg_term" | "wm_term" | "o_term" | "dk_wire"
                | "c_power" | "c_ctrl" | "c_lug" | "u_pipe" | "u_tray" | "u_chan" | "u_box"
                | "swacc" | "acc" | "p_acc" | "tk_sens" | "o_sens"
        ) || nl.contains("шкаф")
            || nl.contains("клемм")
            || nl.contains("кабель")
            || nl.contains("крышк")
            || nl.contains("стопор")
            || nl.contains("перемыч")
            || nl.contains("радиатор")
            || nl.contains("термопаст")
            || nl.contains("колодк")
        {
            continue;
        }

        let poles: u32 = db
            .and_then(|x| x.attr_str("poles"))
            .map(|p| if p.contains('4') { 4 } else if p.contains('3') { 3 } else if p.contains('2') || p.contains("+N") { 2 } else { 1 })
            .unwrap_or_else(|| {
                if nl.contains("3ф") || nl.contains("3p") || nl.contains("380") {
                    3
                } else if nl.contains("2p") || nl.contains("1p+n") {
                    2
                } else {
                    1
                }
            });
        let cur_a = db.and_then(|x| x.attr_f64("cur")).unwrap_or(16.0).max(1.0);
        let curve = db.and_then(|x| x.attr_str("curve")).unwrap_or_else(|| "C".into());
        let leak_ma = db.and_then(|x| x.attr_f64("leak")).map(|v| v.round() as u32);
        let bname = brand_name(&row.b).to_string();

        // Определяем тип аппарата
        let (kind, prefix, kw, ir_a, eff_poles) = if matches!(cid, "vn" | "k_switch") || nl.contains("выключатель нагрузки") || nl.contains("рубильник") {
            // Кандидат на вводной аппарат QS1
            let is_better = incomer_cand.as_ref().map(|ic| cur_a > ic.cur_a).unwrap_or(true);
            if is_better {
                incomer_cand = Some(SldIncomer {
                    tag: "QS1".into(),
                    brand: bname.clone(),
                    sku: row.s.clone(),
                    name: row.n.clone(),
                    poles: poles.max(if is_3p { 3 } else { 2 }),
                    cur_a,
                    curve: "".into(),
                    is_auto: false,
                });
            }
            continue;
        } else if matches!(cid, "mccb" | "acb" | "k_power") || nl.contains("литом корпусе") {
            let is_better = incomer_cand.as_ref().map(|ic| cur_a > ic.cur_a).unwrap_or(true);
            if q == 1 && is_better {
                incomer_cand = Some(SldIncomer {
                    tag: "QF1".into(),
                    brand: bname.clone(),
                    sku: row.s.clone(),
                    name: row.n.clone(),
                    poles: poles.max(3),
                    cur_a,
                    curve: db.and_then(|x| x.attr_str("trip")).unwrap_or_else(|| "TM".into()),
                    is_auto: false,
                });
                continue;
            }
            let kw_est = (3.0_f64.sqrt() * 0.40 * cur_a * 0.72 * cos_phi * 10.0).round() / 10.0;
            ("mccb", "QF", kw_est, (cur_a * 0.72 * 10.0).round() / 10.0, poles.max(3))
        } else if matches!(cid, "v_vfd" | "v_mcd" | "o_drive" | "m_drive" | "eh_drv" | "si_drv" | "dl_drv") || nl.contains("преобразователь частоты") || nl.contains("пчв") {
            let kw = db.and_then(|x| x.attr_f64("kw")).unwrap_or(2.2);
            let p3 = db.and_then(|x| x.attr_str("phs")).map(|s| !s.contains("1Ф")).unwrap_or(is_3p);
            let ir = if p3 { kw * 1000.0 / (3.0_f64.sqrt() * 400.0 * 0.85 * 0.88) } else { kw * 1000.0 / (230.0 * 0.82 * 0.85) };
            ("vfd", "UZ", kw, (ir * 10.0).round() / 10.0, if p3 { 3 } else { 1 })
        } else if matches!(cid, "mw_din" | "mw_psu" | "psu" | "o_comm" | "ar_psu") || nl.contains("блок питания") || nl.contains("hdr-") || nl.contains("ndr-") {
            let w = db.and_then(|x| x.attr_f64("watts")).unwrap_or(60.0);
            let kw = ((w / 1000.0) * 100.0).round() / 100.0;
            let ir = ((w / 230.0 / 0.85) * 10.0).round() / 10.0;
            ("psu", "G", kw.max(0.05), ir.max(0.3), 1)
        } else if matches!(cid, "o_plc" | "o_pr" | "r_plc" | "b_plc" | "m_plc" | "w_plc" | "g_plc" | "si_plc" | "dl_plc" | "td_auto") || nl.contains("плк") || nl.contains("буэп") {
            ("plc", "A", 0.05, 0.2, 1)
        } else if matches!(cid, "uzo" | "avdt" | "sd_uzo") || nl.contains("узо") || nl.contains("авдт") {
            let ir = (cur_a * 0.7 * 10.0).round() / 10.0;
            let kw = if poles >= 3 { 3.0_f64.sqrt() * 0.40 * ir * cos_phi } else { 0.23 * ir * cos_phi };
            ("rcd", "QFD", (kw * 10.0).round() / 10.0, ir, poles.max(2))
        } else if matches!(cid, "km" | "k_ctrl" | "sd_ctrl") || nl.contains("контактор") {
            let ir = (cur_a * 0.65 * 10.0).round() / 10.0;
            let kw = 3.0_f64.sqrt() * 0.40 * ir * 0.85;
            ("km", "KM", (kw * 10.0).round() / 10.0, ir, 3)
        } else if matches!(cid, "mcb" | "k_din" | "sd_break" | "i_modul" | "wk_mod" | "se_mod") || nl.contains("автомат") {
            let ir = (cur_a * 0.72 * 10.0).round() / 10.0;
            let kw = if poles >= 3 { 3.0_f64.sqrt() * 0.40 * ir * cos_phi } else { 0.23 * ir * cos_phi };
            ("mcb", "QF", (kw * 10.0).round() / 10.0, ir, poles)
        } else {
            continue;
        };

        for _ in 0..q {
            if raw_feeders.len() >= 18 {
                break;
            }
            raw_feeders.push(SldFeeder {
                tag: prefix.into(),
                kind: kind.into(),
                brand: bname.clone(),
                sku: row.s.clone(),
                name: row.n.clone(),
                role: if row.role.trim().is_empty() { row.s.clone() } else { row.role.clone() },
                poles: eff_poles,
                cur_a,
                curve: curve.clone(),
                leak_ma,
                kw,
                ir_a,
                phase: if eff_poles >= 3 && is_3p { "3Ф".into() } else { "L1".into() },
                cable: cable_for_feeder(eff_poles, cur_a, kind),
            });
        }
    }

    let is_demo = raw_feeders.is_empty() && incomer_cand.is_none();
    let (incomer, has_meter, has_spd, mut feeders) = if is_demo {
        demo_feeders(is_3p)
    } else {
        // Если вводного не нашли, но есть старший 3P/4P автомат (≥32А и больше всех остальных) — назначаем его вводным
        if incomer_cand.is_none() && raw_feeders.len() >= 2 {
            if let Some((idx, top)) = raw_feeders
                .iter()
                .enumerate()
                .filter(|(_, f)| f.kind == "mcb" && f.poles >= (if is_3p { 3 } else { 2 }) && f.cur_a >= 32.0)
                .max_by(|a, b| a.1.cur_a.total_cmp(&b.1.cur_a))
            {
                let max_other = raw_feeders
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| *i != idx)
                    .map(|(_, f)| f.cur_a)
                    .fold(0.0_f64, f64::max);
                if top.cur_a > max_other {
                    let removed = raw_feeders.remove(idx);
                    incomer_cand = Some(SldIncomer {
                        tag: "QF1".into(),
                        brand: removed.brand,
                        sku: removed.sku,
                        name: removed.name,
                        poles: removed.poles,
                        cur_a: removed.cur_a,
                        curve: removed.curve,
                        is_auto: false,
                    });
                }
            }
        }
        // Нумерация тегов фидеров (QF начинается с QF2, если вводной QF1)
        let mut qf_n = if incomer_cand.as_ref().map(|i| i.tag == "QF1").unwrap_or(true) { 2u32 } else { 1u32 };
        let mut qfd_n = 1u32;
        let mut km_n = 1u32;
        let mut uz_n = 1u32;
        let mut g_n = 1u32;
        let mut a_n = 1u32;
        for f in &mut raw_feeders {
            f.tag = match f.kind.as_str() {
                "rcd" => { let t = format!("QFD{qfd_n}"); qfd_n += 1; t }
                "km" => { let t = format!("KM{km_n}"); km_n += 1; t }
                "vfd" => { let t = format!("UZ{uz_n}"); uz_n += 1; t }
                "psu" => { let t = format!("G{g_n}"); g_n += 1; t }
                "plc" => { let t = format!("A{a_n}"); a_n += 1; t }
                _ => { let t = format!("QF{qf_n}"); qf_n += 1; t }
            };
        }
        let inc = incomer_cand.unwrap_or(SldIncomer {
            tag: "QF1".into(),
            brand: "Расчёт".into(),
            sku: "Автоподбор".into(),
            name: "Вводной автомат (авторасчёт)".into(),
            poles: if is_3p { 3 } else { 2 },
            cur_a: 0.0,
            curve: "C".into(),
            is_auto: true,
        });
        (inc, has_meter, has_spd, raw_feeders)
    };

    // Балансировка 1-фазных нагрузок по L1 / L2 / L3 (жадный алгоритм по убыванию кВт)
    let mut l_kw = [0.0_f64; 3];
    for f in &feeders {
        if f.poles >= 3 && is_3p {
            let third = f.kw / 3.0;
            l_kw[0] += third;
            l_kw[1] += third;
            l_kw[2] += third;
        }
    }
    if is_3p && !is_demo {
        let mut one_p_idx: Vec<usize> = feeders
            .iter()
            .enumerate()
            .filter(|(_, f)| f.poles < 3)
            .map(|(i, _)| i)
            .collect();
        one_p_idx.sort_by(|&a, &b| feeders[b].kw.total_cmp(&feeders[a].kw));
        for idx in one_p_idx {
            let min_ph = (0..3).min_by(|&a, &b| l_kw[a].total_cmp(&l_kw[b])).unwrap_or(0);
            feeders[idx].phase = match min_ph { 0 => "L1", 1 => "L2", _ => "L3" }.into();
            l_kw[min_ph] += feeders[idx].kw;
        }
    } else {
        for f in &feeders {
            if f.poles < 3 {
                match f.phase.as_str() {
                    "L2" if is_3p => l_kw[1] += f.kw,
                    "L3" if is_3p => l_kw[2] += f.kw,
                    _ => l_kw[0] += f.kw,
                }
            }
        }
    }

    let p_inst_kw: f64 = (feeders.iter().map(|f| f.kw).sum::<f64>() * 100.0).round() / 100.0;
    let p_calc_kw = (p_inst_kw * ks * 100.0).round() / 100.0;
    let i_calc_a = if is_3p {
        (p_calc_kw * 1000.0 / (3.0_f64.sqrt() * 400.0 * cos_phi) * 10.0).round() / 10.0
    } else {
        (p_calc_kw * 1000.0 / (230.0 * cos_phi) * 10.0).round() / 10.0
    };
    let max_feeder_a = feeders
        .iter()
        .map(|f| if f.kind == "vfd" { f.cur_a * 1.25 } else { f.cur_a })
        .fold(10.0_f64, f64::max);
    let rec_incomer_a = STD_BREAKERS
        .iter()
        .copied()
        .find(|&a| (a as f64) >= (i_calc_a * 1.15).max(max_feeder_a))
        .unwrap_or(1600);
    let mut final_incomer = incomer;
    if final_incomer.is_auto || final_incomer.cur_a < 1.0 {
        final_incomer.cur_a = rec_incomer_a as f64;
        if final_incomer.sku == "Автоподбор" {
            final_incomer.sku = format!("{}P {}{rec_incomer_a}", final_incomer.poles, final_incomer.curve);
        }
    }
    let incomer_cable = cable_for_feeder(final_incomer.poles, final_incomer.cur_a, "mcb");

    let max_ph = l_kw.iter().copied().fold(0.0_f64, f64::max);
    let min_ph = l_kw.iter().copied().fold(f64::MAX, f64::min);
    let imbalance_pct = if is_3p && max_ph > 0.01 {
        (((max_ph - min_ph) / max_ph) * 1000.0).round() / 10.0
    } else {
        0.0
    };

    let svg = render_sld_svg(
        title,
        if is_3p { "3~ 400 В 50 Гц" } else { "1~ 230 В 50 Гц" },
        earthing,
        &final_incomer,
        has_meter,
        has_spd,
        &feeders,
        p_inst_kw,
        p_calc_kw,
        i_calc_a,
        &incomer_cable,
    );

    SldResp {
        title: title.to_string(),
        supply: if is_3p { "3P400".into() } else { "1P230".into() },
        earthing: earthing.to_string(),
        ks,
        cos_phi,
        is_demo,
        p_inst_kw,
        p_calc_kw,
        i_calc_a,
        rec_incomer_a,
        incomer_cable,
        phase_l1_kw: (l_kw[0] * 100.0).round() / 100.0,
        phase_l2_kw: (l_kw[1] * 100.0).round() / 100.0,
        phase_l3_kw: (l_kw[2] * 100.0).round() / 100.0,
        imbalance_pct,
        has_meter,
        has_spd,
        incomer: final_incomer,
        feeders,
        svg,
    }
}

#[allow(clippy::too_many_arguments)]
fn render_sld_svg(
    title: &str,
    supply_lbl: &str,
    earthing: &str,
    incomer: &SldIncomer,
    has_meter: bool,
    has_spd: bool,
    feeders: &[SldFeeder],
    p_inst_kw: f64,
    p_calc_kw: f64,
    i_calc_a: f64,
    incomer_cable: &str,
) -> String {
    let n = feeders.len().max(1);
    let col_w = 112.0_f64;
    let pad_x = 42.0_f64;
    let vb_w = (pad_x * 2.0 + (n as f64) * col_w).max(680.0);
    let vb_h = 460.0_f64;
    let bus_y = 186.0_f64;
    let cx = vb_w / 2.0;

    let mut svg = String::with_capacity(12288);
    svg.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {vb_w:.0} {vb_h:.0}" width="100%" style="max-height:520px;background:#ffffff;border-radius:8px;font-family:Segoe UI,Arial,sans-serif">
        <defs><pattern id="sgrid" width="20" height="20" patternUnits="userSpaceOnUse"><path d="M 20 0 L 0 0 0 20" fill="none" stroke="#f1f5f9" stroke-width="0.7"/></pattern></defs>
        <rect x="0" y="0" width="{vb_w:.0}" height="{vb_h:.0}" fill="url(#sgrid)"/>
        <rect x="6" y="6" width="{:.0}" height="{:.0}" fill="none" stroke="#cbd5e1" stroke-width="1"/>"##,
        vb_w - 12.0, vb_h - 12.0
    ));

    // Заголовок схемы
    svg.push_str(&format!(
        r##"<text x="20" y="26" font-size="13" font-weight="700" fill="#0f172a">Однолинейная схема {t} (ГОСТ 2.702)</text>
        <text x="20" y="42" font-size="10.5" fill="#475569">Ввод: {supply_lbl} · {earthing} · {ic} · Pуст={p_inst_kw:.1} кВт · Pр={p_calc_kw:.1} кВт · Iр={i_calc_a:.1} А</text>"##,
        t = xml_esc(title),
        ic = xml_esc(incomer_cable),
    ));

    // Ввод сверху к вводному аппарату QF1/QS1
    svg.push_str(&format!(
        r##"<line x1="{cx:.1}" y1="54" x2="{cx:.1}" y2="84" stroke="#0f172a" stroke-width="2.2"/>
        <circle cx="{cx:.1}" cy="54" r="3" fill="#0f172a"/>
        <text x="{:.1}" y="66" font-size="10" font-weight="600" fill="#334155">Ввод {supply_lbl}</text>"##,
        cx + 8.0
    ));
    // УГО вводного автомата (ГОСТ 2.721)
    svg.push_str(&format!(
        r##"<line x1="{cx:.1}" y1="84" x2="{:.1}" y2="112" stroke="#0f172a" stroke-width="2.2"/>
        <line x1="{:.1}" y1="80" x2="{:.1}" y2="88" stroke="#0f172a" stroke-width="1.8"/>
        <line x1="{:.1}" y1="80" x2="{:.1}" y2="88" stroke="#0f172a" stroke-width="1.8"/>
        <circle cx="{cx:.1}" cy="114" r="2.2" fill="#0f172a"/>
        <line x1="{cx:.1}" y1="114" x2="{cx:.1}" y2="{bus_y:.1}" stroke="#0f172a" stroke-width="2.2"/>
        <text x="{:.1}" y="94" font-size="11" font-weight="700" fill="#b91c1c">{tag}</text>
        <text x="{:.1}" y="108" font-size="9.5" fill="#334155">{p}P {cr}{cur:.0}А · {sku}</text>"##,
        cx - 12.0,
        cx - 4.0, cx + 4.0,
        cx + 4.0, cx - 4.0,
        cx + 12.0,
        cx + 12.0,
        tag = xml_esc(&incomer.tag),
        p = incomer.poles,
        cr = xml_esc(&incomer.curve),
        cur = incomer.cur_a,
        sku = xml_esc(&trunc_chars(&incomer.sku, 18)),
    ));

    // Счётчик WH слева от ввода
    if has_meter {
        let mx = cx - 96.0;
        svg.push_str(&format!(
            r##"<line x1="{mx:.1}" y1="142" x2="{cx:.1}" y2="142" stroke="#334155" stroke-width="1.3" stroke-dasharray="3 2"/>
            <rect x="{:.1}" y="128" width="44" height="28" rx="3" fill="#f8fafc" stroke="#1e293b" stroke-width="1.4"/>
            <text x="{:.1}" y="146" text-anchor="middle" font-size="10.5" font-weight="700" fill="#0f172a">WH</text>"##,
            mx - 44.0, mx - 22.0
        ));
    }
    // УЗИП FV справа от ввода
    if has_spd {
        let sx = cx + 92.0;
        svg.push_str(&format!(
            r##"<line x1="{cx:.1}" y1="148" x2="{sx:.1}" y2="148" stroke="#334155" stroke-width="1.3"/>
            <rect x="{sx:.1}" y="136" width="38" height="24" rx="3" fill="#fef9c3" stroke="#a16207" stroke-width="1.4"/>
            <text x="{:.1}" y="152" text-anchor="middle" font-size="10" font-weight="700" fill="#854d0e">FV</text>
            <line x1="{:.1}" y1="160" x2="{:.1}" y2="174" stroke="#15803d" stroke-width="1.3"/>
            <line x1="{:.1}" y1="174" x2="{:.1}" y2="174" stroke="#15803d" stroke-width="1.4"/>
            <line x1="{:.1}" y1="178" x2="{:.1}" y2="178" stroke="#15803d" stroke-width="1.2"/>"##,
            sx + 19.0,
            sx + 19.0, sx + 19.0,
            sx + 11.0, sx + 27.0,
            sx + 14.0, sx + 24.0
        ));
    }

    // Главная сборная шина L1/L2/L3 + N + PE
    let bus_l = pad_x + 20.0;
    let bus_r = vb_w - pad_x - 20.0;
    svg.push_str(&format!(
        r##"<line x1="{bus_l:.1}" y1="{bus_y:.1}" x2="{bus_r:.1}" y2="{bus_y:.1}" stroke="#0f172a" stroke-width="3.4"/>
        <text x="{:.1}" y="{:.1}" font-size="9.5" font-weight="700" fill="#0f172a">L1-L3</text>
        <line x1="{bus_l:.1}" y1="{:.1}" x2="{bus_r:.1}" y2="{:.1}" stroke="#2563eb" stroke-width="1.6"/>
        <text x="{:.1}" y="{:.1}" font-size="9" font-weight="700" fill="#1d4ed8">N</text>
        <line x1="{bus_l:.1}" y1="{:.1}" x2="{bus_r:.1}" y2="{:.1}" stroke="#16a34a" stroke-width="1.6" stroke-dasharray="6 3"/>
        <text x="{:.1}" y="{:.1}" font-size="9" font-weight="700" fill="#15803d">PE</text>"##,
        bus_l - 34.0, bus_y + 3.0,
        bus_y + 11.0, bus_y + 11.0, bus_l - 16.0, bus_y + 14.0,
        bus_y + 21.0, bus_y + 21.0, bus_l - 22.0, bus_y + 24.0
    ));

    // Отходящие фидеры
    let start_x = (vb_w - (n as f64) * col_w) / 2.0 + col_w / 2.0;
    for (idx, f) in feeders.iter().enumerate() {
        let fx = start_x + (idx as f64) * col_w;
        let stroke_col = match f.kind.as_str() {
            "rcd" => "#c2410c",
            "vfd" => "#6d28d9",
            "psu" => "#b45309",
            "plc" => "#047857",
            "km" => "#1d4ed8",
            _ => "#1e40af",
        };
        // Отпайка от шины
        svg.push_str(&format!(
            r##"<circle cx="{fx:.1}" cy="{bus_y:.1}" r="3" fill="#0f172a"/>
            <line x1="{fx:.1}" y1="{bus_y:.1}" x2="{fx:.1}" y2="236" stroke="#0f172a" stroke-width="1.6"/>"##
        ));

        // УГО аппарата фидера
        match f.kind.as_str() {
            "vfd" => {
                svg.push_str(&format!(
                    r##"<rect x="{:.1}" y="236" width="32" height="32" rx="3" fill="#ede9fe" stroke="{stroke_col}" stroke-width="1.5"/>
                    <line x1="{:.1}" y1="268" x2="{:.1}" y2="236" stroke="{stroke_col}" stroke-width="1"/>
                    <text x="{:.1}" y="249" font-size="8.5" font-weight="700" fill="{stroke_col}">~</text>
                    <text x="{:.1}" y="263" font-size="8.5" font-weight="700" fill="{stroke_col}">f</text>"##,
                    fx - 16.0, fx - 16.0, fx + 16.0, fx - 11.0, fx + 4.0
                ));
            }
            "psu" => {
                svg.push_str(&format!(
                    r##"<rect x="{:.1}" y="236" width="32" height="28" rx="3" fill="#fef3c7" stroke="{stroke_col}" stroke-width="1.5"/>
                    <line x1="{:.1}" y1="264" x2="{:.1}" y2="236" stroke="{stroke_col}" stroke-width="1"/>
                    <text x="{:.1}" y="248" font-size="8.5" font-weight="700" fill="{stroke_col}">~</text>
                    <text x="{:.1}" y="260" font-size="8.5" font-weight="700" fill="{stroke_col}">=</text>"##,
                    fx - 16.0, fx - 16.0, fx + 16.0, fx - 11.0, fx + 4.0
                ));
            }
            "plc" => {
                svg.push_str(&format!(
                    r##"<rect x="{:.1}" y="236" width="34" height="28" rx="3" fill="#dcfce7" stroke="{stroke_col}" stroke-width="1.5"/>
                    <text x="{fx:.1}" y="254" text-anchor="middle" font-size="9" font-weight="700" fill="{stroke_col}">ПЛК</text>"##,
                    fx - 17.0
                ));
            }
            "rcd" => {
                svg.push_str(&format!(
                    r##"<line x1="{fx:.1}" y1="236" x2="{:.1}" y2="262" stroke="{stroke_col}" stroke-width="1.8"/>
                    <circle cx="{fx:.1}" cy="264" r="2" fill="{stroke_col}"/>
                    <ellipse cx="{fx:.1}" cy="274" rx="9" ry="4" fill="none" stroke="{stroke_col}" stroke-width="1.3"/>"##,
                    fx - 10.0
                ));
            }
            _ => {
                // Классический автомат QF / KM
                svg.push_str(&format!(
                    r##"<line x1="{fx:.1}" y1="236" x2="{:.1}" y2="262" stroke="{stroke_col}" stroke-width="1.8"/>
                    <line x1="{:.1}" y1="233" x2="{:.1}" y2="239" stroke="{stroke_col}" stroke-width="1.5"/>
                    <line x1="{:.1}" y1="233" x2="{:.1}" y2="239" stroke="{stroke_col}" stroke-width="1.5"/>
                    <circle cx="{fx:.1}" cy="264" r="2" fill="{stroke_col}"/>"##,
                    fx - 10.0, fx - 3.0, fx + 3.0, fx + 3.0, fx - 3.0
                ));
            }
        }

        // Отходящая линия к клеммнику и таблице нагрузок (без наложения на текст!)
        let bot_y = if f.kind == "rcd" { 278.0 } else { 268.0 };
        svg.push_str(&format!(
            r##"<line x1="{fx:.1}" y1="{bot_y:.1}" x2="{fx:.1}" y2="306" stroke="#334155" stroke-width="1.5"/>
            <polygon points="{fx:.1},312 {:.1},302 {:.1},302" fill="#334155"/>"##,
            fx - 4.0, fx + 4.0
        ));

        // Подпись аппарата справа от УГО + табличная карточка фидера снизу (ГОСТ 2.702)
        let spec_str = if let Some(lk) = f.leak_ma {
            format!("{}P {}{:.0}А {}мА", f.poles, f.curve, f.cur_a, lk)
        } else if f.kind == "vfd" {
            format!("{:.1} кВт {}", f.kw, f.phase)
        } else {
            format!("{}P {}{:.0}А", f.poles, f.curve, f.cur_a)
        };
        let tx = fx + 19.0;
        svg.push_str(&format!(
            r##"<text x="{tx:.1}" y="248" text-anchor="start" font-size="10.5" font-weight="700" fill="{stroke_col}">{tag}</text>
            <text x="{tx:.1}" y="261" text-anchor="start" font-size="8.5" font-weight="600" fill="#334155">{ph}</text>
            <rect x="{:.1}" y="314" width="{:.1}" height="128" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
            <rect x="{:.1}" y="314" width="{:.1}" height="20" rx="4" fill="#e2e8f0"/>
            <text x="{fx:.1}" y="328" text-anchor="middle" font-size="9.5" font-weight="700" fill="#0f172a">Гр.{num} · {tag}</text>
            <text x="{fx:.1}" y="349" text-anchor="middle" font-size="9" font-weight="700" fill="{stroke_col}">{sp}</text>
            <text x="{fx:.1}" y="365" text-anchor="middle" font-size="8.5" fill="#1e293b">{role}</text>
            <text x="{fx:.1}" y="381" text-anchor="middle" font-size="8.5" font-weight="600" fill="#0f172a">{kw:.2} кВт · {ir:.1} А</text>
            <text x="{fx:.1}" y="397" text-anchor="middle" font-size="8" fill="#475569">{cab}</text>
            <text x="{fx:.1}" y="413" text-anchor="middle" font-size="8" fill="#64748b">{br}</text>
            <text x="{fx:.1}" y="429" text-anchor="middle" font-size="7.8" font-family="Consolas,monospace" fill="#334155">{sku}</text>"##,
            fx - col_w * 0.46, col_w * 0.92,
            fx - col_w * 0.46, col_w * 0.92,
            tag = xml_esc(&f.tag),
            ph = xml_esc(&f.phase),
            num = idx + 1,
            sp = xml_esc(&spec_str),
            role = xml_esc(&trunc_chars(&f.role, 16)),
            kw = f.kw,
            ir = f.ir_a,
            cab = xml_esc(&trunc_chars(&f.cable, 17)),
            br = xml_esc(&trunc_chars(&f.brand, 15)),
            sku = xml_esc(&trunc_chars(&f.sku, 15)),
        ));
    }

    svg.push_str("</svg>");
    svg
}
