use crate::catalog::Catalog;
use crate::models::Item;
use crate::wizards::{finalize_kit, push_item, Kit};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct MeterReq {
    #[serde(default = "d_3p")]
    pub phs: String,
    #[serde(default = "d63")]
    pub cur: u32,
    #[serde(default = "d_meandr")]
    pub prot: String,
    #[serde(default = "d_true")]
    pub add_box: bool,
}
fn d_3p() -> String { "3p".into() }
fn d63() -> u32 { 63 }
fn d_meandr() -> String { "meandr".into() }
fn d_true() -> bool { true }

pub fn calc_meter(cat: &Catalog, req: &MeterReq) -> Vec<Kit> {
    let is_3p = req.phs == "3p";
    let mut kits = Vec::new();
    for (b, c, title) in [("q", "q_meter", "Энергомера (CE)"), ("mr", "mr_meter", "Меркурий (Инкотекс)")] {
        let mut bom = Vec::new();
        let meter = cat.cat_slice(c).iter().map(|&i| &cat.items[i]).find(|x| {
            let nl = x.n.to_lowercase();
            if is_3p { nl.contains("ce30") || nl.contains("230") || nl.contains("234") || nl.contains("трехфаз") || nl.contains("3-ф") }
            else { nl.contains("ce10") || nl.contains("ce20") || nl.contains("200") || nl.contains("206") || nl.contains("однофаз") }
        }).or_else(|| cat.cat_slice(c).first().map(|&i| &cat.items[i]));
        if let Some(m) = meter { push_item(&mut bom, m, 1, "Счётчик электроэнергии"); }
        if req.cur >= 100 {
            if let Some(tt) = cat.cat_slice("meas").iter().map(|&i| &cat.items[i]).find(|x| x.n.to_lowercase().contains("тт") && x.p.is_some()) {
                push_item(&mut bom, tt, 3, "Трансформаторы тока (3 шт.)");
            }
        }
        let prot_cat = if req.prot == "novatek" { "nv_rel" } else { "z_prot" };
        if let Some(pr) = cat.cat_slice(prot_cat).iter().map(|&i| &cat.items[i]).find(|x| {
            let nl = x.n.to_lowercase();
            (nl.contains("узм") || nl.contains("рн-") || nl.contains("ркн")) && x.p.is_some()
        }) {
            push_item(&mut bom, pr, 1, "Реле напряжения");
        }
        if req.add_box {
            if let Some(bx) = cat.cat_slice("enc").iter().map(|&i| &cat.items[i]).find(|x| x.n.to_lowercase().contains("щу") && x.p.is_some()) {
                push_item(&mut bom, bx, 1, "Щит учёта ЩУР");
            }
        }
        kits.push(finalize_kit(
            format!("mtr_{b}"), b, "meter", title,
            format!("{} · {} А", if is_3p { "3Ф 380В" } else { "1Ф 220В" }, req.cur),
            bom, Vec::new(), None,
        ));
    }
    kits
}

#[derive(Debug, Deserialize)]
pub struct CabinetReq {
    #[serde(default = "d600")]
    pub h: f64,
    #[serde(default = "d400")]
    pub w: f64,
    #[serde(default = "d200")]
    pub d: f64,
    #[serde(default = "d_all")]
    pub ip: String,
    #[serde(default)]
    pub brand: String,
}
fn d600() -> f64 { 600.0 }
fn d400() -> f64 { 400.0 }
fn d200() -> f64 { 200.0 }
fn d_all() -> String { "all".into() }

pub fn calc_cabinet(cat: &Catalog, req: &CabinetReq) -> Vec<Kit> {
    let mut cands: Vec<&Item> = ["p_cab", "dk_enc", "sd_cab", "enc", "x_cab"]
        .iter()
        .flat_map(|c| cat.cat_slice(c).iter().map(|&i| &cat.items[i]))
        .filter(|x| {
            if !req.brand.is_empty() && x.b != req.brand { return false; }
            let Some(h) = x.attr_f64("h") else { return false };
            let Some(w) = x.attr_f64("w") else { return false };
            let Some(d) = x.attr_f64("d") else { return false };
            if req.ip != "all" && x.attr_str("ip").as_deref() != Some(req.ip.as_str()) { return false; }
            h >= req.h && w >= req.w && d >= req.d
        })
        .collect();
    cands.sort_by(|a, b| {
        let va = a.attr_f64("h").unwrap_or(0.0) * a.attr_f64("w").unwrap_or(0.0) * a.attr_f64("d").unwrap_or(0.0);
        let vb = b.attr_f64("h").unwrap_or(0.0) * b.attr_f64("w").unwrap_or(0.0) * b.attr_f64("d").unwrap_or(0.0);
        va.total_cmp(&vb).then_with(|| a.p.is_none().cmp(&b.p.is_none())).then_with(|| a.p.unwrap_or(1e12).total_cmp(&b.p.unwrap_or(1e12)))
    });
    cands.into_iter().take(12).map(|x| {
        let mut bom = Vec::new();
        push_item(&mut bom, x, 1, "Шкаф / корпус НКУ");
        let h = x.attr_f64("h").unwrap_or(0.0);
        let w = x.attr_f64("w").unwrap_or(0.0);
        let d = x.attr_f64("d").unwrap_or(0.0);
        let ip = x.attr_str("ip").unwrap_or_default();
        finalize_kit(
            format!("cab_{}_{}", x.b, x.s), x.b.clone(), "cab",
            format!("{} · {h:.0}×{w:.0}×{d:.0} мм", crate::meta::brand_name(&x.b)),
            if ip.is_empty() { x.s.clone() } else { format!("{} · {ip}", x.s) },
            bom, Vec::new(), None,
        )
    }).collect()
}
