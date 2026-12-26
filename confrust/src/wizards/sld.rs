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
        let cur_a = db
            .and_then(|x| x.attr_f64("cur"))
            .or_else(|| crate::wizards::parse_num_before_units(&nl, &["а", "a"]))
            .unwrap_or(16.0)
            .max(1.0);
        let curve = db.and_then(|x| x.attr_str("curve")).unwrap_or_else(|| "C".into());
        let leak_ma = db
            .and_then(|x| x.attr_f64("leak"))
            .or_else(|| crate::wizards::parse_num_before_units(&nl, &["ма", "ma"]))
            .map(|v| v.round() as u32);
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
        } else if matches!(cid, "mccb" | "acb" | "k_power" | "kn_pwr" | "hy_pwr") || nl.contains("литом корпусе") {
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
        } else if matches!(cid, "v_vfd" | "v_mcd" | "o_drive" | "m_drive" | "eh_drv" | "in_drv" | "si_drv" | "dl_drv" | "vs_drv" | "rd_drv") || nl.contains("преобразователь частоты") || nl.contains("пчв") {
            let kw = db.and_then(|x| x.attr_f64("kw")).unwrap_or(2.2);
            let p3 = db.and_then(|x| x.attr_str("phs")).map(|s| !s.contains("1Ф")).unwrap_or(is_3p);
            let ir = if p3 { kw * 1000.0 / (3.0_f64.sqrt() * 400.0 * 0.85 * 0.88) } else { kw * 1000.0 / (230.0 * 0.82 * 0.85) };
            ("vfd", "UZ", kw, (ir * 10.0).round() / 10.0, if p3 { 3 } else { 1 })
        } else if matches!(cid, "mw_din" | "mw_psu" | "psu" | "o_comm" | "ar_psu" | "ba_ups" | "im_ups") || nl.contains("блок питания") || nl.contains("hdr-") || nl.contains("ndr-") {
            let w = db.and_then(|x| x.attr_f64("watts").or_else(|| x.attr_f64("pw"))).unwrap_or(60.0);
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
        } else if matches!(cid, "mcb" | "k_din" | "sd_break" | "i_modul" | "wk_mod" | "se_mod" | "ab_mod" | "lg_mod" | "ea_mod" | "tdm_mod") || nl.contains("автомат") {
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
        if is_3p { "3~ 400/230 В 50 Гц" } else { "1~ 230 В 50 Гц" },
        is_3p,
        earthing,
        &final_incomer,
        has_meter,
        has_spd,
        &feeders,
        p_inst_kw,
        p_calc_kw,
        i_calc_a,
        &incomer_cable,
        l_kw,
        imbalance_pct,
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

/// УГО автоматического выключателя QF по ГОСТ 2.755-87:
/// верхний контакт с «×» (автоматическое отключение), подвижный нож влево,
/// пунктирная механическая связь с тепловым (⊓) и электромагнитным (⊃) расцепителями.
fn svg_ugo_qf(svg: &mut String, x: f64, y_top: f64, col: &str, thick: f64, with_releases: bool) {
    let y_c = y_top + 6.0;
    let y_h = y_top + 30.0;
    let bx = x - 11.0;
    let by = y_c + 2.0;
    svg.push_str(&format!(
        r##"<line x1="{x:.1}" y1="{y_top:.1}" x2="{x:.1}" y2="{y_c:.1}" stroke="{col}" stroke-width="{thick:.1}"/>
        <line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{col}" stroke-width="1.6"/>
        <line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{col}" stroke-width="1.6"/>
        <line x1="{x:.1}" y1="{y_h:.1}" x2="{bx:.1}" y2="{by:.1}" stroke="{col}" stroke-width="{thick:.1}"/>
        <circle cx="{x:.1}" cy="{y_h:.1}" r="2.1" fill="{col}"/>"##,
        x - 3.6, y_c - 3.6, x + 3.6, y_c + 3.6,
        x + 3.6, y_c - 3.6, x - 3.6, y_c + 3.6
    ));
    if with_releases {
        // Пунктирная кинематическая связь к расцепителям слева (ГОСТ 2.755-87 табл. 13)
        let mx = (x + bx) / 2.0;
        let my = (y_h + by) / 2.0;
        let rx = mx - 13.0;
        svg.push_str(&format!(
            r##"<line x1="{mx:.1}" y1="{my:.1}" x2="{rx:.1}" y2="{my:.1}" stroke="{col}" stroke-width="1.0" stroke-dasharray="2.6 1.8"/>
            <polyline points="{rx:.1},{:.1} {:.1},{:.1} {:.1},{:.1} {rx:.1},{:.1}" fill="none" stroke="{col}" stroke-width="1.2"/>
            <path d="M {rx:.1} {:.1} A 4.0 4.0 0 0 0 {rx:.1} {:.1}" fill="none" stroke="{col}" stroke-width="1.2"/>"##,
            my - 7.5, rx - 4.2, my - 7.5, rx - 4.2, my - 1.5, my - 1.5,
            my + 1.0, my + 8.5
        ));
    }
}

/// УГО выключателя нагрузки / рубильника QS по ГОСТ 2.755-87:
/// верхний контакт с поперечиной ⊥ + малый круг выключателя нагрузки, без расцепителей.
fn svg_ugo_qs(svg: &mut String, x: f64, y_top: f64, col: &str, thick: f64) {
    let y_c = y_top + 6.0;
    let y_h = y_top + 30.0;
    svg.push_str(&format!(
        r##"<line x1="{x:.1}" y1="{y_top:.1}" x2="{x:.1}" y2="{y_c:.1}" stroke="{col}" stroke-width="{thick:.1}"/>
        <line x1="{:.1}" y1="{y_c:.1}" x2="{:.1}" y2="{y_c:.1}" stroke="{col}" stroke-width="1.8"/>
        <circle cx="{x:.1}" cy="{:.1}" r="2.6" fill="#ffffff" stroke="{col}" stroke-width="1.4"/>
        <line x1="{x:.1}" y1="{y_h:.1}" x2="{:.1}" y2="{:.1}" stroke="{col}" stroke-width="{thick:.1}"/>
        <circle cx="{x:.1}" cy="{y_h:.1}" r="2.1" fill="{col}"/>"##,
        x - 5.5, x + 5.5, y_c + 3.0, x - 11.0, y_c + 2.0
    ));
}

/// УГО контактора KM по ГОСТ 2.755-87: полукруглая дуга на верхнем контакте + нож влево.
fn svg_ugo_km(svg: &mut String, x: f64, y_top: f64, col: &str) {
    let y_c = y_top + 5.0;
    let y_h = y_top + 25.0;
    svg.push_str(&format!(
        r##"<line x1="{x:.1}" y1="{y_top:.1}" x2="{x:.1}" y2="{y_c:.1}" stroke="{col}" stroke-width="1.6"/>
        <path d="M {:.1} {:.1} A 4.2 4.2 0 0 1 {:.1} {:.1}" fill="none" stroke="{col}" stroke-width="1.5"/>
        <line x1="{x:.1}" y1="{y_h:.1}" x2="{:.1}" y2="{:.1}" stroke="{col}" stroke-width="1.6"/>
        <circle cx="{x:.1}" cy="{y_h:.1}" r="1.9" fill="{col}"/>"##,
        x - 3.6, y_c - 1.5, x + 1.8, y_c + 4.0,
        x - 9.0, y_c + 2.0
    ));
}

/// УГО теплового реле KK по ГОСТ 2.755-87 (прямоугольный изгиб ⊓ на линии).
fn svg_ugo_kk(svg: &mut String, x: f64, y_top: f64, col: &str) {
    svg.push_str(&format!(
        r##"<polyline points="{x:.1},{y_top:.1} {x:.1},{:.1} {:.1},{:.1} {:.1},{:.1} {x:.1},{:.1} {x:.1},{:.1}" fill="none" stroke="{col}" stroke-width="1.5"/>"##,
        y_top + 3.0, x - 6.0, y_top + 3.0, x - 6.0, y_top + 11.0, y_top + 11.0, y_top + 14.0
    ));
}

/// УГО заземления PE по ГОСТ 2.721-74 (3 убывающих горизонтальных штриха).
fn svg_ugo_gnd(svg: &mut String, x: f64, y_top: f64, col: &str) {
    let y1 = y_top + 9.0;
    svg.push_str(&format!(
        r##"<line x1="{x:.1}" y1="{y_top:.1}" x2="{x:.1}" y2="{y1:.1}" stroke="{col}" stroke-width="1.4"/>
        <line x1="{:.1}" y1="{y1:.1}" x2="{:.1}" y2="{y1:.1}" stroke="{col}" stroke-width="1.6"/>
        <line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{col}" stroke-width="1.4"/>
        <line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{col}" stroke-width="1.2"/>"##,
        x - 7.5, x + 7.5,
        x - 4.8, y1 + 3.2, x + 4.8, y1 + 3.2,
        x - 2.2, y1 + 6.4, x + 2.2, y1 + 6.4
    ));
}

/// Засечка числа проводников по ГОСТ 2.702 (косая черта + цифра 3 / 4 / 5).
fn svg_wire_count(svg: &mut String, x: f64, y: f64, count: u8) {
    svg.push_str(&format!(
        r##"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#0f172a" stroke-width="1.2"/>
        <text x="{:.1}" y="{:.1}" font-size="8.2" font-weight="700" fill="#0f172a">{count}</text>"##,
        x - 4.5, y + 4.5, x + 4.5, y - 4.5,
        x + 6.5, y - 2.0
    ));
}

#[allow(clippy::too_many_arguments)]
fn render_sld_svg(
    title: &str,
    supply_lbl: &str,
    is_3p: bool,
    earthing: &str,
    incomer: &SldIncomer,
    has_meter: bool,
    has_spd: bool,
    feeders: &[SldFeeder],
    p_inst_kw: f64,
    p_calc_kw: f64,
    i_calc_a: f64,
    incomer_cable: &str,
    l_kw: [f64; 3],
    imbalance_pct: f64,
) -> String {
    let n = feeders.len().max(1);
    let hdr_col_w = 152.0_f64;
    let col_w = 114.0_f64;
    let pad_l = 16.0_f64;
    let pad_r = 18.0_f64;
    let table_x0 = pad_l;
    let feeders_x0 = table_x0 + hdr_col_w;
    let table_x1 = feeders_x0 + (n as f64) * col_w;
    let vb_w = (table_x1 + pad_r).max(840.0);
    let bus_y = 204.0_f64;
    let tbl_y0 = 376.0_f64;
    let row_h = [22.0, 26.0, 26.0, 24.0, 22.0, 20.0, 24.0];
    let tbl_h: f64 = row_h.iter().sum();
    let vb_h = tbl_y0 + tbl_h + 44.0;
    let cx = feeders_x0 + ((n as f64) * col_w) / 2.0;

    let mut svg = String::with_capacity(20_480);
    svg.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {vb_w:.0} {vb_h:.0}" width="100%" style="max-height:590px;background:#ffffff;border-radius:8px;font-family:Segoe UI,Arial,sans-serif">
        <defs><pattern id="sgrid" width="20" height="20" patternUnits="userSpaceOnUse"><path d="M 20 0 L 0 0 0 20" fill="none" stroke="#f1f5f9" stroke-width="0.65"/></pattern></defs>
        <rect x="0" y="0" width="{vb_w:.0}" height="{vb_h:.0}" fill="url(#sgrid)"/>
        <rect x="6" y="6" width="{:.0}" height="{:.0}" fill="none" stroke="#334155" stroke-width="1.4"/>"##,
        vb_w - 12.0, vb_h - 12.0
    ));

    // Заголовок схемы по ГОСТ 2.702-2011 / ГОСТ 2.755-87
    svg.push_str(&format!(
        r##"<text x="18" y="25" font-size="13" font-weight="700" fill="#0f172a">Схема электрическая принципиальная однолинейная {t} (ГОСТ 2.702-2011, ГОСТ 2.755-87)</text>
        <text x="18" y="40" font-size="10" fill="#475569">Питание: {supply_lbl} · Система {earthing} · Вводной кабель: {ic} · Pуст={p_inst_kw:.2} кВт · Pр={p_calc_kw:.2} кВт · Iр={i_calc_a:.1} А</text>"##,
        t = xml_esc(title),
        ic = xml_esc(incomer_cable),
    ));

    // Ввод сверху к вводному аппарату QF1 / QS1
    let inc_wires: u8 = match (is_3p, earthing) {
        (true, "TN-C-S") => 4,
        (true, _) => 5,
        (false, _) => 3,
    };
    svg.push_str(&format!(
        r##"<circle cx="{cx:.1}" cy="52" r="3" fill="#0f172a"/>
        <line x1="{cx:.1}" y1="52" x2="{cx:.1}" y2="82" stroke="#0f172a" stroke-width="2.2"/>
        <text x="{:.1}" y="62" font-size="9.5" font-weight="700" fill="#0f172a">Ввод {supply_lbl} ({earthing})</text>"##,
        cx + 14.0
    ));
    svg_wire_count(&mut svg, cx, 68.0, inc_wires);

    // Строгое УГО вводного аппарата (QF с расцепителями ⊓/⊃ ИЛИ QS рубильник с ⊥)
    let is_qs = incomer.tag.starts_with("QS");
    if is_qs {
        svg_ugo_qs(&mut svg, cx, 82.0, "#0f172a", 2.2);
    } else {
        svg_ugo_qf(&mut svg, cx, 82.0, "#0f172a", 2.2, true);
    }
    svg.push_str(&format!(
        r##"<line x1="{cx:.1}" y1="112" x2="{cx:.1}" y2="{bus_y:.1}" stroke="#0f172a" stroke-width="2.2"/>
        <text x="{:.1}" y="94" font-size="11" font-weight="700" fill="#b91c1c">{tag}</text>
        <text x="{:.1}" y="107" font-size="9.2" font-weight="600" fill="#1e293b">{p}P {cr}{cur:.0} А</text>
        <text x="{:.1}" y="118" font-size="8.4" fill="#475569">{sku}</text>"##,
        cx + 12.0, cx + 12.0, cx + 12.0,
        tag = xml_esc(&incomer.tag),
        p = incomer.poles,
        cr = xml_esc(&incomer.curve),
        cur = incomer.cur_a,
        sku = xml_esc(&trunc_chars(&incomer.sku, 22)),
    ));

    // Счётчик электроэнергии WH1 по ГОСТ 2.721 (+ трансформаторы тока TA1 при I >= 100 А!)
    if has_meter {
        let wy = 152.0;
        let wx = cx - 96.0;
        if incomer.cur_a >= 100.0 {
            let ct_n = ((incomer.cur_a / 50.0).ceil() as u32 * 50).max(100);
            svg.push_str(&format!(
                r##"<circle cx="{cx:.1}" cy="{wy:.1}" r="7.5" fill="none" stroke="#0f172a" stroke-width="1.6"/>
                <line x1="{:.1}" y1="{wy:.1}" x2="{:.1}" y2="{wy:.1}" stroke="#0f172a" stroke-width="1.2"/>
                <text x="{:.1}" y="{:.1}" text-anchor="end" font-size="8.5" font-weight="700" fill="#0f172a">TA1 ({ct_n}/5А)</text>"##,
                cx - 7.5, wx + 46.0, cx - 10.0, wy - 10.0
            ));
        } else {
            svg.push_str(&format!(
                r##"<circle cx="{cx:.1}" cy="{wy:.1}" r="2.4" fill="#0f172a"/>
                <line x1="{cx:.1}" y1="{wy:.1}" x2="{:.1}" y2="{wy:.1}" stroke="#334155" stroke-width="1.3" stroke-dasharray="4 2"/>"##,
                wx + 46.0
            ));
        }
        // Прямоугольник счётчика с верхней полосой по ГОСТ 2.721
        svg.push_str(&format!(
            r##"<rect x="{wx:.1}" y="{:.1}" width="46" height="36" fill="#ffffff" stroke="#0f172a" stroke-width="1.6"/>
            <line x1="{wx:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#0f172a" stroke-width="1.2"/>
            <text x="{:.1}" y="{:.1}" text-anchor="middle" font-size="8" font-weight="700" fill="#334155">WH1</text>
            <text x="{:.1}" y="{:.1}" text-anchor="middle" font-size="11.5" font-weight="700" fill="#0f172a">Wh</text>
            <text x="{:.1}" y="{:.1}" text-anchor="middle" font-size="7.8" fill="#64748b">кл. 1.0 ({})</text>"##,
            wy - 18.0,
            wy - 8.0, wx + 46.0, wy - 8.0,
            wx + 23.0, wy - 10.5,
            wx + 23.0, wy + 8.0,
            wx + 23.0, wy + 29.0, if is_3p { "3Ф" } else { "1Ф" }
        ));
    }

    // УЗИП FV1 по ГОСТ Р 51992 / ГОСТ 2.728 (варистор _/ соединённый с шиной PE!)
    if has_spd {
        let fx_s = cx + 114.0;
        let fy_t = 148.0;
        svg.push_str(&format!(
            r##"<circle cx="{cx:.1}" cy="{fy_t:.1}" r="2.5" fill="#0f172a"/>
            <line x1="{cx:.1}" y1="{fy_t:.1}" x2="{fx_s:.1}" y2="{fy_t:.1}" stroke="#0f172a" stroke-width="1.5"/>
            <line x1="{fx_s:.1}" y1="{fy_t:.1}" x2="{fx_s:.1}" y2="158" stroke="#0f172a" stroke-width="1.5"/>
            <rect x="{:.1}" y="158" width="18" height="28" fill="#fefce8" stroke="#854d0e" stroke-width="1.5"/>
            <polyline points="{:.1},182 {:.1},182 {:.1},162" fill="none" stroke="#854d0e" stroke-width="1.5"/>
            <line x1="{fx_s:.1}" y1="186" x2="{fx_s:.1}" y2="{:.1}" stroke="#16a34a" stroke-width="1.6"/>
            <circle cx="{fx_s:.1}" cy="{:.1}" r="2.5" fill="#16a34a"/>
            <text x="{:.1}" y="170" font-size="9.5" font-weight="700" fill="#854d0e">FV1</text>
            <text x="{:.1}" y="181" font-size="8" fill="#64748b">УЗИП II кл.</text>"##,
            fx_s - 9.0,
            fx_s - 6.0, fx_s - 2.0, fx_s + 5.0,
            bus_y + 22.0, bus_y + 22.0,
            fx_s + 13.0, fx_s + 13.0
        ));
    }

    // Главная сборная шина L1-L3 + N + PE + знак заземления ГОСТ 2.721 (+ перемычка PEN при TN-C-S)
    let bus_l = feeders_x0 - 20.0;
    let bus_r = table_x1 - 10.0;
    let bus_n_y = bus_y + 11.0;
    let bus_pe_y = bus_y + 22.0;
    svg.push_str(&format!(
        r##"<line x1="{bus_l:.1}" y1="{bus_y:.1}" x2="{bus_r:.1}" y2="{bus_y:.1}" stroke="#0f172a" stroke-width="3.2"/>
        <text x="{:.1}" y="{:.1}" text-anchor="end" font-size="9.5" font-weight="700" fill="#0f172a">{}</text>
        <line x1="{bus_l:.1}" y1="{bus_n_y:.1}" x2="{bus_r:.1}" y2="{bus_n_y:.1}" stroke="#2563eb" stroke-width="1.6"/>
        <text x="{:.1}" y="{:.1}" text-anchor="end" font-size="9" font-weight="700" fill="#1d4ed8">Шина N</text>
        <line x1="{bus_l:.1}" y1="{bus_pe_y:.1}" x2="{bus_r:.1}" y2="{bus_pe_y:.1}" stroke="#16a34a" stroke-width="1.6" stroke-dasharray="7 3 2 3"/>
        <text x="{:.1}" y="{:.1}" text-anchor="end" font-size="9" font-weight="700" fill="#15803d">Шина PE</text>"##,
        bus_l - 6.0, bus_y + 3.0, if is_3p { "Шина L1,L2,L3" } else { "Шина L" },
        bus_l - 6.0, bus_n_y + 3.0,
        bus_l - 6.0, bus_pe_y + 3.0
    ));
    // Знак заземления ГОСТ 2.721 на шине PE слева
    let gnd_x = bus_l + 10.0;
    svg.push_str(&format!(r##"<circle cx="{gnd_x:.1}" cy="{bus_pe_y:.1}" r="2.2" fill="#16a34a"/>"##));
    svg_ugo_gnd(&mut svg, gnd_x, bus_pe_y, "#15803d");
    // При TN-C-S — перемычка разделения PEN → PE + N!
    if earthing == "TN-C-S" {
        let px_j = bus_l + 24.0;
        svg.push_str(&format!(
            r##"<line x1="{px_j:.1}" y1="{bus_n_y:.1}" x2="{px_j:.1}" y2="{bus_pe_y:.1}" stroke="#0f172a" stroke-width="1.8"/>
            <circle cx="{px_j:.1}" cy="{bus_n_y:.1}" r="2.2" fill="#2563eb"/>
            <circle cx="{px_j:.1}" cy="{bus_pe_y:.1}" r="2.2" fill="#16a34a"/>
            <text x="{:.1}" y="{:.1}" font-size="7.5" font-weight="700" fill="#0f172a">PEN</text>"##,
            px_j + 4.0, bus_pe_y + 11.0
        ));
    }

    // Отходящие фидеры (строгие УГО по ГОСТ 2.755-87 / ГОСТ 2.721-74)
    for (idx, f) in feeders.iter().enumerate() {
        let fx = feeders_x0 + (idx as f64 + 0.5) * col_w;
        let stroke_col = match f.kind.as_str() {
            "rcd" => "#c2410c",
            "vfd" => "#5b21b6",
            "psu" => "#b45309",
            "plc" => "#047857",
            "km" => "#1d4ed8",
            "mccb" => "#991b1b",
            _ => "#0f172a",
        };
        // Отпайка от сборной шины
        svg.push_str(&format!(
            r##"<circle cx="{fx:.1}" cy="{bus_y:.1}" r="2.8" fill="#0f172a"/>
            <line x1="{fx:.1}" y1="{bus_y:.1}" x2="{fx:.1}" y2="246" stroke="#0f172a" stroke-width="1.6"/>"##
        ));

        let line_bot_y: f64;
        match f.kind.as_str() {
            "rcd" => {
                // АВДТ: QF с тепловым/ЭМ расцепителем + ТТНП (тор) + пунктирная связь к ножу
                svg_ugo_qf(&mut svg, fx, 246.0, stroke_col, 1.8, true);
                svg.push_str(&format!(
                    r##"<line x1="{fx:.1}" y1="276" x2="{fx:.1}" y2="296" stroke="{stroke_col}" stroke-width="1.6"/>
                    <ellipse cx="{fx:.1}" cy="288" rx="9.5" ry="4.2" fill="none" stroke="{stroke_col}" stroke-width="1.4"/>
                    <polyline points="{:.1},288 {:.1},288 {:.1},264 {:.1},264" fill="none" stroke="{stroke_col}" stroke-width="1.0" stroke-dasharray="2.5 1.8"/>"##,
                    fx - 9.5, fx - 18.0, fx - 18.0, fx - 5.5
                ));
                line_bot_y = 296.0;
            }
            "km" => {
                // Магнитный пускатель: защитный АВ + контактор KM (дуга ГОСТ) + тепловое реле KK (⊓) + двигатель M 3~
                svg_ugo_qf(&mut svg, fx, 246.0, "#0f172a", 1.5, false);
                svg_ugo_km(&mut svg, fx, 276.0, stroke_col);
                svg_ugo_kk(&mut svg, fx, 301.0, stroke_col);
                svg.push_str(&format!(
                    r##"<line x1="{fx:.1}" y1="315" x2="{fx:.1}" y2="332" stroke="{stroke_col}" stroke-width="1.5"/>
                    <circle cx="{fx:.1}" cy="346" r="14" fill="#eff6ff" stroke="{stroke_col}" stroke-width="1.6"/>
                    <text x="{fx:.1}" y="345" text-anchor="middle" font-size="10.5" font-weight="700" fill="{stroke_col}">M</text>
                    <text x="{fx:.1}" y="355" text-anchor="middle" font-size="7.5" fill="{stroke_col}">{}</text>
                    <text x="{:.1}" y="311" font-size="7.8" font-weight="600" fill="{stroke_col}">KK{}</text>"##,
                    if f.poles >= 3 { "3~" } else { "1~" },
                    fx + 10.0, idx + 1
                ));
                svg_ugo_gnd(&mut svg, fx + 21.0, 346.0, "#15803d");
                svg.push_str(&format!(r##"<line x1="{:.1}" y1="346" x2="{:.1}" y2="346" stroke="#15803d" stroke-width="1.2"/>"##, fx + 14.0, fx + 21.0));
                line_bot_y = 360.0;
            }
            "vfd" => {
                // ПЧ: вводной автомат QF + блок преобразователя ~/f~ + двигатель M 3~ с PE!
                svg_ugo_qf(&mut svg, fx, 246.0, "#0f172a", 1.5, false);
                svg.push_str(&format!(
                    r##"<line x1="{fx:.1}" y1="276" x2="{fx:.1}" y2="286" stroke="{stroke_col}" stroke-width="1.5"/>
                    <rect x="{:.1}" y="286" width="30" height="28" fill="#f5f3ff" stroke="{stroke_col}" stroke-width="1.6"/>
                    <line x1="{:.1}" y1="314" x2="{:.1}" y2="286" stroke="{stroke_col}" stroke-width="1.1"/>
                    <text x="{:.1}" y="298" font-size="8.5" font-weight="700" fill="{stroke_col}">~</text>
                    <text x="{:.1}" y="310" font-size="8" font-weight="700" fill="{stroke_col}">f~</text>
                    <line x1="{fx:.1}" y1="314" x2="{fx:.1}" y2="332" stroke="{stroke_col}" stroke-width="1.5"/>
                    <circle cx="{fx:.1}" cy="346" r="14" fill="#f5f3ff" stroke="{stroke_col}" stroke-width="1.6"/>
                    <text x="{fx:.1}" y="345" text-anchor="middle" font-size="10.5" font-weight="700" fill="{stroke_col}">M</text>
                    <text x="{fx:.1}" y="355" text-anchor="middle" font-size="7.5" fill="{stroke_col}">3~</text>"##,
                    fx - 15.0, fx - 15.0, fx + 15.0, fx - 10.5, fx + 2.0
                ));
                svg_ugo_gnd(&mut svg, fx + 21.0, 346.0, "#15803d");
                svg.push_str(&format!(r##"<line x1="{:.1}" y1="346" x2="{:.1}" y2="346" stroke="#15803d" stroke-width="1.2"/>"##, fx + 14.0, fx + 21.0));
                line_bot_y = 360.0;
            }
            "psu" => {
                // БП: автомат защиты QF + преобразователь ~/= по ГОСТ 2.721
                svg_ugo_qf(&mut svg, fx, 246.0, "#0f172a", 1.5, false);
                svg.push_str(&format!(
                    r##"<line x1="{fx:.1}" y1="276" x2="{fx:.1}" y2="288" stroke="{stroke_col}" stroke-width="1.5"/>
                    <rect x="{:.1}" y="288" width="30" height="28" fill="#fffbeb" stroke="{stroke_col}" stroke-width="1.6"/>
                    <line x1="{:.1}" y1="316" x2="{:.1}" y2="288" stroke="{stroke_col}" stroke-width="1.1"/>
                    <text x="{:.1}" y="300" font-size="8.5" font-weight="700" fill="{stroke_col}">~</text>
                    <text x="{:.1}" y="312" font-size="9" font-weight="700" fill="{stroke_col}">=</text>
                    <text x="{:.1}" y="330" font-size="8" font-weight="700" fill="{stroke_col}">=24 В</text>"##,
                    fx - 15.0, fx - 15.0, fx + 15.0, fx - 10.5, fx + 4.0, fx + 8.0
                ));
                line_bot_y = 316.0;
            }
            "plc" => {
                // ПЛК: функциональный блок A1 по ГОСТ 2.702
                svg.push_str(&format!(
                    r##"<rect x="{:.1}" y="248" width="38" height="32" fill="#ecfdf5" stroke="{stroke_col}" stroke-width="1.6"/>
                    <text x="{fx:.1}" y="263" text-anchor="middle" font-size="9.5" font-weight="700" fill="{stroke_col}">ПЛК</text>
                    <text x="{fx:.1}" y="274" text-anchor="middle" font-size="7.5" fill="#065f46">=24 В</text>"##,
                    fx - 19.0
                ));
                line_bot_y = 280.0;
            }
            _ => {
                // Классический автомат QF (MCB / MCCB) строго по ГОСТ 2.755-87 с ⊓ и ⊃!
                let thk = if f.kind == "mccb" { 2.1 } else { 1.7 };
                svg_ugo_qf(&mut svg, fx, 246.0, stroke_col, thk, true);
                line_bot_y = 276.0;
            }
        }

        // Отходящая линия к клеммнику XT + засечка числа жил кабеля по ГОСТ 2.702
        if line_bot_y < tbl_y0 - 6.0 {
            svg.push_str(&format!(
                r##"<line x1="{fx:.1}" y1="{line_bot_y:.1}" x2="{fx:.1}" y2="{:.1}" stroke="#0f172a" stroke-width="1.5"/>"##,
                tbl_y0
            ));
            if !matches!(f.kind.as_str(), "km" | "vfd" | "plc") {
                let wc: u8 = if f.poles >= 3 { 5 } else { 3 };
                svg_wire_count(&mut svg, fx, (line_bot_y + tbl_y0) / 2.0 - 4.0, wc);
            }
            // Клемма XT на входе в таблицу
            svg.push_str(&format!(
                r##"<circle cx="{fx:.1}" cy="{:.1}" r="2.8" fill="#ffffff" stroke="#0f172a" stroke-width="1.4"/>"##,
                tbl_y0 - 4.0
            ));
        } else {
            svg.push_str(&format!(
                r##"<line x1="{fx:.1}" y1="{line_bot_y:.1}" x2="{fx:.1}" y2="{tbl_y0:.1}" stroke="#0f172a" stroke-width="1.4"/>"##
            ));
        }

        // Позиционное обозначение и фаза справа от УГО (ГОСТ 2.710-81)
        let tx = if matches!(f.kind.as_str(), "vfd" | "psu" | "plc") { fx + 20.0 } else { fx + 10.0 };
        let spec_short = if let Some(lk) = f.leak_ma {
            format!("{}{:.0}А/{lk}мА", f.curve, f.cur_a)
        } else if f.kind == "vfd" {
            format!("{:.1} кВт", f.kw)
        } else if f.kind == "plc" {
            "АСУ ТП".into()
        } else {
            format!("{}{:.0}А", f.curve, f.cur_a)
        };
        svg.push_str(&format!(
            r##"<text x="{tx:.1}" y="258" text-anchor="start" font-size="10" font-weight="700" fill="{stroke_col}">{tag}</text>
            <text x="{tx:.1}" y="270" text-anchor="start" font-size="8.2" font-weight="600" fill="#334155">{sp}</text>
            <text x="{tx:.1}" y="280" text-anchor="start" font-size="7.8" fill="#64748b">{ph}</text>"##,
            tag = xml_esc(&f.tag),
            sp = xml_esc(&spec_short),
            ph = xml_esc(&f.phase),
        ));
    }

    // === ЕДИНАЯ ТАБЛИЦА ДАННЫХ ФИДЕРОВ ПО ГОСТ 2.702 / ГОСТ 21.613 ===
    svg.push_str(&format!(
        r##"<rect x="{table_x0:.1}" y="{tbl_y0:.1}" width="{:.1}" height="{tbl_h:.1}" fill="#ffffff" stroke="#0f172a" stroke-width="1.4"/>
        <rect x="{table_x0:.1}" y="{tbl_y0:.1}" width="{hdr_col_w:.1}" height="{tbl_h:.1}" fill="#f8fafc" stroke="#0f172a" stroke-width="1.1"/>
        <rect x="{table_x0:.1}" y="{tbl_y0:.1}" width="{:.1}" height="{:.1}" fill="#e2e8f0" stroke="#0f172a" stroke-width="1.0"/>"##,
        table_x1 - table_x0, table_x1 - table_x0, row_h[0]
    ));
    let row_labels = [
        "№ группы / Обозначение",
        "Наименование потребителя",
        "Аппарат защиты / уставка",
        "Марка и сечение кабеля",
        "Pу, кВт / Iр, А",
        "Фаза питания",
        "Бренд / артикул",
    ];
    let mut ry_cur = tbl_y0;
    for (ri, &rh) in row_h.iter().enumerate() {
        if ri > 0 {
            svg.push_str(&format!(
                r##"<line x1="{table_x0:.1}" y1="{ry_cur:.1}" x2="{table_x1:.1}" y2="{ry_cur:.1}" stroke="#475569" stroke-width="0.9"/>"##
            ));
        }
        svg.push_str(&format!(
            r##"<text x="{:.1}" y="{:.1}" font-size="8.8" font-weight="700" fill="#0f172a">{}</text>"##,
            table_x0 + 7.0, ry_cur + rh * 0.64, row_labels[ri]
        ));
        ry_cur += rh;
    }

    for (idx, f) in feeders.iter().enumerate() {
        let col_x0 = feeders_x0 + (idx as f64) * col_w;
        let fx = col_x0 + col_w / 2.0;
        svg.push_str(&format!(
            r##"<line x1="{col_x0:.1}" y1="{tbl_y0:.1}" x2="{col_x0:.1}" y2="{:.1}" stroke="#475569" stroke-width="0.9"/>"##,
            tbl_y0 + tbl_h
        ));
        let app_str = if let Some(lk) = f.leak_ma {
            format!("{}P {}{:.0}А / {lk}мА", f.poles, f.curve, f.cur_a)
        } else if f.kind == "vfd" {
            format!("ПЧ {:.1} кВт + QF", f.kw)
        } else if f.kind == "km" {
            format!("QF + KM {:.0}А + KK", f.cur_a)
        } else if f.kind == "psu" {
            "QF + БП =24В".into()
        } else {
            format!("{}P {}{:.0}А", f.poles, f.curve, f.cur_a)
        };
        let vals = [
            format!("Гр.{} · {}", idx + 1, f.tag),
            trunc_chars(&f.role, 16),
            trunc_chars(&app_str, 17),
            trunc_chars(&f.cable, 17),
            format!("{:.2} кВт / {:.1} А", f.kw, f.ir_a),
            f.phase.clone(),
            trunc_chars(&format!("{} {}", f.brand, f.sku), 18),
        ];
        let mut cy_r = tbl_y0;
        for (ri, val) in vals.iter().enumerate() {
            let rh = row_h[ri];
            let fw = if ri == 0 || ri == 4 { "700" } else { "500" };
            let fs = if ri == 6 { 7.6 } else if ri == 0 { 9.0 } else { 8.3 };
            let col = if ri == 0 { "#0f172a" } else if ri == 2 { "#1e40af" } else { "#1e293b" };
            svg.push_str(&format!(
                r##"<text x="{fx:.1}" y="{:.1}" text-anchor="middle" font-size="{fs:.1}" font-weight="{fw}" fill="{col}">{}</text>"##,
                cy_r + rh * 0.64, xml_esc(val)
            ));
            cy_r += rh;
        }
    }

    // Технические примечания внизу схемы (ГОСТ 2.702 / ПУЭ-7)
    let note_y = tbl_y0 + tbl_h + 16.0;
    svg.push_str(&format!(
        r##"<text x="18" y="{note_y:.1}" font-size="8.6" font-weight="600" fill="#334155">Примечания: 1. УГО выполнены по ГОСТ 2.755-87, ГОСТ 2.721-74, ГОСТ 2.710-81. 2. Система заземления: {earthing}, защитные проводники PE подключить к шине PE.</text>
        <text x="18" y="{:.1}" font-size="8.6" fill="#475569">3. Распределение нагрузок по фазам: L1 = {:.2} кВт, L2 = {:.2} кВт, L3 = {:.2} кВт (несимметрия фаз {:.1}% · норма ≤ 15%).</text></svg>"##,
        note_y + 14.0, l_kw[0], l_kw[1], l_kw[2], imbalance_pct
    ));
    svg
}
