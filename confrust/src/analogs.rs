use crate::catalog::Catalog;
use crate::models::{ExportRow, Item};
use crate::wizards::{has_voltage_token, parse_num_before_units};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

const PARALLEL_IMPORT_BRANDS: &[&str] = &["si", "se", "mx", "px", "wg", "wm", "fn", "ab", "rt", "lg", "sg", "om", "ea", "wi"];

pub fn equivalent_cats(cat_id: &str) -> &'static [&'static str] {
    match cat_id {
        "mcb" | "k_din" | "sd_break" | "i_modul" | "tdm_mod" | "wk_mod" | "se_mod" | "ab_mod" | "lg_mod" | "ea_mod" => {
            &["mcb", "k_din", "sd_break", "i_modul", "tdm_mod", "wk_mod", "se_mod", "ab_mod", "lg_mod", "ea_mod"]
        }
        "uzo" | "avdt" | "sd_uzo" => &["uzo", "avdt", "sd_uzo", "tdm_mod", "ab_mod"],
        "mccb" | "acb" | "k_power" | "kn_pwr" | "hy_pwr" => &["mccb", "acb", "k_power", "kn_pwr", "hy_pwr"],
        "km" | "vn" | "k_switch" | "k_ctrl" | "sd_ctrl" | "i_switch" => {
            &["km", "vn", "k_switch", "k_ctrl", "sd_ctrl", "i_switch"]
        }
        "relay" | "sh_rel" | "st_rel" | "fn_rel" | "ra_rel" | "kp_ssr" | "k_rel" | "k_auto" | "z_prot" | "z_relay" | "j_auto" | "nv_rel" | "td_auto" | "om_auto" => {
            &["relay", "sh_rel", "st_rel", "fn_rel", "ra_rel", "kp_ssr", "k_rel", "k_auto", "z_prot", "z_relay", "j_auto", "nv_rel", "td_auto", "om_auto"]
        }
        "cw_term" | "st_term" | "kl_term" | "dg_term" | "mt_term" | "px_term" | "wg_term" | "wm_term" | "o_term" | "dk_wire" => {
            &["cw_term", "st_term", "kl_term", "dg_term", "mt_term", "px_term", "wg_term", "wm_term", "o_term", "dk_wire", "t_gland"]
        }
        "c_lug" | "t_gland" => {
            &["c_lug", "t_gland", "mt_term", "dk_wire", "i_mount", "px_term", "gt_ex"]
        }
        "v_vfd" | "o_drive" | "m_drive" | "iv_drv" | "eh_drv" | "in_drv" | "vs_drv" | "rd_drv" | "si_drv" | "dl_drv" => {
            &["v_vfd", "o_drive", "m_drive", "iv_drv", "eh_drv", "in_drv", "vs_drv", "rd_drv", "si_drv", "dl_drv"]
        }
        "v_mcd" => &["v_mcd"],
        "m_motor" | "l_motor" => &["m_motor", "l_motor"],
        "sl_ups" | "ba_ups" | "im_ups" | "dk_ups" => {
            &["sl_ups", "ba_ups", "im_ups", "dk_ups", "mw_din", "psu"]
        }
        "mw_din" | "mw_psu" | "psu" | "o_comm" | "ar_psu" => {
            &["mw_din", "mw_psu", "psu", "o_comm", "ar_psu", "ba_ups", "im_ups", "sl_ups"]
        }
        "p_cab" | "dk_enc" | "sd_cab" | "enc" | "x_cab" | "rt_cab" | "gt_ex" => {
            &["p_cab", "dk_enc", "sd_cab", "enc", "x_cab", "rt_cab", "gt_ex", "dk_ex", "t_gland"]
        }
        "fn_clim" | "sg_clim" => &["fn_clim", "sg_clim", "rt_cab", "p_acc", "dk_ram"],
        "mx_eth" | "ky_eth" | "qt_eth" => &["mx_eth", "ky_eth", "qt_eth"],
        "mx_com" => &["mx_com", "ky_eth", "qt_eth"],
        "o_plc" | "r_plc" | "b_plc" | "m_plc" | "mz_plc" | "w_plc" | "g_plc" | "si_plc" | "dl_plc" => {
            &["o_plc", "o_pr", "r_plc", "b_plc", "m_plc", "mz_plc", "w_plc", "g_plc", "si_plc", "dl_plc"]
        }
        "o_pr" => &["o_pr", "m_plc", "mz_plc", "si_plc"],
        "o_hmi" | "m_hmi" | "wt_hmi" => &["o_hmi", "m_hmi", "wt_hmi"],
        "o_io" | "r_io" | "b_io" | "w_io" => &["o_io", "r_io", "b_io", "w_io", "si_plc", "mz_plc"],
        "o_sens" | "el_kip" | "pm_kip" | "vz_kip" | "rm_kip" | "rs_kip" | "me_kip" | "em_kip" | "rd_kip" | "wi_kip" | "m_kip" | "tk_sens" | "eh_kip" => {
            &["o_sens", "el_kip", "pm_kip", "vz_kip", "rm_kip", "rs_kip", "me_kip", "em_kip", "rd_kip", "wi_kip", "m_kip", "tk_sens", "eh_kip", "ka_exi", "o_kip"]
        }
        "o_kip" | "ka_exi" => &["o_kip", "ka_exi", "eh_kip", "rs_kip", "el_kip", "pm_kip", "vz_kip", "rm_kip", "me_kip", "em_kip", "rd_kip", "wi_kip", "td_auto", "om_auto"],
        "q_meter" | "mr_meter" | "meas" | "w_meas" => &["q_meter", "mr_meter", "meas", "w_meas"],
        "wk_mech" | "ar_eui" | "se_eui" | "sd_socket" | "i_elec" => {
            &["wk_mech", "ar_eui", "se_eui", "sd_socket", "i_elec"]
        }
        "e_ctl" | "n_ctl" => &["e_ctl", "n_ctl", "mt_term"],
        "surge" | "dk_ground" | "zz_gnd" => &["surge", "st_rel", "dk_ground", "zz_gnd"],
        "c_power" | "i_cable" => &["c_power", "i_cable"],
        "c_ctrl" | "sp_cab" => &["c_ctrl", "sp_cab"],
        "sv_led" | "vt_led" | "i_light" => &["sv_led", "vt_led", "i_light"],
        "u_pipe" | "sd_mount" | "i_mount" => &["u_pipe", "sd_mount", "i_mount", "t_gland"],
        "bl_orion" | "rb_aps" => &["bl_orion", "rb_aps"],
        "rb_skud" | "pc_skud" => &["rb_skud", "pc_skud"],
        _ => &[],
    }
}

fn is_accessory_name(name: &str) -> bool {
    let mut nl = name.to_lowercase();
    for ok in [
        "со встроенным эмс фильтром",
        "со встроенным фильтром",
        "без фильтра",
        "без эмс фильтра",
    ] {
        nl = nl.replace(ok, "");
    }
    [
        "контакт дополн",
        "вспомогат",
        "расцепител",
        "привод электро",
        "рукоятк",
        "заглушк",
        "адаптер",
        "переходн",
        "рамк",
        "кабель ",
        "шина ",
        "разъем ",
        "лиценз",
        "карта памяти",
        "кронштейн",
        "держател",
        "крышк",
    ]
    .iter()
    .any(|w| nl.contains(w))
}

fn parse_ka(s: &str) -> Option<f64> {
    parse_num_before_units(s, &["кА", "kA"]).or_else(|| {
        let cleaned: String = s
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == ',')
            .collect();
        cleaned.replace(',', ".").parse::<f64>().ok()
    })
}

fn detect_coil_v(x: &Item) -> Option<u32> {
    let txt = format!("{} {}", x.attr_str("coil").unwrap_or_default(), x.n);
    if has_voltage_token(&txt, 24) {
        Some(24)
    } else if has_voltage_token(&txt, 230) || has_voltage_token(&txt, 220) {
        Some(230)
    } else if has_voltage_token(&txt, 110) {
        Some(110)
    } else if has_voltage_token(&txt, 400) || has_voltage_token(&txt, 380) {
        Some(400)
    } else {
        None
    }
}

fn detect_psu_v(x: &Item) -> Option<u32> {
    for v in [24u32, 12, 48, 5, 15] {
        if has_voltage_token(&x.n, v) {
            return Some(v);
        }
    }
    None
}

fn detect_psu_w(x: &Item) -> Option<f64> {
    x.attr_f64("watts")
        .or_else(|| parse_num_before_units(&x.n, &["Вт", "W"]))
}

fn is_breaker_like(cat_id: &str) -> bool {
    matches!(
        cat_id,
        "mcb" | "k_din" | "sd_break" | "i_modul" | "tdm_mod" | "wk_mod" | "se_mod" | "ab_mod" | "lg_mod" | "ea_mod" | "uzo" | "avdt" | "sd_uzo"
            | "mccb" | "acb" | "k_power" | "kn_pwr" | "hy_pwr" | "vn" | "k_switch"
    )
}

fn is_rcd_like(cat_id: &str, name: &str) -> bool {
    let nl = name.to_lowercase();
    matches!(cat_id, "uzo" | "avdt" | "sd_uzo") || nl.contains("узо") || nl.contains("авдт") || nl.contains("диф")
}

fn is_psu_like(cat_id: &str) -> bool {
    matches!(cat_id, "mw_din" | "mw_psu" | "psu" | "o_comm" | "ar_psu")
}

fn is_cab_like(cat_id: &str, name: &str) -> bool {
    if cat_id == "gt_ex" {
        let nl = name.to_lowercase();
        return nl.contains("шкаф") || nl.contains("коробк") || nl.contains("корпус");
    }
    matches!(cat_id, "p_cab" | "dk_enc" | "sd_cab" | "enc" | "x_cab" | "rt_cab")
}

fn is_drive_like(cat_id: &str) -> bool {
    matches!(cat_id, "v_vfd" | "v_mcd" | "o_drive" | "m_drive" | "iv_drv" | "eh_drv" | "in_drv" | "vs_drv" | "rd_drv" | "si_drv" | "dl_drv" | "m_motor" | "l_motor")
}

fn is_ups_like(cat_id: &str) -> bool {
    matches!(cat_id, "sl_ups" | "ba_ups" | "im_ups" | "dk_ups")
}

fn is_led_like(cat_id: &str) -> bool {
    matches!(cat_id, "sv_led" | "vt_led" | "i_light")
}

fn is_plc_like(cat_id: &str) -> bool {
    matches!(cat_id, "o_plc" | "o_pr" | "r_plc" | "b_plc" | "m_plc" | "mz_plc" | "w_plc" | "g_plc" | "si_plc" | "dl_plc")
}

fn is_lug_or_gland_cat(cat_id: &str, name: &str) -> bool {
    if matches!(cat_id, "c_lug" | "t_gland") {
        return true;
    }
    let nl = name.to_lowercase();
    nl.contains("кабельный ввод") || nl.contains("сальник") || nl.contains("ншви") || nl.contains("тмл") || nl.contains("гмл") || nl.contains("термоусадоч")
}

fn detect_ups_w(x: &Item) -> Option<f64> {
    x.attr_f64("watts")
        .or_else(|| x.attr_f64("pw"))
        .or_else(|| x.attr_f64("kva").map(|k| k * 850.0))
        .or_else(|| parse_num_before_units(&x.n, &["Вт", "W"]))
        .or_else(|| parse_num_before_units(&x.n, &["кВт", "kW"]).map(|k| k * 1000.0))
        .or_else(|| parse_num_before_units(&x.n, &["ВА", "VA"]).map(|va| va * 0.85))
        .or_else(|| parse_num_before_units(&x.n, &["кВА", "kVA"]).map(|kva| kva * 850.0))
}

fn ups_kind(x: &Item) -> &'static str {
    let nl = x.n.to_lowercase();
    let grp = x.attr_str("group").unwrap_or_default().to_lowercase();
    if nl.contains("батарейный модуль") || grp.contains("батарей") {
        "bat"
    } else if nl.contains("стабилизатор") || nl.contains("инстаб") || grp.contains("стабилизатор") {
        "stab"
    } else if nl.contains("12в dc") || nl.contains("24в dc") || nl.contains("=12в") || nl.contains("=24в") || x.attr_str("pwr").unwrap_or_default().contains("DC") {
        "dc_ups"
    } else if nl.contains("ибп") || nl.contains("ups") || grp.contains("ибп") {
        "ac_ups"
    } else {
        "other"
    }
}

fn lug_gland_kind(x: &Item) -> &'static str {
    let nl = x.n.to_lowercase();
    let grp = x.attr_str("group").unwrap_or_default().to_lowercase();
    if nl.contains("кабельный ввод") || nl.contains("сальник") || grp.contains("ввод") {
        "gland"
    } else if nl.contains("ншви") || grp.contains("ншви") {
        "nshvi"
    } else if nl.contains("тмл") || grp.contains("тмл") {
        "tml"
    } else if nl.contains("гмл") || nl.contains("гильза") {
        "gml"
    } else if nl.contains("термоусадоч") || nl.contains("тут") {
        "tut"
    } else if nl.contains("din-рейк") {
        "din"
    } else if nl.contains("шина ") || nl.contains("шни") {
        "busbar"
    } else {
        "other"
    }
}

fn is_term_cat(cat_id: &str) -> bool {
    matches!(cat_id, "cw_term" | "st_term" | "kl_term" | "dg_term" | "mt_term" | "px_term" | "wg_term" | "wm_term" | "o_term" | "dk_wire")
}

fn term_func(x: &Item) -> &'static str {
    let g = x.attr_str("group").unwrap_or_default().to_lowercase();
    let nl = x.n.to_lowercase();
    if g.contains("крыш") || nl.contains("торцевая крышка") || nl.contains("торцевая заглушка") || nl.contains("концевая крышка") {
        "endplate"
    } else if g.contains("стопор") || nl.contains("концевой стопор") || nl.contains("концевой фиксатор") {
        "endstop"
    } else if g.contains("перемыч") || nl.contains("перемычка") {
        "jumper"
    } else if g.contains("маркир") || nl.contains("маркиров") {
        "marker"
    } else if g.contains("ввод") || nl.contains("сальник") {
        "gland"
    } else if g.contains("кнопк") || nl.contains("кнопка") {
        "button"
    } else if g.contains("заземл") || nl.contains("заземлен") || nl.contains("земля") || nl.contains(" pe ") || x.s.ends_with("PE") {
        "pe"
    } else if g.contains("предохр") || nl.contains("предохранител") {
        "fuse"
    } else if g.contains("размык") || nl.contains("размыкател") || nl.contains("размыкаем") || nl.contains("измерит") {
        "disc"
    } else if g.contains("двухуровн") || nl.contains("двухуровн") || nl.contains("2-уровн") {
        "2lvl"
    } else if nl.contains("клемма") {
        "feed"
    } else {
        "other"
    }
}

fn term_tech(x: &Item) -> &'static str {
    let m = x.attr_str("mount").unwrap_or_default().to_lowercase();
    let nl = x.n.to_lowercase();
    if m.contains("push") || nl.contains("push-in") {
        "Push-in"
    } else if m.contains("пружин") || nl.contains("пружин") {
        "Пружинный"
    } else {
        "Винтовой"
    }
}

fn term_cs(x: &Item) -> Option<f64> {
    x.attr_f64("cs").or_else(|| parse_num_before_units(&x.n, &["мм²", "мм2", "mm2"]))
}

fn term_color(x: &Item) -> &'static str {
    let c = x.attr_str("color").unwrap_or_default().to_lowercase();
    let nl = x.n.to_lowercase();
    if c.contains("сини") || nl.contains("синяя") || nl.contains("синий") {
        "Синий"
    } else if c.contains("жёлт") || c.contains("желт") || nl.contains("ж/з") {
        "Жёлто-зелёный"
    } else if c.contains("красн") || nl.contains("красная") || nl.contains("красный") {
        "Красный"
    } else {
        "Серый"
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct AnalogHit {
    pub item: Item,
    pub score: u8,
    pub matched: Vec<String>,
    pub diffs: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_delta_pct: Option<f64>,
}

pub fn find_item_analogs(
    cat: &Catalog,
    brand: &str,
    sku: &str,
    target_brand: Option<&str>,
    limit: usize,
) -> Vec<AnalogHit> {
    let Some(src) = cat.find_bs(brand, sku) else {
        return Vec::new();
    };
    let src_is_acc = is_accessory_name(&src.n);
    let src_is_brk = is_breaker_like(&src.c);
    let src_is_rcd = is_rcd_like(&src.c, &src.n);
    let src_is_psu = is_psu_like(&src.c);
    let src_is_ups = is_ups_like(&src.c);
    let src_ups_kind = if src_is_ups { ups_kind(src) } else { "" };
    let src_ups_w = if src_is_ups { detect_ups_w(src) } else { None };
    let src_is_cab = is_cab_like(&src.c, &src.n);
    let src_is_drv = is_drive_like(&src.c);
    let src_is_led = is_led_like(&src.c);
    let src_is_plc = is_plc_like(&src.c);
    let src_is_lg = is_lug_or_gland_cat(&src.c, &src.n);
    let src_lg_kind = if src_is_lg { lug_gland_kind(src) } else { "" };
    let src_is_term = is_term_cat(&src.c) && !src_is_lg;
    let src_t_fn = if src_is_term { term_func(src) } else { "" };
    let src_t_cs = if src_is_term { term_cs(src) } else { None };
    let src_t_tech = if src_is_term { term_tech(src) } else { "" };
    let src_t_col = if src_is_term { term_color(src) } else { "" };
    let src_is_ssr = src.n.to_lowercase().contains("твердотельн") || src.c == "kp_ssr";

    let src_poles = src.attr_str("poles");
    let src_cur = src.attr_f64("cur");
    let src_curve = src.attr_str("curve");
    let src_leak = src.attr_f64("leak");
    let src_kw = src.attr_f64("kw");
    let src_phs = src.attr_str("phs");
    let src_ip = src.attr_str("ip");
    let src_icu = src.attr_str("icu").and_then(|s| parse_ka(&s));
    let src_coil = if matches!(src.c.as_str(), "km" | "relay" | "sh_rel" | "k_rel") {
        detect_coil_v(src)
    } else {
        None
    };
    let src_psu_v = if src_is_psu { detect_psu_v(src) } else { None };
    let src_psu_w = if src_is_psu { detect_psu_w(src) } else { None };
    let src_h = src.attr_f64("h");
    let src_w = src.attr_f64("w");
    let src_d = src.attr_f64("d");

    let cats_vec: Vec<&str> = {
        let eq = equivalent_cats(&src.c);
        if eq.is_empty() {
            vec![src.c.as_str()]
        } else {
            eq.to_vec()
        }
    };

    let want_mode = target_brand.unwrap_or("");
    let rf_only = want_mode == "rf_domestic";
    let specific_brand = !want_mode.is_empty() && want_mode != "best_priced" && !rf_only;
    let must_priced = want_mode == "best_priced";

    let mut out: Vec<AnalogHit> = Vec::new();
    for c_id in cats_vec {
        for &idx in cat.cat_slice(c_id) {
            let cand = &cat.items[idx];
            if cand.b == src.b && (!specific_brand || want_mode != src.b) {
                continue;
            }
            if specific_brand && cand.b != want_mode {
                continue;
            }
            if rf_only && PARALLEL_IMPORT_BRANDS.contains(&cand.b.as_str()) {
                continue;
            }
            if must_priced && cand.p.is_none() {
                continue;
            }
            if cand.s == src.s && cand.b == src.b {
                continue;
            }
            if cand
                .st
                .as_deref()
                .unwrap_or("")
                .to_lowercase()
                .contains("снят")
            {
                continue;
            }
            if !src_is_term && !src_is_lg && !src_is_acc && is_accessory_name(&cand.n) {
                continue;
            }
            if src_is_term {
                if !is_term_cat(&cand.c) {
                    continue;
                }
                let cf = term_func(cand);
                if cf != src_t_fn || cf == "other" {
                    continue;
                }
            }
            if src_is_rcd != is_rcd_like(&cand.c, &cand.n) && (src_is_brk || src_is_rcd) {
                continue;
            }

            let mut score: i32 = 20; // базовый балл за ту же функциональную группу
            let mut matched = Vec::new();
            let mut diffs = Vec::new();

            // Полюса
            if let (Some(sp), Some(cp)) = (&src_poles, cand.attr_str("poles")) {
                if sp == &cp {
                    score += 24;
                    matched.push(format!("{cp}"));
                } else if src_is_brk || src_is_rcd {
                    continue;
                } else {
                    diffs.push(format!("полюса {sp} → {cp}"));
                }
            }

            // Ток номинальный
            if let (Some(sc), Some(cc)) = (src_cur, cand.attr_f64("cur")) {
                if (cc - sc).abs() < 0.01 {
                    score += 28;
                    matched.push(format!("{cc} А"));
                } else if cc >= sc * 0.95 && cc <= sc * 1.25 {
                    score += 20;
                    diffs.push(format!("ток {sc} → {cc} А"));
                } else if cc < sc * 0.95 || cc > sc * 1.40 {
                    continue;
                } else {
                    score += 8;
                    diffs.push(format!("ток {sc} → {cc} А"));
                }
            }

            // Характеристика расцепления B/C/D
            if let (Some(scrv), Some(ccrv)) = (&src_curve, cand.attr_str("curve")) {
                if scrv == &ccrv {
                    score += 12;
                    matched.push(format!("кривая {ccrv}"));
                } else {
                    score -= 6;
                    diffs.push(format!("кривая {scrv} → {ccrv}"));
                }
            }

            // Ток утечки (УЗО / АВДТ)
            if let (Some(sl), Some(cl)) = (src_leak, cand.attr_f64("leak")) {
                if (cl - sl).abs() < 0.5 {
                    score += 18;
                    matched.push(format!("{cl:.0} мА"));
                } else if src_is_rcd {
                    continue;
                }
            }

            // Мощность двигателя / ПЧ
            if let (Some(skw), Some(ckw)) = (src_kw, cand.attr_f64("kw")) {
                if (ckw - skw).abs() < 0.05 {
                    score += 34;
                    matched.push(format!("{ckw} кВт"));
                } else if ckw >= skw * 0.97 && ckw <= skw * 1.25 {
                    score += 28;
                    diffs.push(format!("мощность {skw} → {ckw} кВт"));
                } else if src_is_drv {
                    continue;
                }
            }

            // Сеть питания
            if let (Some(sph), Some(cph)) = (&src_phs, cand.attr_str("phs")) {
                if sph == &cph {
                    score += 16;
                    matched.push(cph);
                } else if src_is_drv {
                    continue;
                }
            }

            // Шкафы / корпуса (В×Ш×Г)
            if src_is_cab {
                if let (Some(sh), Some(sw), Some(sd), Some(ch), Some(cw), Some(cd)) = (
                    src_h,
                    src_w,
                    src_d,
                    cand.attr_f64("h"),
                    cand.attr_f64("w"),
                    cand.attr_f64("d"),
                ) {
                    let exact = (ch - sh).abs() <= 10.0 && (cw - sw).abs() <= 10.0 && (cd - sd).abs() <= 10.0;
                    let close = ch >= sh * 0.95
                        && ch <= sh * 1.25
                        && cw >= sw * 0.95
                        && cw <= sw * 1.25
                        && cd >= sd * 0.95
                        && cd <= sd * 1.25;
                    if exact {
                        score += 36;
                        matched.push(format!("{ch:.0}×{cw:.0}×{cd:.0} мм"));
                    } else if close {
                        score += 26;
                        diffs.push(format!("габ. {sh:.0}×{sw:.0}×{sd:.0} → {ch:.0}×{cw:.0}×{cd:.0}"));
                    } else {
                        continue;
                    }
                } else {
                    continue;
                }
            }

            // IP
            if let (Some(sip), Some(cip)) = (&src_ip, cand.attr_str("ip")) {
                if sip == &cip {
                    score += 10;
                    matched.push(cip);
                } else {
                    diffs.push(format!("IP {sip} → {cip}"));
                }
            }

            // Отключающая способность Icu
            if let (Some(sicu), Some(cicu)) = (src_icu, cand.attr_str("icu").and_then(|s| parse_ka(&s))) {
                if cicu >= sicu {
                    score += 10;
                    matched.push(format!("{cicu:.0} кА"));
                } else if cicu >= sicu * 0.65 {
                    score += 4;
                    diffs.push(format!("Icu {sicu:.0} → {cicu:.0} кА"));
                }
            }

            // Напряжение катушки
            if let Some(scv) = src_coil {
                if let Some(ccv) = detect_coil_v(cand) {
                    if scv == ccv {
                        score += 16;
                        matched.push(format!("катушка {ccv} В"));
                    } else {
                        score -= 10;
                        diffs.push(format!("катушка {scv} → {ccv} В"));
                    }
                }
            }

            // Блоки питания (обязательное совпадение Uвых и мощность >= 1.0x..1.6x)
            if src_is_psu {
                if let Some(sv) = src_psu_v {
                    if detect_psu_v(cand) != Some(sv) {
                        continue;
                    }
                    score += 18;
                    matched.push(format!("{sv} В"));
                }
                if let (Some(sw), Some(cw)) = (src_psu_w, detect_psu_w(cand)) {
                    if cw < sw * 0.95 || cw > sw * 1.65 {
                        continue;
                    }
                    if (cw - sw).abs() <= 5.0 {
                        score += 32;
                        matched.push(format!("{cw:.0} Вт"));
                    } else {
                        score += 24;
                        diffs.push(format!("мощность {sw:.0} → {cw:.0} Вт"));
                    }
                }
                let is_din = |x: &Item| {
                    let nl = x.n.to_lowercase();
                    matches!(x.c.as_str(), "mw_din" | "o_comm")
                        || nl.contains("din")
                        || nl.contains("дин-рейк")
                };
                if is_din(src) {
                    if is_din(cand) {
                        score += 14;
                        matched.push("DIN".into());
                    } else {
                        score -= 10;
                        diffs.push("корпус не DIN".into());
                    }
                }
            }

            // Сетевые коммутаторы и шлюзы
            if matches!(src.c.as_str(), "mx_eth" | "ky_eth" | "qt_eth" | "mx_com") {
                let sn = src.n.to_lowercase();
                let cn = cand.n.to_lowercase();
                if sn.contains("sfp") && cn.contains("sfp") && !sn.contains("коммутатор") {
                    score += 28;
                    matched.push("SFP".into());
                } else if sn.contains("коммутатор") && cn.contains("коммутатор") {
                    score += 28;
                    matched.push("Коммутатор".into());
                } else if (sn.contains("mgate") || sn.contains("шлюз") || sn.contains("nport"))
                    && (cn.contains("mgate") || cn.contains("шлюз") || cn.contains("nport") || cn.contains("kps"))
                {
                    score += 28;
                    matched.push("COM→Eth".into());
                } else {
                    continue;
                }
            }

            // Клеммные блоки и их аксессуары
            if src_is_term {
                if let Some(scs) = src_t_cs {
                    if let Some(ccs) = term_cs(cand) {
                        if (ccs - scs).abs() < 0.25 {
                            score += 34;
                            matched.push(format!("{ccs} мм²"));
                        } else if ccs > scs && ccs <= scs * 1.65 {
                            score += 22;
                            diffs.push(format!("сечение {scs} → {ccs} мм²"));
                        } else {
                            continue;
                        }
                    } else if matches!(src_t_fn, "feed" | "pe" | "2lvl" | "fuse" | "disc") {
                        continue;
                    }
                }
                if matches!(src_t_fn, "feed" | "pe" | "2lvl" | "fuse" | "disc") {
                    let ct = term_tech(cand);
                    if ct == src_t_tech {
                        score += 18;
                        matched.push(ct.to_string());
                    } else {
                        score -= 6;
                        diffs.push(format!("зажим {src_t_tech} → {ct}"));
                    }
                    let cc = term_color(cand);
                    if cc == src_t_col {
                        score += 10;
                        matched.push(cc.to_string());
                    } else if src_t_fn != "pe" {
                        diffs.push(format!("цвет {src_t_col} → {cc}"));
                    }
                } else {
                    score += 32;
                    matched.push(src_t_fn.to_string());
                }
            }

            // Твердотельные реле ТТР
            if src_is_ssr && (src.n.to_lowercase().contains("твердотельн") || cand.n.to_lowercase().contains("твердотельн")) {
                let s3 = src.n.to_lowercase().contains("3ф");
                let c3 = cand.n.to_lowercase().contains("3ф");
                if s3 != c3 {
                    continue;
                }
                score += 16;
                matched.push(if c3 { "3Ф ТТР".into() } else { "1Ф ТТР".into() });
            }

            // ИБП и стабилизаторы напряжения (ГК Штиль ↔ Бастион SKAT ↔ ИМПУЛЬС)
            if src_is_ups {
                let ck = ups_kind(cand);
                if src_ups_kind == "bat" {
                    if ck != "bat" { continue; }
                    score += 36;
                    matched.push("Батарейный модуль".into());
                } else if src_ups_kind == "dc_ups" {
                    if ck != "dc_ups" && !is_psu_like(&cand.c) { continue; }
                    if let Some(sv) = detect_psu_v(src) {
                        if detect_psu_v(cand) != Some(sv) { continue; }
                        score += 22;
                        matched.push(format!("{sv} В DC"));
                    }
                    score += 24;
                    matched.push("ИБП / БП DC".into());
                } else if src_ups_kind == "ac_ups" || src_ups_kind == "stab" {
                    if ck != "ac_ups" && ck != "stab" { continue; }
                    if ck == src_ups_kind {
                        score += 26;
                        matched.push(if ck == "stab" { "Стабилизатор".into() } else { "ИБП ~220/380В".into() });
                    } else {
                        score += 14;
                        diffs.push(if ck == "stab" { "ИБП → стабилизатор".into() } else { "стабилизатор → ИБП".into() });
                    }
                    if let (Some(sw), Some(cw)) = (src_ups_w, detect_ups_w(cand)) {
                        if cw < sw * 0.75 || cw > sw * 1.85 { continue; }
                        if (cw - sw).abs() <= sw * 0.2 {
                            score += 30;
                            matched.push(format!("{cw:.0} Вт"));
                        } else {
                            score += 20;
                            diffs.push(format!("мощность {sw:.0} → {cw:.0} Вт"));
                        }
                    }
                    let s3 = src.n.contains("3Ф") || src.attr_str("phs").as_deref() == Some("3Ф 380В");
                    let c3 = cand.n.contains("3Ф") || cand.attr_str("phs").as_deref() == Some("3Ф 380В");
                    if s3 != c3 { continue; }
                    score += 10;
                    matched.push(if c3 { "3Ф 380В".into() } else { "1Ф 220В".into() });
                }
            }

            // ПЛК и контроллеры АСУ ТП / HVAC (ONI ↔ Siemens ↔ ОВЕН ↔ МЗТА)
            if src_is_plc {
                let sn = src.n.to_lowercase();
                let cn = cand.n.to_lowercase();
                let is_ctrl = |nl: &str, c: &str| {
                    !nl.contains("модуль расширен") && !nl.contains("пульт") && !nl.contains("датчик")
                        && !nl.contains("кабель") && !nl.contains("панель")
                        && (nl.contains("плк") || nl.contains("cpu") || nl.contains("цпу") || nl.contains("контроллер") || nl.contains("реле") || c == "o_pr")
                };
                if is_ctrl(&sn, &src.c) {
                    if !is_ctrl(&cn, &cand.c) { continue; }
                    score += 30;
                    matched.push("ПЛК / Контроллер".into());
                    let s_eth = sn.contains("eth") || sn.contains("profinet") || src.attr_str("bus").unwrap_or_default().to_lowercase().contains("eth");
                    let c_eth = cn.contains("eth") || cn.contains("profinet") || cand.attr_str("bus").unwrap_or_default().to_lowercase().contains("eth");
                    if s_eth && c_eth {
                        score += 14;
                        matched.push("Ethernet".into());
                    }
                    let s_mb = sn.contains("modbus") || sn.contains("rs-485") || src.attr_str("bus").unwrap_or_default().to_lowercase().contains("485");
                    let c_mb = cn.contains("modbus") || cn.contains("rs-485") || cand.attr_str("bus").unwrap_or_default().to_lowercase().contains("485");
                    if s_mb && c_mb {
                        score += 10;
                        matched.push("RS-485 / Modbus".into());
                    }
                    let s24 = sn.contains("24в") || sn.contains("24v") || src.attr_str("pwr").unwrap_or_default().contains("24");
                    let c24 = cn.contains("24в") || cn.contains("24v") || cand.attr_str("pwr").unwrap_or_default().contains("24");
                    if s24 == c24 {
                        score += 8;
                        matched.push(if c24 { "=24 В DC".into() } else { "~230 В AC".into() });
                    }
                }
            }

            // LED-светильники (VARTON ↔ Световые Технологии ↔ IEK)
            if src_is_led {
                let sn = src.n.to_lowercase();
                let cn = cand.n.to_lowercase();
                let led_kind = |nl: &str| -> &'static str {
                    if nl.contains("взрывозащищ") || nl.contains(" ex") || nl.contains("ex ") { "ex" }
                    else if nl.contains("армстронг") || nl.contains("595×595") || nl.contains("595x595") || nl.contains("офисн") { "office" }
                    else if nl.contains("уличн") || nl.contains("консольн") || nl.contains("магистрал") { "street" }
                    else { "ind" }
                };
                let sk = led_kind(&sn);
                let ck = led_kind(&cn);
                if sk != ck { continue; }
                score += 28;
                matched.push(match sk {
                    "ex" => "Взрывозащищённый Ex".into(),
                    "office" => "Офисный 595×595".into(),
                    "street" => "Уличный консольный".into(),
                    _ => "Промышленный LED".into(),
                });
                if let (Some(sw), Some(cw)) = (
                    src.attr_f64("watts").or_else(|| parse_num_before_units(&src.n, &["Вт", "W"])),
                    cand.attr_f64("watts").or_else(|| parse_num_before_units(&cand.n, &["Вт", "W"])),
                ) {
                    if cw < sw * 0.65 || cw > sw * 1.55 { continue; }
                    if (cw - sw).abs() <= sw * 0.2 {
                        score += 26;
                        matched.push(format!("{cw:.0} Вт"));
                    } else {
                        score += 16;
                        diffs.push(format!("мощность {sw:.0} → {cw:.0} Вт"));
                    }
                }
                if (sn.contains("5000к") || sn.contains("5000k")) && (cn.contains("5000к") || cn.contains("5000k")) {
                    score += 6;
                    matched.push("5000K".into());
                } else if (sn.contains("4000к") || sn.contains("4000k")) && (cn.contains("4000к") || cn.contains("4000k")) {
                    score += 6;
                    matched.push("4000K".into());
                }
                if sn.contains("1200") && cn.contains("1200") {
                    score += 6;
                    matched.push("1200 мм".into());
                }
            }

            // Наконечники, гильзы, кабельные вводы PG/MG, термоусадка (КВТ ↔ MEYERTEC / IEK / DKC / ГОРЭЛТЕХ)
            if src_is_lg && src_lg_kind != "other" {
                let ck = lug_gland_kind(cand);
                if ck != src_lg_kind { continue; }
                score += 32;
                matched.push(match ck {
                    "gland" => "Кабельный ввод".into(),
                    "nshvi" => "Наконечник НШВИ".into(),
                    "tml" => "Наконечник ТМЛ".into(),
                    "gml" => "Гильза ГМЛ".into(),
                    "tut" => "Термоусадка ТУТ".into(),
                    "din" => "DIN-рейка".into(),
                    "busbar" => "Шина N/PE".into(),
                    _ => "Монтаж".into(),
                });
                if matches!(ck, "nshvi" | "tml" | "gml") {
                    if let (Some(scs), Some(ccs)) = (term_cs(src), term_cs(cand)) {
                        if (ccs - scs).abs() < 0.3 {
                            score += 32;
                            matched.push(format!("{ccs} мм²"));
                        } else {
                            continue;
                        }
                    }
                } else if ck == "gland" {
                    let s_sz = ["m16", "m20", "m25", "m32", "mg16", "mg20", "mg25", "mg32", "pg9", "pg13", "pg16", "pg21"]
                        .iter()
                        .find(|&&k| src.s.to_lowercase().contains(k) || src.n.to_lowercase().contains(k));
                    let c_sz = ["m16", "m20", "m25", "m32", "mg16", "mg20", "mg25", "mg32", "pg9", "pg13", "pg16", "pg21"]
                        .iter()
                        .find(|&&k| cand.s.to_lowercase().contains(k) || cand.n.to_lowercase().contains(k));
                    if let (Some(ss), Some(csz)) = (s_sz, c_sz) {
                        let snorm = ss.trim_start_matches('m').trim_start_matches('g');
                        let cnorm = csz.trim_start_matches('m').trim_start_matches('g');
                        if snorm == cnorm {
                            score += 24;
                            matched.push(csz.to_uppercase());
                        }
                    }
                }
            }

            // Датчики и приборы КИПиА (давление, температура, расход, тепловычислители, манометры, барьеры Exi, уровень, индуктивные)
            if matches!(src.c.as_str(), "o_sens" | "el_kip" | "pm_kip" | "vz_kip" | "rm_kip" | "rs_kip" | "me_kip" | "em_kip" | "rd_kip" | "wi_kip" | "m_kip" | "tk_sens" | "eh_kip" | "ka_exi" | "o_kip") {
                let sn = src.n.to_lowercase();
                let cn = cand.n.to_lowercase();
                let kip_kind = |nl: &str| -> &'static str {
                    if (nl.contains("давлен") && nl.contains("реле")) || nl.contains("рд-2") || nl.contains("рд-016") || nl.contains("kpi ") { "press_sw" }
                    else if nl.contains("давлен") || nl.contains("mbs") || nl.contains("пд100") || nl.contains("аир-") || nl.contains("ддм-") || nl.contains("метран-75") || nl.contains("метран-150") || nl.contains("эмис-бар") { "press" }
                    else if nl.contains("термоманометр") || nl.contains("манометр") || nl.contains("232.50") || nl.contains("тм-510") || nl.contains("тм-520") || nl.contains("тм-610") { "mano" }
                    else if nl.contains("тепловычислител") || nl.contains("тсрв") { "heat_meter" }
                    else if nl.contains("расходомер") || nl.contains("ротаметр") || nl.contains("эрсв") || nl.contains("урсв") || nl.contains("эм профи") || nl.contains("эм-профи") { "flow" }
                    else if nl.contains("барьер") || nl.contains("искрозащит") || nl.contains("бриз") { "exi" }
                    else if nl.contains("температур") || nl.contains("термопреобр") || nl.contains("термометр") || nl.contains("pt100") || nl.contains("тсп") || nl.contains("тха") || nl.contains("дтс") || nl.contains("бт-51") { "temp" }
                    else if nl.contains("уровн") || nl.contains("су-01") || nl.contains("сду-") { "level" }
                    else if nl.contains("регистратор") || nl.contains("рмт ") { "rec" }
                    else if nl.contains("индуктив") || nl.contains("namur") || nl.contains("емкост") || nl.contains("бесконтакт") { "prox" }
                    else { "other" }
                };
                let sk = kip_kind(&sn);
                let ck = kip_kind(&cn);
                if sk != "other" {
                    if sk != ck {
                        continue;
                    }
                    score += 34;
                    let lbl = match sk {
                        "press" => "Датчик давления",
                        "press_sw" => "Реле давления",
                        "mano" => "Манометр",
                        "heat_meter" => "Тепловычислитель",
                        "flow" => "Расходомер",
                        "exi" => "Барьер Exi",
                        "temp" => "Датчик температуры",
                        "level" => "Сигнализатор уровня",
                        "rec" => "Регистратор",
                        "prox" => "Бесконтактный датчик",
                        _ => "КИПиА",
                    };
                    matched.push(lbl.into());
                }
                let s_420 = sn.contains("4–20") || sn.contains("4-20") || src.attr_str("bus").unwrap_or_default().contains("4-20");
                let c_420 = cn.contains("4–20") || cn.contains("4-20") || cand.attr_str("bus").unwrap_or_default().contains("4-20");
                if s_420 && c_420 {
                    score += 18;
                    matched.push("4–20 мА".into());
                }
                if (sn.contains("hart") || src.attr_str("bus").unwrap_or_default().contains("HART"))
                    && (cn.contains("hart") || cand.attr_str("bus").unwrap_or_default().contains("HART"))
                {
                    score += 10;
                    matched.push("HART".into());
                }
                if let (Some(sdn), Some(cdn)) = (src.attr_str("dn"), cand.attr_str("dn")) {
                    if sdn == cdn {
                        score += 14;
                        matched.push(cdn);
                    }
                }
            }

            // Бонус за наличие цены (при прочих равных)
            if cand.p.is_some() {
                score += 4;
            }
            let clamped = score.clamp(0, 100) as u8;
            if clamped < 45 {
                continue;
            }
            let price_delta_pct = match (src.p, cand.p) {
                (Some(sp), Some(cp)) if sp > 0.0 => Some((((cp - sp) / sp) * 1000.0).round() / 10.0),
                _ => None,
            };
            out.push(AnalogHit {
                item: cand.clone(),
                score: clamped,
                matched,
                diffs,
                price_delta_pct,
            });
        }
    }

    out.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| a.item.p.is_none().cmp(&b.item.p.is_none()))
            .then_with(|| a.item.p.unwrap_or(1e12).total_cmp(&b.item.p.unwrap_or(1e12)))
    });
    // Дедуп по (бренд, артикул) и лимит
    let mut seen = std::collections::HashSet::new();
    let mut dedup = Vec::new();
    for hit in out {
        if seen.insert((hit.item.b.clone(), hit.item.s.clone())) {
            dedup.push(hit);
            if dedup.len() >= limit.max(1) {
                break;
            }
        }
    }
    dedup
}

#[derive(Debug, Deserialize)]
pub struct MigrateBomReq {
    #[serde(default)]
    pub rows: Vec<ExportRow>,
    #[serde(default = "d_best")]
    pub target_brand: String,
    #[serde(default = "d_true")]
    pub only_priced: bool,
}
fn d_best() -> String {
    "best_priced".into()
}
fn d_true() -> bool {
    true
}

#[derive(Debug, Serialize)]
pub struct MigrateBomRow {
    pub idx: usize,
    pub src_b: String,
    pub src_s: String,
    pub src_n: String,
    pub qty: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub src_p: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub best: Option<AnalogHit>,
    pub alts: Vec<AnalogHit>,
}

#[derive(Debug, Serialize)]
pub struct MigrateBomResp {
    pub rows: Vec<MigrateBomRow>,
    pub old_total: f64,
    pub new_total: f64,
    pub replaced_count: usize,
}

pub fn migrate_bom(cat: &Catalog, req: &MigrateBomReq) -> MigrateBomResp {
    let mut rows = Vec::with_capacity(req.rows.len());
    let mut old_total = 0.0;
    let mut new_total = 0.0;
    let mut replaced_count = 0usize;

    for (idx, r) in req.rows.iter().enumerate() {
        let src_p = r.p.or_else(|| cat.find_bs(&r.b, &r.s).and_then(|x| x.p));
        if let Some(p) = src_p {
            old_total += p * r.q;
        }
        let mut alts = find_item_analogs(cat, &r.b, &r.s, Some(&req.target_brand), 5);
        if req.only_priced {
            alts.retain(|a| a.item.p.is_some());
        }
        if let Some(sp) = src_p.filter(|&v| v > 0.0) {
            for a in &mut alts {
                a.price_delta_pct = a.item.p.map(|cp| (((cp - sp) / sp) * 1000.0).round() / 10.0);
            }
        }
        let best = alts.first().cloned();
        if let Some(ref b) = best {
            replaced_count += 1;
            if let Some(np) = b.item.p {
                new_total += np * r.q;
            }
        } else if let Some(p) = src_p {
            new_total += p * r.q;
        }
        rows.push(MigrateBomRow {
            idx,
            src_b: r.b.clone(),
            src_s: r.s.clone(),
            src_n: r.n.clone(),
            qty: r.q,
            src_p,
            best,
            alts,
        });
    }

    MigrateBomResp {
        rows,
        old_total: (old_total * 100.0).round() / 100.0,
        new_total: (new_total * 100.0).round() / 100.0,
        replaced_count,
    }
}

#[derive(Debug, Deserialize)]
pub struct CompareVariantsReq {
    #[serde(default)]
    pub rows: Vec<ExportRow>,
    #[serde(default = "d_one_m")]
    pub mult: f64,
}
fn d_one_m() -> f64 { 1.0 }

#[derive(Debug, Serialize)]
pub struct VariantSummary {
    pub id: String,
    pub title: String,
    pub desc: String,
    pub target_brand: String,
    pub total: f64,
    pub delta_rub: f64,
    pub delta_pct: f64,
    pub replaced_count: usize,
    pub total_rows: usize,
    pub unpriced_count: usize,
}

#[derive(Debug, Serialize)]
pub struct CompareVariantsResp {
    pub base_total: f64,
    pub variants: Vec<VariantSummary>,
}

/// Одновременный расчёт 5 коммерческих вариантов КП по текущей спецификации.
pub fn compare_bom_variants(cat: &Catalog, req: &CompareVariantsReq) -> CompareVariantsResp {
    let mult = if req.mult.is_finite() && req.mult > 0.0 { req.mult } else { 1.0 };
    let mut base_total = 0.0;
    let mut base_unp = 0usize;
    for r in &req.rows {
        let p = r.p.or_else(|| cat.find_bs(&r.b, &r.s).and_then(|x| x.p));
        if let Some(v) = p {
            base_total += v * mult * r.q;
        } else {
            base_unp += 1;
        }
    }
    base_total = (base_total * 100.0).round() / 100.0;

    let mut variants = vec![VariantSummary {
        id: "source".into(),
        title: "Исходная спецификация".into(),
        desc: "Текущий состав оборудования без замен".into(),
        target_brand: String::new(),
        total: base_total,
        delta_rub: 0.0,
        delta_pct: 0.0,
        replaced_count: 0,
        total_rows: req.rows.len(),
        unpriced_count: base_unp,
    }];

    let presets: &[(&str, &str, &str, &str)] = &[
        ("best_priced", "Оптимальная по цене", "Минимальная цена среди всех 88 брендов с наличием цены", "best_priced"),
        ("rf_domestic", "Импортозамещение РФ", "Только бренды РФ и дружественных стран (СТЭЗ, КЭАЗ, ОВЕН, ONI, ЭЛЕМЕР, ПРОМА, INNOVERT, ГК Штиль, VARTON, Взлёт, КВТ)", "rf_domestic"),
        ("tier_iek", "Бюджетная (IEK / EKF / TDM)", "Перевод силовой и модульной части на IEK", "i"),
        ("tier_keaz", "Промышленная РФ (КЭАЗ)", "Перевод коммутации и защиты на завод КЭАЗ (Курск)", "k"),
        ("tier_se", "Проектная (Systeme Electric)", "Перевод на Systeme Electric (прямой преемник Schneider)", "s"),
    ];

    for &(vid, title, desc, target) in presets {
        let mig = migrate_bom(
            cat,
            &MigrateBomReq {
                rows: req.rows.clone(),
                target_brand: target.into(),
                only_priced: true,
            },
        );
        let tot = (mig.new_total * mult * 100.0).round() / 100.0;
        let dr = ((tot - base_total) * 100.0).round() / 100.0;
        let dp = if base_total > 0.01 { ((dr / base_total) * 1000.0).round() / 10.0 } else { 0.0 };
        let unp = mig
            .rows
            .iter()
            .filter(|r| r.best.as_ref().and_then(|b| b.item.p).or(r.src_p).is_none())
            .count();
        variants.push(VariantSummary {
            id: vid.into(),
            title: title.into(),
            desc: desc.into(),
            target_brand: target.into(),
            total: tot,
            delta_rub: dr,
            delta_pct: dp,
            replaced_count: mig.replaced_count,
            total_rows: req.rows.len(),
            unpriced_count: unp,
        });
    }

    CompareVariantsResp { base_total, variants }
}

pub fn western_guide_json() -> Value {
    json!([
        {
            "western": "ABB System pro M (S200)",
            "type": "Модульные автоматы 6 кА",
            "replacements": ["КЭАЗ OptiDin BM63", "EKF PROXIMA ВА-47/63", "IEK KARAT ВА47-29", "Systeme9 / City9"],
            "cat": "mcb",
            "q": "6 кА",
            "note": "Прямой переход по номиналу, кривой B/C/D и полюсам 1P–4P."
        },
        {
            "western": "ABB Tmax XT (XT1–XT4)",
            "type": "Силовые автоматы MCCB",
            "replacements": ["КЭАЗ OptiMat D", "EKF ВА-99М", "АКЭЛ ВА55/ВА57", "CHINT NM8N"],
            "cat": "mccb",
            "q": "100A",
            "note": "Сверяйте отключающую способность Icu и тип расцепителя (ТМ / МП)."
        },
        {
            "western": "Schneider Electric Acti 9 iC60N",
            "type": "Модульная защита DIN",
            "replacements": ["Systeme Electric City9/Systeme9", "Dekraft ВА-103", "КЭАЗ OptiDin BM63", "IEK ARMAT"],
            "cat": "mcb",
            "q": "C16",
            "note": "Systeme Electric — прямой российский преемник Schneider Electric."
        },
        {
            "western": "Schneider Electric Compact NSX",
            "type": "Силовые автоматы до 630 А",
            "replacements": ["Systeme Electric", "КЭАЗ OptiMat D", "CHINT NM8N", "EKF ВА-99М"],
            "cat": "mccb",
            "q": "250A",
            "note": "Для Micrologic подбирайте электронные расцепители МП / ЭР."
        },
        {
            "western": "Schneider Altivar ATV320 / ATV630",
            "type": "Преобразователи частоты",
            "replacements": ["VEDA MC VF-51/VF-101", "ОВЕН ПЧВ1/ПЧВ3", "Delta VFD/MS300/C2000", "ONI"],
            "view": "drive",
            "note": "Подбирайте по номинальному току двигателя и режиму перегрузки."
        },
        {
            "western": "Siemens SIMATIC S7-1200 / S7-1500",
            "type": "Промышленные ПЛК и I/O",
            "replacements": ["ОВЕН ПЛК210 + Мх210", "Regul R500/R050", "АБАК K2/K3", "Delta AS/DVP"],
            "view": "signals",
            "note": "В конфигураторе сигналов доступен мгновенный пересчёт 8 платформ."
        },
        {
            "western": "Siemens SINAMICS V20 / G120",
            "type": "Частотные преобразователи",
            "replacements": ["VEDA MC", "Delta Electronics", "ОВЕН ПЧВ", "ONI"],
            "view": "drive",
            "note": "При наличии в РФ можно сравнить SINAMICS с российскими и тайваньскими ПЧ."
        },
        {
            "western": "Siemens SITOP PSU / Phoenix QUINT",
            "type": "Блоки питания =24 В на DIN-рейку",
            "replacements": ["Mean Well HDR/NDR/SDR", "ОВЕН БП60Б/БП120К/БП240К", "Delta Chrome/CliQ"],
            "cat": "mw_din",
            "q": "24",
            "note": "Mean Well доступен на официальных складах РФ с широким запасом по мощности."
        },
        {
            "western": "Legrand TX3 / DX3",
            "type": "Модульная автоматика и УЗО",
            "replacements": ["IEK KARAT / ARMAT", "EKF PROXIMA", "КЭАЗ OptiDin", "Dekraft"],
            "cat": "mcb",
            "q": "16",
            "note": "Обратите внимание на тип УЗО (AC / A) и номинальный ток утечки."
        },
        {
            "western": "Rittal AE / AX / VX25",
            "type": "Шкафы и корпуса НКУ",
            "replacements": ["Провенто MES/MPM", "DKC RAM block/CQE", "Systeme Electric", "IEK TITAN"],
            "view": "cabinet",
            "note": "Провенто и DKC повторяют стандартные типоразмеры и аксессуары (IP54–IP66)."
        },
        {
            "western": "Moxa EDS / NPort / MGate",
            "type": "Пром. Ethernet и шлюзы COM→Eth",
            "replacements": ["Kyland SICOM/Opal/KPS", "ОВЕН КС210", "ICP DAS"],
            "view": "net",
            "note": "Kyland — полная альтернатива Moxa для энергетики, АСУ ТП и МЭК 61850."
        },
        {
            "western": "ABB / Schneider ЭУИ (Unica, Merten)",
            "type": "Розетки, выключатели и рамки",
            "replacements": ["Werkel", "Systeme Electric AtlasDesign", "Arlight", "IEK BRITE"],
            "view": "eui",
            "note": "Подбор комплектов с рамками 1–4 поста, USB-C и диммерами."
        },
        {
            "western": "Phoenix Contact UT / PT / UK",
            "type": "Винтовые и Push-in клеммы DIN",
            "replacements": ["СТЭЗ КНВ / PTU (РФ)", "Connectwell CTS / CP", "Klemsan AVK / PYK", "MEYERTEC MTU"],
            "view": "terminals",
            "note": "СТЭЗ выпускается в РФ (реестр Минпромторга) на бывшей линии Phoenix Contact."
        },
        {
            "western": "WAGO TOPJOB S (2002) / Weidmüller WDU",
            "type": "Пружинные и многоуровневые клеммы",
            "replacements": ["СТЭЗ КНЗ / PTU", "Connectwell CP Push-in", "DEGSON DS Push-in", "Klemsan PYK"],
            "view": "terminals",
            "note": "В конфигураторе клемм автоматически добавляются крышки, стопоры и перемычки."
        },
        {
            "western": "Finder 40 / 55 / 38 (реле и колодки)",
            "type": "Промежуточные и интерфейсные реле",
            "replacements": ["Shenler RKE / RKL", "СТЭЗ РПМ (РФ)", "KIPPRIBOR RP", "Меандр / EKF"],
            "cat": "fn_rel",
            "q": "24",
            "note": "Все артикулы Finder 40/55/38 есть в базе и переводятся на Shenler/СТЭЗ в 1 клик."
        },
        {
            "western": "Sick / Omron / IFM (индуктивные датчики)",
            "type": "Бесконтактные выключатели M12/M18/M30 и NAMUR",
            "replacements": ["НПК ТЕКО ISB / ВБ (РФ)", "ОВЕН ВБ / датчики", "ONI"],
            "cat": "tk_sens",
            "q": "ISB",
            "note": "НПК ТЕКО (Челябинск) выпускает полную линейку PNP/NPN и искробезопасных датчиков NAMUR."
        },
        {
            "western": "WIKA A-10 / S-20 / 232.50 / TR10",
            "type": "Датчики давления, манометры и термопреобразователи",
            "replacements": ["ПГ Метран-75/150 (РФ)", "Ридан MBS 3000R", "АО ЭМИС-БАР (РФ)", "ЭЛЕМЕР / ОВЕН ПД100"],
            "cat": "wi_kip",
            "q": "A-10",
            "note": "Метран, ЭМИС и Ридан закрывают 95% применений WIKA с поверкой и сертификатами РФ."
        },
        {
            "western": "Pepperl+Fuchs K-System / MTL (барьеры Exi)",
            "type": "Барьеры искрозащиты [Ex ia Ga] IIC",
            "replacements": ["НПФ КонтрАвт КА5131Ex / КА5241Ex (РФ)", "ЭЛЕМЕР-БРИЗ-АИ / ДИ (РФ)"],
            "cat": "ka_exi",
            "q": "Ex",
            "note": "Серии КонтрАвт КА5000Ex и ЭЛЕМЕР-БРИЗ (12.5 мм DIN) поддерживают HART и датчики NAMUR с контролем обрыва линии."
        },
        {
            "western": "APC Smart-UPS / Eaton 9PX / Riello",
            "type": "Онлайн-ИБП и инверторные стабилизаторы",
            "replacements": ["ГК «Штиль» ST1101L–ST3310L / ИнСтаб IS (РФ)", "ИМПУЛЬС Фристайл / Спринтер (РФ)", "Бастион SKAT-UPS (РФ)"],
            "cat": "sl_ups",
            "q": "ST110",
            "note": "Российские онлайн-ИБП двойного преобразования и стабилизаторы ИнСтаб с чистой синусоидой для ПЛК, ИТП и котельных."
        },
        {
            "western": "Danfoss VLT / Siemens SINAMICS V20",
            "type": "Компактные и насосно-вентиляторные ПЧ",
            "replacements": ["INNOVERT ISD mini Plus / IBD / ITD (РФ)", "ONI A650 / M680 (IEK Group)", "VEDA MC / ОВЕН ПЧВ / INVT"],
            "cat": "iv_drv",
            "q": "ISD",
            "note": "INNOVERT и ONI закрывают диапазон 0.37–55 кВт со встроенным Modbus RTU и ПИД-регулятором."
        },
        {
            "western": "Endress+Hauser Promag / Kamstrup / Danfoss Sono",
            "type": "Расходомеры и тепловычислители ИТП/ЦТП",
            "replacements": ["АО «Взлёт» ЭМ ПРОФИ / ЭРСВ / ТСРВ-043 (РФ)", "АО «ЭМИС» ВИХРЬ 200 / МАСС 260 (РФ)", "НПП «ПРОМА» ДДМ-03 / РД-2 (РФ)"],
            "cat": "vz_kip",
            "q": "ТСРВ",
            "note": "Полный комплекс узла учёта тепла (УУТЭ) и котельной автоматики с поверкой и Госреестром СИ РФ."
        },
        {
            "western": "Philips / Thorn / R.Stahl (LED и Ex-оборудование)",
            "type": "Промышленное освещение LED и оболочки Exd/Exe",
            "replacements": ["VARTON Айсберг / Торнадо / ДСП57 Ex (РФ)", "Световые Технологии ARCTIC / INSEL Ex (РФ)", "ЗАВОД «ГОРЭЛТЕХ» ЩОРВ / КВА / ВК (РФ)"],
            "cat": "vt_led",
            "q": "V1-",
            "note": "Российские светильники VARTON (до IP67 / 1Ex d) и сертифицированные взрывозащищённые шкафы и вводы ГОРЭЛТЕХ."
        },
        {
            "western": "Lapp Skintop / Klauke / Weidmüller (вводы и наконечники)",
            "type": "Кабельные вводы PG/MG IP68, наконечники НШВИ/ТМЛ, ТУТ",
            "replacements": ["КВТ PG/MG IP68, НШВИ, ТМЛ, ГМЛ, ТУТ (РФ)", "MEYERTEC MG IP68 (ОВЕН, РФ)"],
            "cat": "t_gland",
            "q": "IP68",
            "note": "Завод КВТ (Калуга) поставляет полный спектр арматуры оконцевания по ГОСТ и герметичных вводов IP68."
        }
    ])
}
