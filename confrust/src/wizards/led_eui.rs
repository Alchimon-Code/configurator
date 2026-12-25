use crate::catalog::Catalog;
use crate::models::Item;
use crate::wizards::{finalize_kit, has_voltage_token, parse_num_before_units, push_item, Kit};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct EuiReq {
    #[serde(default = "d_led")]
    pub tab: String,
    #[serde(default = "d_in")]
    pub mount: String,
    #[serde(default = "d_12")]
    pub sock: u32,
    #[serde(default)]
    pub sock_usb: u32,
    #[serde(default = "d_4")]
    pub sw1: u32,
    #[serde(default = "d_2")]
    pub sw2: u32,
    #[serde(default)]
    pub sw_pass: u32,
    #[serde(default)]
    pub dim: u32,
    #[serde(default)]
    pub therm: u32,
    #[serde(default = "d_6")]
    pub f1: u32,
    #[serde(default = "d_4")]
    pub f2: u32,
    #[serde(default)]
    pub f3: u32,
    #[serde(default)]
    pub f4: u32,
    #[serde(default = "d_white")]
    pub color: String,
    #[serde(default = "d_15")]
    pub led_len: f64,
    #[serde(default = "d_144")]
    pub led_wpm: f64,
    #[serde(default = "d_24")]
    pub led_v: u32,
    #[serde(default = "d_25")]
    pub led_res: f64,
    #[serde(default = "d_din")]
    pub psu_type: String,
    #[serde(default = "d_none")]
    pub led_dim: String,
}
fn d_led() -> String { "led".into() }
fn d_in() -> String { "in".into() }
fn d_12() -> u32 { 12 }
fn d_6() -> u32 { 6 }
fn d_4() -> u32 { 4 }
fn d_2() -> u32 { 2 }
fn d_white() -> String { "white".into() }
fn d_15() -> f64 { 15.0 }
fn d_144() -> f64 { 14.4 }
fn d_24() -> u32 { 24 }
fn d_25() -> f64 { 25.0 }
fn d_din() -> String { "din".into() }
fn d_none() -> String { "none".into() }

#[derive(Debug, Serialize)]
pub struct EuiResp {
    pub p_led: f64,
    pub p_req: f64,
    pub i_load: f64,
    pub cable_mm2: f64,
    pub kits: Vec<Kit>,
}

fn match_psu_type(it: &Item, psu_type: &str) -> bool {
    let txt = format!("{} {}", it.n, it.attr_str("group").unwrap_or_default()).to_lowercase();
    match psu_type {
        "din" => ["din", "дин-рейк", "hdr-", "mdr-", "edr-", "ndr-", "sdr-", "wdr-", "tdr-"].iter().any(|k| txt.contains(k)),
        "ip67" => ["ip65", "ip66", "ip67", "ip68", "гермет", "hlg-", "elg-", "xlg-", "lpv-"].iter().any(|k| txt.contains(k)),
        _ => ["ip20", "кожух", "lrs-", "rsp-"].iter().any(|k| txt.contains(k)),
    }
}

fn pick_psu<'a>(pool: &[&'a Item], u: u32, p_req: f64, psu_type: &str) -> Option<(&'a Item, f64, u32)> {
    let search = |req_type: bool| -> Option<(&'a Item, f64, u32)> {
        let mut single: Vec<(&Item, f64)> = Vec::new();
        let mut multi: Vec<(&Item, f64)> = Vec::new();
        for &x in pool {
            if !has_voltage_token(&x.n, u) { continue; }
            if req_type && !match_psu_type(x, psu_type) { continue; }
            let Some(w) = parse_num_before_units(&x.n, &["Вт", "W"]) else { continue };
            if w >= 60.0 { multi.push((x, w)); }
            if w >= p_req && w <= (p_req * 2.5).max(400.0) {
                single.push((x, w));
            }
        }
        if !single.is_empty() {
            single.sort_by(|a, b| {
                a.0.p.is_none().cmp(&b.0.p.is_none())
                    .then_with(|| a.1.total_cmp(&b.1))
                    .then_with(|| a.0.p.unwrap_or(1e12).total_cmp(&b.0.p.unwrap_or(1e12)))
            });
            return Some((single[0].0, single[0].1, 1));
        }
        if !multi.is_empty() {
            multi.sort_by(|a, b| {
                a.0.p.is_none().cmp(&b.0.p.is_none())
                    .then_with(|| b.1.total_cmp(&a.1))
                    .then_with(|| a.0.p.unwrap_or(1e12).total_cmp(&b.0.p.unwrap_or(1e12)))
            });
            let (x, w) = multi[0];
            let q = ((p_req / w).ceil() as u32).max(2);
            return Some((x, w, q));
        }
        None
    };
    search(true).or_else(|| search(false))
}

pub fn calc_eui(cat: &Catalog, req: &EuiReq) -> EuiResp {
    let len = req.led_len.max(0.5);
    let wpm = req.led_wpm.max(1.0);
    let u = if req.led_v == 12 { 12 } else { 24 };
    let res = req.led_res.max(0.0);
    let p_led = len * wpm;
    let p_req = p_led * (1.0 + res / 100.0);
    let i_load = p_led / (u as f64);
    let s_min = (2.0 * 0.0175 * i_load * 5.0) / (0.05 * (u as f64));
    let cable_mm2 = [0.5, 0.75, 1.0, 1.5, 2.5, 4.0, 6.0, 10.0, 16.0]
        .into_iter()
        .find(|&s| s >= s_min)
        .unwrap_or(16.0);

    let mut kits = Vec::new();
    if req.tab == "led" {
        let ar_pool: Vec<&Item> = cat.cat_slice("ar_psu").iter().map(|&i| &cat.items[i]).collect();
        let mw_pool: Vec<&Item> = ["mw_din", "mw_psu"].iter().flat_map(|c| cat.cat_slice(c).iter().map(|&i| &cat.items[i])).collect();
        let rf_pool: Vec<&Item> = ["psu", "o_comm"].iter().flat_map(|c| cat.cat_slice(c).iter().map(|&i| &cat.items[i])).filter(|x| x.b != "ar").collect();
        let strip = cat.cat_slice("ar_led").iter().map(|&i| &cat.items[i])
            .filter(|x| has_voltage_token(&x.n, u))
            .min_by(|a, b| a.p.unwrap_or(1e12).total_cmp(&b.p.unwrap_or(1e12)));
        let dimmer = if req.led_dim != "none" {
            let kw = match req.led_dim.as_str() { "dali" => "dali", "010" => "0-10", _ => "rf" };
            cat.cat_slice("ar_ctrl").iter().map(|&i| &cat.items[i])
                .filter(|x| x.n.to_lowercase().contains(kw))
                .min_by(|a, b| a.p.unwrap_or(1e12).total_cmp(&b.p.unwrap_or(1e12)))
        } else {
            None
        };

        for (id, br, title, pool) in [
            ("led_ar", "ar", "Arlight (профильный свет)", &ar_pool),
            ("led_mw", "mw", "Mean Well (промышленный БП)", &mw_pool),
            ("led_alt", "o", "ОВЕН / IEK / EKF (щитовой БП)", &rf_pool),
        ] {
            let mut bom = Vec::new();
            let mut notes = vec![format!("Рекомендуемый кабель (5 м, ΔU ≤ 5%): 2×{cable_mm2} мм² Cu.")];
            if let Some((psu, w, q)) = pick_psu(pool, u, p_req, &req.psu_type) {
                let tot_w = w * (q as f64);
                push_item(&mut bom, psu, q, format!("БП {u}В ({q}×{w:.0} = {tot_w:.0} Вт ≥ {p_req:.0} Вт)"));
                notes.push(format!("Запас выбранного БП: {:.0}%.", (tot_w / p_led - 1.0) * 100.0));
            }
            if let Some(d) = dimmer {
                push_item(&mut bom, d, 1, format!("Диммер {}", req.led_dim.to_uppercase()));
            }
            if let Some(st) = strip {
                let reels = (len / 5.0).ceil() as u32;
                push_item(&mut bom, st, reels.max(1), format!("LED-лента {u}В ({reels}×5 м)"));
            }
            kits.push(finalize_kit(
                id, br, "led", title,
                format!("Нагрузка {p_led:.0} Вт · с запасом {res:.0}%: {p_req:.0} Вт · {i_load:.1} А"),
                bom, notes, None,
            ));
        }
    } else {
        let color_kw = match req.color.as_str() {
            "black" => "черн", "beige" => "шампан", "silver" => "серебр", "graphite" => "графит", _ => "бел",
        };
        let is_out = req.mount == "out";
        let mount_kw = if is_out { "накладн" } else { "скрыт" };
        for (b, cats) in [
            ("wk", vec!["wk_mech", "wk_frame"]),
            ("s", vec!["sd_socket"]),
            ("se", vec!["se_eui"]),
            ("ar", vec!["ar_eui"]),
            ("i", vec!["i_elec"]),
            ("e", vec!["sd_socket", "i_elec"]),
        ] {
            let pool: Vec<&Item> = cats.iter().flat_map(|c| cat.cat_slice(c).iter().map(|&i| &cat.items[i])).filter(|x| x.b == b).collect();
            if pool.is_empty() { continue; }
            let pick = |kws: &[&str]| -> Option<&Item> {
                let score_opt = |x: &Item| {
                    let nl = x.n.to_lowercase();
                    let color_miss = !nl.contains(color_kw);
                    let mount_miss = if is_out { !nl.contains(mount_kw) && !nl.contains("открыт") } else { nl.contains("накладн") || nl.contains("открыт") };
                    (color_miss, mount_miss, x.p.is_none(), x.p.unwrap_or(1e12) as u64)
                };
                pool.iter().copied()
                    .filter(|x| {
                        let nl = x.n.to_lowercase();
                        kws.iter().any(|k| nl.contains(k))
                    })
                    .min_by_key(|x| score_opt(x))
            };
            let mut bom = Vec::new();
            if req.sock > 0 { if let Some(x) = pick(&["розетк"]) { push_item(&mut bom, x, req.sock, "Розетки 16А"); } }
            if req.sock_usb > 0 { if let Some(x) = pick(&["usb", "type-c"]) { push_item(&mut bom, x, req.sock_usb, "Розетки USB / Type-C"); } }
            if req.sw1 > 0 { if let Some(x) = pick(&["выключатель 1", "1-кл"]) { push_item(&mut bom, x, req.sw1, "Выкл. 1-кл."); } else if let Some(x) = pick(&["выключатель"]) { push_item(&mut bom, x, req.sw1, "Выкл. 1-кл."); } }
            if req.sw2 > 0 { if let Some(x) = pick(&["2-кл", "двухкл"]) { push_item(&mut bom, x, req.sw2, "Выкл. 2-кл."); } }
            if req.sw_pass > 0 { if let Some(x) = pick(&["переключател", "проходн"]) { push_item(&mut bom, x, req.sw_pass, "Переключатель проходной"); } }
            if req.dim > 0 { if let Some(x) = pick(&["диммер", "светорегул"]) { push_item(&mut bom, x, req.dim, "Диммер / светорегулятор"); } }
            if req.therm > 0 { if let Some(x) = pick(&["терморегул"]) { push_item(&mut bom, x, req.therm, "Терморегулятор тёплого пола"); } }
            if req.f1 > 0 { if let Some(x) = pick(&["рамка 1", "1-пост", "1 пост"]) { push_item(&mut bom, x, req.f1, "Рамка 1 пост"); } }
            if req.f2 > 0 { if let Some(x) = pick(&["рамка 2", "2-пост", "2 поста"]) { push_item(&mut bom, x, req.f2, "Рамка 2 поста"); } }
            if req.f3 > 0 { if let Some(x) = pick(&["рамка 3", "3-пост", "3 поста"]) { push_item(&mut bom, x, req.f3, "Рамка 3 поста"); } }
            if req.f4 > 0 { if let Some(x) = pick(&["рамка 4", "4-пост", "4 поста"]) { push_item(&mut bom, x, req.f4, "Рамка 4 поста"); } }
            if !bom.is_empty() {
                kits.push(finalize_kit(
                    format!("eui_{b}"), b, "eui",
                    format!("{} · Комплект ЭУИ", crate::meta::brand_name(b)),
                    format!("{} · цвет: {}", if is_out { "Накладной" } else { "Скрытый" }, req.color),
                    bom, Vec::new(), None,
                ));
            }
        }
    }

    EuiResp {
        p_led: (p_led * 10.0).round() / 10.0,
        p_req: (p_req * 10.0).round() / 10.0,
        i_load: (i_load * 10.0).round() / 10.0,
        cable_mm2,
        kits,
    }
}
