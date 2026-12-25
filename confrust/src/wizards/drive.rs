use crate::catalog::Catalog;
use crate::models::Item;
use crate::wizards::{finalize_kit, push_item, Kit};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

const KW_STEPS: &[f64] = &[0.37, 0.55, 0.75, 1.1, 1.5, 2.2, 3.0, 4.0, 5.5, 7.5, 11.0, 15.0, 18.5, 22.0, 30.0, 37.0, 45.0, 55.0, 75.0, 90.0, 110.0, 132.0, 160.0, 200.0, 250.0];

#[derive(Debug, Deserialize)]
pub struct DriveReq {
    #[serde(default = "d_kw")]
    pub kw: f64,
    #[serde(default = "d_phs")]
    pub phs: String,
    #[serde(default = "d_norm")]
    pub duty: String,
    #[serde(default = "d_vfd")]
    pub mode: String,
    #[serde(default = "d_230")]
    pub coil: String,
    #[serde(default = "d_1500")]
    pub rpm: u32,
    #[serde(default = "d_true")]
    pub add_cb: bool,
    #[serde(default)]
    pub add_motor: bool,
}
fn d_kw() -> f64 { 4.0 }
fn d_phs() -> String { "3Ф 380В".into() }
fn d_norm() -> String { "norm".into() }
fn d_vfd() -> String { "vfd".into() }
fn d_230() -> String { "230".into() }
fn d_1500() -> u32 { 1500 }
fn d_true() -> bool { true }

#[derive(Debug, Serialize)]
pub struct DriveResp {
    pub in_motor: f64,
    pub kw_target: f64,
    pub cb_min_a: u32,
    pub kits: Vec<Kit>,
}

fn motor_current(kw: f64, phs: &str) -> f64 {
    let (cos, eta) = if kw <= 1.1 {
        (0.76, 0.78)
    } else if kw <= 4.0 {
        (0.82, 0.84)
    } else if kw <= 15.0 {
        (0.85, 0.89)
    } else if kw <= 45.0 {
        (0.87, 0.92)
    } else {
        (0.88, 0.94)
    };
    if phs == "1Ф 220В" {
        kw * 1000.0 / (230.0 * cos * eta)
    } else {
        kw * 1000.0 / (3.0_f64.sqrt() * 400.0 * cos * eta)
    }
}

fn is_bad_drive_accessory(name: &str) -> bool {
    let mut s = name.to_lowercase();
    for ok_phrase in [
        "со встроенным эмс фильтром",
        "со встроенным фильтром",
        "с встроенным фильтром",
        "с эмс фильтром",
        "без фильтра",
        "без эмс фильтра",
    ] {
        s = s.replace(ok_phrase, "");
    }
    ["опци", "дроссел", "фильтр", "резистор", "пульт", "плата", "кабел", "модуль управлен", "рамк", "крышк", "тормозн", "реле"]
        .iter()
        .any(|w| s.contains(w))
}

fn coil_matches(x: &Item, want_coil: &str) -> bool {
    let c = format!("{} {}", x.attr_str("coil").unwrap_or_default(), x.n).to_lowercase();
    if want_coil == "24" {
        c.contains("24в") || c.contains("24v") || c.contains("dc24") || c.contains("24 dc") || c.contains("=24")
    } else {
        c.contains("230") || c.contains("220") || c.contains("~230") || c.contains("230в")
    }
}

fn find_breaker<'a>(cat: &'a Catalog, brand: &str, min_a: f64) -> Option<&'a Item> {
    let cats = ["mcb", "mccb", "k_din", "sd_break"];
    let mut same_priced: Vec<&Item> = Vec::new();
    let mut any_priced: Vec<&Item> = Vec::new();
    for c in cats {
        for &i in cat.cat_slice(c) {
            let x = &cat.items[i];
            if x.attr_str("poles").as_deref() != Some("3P") { continue; }
            let Some(cur) = x.attr_f64("cur") else { continue };
            if cur < min_a || cur > min_a * 2.2 { continue; }
            if x.attr_str("curve").as_deref() == Some("B") { continue; }
            if x.st.as_deref().unwrap_or("").to_lowercase().contains("снят") { continue; }
            let nl = x.n.to_lowercase();
            if ["контакт", "привод", "расцепител", "рукоятк", "держател", "предохр", "крышк", "legrand"].iter().any(|w| nl.contains(w)) {
                continue;
            }
            if x.p.is_some() {
                if x.b == brand { same_priced.push(x); }
                any_priced.push(x);
            }
        }
    }
    let sort_fn = |v: &mut Vec<&Item>| {
        v.sort_by(|a, b| {
            a.attr_f64("cur").unwrap_or(999.0).total_cmp(&b.attr_f64("cur").unwrap_or(999.0))
                .then_with(|| a.p.unwrap_or(1e12).total_cmp(&b.p.unwrap_or(1e12)))
        });
    };
    if !same_priced.is_empty() {
        sort_fn(&mut same_priced);
        Some(same_priced[0])
    } else {
        sort_fn(&mut any_priced);
        any_priced.into_iter().next()
    }
}

pub fn calc_drive(cat: &Catalog, req: &DriveReq) -> DriveResp {
    let kw_req = req.kw.max(0.1);
    let kw_target = if req.duty == "heavy" {
        KW_STEPS.iter().copied().find(|&x| x >= kw_req * 1.25).unwrap_or(kw_req * 1.25)
    } else {
        kw_req
    };
    let in_motor = motor_current(kw_req, &req.phs);
    let in_target = motor_current(kw_target, &req.phs);
    let cb_min_a = (in_target * 1.25).ceil() as u32;

    let want_rpm = if req.rpm == 3000 || req.rpm == 1000 { req.rpm } else { 1500 };
    let motor = if req.add_motor {
        ["m_motor", "l_motor", "i_auto"]
            .iter()
            .flat_map(|c| cat.cat_slice(c).iter().map(|&i| &cat.items[i]))
            .filter(|x| {
                let Some(kw) = x.attr_f64("kw") else { return false };
                kw >= kw_req && kw <= kw_req * 1.35 && x.n.to_lowercase().contains("двигат")
            })
            .min_by(|a, b| {
                let a_rpm_miss = a.attr_f64("rpm").map(|r| (r as u32).abs_diff(want_rpm) > 150).unwrap_or(true);
                let b_rpm_miss = b.attr_f64("rpm").map(|r| (r as u32).abs_diff(want_rpm) > 150).unwrap_or(true);
                a_rpm_miss.cmp(&b_rpm_miss)
                    .then_with(|| a.attr_f64("kw").unwrap_or(999.0).total_cmp(&b.attr_f64("kw").unwrap_or(999.0)))
                    .then_with(|| a.p.is_none().cmp(&b.p.is_none()))
                    .then_with(|| a.p.unwrap_or(1e12).total_cmp(&b.p.unwrap_or(1e12)))
            })
    } else {
        None
    };

    let mut kits = Vec::new();
    if req.mode == "dol" {
        let brands = ["k", "e", "n", "s", "d", "a", "i"];
        for b in brands {
            let km = cat.cat_slice("km").iter().map(|&i| &cat.items[i]).filter(|x| {
                x.b == b && x.attr_f64("cur").map(|c| c >= in_target && c <= in_target * 2.4).unwrap_or(false)
                    && !x.st.as_deref().unwrap_or("").to_lowercase().contains("снят")
            }).min_by(|a, b2| {
                let a_coil_miss = !coil_matches(a, &req.coil);
                let b_coil_miss = !coil_matches(b2, &req.coil);
                a_coil_miss.cmp(&b_coil_miss)
                    .then_with(|| a.attr_f64("cur").unwrap_or(999.0).total_cmp(&b2.attr_f64("cur").unwrap_or(999.0)))
                    .then_with(|| a.p.is_none().cmp(&b2.p.is_none()))
                    .then_with(|| a.p.unwrap_or(1e12).total_cmp(&b2.p.unwrap_or(1e12)))
            });
            let Some(km) = km else { continue };
            let mut bom = Vec::new();
            let mut notes = Vec::new();
            if req.add_cb {
                if let Some(cb) = find_breaker(cat, b, cb_min_a as f64) {
                    push_item(&mut bom, cb, 1, format!("Автомат защиты {} А", cb.attr_f64("cur").unwrap_or(cb_min_a as f64)));
                }
            }
            let coil_lbl = if req.coil == "24" { "=24 В" } else { "~230 В" };
            push_item(&mut bom, km, 1, format!("Контактор {} А (катушка {coil_lbl})", km.attr_f64("cur").unwrap_or(0.0)));
            if !coil_matches(km, &req.coil) {
                notes.push(format!("Катушка {coil_lbl} не найдена точно в серии — проверьте исполнение в карточке."));
            }
            if let Some(tr) = ["relay", "k_rel"].iter().flat_map(|c| cat.cat_slice(c).iter().map(|&i| &cat.items[i])).find(|x| {
                x.b == b
                    && x.attr_f64("rmin").map(|v| v <= in_motor).unwrap_or(false)
                    && x.attr_f64("rmax").map(|v| v >= in_motor).unwrap_or(false)
            }) {
                push_item(&mut bom, tr, 1, "Тепловое реле");
            }
            if let Some(m) = motor {
                push_item(&mut bom, m, 1, format!("Электродвигатель {want_rpm} об/мин"));
            }
            kits.push(finalize_kit(
                format!("dol_{b}"), b, "dol", format!("{} · Прямой пуск", crate::meta::brand_name(b)),
                format!("{kw_req:.1} кВт · ~{in_motor:.1} А · катушка {coil_lbl}"), bom, notes, None,
            ));
        }
    } else {
        let is_ss = req.mode == "ss";
        let drive_cats = ["v_vfd", "v_mcd", "o_drive", "m_drive", "eh_drv", "in_drv", "vs_drv", "rd_drv", "si_drv", "dl_drv", "l_motor", "i_auto", "k_ctrl", "n_other", "e_other", "psu"];
        let mut best_by_brand: HashMap<&str, &Item> = HashMap::new();
        for c in drive_cats {
            for &i in cat.cat_slice(c) {
                let x = &cat.items[i];
                let Some(kw) = x.attr_f64("kw") else { continue };
                if kw < kw_target * 0.96 || kw > kw_target * 1.45 { continue; }
                let nl = x.n.to_lowercase();
                let kind_ok = if is_ss {
                    nl.contains("плавного пуска") || nl.contains("упп")
                } else {
                    nl.contains("преобразователь частоты") || nl.contains("пчв") || nl.contains(" пч ")
                };
                if !kind_ok || is_bad_drive_accessory(&x.n) { continue; }
                if let Some(ph) = x.attr_str("phs") {
                    if !ph.is_empty() && ph != req.phs { continue; }
                }
                let score = |y: &Item| -> f64 {
                    (if y.p.is_none() { 1e9 } else { 0.0 })
                        + (y.attr_f64("kw").unwrap_or(99.0) - kw_target) * 100000.0
                        + y.p.unwrap_or(0.0)
                };
                match best_by_brand.get(x.b.as_str()) {
                    Some(prev) if score(prev) <= score(x) => {}
                    _ => { best_by_brand.insert(x.b.as_str(), x); }
                }
            }
        }
        for (b, x) in best_by_brand {
            let mut bom = Vec::new();
            let kw = x.attr_f64("kw").unwrap_or(kw_target);
            push_item(&mut bom, x, 1, format!("{} {kw} кВт, {}", if is_ss { "УПП" } else { "ПЧ" }, req.phs));
            if req.add_cb {
                if let Some(cb) = find_breaker(cat, b, cb_min_a as f64) {
                    push_item(&mut bom, cb, 1, format!("Вводной автомат {} А", cb.attr_f64("cur").unwrap_or(cb_min_a as f64)));
                }
            }
            if let Some(m) = motor {
                push_item(&mut bom, m, 1, format!("Электродвигатель {want_rpm} об/мин"));
            }
            let ser = x.attr_str("series").unwrap_or_else(|| if is_ss { "УПП".into() } else { "ПЧ".into() });
            kits.push(finalize_kit(
                format!("drv_{b}"), b, if is_ss { "ss" } else { "vfd" },
                format!("{} · {ser}", crate::meta::brand_name(b)),
                format!("{kw} кВт · {}", req.phs), bom, Vec::new(), None,
            ));
        }
    }

    kits.sort_by(|a, b| (a.unpriced > 0).cmp(&(b.unpriced > 0)).then_with(|| a.sum.total_cmp(&b.sum)));
    DriveResp {
        in_motor: (in_motor * 10.0).round() / 10.0,
        kw_target,
        cb_min_a,
        kits,
    }
}
