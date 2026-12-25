use crate::catalog::Catalog;
use crate::models::Item;
use crate::wizards::{finalize_kit, push_item, Kit};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct BoardReq {
    #[serde(default = "d_3p")]
    pub phs: String,
    #[serde(default = "d_mcb")]
    pub in_type: String,
    #[serde(default = "d32")]
    pub in_cur: u32,
    #[serde(default = "d_true")]
    pub rcd: bool,
    #[serde(default = "d30")]
    pub uzo_leak: u32,
    #[serde(default)]
    pub spd: bool,
    #[serde(default = "d6")]
    pub l16: u32,
    #[serde(default = "d4")]
    pub l10: u32,
    #[serde(default = "d1")]
    pub l3p: u32,
    #[serde(default = "d2")]
    pub avdt: u32,
    #[serde(default = "d25")]
    pub spare: u32,
}
fn d_3p() -> String { "3p".into() }
fn d_mcb() -> String { "mcb".into() }
fn d_true() -> bool { true }
fn d32() -> u32 { 32 }
fn d30() -> u32 { 30 }
fn d6() -> u32 { 6 }
fn d4() -> u32 { 4 }
fn d1() -> u32 { 1 }
fn d2() -> u32 { 2 }
fn d25() -> u32 { 25 }

#[derive(Debug, Serialize)]
pub struct BoardResp {
    pub mod_base: u32,
    pub mod_total: u32,
    pub rows: u32,
    pub kits: Vec<Kit>,
}

fn bad_acc(name: &str) -> bool {
    let nl = name.to_lowercase();
    ["контакт", "расцепител", "привод", "приставк", "рукоятк", "заглушк", "крышк", "шина", "гребенк", "клемм", "корпус", "бокс", "шкаф", "legrand", "tx3", "rx3", "dx3"]
        .iter()
        .any(|w| nl.contains(w))
}

fn pick_best<'a>(cat: &'a Catalog, cats: &[&str], brand: &str, pred: impl Fn(&Item) -> bool) -> Option<&'a Item> {
    let mut cands: Vec<&Item> = Vec::new();
    for c in cats {
        for &i in cat.cat_slice(c) {
            let x = &cat.items[i];
            if x.b != brand || bad_acc(&x.n) { continue; }
            if x.st.as_deref().unwrap_or("").to_lowercase().contains("снят") { continue; }
            if pred(x) { cands.push(x); }
        }
    }
    cands.sort_by(|a, b| a.p.is_none().cmp(&b.p.is_none()).then_with(|| a.p.unwrap_or(1e12).total_cmp(&b.p.unwrap_or(1e12))));
    cands.into_iter().next()
}

pub fn calc_board(cat: &Catalog, req: &BoardReq) -> BoardResp {
    let is_3p = req.phs == "3p";
    let in_mod = if is_3p { 3 } else { 2 };
    let rcd_mod = if req.rcd { if is_3p { 4 } else { 2 } } else { 0 };
    let spd_mod = if req.spd { if is_3p { 4 } else { 2 } } else { 0 };
    let mod_base = in_mod + rcd_mod + spd_mod + req.l16 + req.l10 + req.l3p * 3 + req.avdt * 2;
    let mod_total = ((mod_base as f64) * (1.0 + (req.spare as f64) / 100.0)).ceil() as u32;
    let rows = mod_total.div_ceil(12).max(1);

    let in_poles = if is_3p { "3P" } else { "2P" };
    let rcd_poles = if is_3p { "4P" } else { "2P" };
    let uzo_cur = if req.in_cur <= 40 { 40.0 } else if req.in_cur <= 63 { 63.0 } else { 80.0 };

    let mcb_cats = ["mcb", "k_din", "sd_break"];
    let vn_cats = ["vn", "k_din", "sd_break"];
    let uzo_cats = ["uzo", "sd_uzo", "k_din"];
    let avdt_cats = ["avdt", "sd_uzo", "k_din"];

    let mut kits = Vec::new();
    for b in ["e", "i", "k", "n", "s", "d"] {
        let mut bom = Vec::new();
        let mut notes = Vec::new();
        if req.in_type == "vn" {
            if let Some(vn) = pick_best(cat, &vn_cats, b, |x| {
                x.attr_str("poles").as_deref() == Some(in_poles)
                    && x.attr_f64("cur").map(|c| c >= req.in_cur as f64 && c <= (req.in_cur as f64) * 1.6).unwrap_or(false)
            }) {
                push_item(&mut bom, vn, 1, format!("Вводной ВН {in_poles}"));
            }
        } else if let Some(cb) = pick_best(cat, &mcb_cats, b, |x| {
            x.attr_str("poles").as_deref() == Some(in_poles)
                && x.attr_f64("cur").map(|c| (c - req.in_cur as f64).abs() < 0.1).unwrap_or(false)
                && x.attr_str("curve").as_deref() == Some("C")
        }) {
            push_item(&mut bom, cb, 1, format!("Вводной АВ {in_poles} C{}", req.in_cur));
        }
        if req.rcd {
            if let Some(uzo) = pick_best(cat, &uzo_cats, b, |x| {
                let nl = x.n.to_lowercase();
                !nl.contains("авдт") && x.attr_str("poles").as_deref() == Some(rcd_poles)
                    && x.attr_f64("cur").map(|c| c >= uzo_cur && c <= uzo_cur + 40.0).unwrap_or(false)
                    && x.attr_f64("leak").map(|l| (l - req.uzo_leak as f64).abs() < 0.5).unwrap_or(false)
            }) {
                push_item(&mut bom, uzo, 1, format!("Общее УЗО {rcd_poles} {} мА", req.uzo_leak));
            }
        }
        if req.spd {
            let need_p = if is_3p { "3P" } else { "2P" };
            if let Some(sp) = pick_best(cat, &["surge"], b, |x| x.attr_str("poles").as_deref() == Some(need_p))
                .or_else(|| pick_best(cat, &["surge"], b, |x| x.attr_str("poles").as_deref() == Some("1P")))
            {
                let q = if sp.attr_str("poles").as_deref() == Some("1P") && is_3p { 3 } else { 1 };
                push_item(&mut bom, sp, q, "УЗИП");
            }
        }
        if req.l16 > 0 {
            if let Some(c) = pick_best(cat, &mcb_cats, b, |x| x.attr_str("poles").as_deref() == Some("1P") && x.attr_f64("cur") == Some(16.0) && x.attr_str("curve").as_deref() == Some("C")) {
                push_item(&mut bom, c, req.l16, "Линия розеток 1P C16");
            }
        }
        if req.l10 > 0 {
            if let Some(c) = pick_best(cat, &mcb_cats, b, |x| x.attr_str("poles").as_deref() == Some("1P") && x.attr_f64("cur") == Some(10.0) && x.attr_str("curve").as_deref() == Some("C")) {
                push_item(&mut bom, c, req.l10, "Линия освещения 1P C10");
            }
        }
        if req.l3p > 0 {
            if let Some(c) = pick_best(cat, &mcb_cats, b, |x| x.attr_str("poles").as_deref() == Some("3P") && x.attr_f64("cur") == Some(16.0)) {
                push_item(&mut bom, c, req.l3p, "3-фазная линия 3P 16А");
            }
        }
        if req.avdt > 0 {
            if let Some(av) = pick_best(cat, &avdt_cats, b, |x| {
                (x.c == "avdt" || x.n.to_lowercase().contains("авдт"))
                    && x.attr_str("poles").as_deref() == Some("1P+N")
                    && x.attr_f64("cur").map(|c| c == 16.0 || c == 20.0).unwrap_or(false)
            }) {
                push_item(&mut bom, av, req.avdt, "АВДТ мокрые зоны");
            }
        }
        if bom.is_empty() {
            continue;
        }
        if bom.len() < 3 {
            notes.push("Часть позиций не найдена в этом бренде — проверьте каталог.".into());
        }
        kits.push(finalize_kit(
            format!("brd_{b}"), b, "board",
            format!("{} · Щит {mod_total} мод.", crate::meta::brand_name(b)),
            format!("{rows} рядов DIN · запас {}%", req.spare), bom, notes, None,
        ));
    }
    kits.sort_by(|a, b| a.sum.total_cmp(&b.sum));
    BoardResp { mod_base, mod_total, rows, kits }
}
