use crate::catalog::Catalog;
use crate::models::Item;
use crate::wizards::{finalize_kit, push_item, Kit};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct MeterReq {
    #[serde(default = "d_3p")]
    pub phs: String,
    #[serde(default = "d63")]
    pub cur: u32,
    #[serde(default = "d_multi")]
    pub tariff: String,
    #[serde(default = "d_true")]
    pub rs485: bool,
    #[serde(default = "d_meandr")]
    pub prot: String,
    #[serde(default = "d_none")]
    pub avr: String,
    #[serde(default = "d_true")]
    pub add_box: bool,
}
fn d_3p() -> String { "3p".into() }
fn d63() -> u32 { 63 }
fn d_multi() -> String { "multi".into() }
fn d_meandr() -> String { "meandr".into() }
fn d_none() -> String { "none".into() }
fn d_true() -> bool { true }

pub fn calc_meter(cat: &Catalog, req: &MeterReq) -> Vec<Kit> {
    let is_3p = req.phs == "3p";
    let mut kits = Vec::new();
    for (b, c, title) in [("q", "q_meter", "Энергомера (CE)"), ("mr", "mr_meter", "Меркурий (Инкотекс)")] {
        let mut bom = Vec::new();
        let mut notes = Vec::new();
        let meter = cat.cat_slice(c).iter().map(|&i| &cat.items[i]).find(|x| {
            let nl = x.n.to_lowercase();
            let ph_ok = if is_3p {
                nl.contains("ce30") || nl.contains("230") || nl.contains("234") || nl.contains("236") || nl.contains("трехфаз") || nl.contains("3-ф")
            } else {
                nl.contains("ce10") || nl.contains("ce20") || nl.contains("200") || nl.contains("206") || nl.contains("однофаз")
            };
            let rs_ok = !req.rs485 || nl.contains("485") || nl.contains("r") || nl.contains("ar") || nl.contains("аскуэ");
            ph_ok && rs_ok
        }).or_else(|| cat.cat_slice(c).iter().map(|&i| &cat.items[i]).find(|x| {
            let nl = x.n.to_lowercase();
            if is_3p { nl.contains("ce30") || nl.contains("230") || nl.contains("234") }
            else { nl.contains("ce10") || nl.contains("ce20") || nl.contains("200") || nl.contains("206") }
        })).or_else(|| cat.cat_slice(c).first().map(|&i| &cat.items[i]));

        let m_role = format!(
            "Счётчик ({}, {})",
            if req.tariff == "multi" { "многотариф." } else { "однотариф." },
            if req.rs485 { "RS-485/АСКУЭ" } else { "базовый" }
        );
        if let Some(m) = meter { push_item(&mut bom, m, 1, m_role); }

        // Вводной автомат
        let poles = if is_3p { "3P" } else { "2P" };
        if let Some(cb) = ["mcb", "mccb", "k_din"].iter().flat_map(|ct| cat.cat_slice(ct).iter().map(|&i| &cat.items[i])).find(|x| {
            x.attr_str("poles").as_deref() == Some(poles)
                && x.attr_f64("cur").map(|v| (v - req.cur as f64).abs() < 1.0).unwrap_or(false)
                && x.p.is_some()
        }) {
            push_item(&mut bom, cb, 1, format!("Вводной АВ {poles} {} А (под пломбу)", req.cur));
        }

        if req.cur >= 100 {
            if let Some(tt) = cat.cat_slice("meas").iter().map(|&i| &cat.items[i]).find(|x| x.n.to_lowercase().contains("тт") && x.p.is_some()) {
                push_item(&mut bom, tt, 3, "Трансформаторы тока (3 шт.)");
                notes.push("При токе ≥ 100 А применён трансформаторный учёт (3×ТТ + испытательная колодка).".into());
            }
        }
        let prot_cat = if req.prot == "novatek" { "nv_rel" } else { "z_prot" };
        if let Some(pr) = cat.cat_slice(prot_cat).iter().map(|&i| &cat.items[i]).find(|x| {
            let nl = x.n.to_lowercase();
            (nl.contains("узм") || nl.contains("рн-") || nl.contains("ркн")) && x.p.is_some()
        }) {
            push_item(&mut bom, pr, 1, "Реле напряжения");
        }
        if req.avr == "pef" {
            if let Some(pef) = cat.cat_slice("nv_rel").iter().map(|&i| &cat.items[i]).find(|x| x.n.to_lowercase().contains("пэф") || x.s.to_lowercase().contains("пэф")) {
                push_item(&mut bom, pef, 1, "Переключатель фаз ПЭФ");
            }
        } else if req.avr == "avr" {
            if let Some(avr) = ["e_ctl", "n_ctl", "i_auto", "z_prot", "k_auto"].iter().flat_map(|ct| cat.cat_slice(ct).iter().map(|&i| &cat.items[i])).find(|x| {
                let nl = x.n.to_lowercase();
                (nl.contains("авр") || nl.contains("avr")) && x.p.is_some()
            }) {
                push_item(&mut bom, avr, 1, "Контроллер / блок АВР");
            }
        }
        if req.add_box {
            if let Some(bx) = cat.cat_slice("enc").iter().map(|&i| &cat.items[i]).find(|x| x.n.to_lowercase().contains("щу") && x.p.is_some()) {
                push_item(&mut bom, bx, 1, "Щит учёта ЩУР");
            }
        }
        kits.push(finalize_kit(
            format!("mtr_{b}"), b, "meter", title,
            format!("{} · {} А · {}{}", if is_3p { "3Ф 380В" } else { "1Ф 220В" }, req.cur, if req.tariff == "multi" { "многотар." } else { "однотар." }, if req.avr != "none" { format!(" · {}", req.avr.to_uppercase()) } else { String::new() }),
            bom, notes, None,
        ));
    }
    kits
}

#[derive(Debug, Deserialize)]
pub struct CabinetReq {
    #[serde(default = "d_dim")]
    pub src: String,
    #[serde(default = "d600")]
    pub h: f64,
    #[serde(default = "d400")]
    pub w: f64,
    #[serde(default = "d200")]
    pub d: f64,
    #[serde(default = "d24")]
    pub mod18: u32,
    #[serde(default = "d6")]
    pub plc_mods: u32,
    #[serde(default)]
    pub drives: u32,
    #[serde(default = "d1")]
    pub mccb: u32,
    #[serde(default = "d30")]
    pub spare: u32,
    #[serde(default = "d_fit")]
    pub tol: String,
    #[serde(default = "d_all")]
    pub mat: String,
    #[serde(default = "d_all")]
    pub ip: String,
    #[serde(default)]
    pub brand: String,
}
fn d_dim() -> String { "dim".into() }
fn d600() -> f64 { 600.0 }
fn d400() -> f64 { 400.0 }
fn d200() -> f64 { 200.0 }
fn d24() -> u32 { 24 }
fn d6() -> u32 { 6 }
fn d1() -> u32 { 1 }
fn d30() -> u32 { 30 }
fn d_fit() -> String { "fit".into() }
fn d_all() -> String { "all".into() }

#[derive(Debug, Serialize)]
pub struct CabinetResp {
    pub rec_h: f64,
    pub rec_w: f64,
    pub rec_d: f64,
    pub est_mods: u32,
    pub kits: Vec<Kit>,
}

const CAB_STD: &[(f64, f64, f64, u32)] = &[
    (300.0, 200.0, 150.0, 12),
    (400.0, 300.0, 200.0, 24),
    (500.0, 400.0, 200.0, 36),
    (600.0, 400.0, 250.0, 48),
    (700.0, 500.0, 250.0, 72),
    (800.0, 600.0, 250.0, 96),
    (1000.0, 600.0, 300.0, 120),
    (1000.0, 800.0, 300.0, 160),
    (1200.0, 800.0, 300.0, 200),
    (1600.0, 800.0, 400.0, 280),
    (1800.0, 800.0, 400.0, 340),
    (2000.0, 800.0, 500.0, 420),
    (2000.0, 1000.0, 500.0, 520),
];

fn cab_mat_matches(x: &Item, want: &str) -> bool {
    if want == "all" { return true; }
    let t = format!("{} {}", x.attr_str("material").unwrap_or_default(), x.n).to_lowercase();
    match want {
        "metal" => t.contains("сталь") || t.contains("метал") || t.contains("steel"),
        "plastic" => t.contains("пласт") || t.contains("abs") || t.contains("поликарб") || t.contains("полиэст"),
        "inox" => t.contains("нержав") || t.contains("aisi") || t.contains("inox"),
        _ => true,
    }
}

pub fn calc_cabinet(cat: &Catalog, req: &CabinetReq) -> CabinetResp {
    let base_mods = req.mod18 + req.plc_mods * 3 + req.drives * 8 + req.mccb * 6;
    let est_mods = ((base_mods as f64) * (1.0 + (req.spare as f64) / 100.0)).ceil() as u32;

    let (th, tw, td) = if req.src == "fill" {
        let min_d = if req.drives > 0 { 300.0 } else if req.plc_mods > 0 || req.mccb > 0 { 250.0 } else { 150.0 };
        let &(rh, rw, rd, _) = CAB_STD
            .iter()
            .find(|&&(_, _, d, cap)| cap >= est_mods && d >= min_d)
            .unwrap_or_else(|| CAB_STD.last().unwrap());
        (rh, rw, rd)
    } else {
        (req.h.max(100.0), req.w.max(100.0), req.d.max(80.0))
    };

    let mut cands: Vec<&Item> = ["p_cab", "dk_enc", "sd_cab", "enc", "x_cab"]
        .iter()
        .flat_map(|c| cat.cat_slice(c).iter().map(|&i| &cat.items[i]))
        .filter(|x| {
            if !req.brand.is_empty() && x.b != req.brand { return false; }
            if !cab_mat_matches(x, &req.mat) { return false; }
            let Some(h) = x.attr_f64("h") else { return false };
            let Some(w) = x.attr_f64("w") else { return false };
            let Some(d) = x.attr_f64("d") else { return false };
            if req.ip != "all" && x.attr_str("ip").as_deref() != Some(req.ip.as_str()) { return false; }
            let min_ok = h >= th && w >= tw && d >= td;
            let tol_ok = req.tol != "fit" || (h <= th * 1.6 && w <= tw * 1.6 && d <= td * 1.8);
            min_ok && tol_ok
        })
        .collect();
    cands.sort_by(|a, b| {
        let va = a.attr_f64("h").unwrap_or(0.0) * a.attr_f64("w").unwrap_or(0.0) * a.attr_f64("d").unwrap_or(0.0);
        let vb = b.attr_f64("h").unwrap_or(0.0) * b.attr_f64("w").unwrap_or(0.0) * b.attr_f64("d").unwrap_or(0.0);
        va.total_cmp(&vb).then_with(|| a.p.is_none().cmp(&b.p.is_none())).then_with(|| a.p.unwrap_or(1e12).total_cmp(&b.p.unwrap_or(1e12)))
    });
    let kits = cands.into_iter().take(12).map(|x| {
        let mut bom = Vec::new();
        push_item(&mut bom, x, 1, "Шкаф / корпус НКУ");
        let h = x.attr_f64("h").unwrap_or(0.0);
        let w = x.attr_f64("w").unwrap_or(0.0);
        let d = x.attr_f64("d").unwrap_or(0.0);
        let ip = x.attr_str("ip").unwrap_or_default();
        let mat = x.attr_str("material").unwrap_or_default();
        let sub_parts: Vec<String> = [Some(x.s.clone()), if ip.is_empty() { None } else { Some(ip) }, if mat.is_empty() { None } else { Some(mat) }]
            .into_iter()
            .flatten()
            .collect();
        finalize_kit(
            format!("cab_{}_{}", x.b, x.s), x.b.clone(), "cab",
            format!("{} · {h:.0}×{w:.0}×{d:.0} мм", crate::meta::brand_name(&x.b)),
            sub_parts.join(" · "),
            bom, Vec::new(), None,
        )
    }).collect();

    CabinetResp { rec_h: th, rec_w: tw, rec_d: td, est_mods, kits }
}
