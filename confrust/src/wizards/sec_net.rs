use crate::catalog::Catalog;
use crate::models::Item;
use crate::wizards::{finalize_kit, push_item, Kit};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct SecReq {
    #[serde(default = "d40")]
    pub smoke: u32,
    #[serde(default = "d4")]
    pub mcp: u32,
    #[serde(default = "d8")]
    pub os_zones: u32,
    #[serde(default = "d4")]
    pub doors: u32,
    #[serde(default = "d1")]
    pub turnstiles: u32,
    #[serde(default = "d6")]
    pub sounders: u32,
    #[serde(default = "d12")]
    pub pwr_v: u32,
    #[serde(default = "d_true")]
    pub add_cable: bool,
}
fn d40() -> u32 { 40 }
fn d4() -> u32 { 4 }
fn d8() -> u32 { 8 }
fn d1() -> u32 { 1 }
fn d6() -> u32 { 6 }
fn d12() -> u32 { 12 }
fn d_true() -> bool { true }

#[derive(Debug, Serialize)]
pub struct SecResp {
    pub akb_ah: f64,
    pub cable_m: u32,
    pub pwr_v: u32,
    pub kits: Vec<Kit>,
}

pub fn calc_sec(cat: &Catalog, req: &SecReq) -> SecResp {
    let pwr_v = if req.pwr_v == 24 { 24 } else { 12 };
    let v_scale = if pwr_v == 24 { 0.5 } else { 1.0 };
    let i_standby = ((req.smoke + req.os_zones) as f64) * 0.0006 + (req.doors as f64) * 0.15 * v_scale + 0.25 * v_scale;
    let i_alarm = i_standby + (req.sounders as f64) * 0.08 * v_scale + 0.15 * v_scale;
    let akb_ah = ((i_standby * 24.0 + i_alarm * 1.0) * 1.25).max(if pwr_v == 24 { 4.5 } else { 7.0 });
    let cable_m = ((req.smoke + req.mcp + req.sounders + req.os_zones) * 8).max(50);

    let frls = cat.cat_slice("c_ctrl").iter().map(|&i| &cat.items[i])
        .find(|x| x.n.to_lowercase().contains("кпс") && x.n.to_lowercase().contains("frls"));

    let mut kits = Vec::new();
    // 1. Болид
    {
        let p: Vec<&Item> = ["bl_orion", "bl_rip"].iter().flat_map(|c| cat.cat_slice(c).iter().map(|&i| &cat.items[i])).collect();
        let find = |kw: &str| p.iter().copied().find(|x| x.n.to_lowercase().contains(kw) || x.s.to_lowercase().contains(kw));
        let mut bom = Vec::new();
        if let Some(x) = find("с2000-кдл") { push_item(&mut bom, x, (req.smoke + req.mcp + req.os_zones).div_ceil(120).max(1), "Контроллер ДПЛС"); }
        if req.smoke > 0 { if let Some(x) = find("дип-34а") { push_item(&mut bom, x, req.smoke, "Дымовые извещатели АПС"); } }
        if req.mcp > 0 { if let Some(x) = find("ипр 513") { push_item(&mut bom, x, req.mcp, "Ручные извещатели ИПР"); } }
        if req.os_zones > 0 {
            if let Some(x) = find("с2000-4") { push_item(&mut bom, x, req.os_zones.div_ceil(4), "Прибор охранный (4 шлейфа ОС)"); }
            if let Some(x) = find("с2000-смк").or_else(|| find("фотон")).or_else(|| find("ио 102")) {
                push_item(&mut bom, x, req.os_zones, "Извещатели охранные ОС");
            }
        }
        if req.doors > 0 { if let Some(x) = find("с2000-2") { push_item(&mut bom, x, req.doors.div_ceil(2), "Контроллер СКУД (2 двери)"); } }
        if req.sounders > 0 {
            if let Some(x) = find("оповещ").or_else(|| find("с2000-опз")).or_else(|| find("маяк")) {
                push_item(&mut bom, x, req.sounders, "Оповещатели СОУЭ");
            }
        }
        let rip_kw = if pwr_v == 24 { "рип-24" } else { "рип-12" };
        if let Some(x) = find(rip_kw).or_else(|| find("рип-12")) { push_item(&mut bom, x, 1, format!("ИБП {pwr_v} В ({})", rip_kw.to_uppercase())); }
        if req.add_cable { if let Some(c) = frls { push_item(&mut bom, c, cable_m, "Кабель КПС FRLS"); } }
        kits.push(finalize_kit("sec_bl", "bl", "sec", "НВП «Болид» (Орион)", format!("Питание {pwr_v} В · АКБ ≥ {akb_ah:.1} А·ч (СП 484)"), bom, vec!["Цены с НДС из прайса bolid.ru.".into()], None));
    }
    // 2. Рубеж
    {
        let p: Vec<&Item> = ["rb_aps", "rb_skud"].iter().flat_map(|c| cat.cat_slice(c).iter().map(|&i| &cat.items[i])).collect();
        let find = |kw: &str| p.iter().copied().find(|x| x.n.to_lowercase().contains(kw) || x.s.to_lowercase().contains(kw));
        let mut bom = Vec::new();
        if let Some(x) = find("рубеж-2оп") { push_item(&mut bom, x, 1, "ППКП R3-Рубеж-2ОП"); }
        if req.smoke > 0 { if let Some(x) = find("ип 212") { push_item(&mut bom, x, req.smoke, "Дымовые извещатели АПС"); } }
        if req.mcp > 0 { if let Some(x) = find("ипр 513") { push_item(&mut bom, x, req.mcp, "Ручные извещатели ИПР"); } }
        if req.os_zones > 0 {
            if let Some(x) = find("ам-1").or_else(|| find("ам-4")) {
                push_item(&mut bom, x, req.os_zones.div_ceil(4).max(1), "Адресная метка ОС (АМ)");
            }
        }
        if req.sounders > 0 {
            if let Some(x) = find("оповещ").or_else(|| find("оп-")) {
                push_item(&mut bom, x, req.sounders, "Оповещатели СОУЭ");
            }
        }
        let iv_kw = if pwr_v == 24 { "ивэпр 24" } else { "ивэпр 12" };
        if let Some(x) = find(iv_kw).or_else(|| find("ивэпр")) { push_item(&mut bom, x, 1, format!("ИБП ИВЭПР {pwr_v} В")); }
        if req.add_cable { if let Some(c) = frls { push_item(&mut bom, c, cable_m, "Кабель КПС FRLS"); } }
        kits.push(finalize_kit("sec_rb", "rb", "sec", "Рубеж (R3 / Strazh)", format!("Питание {pwr_v} В · АКБ ≥ {akb_ah:.1} А·ч (СП 484)"), bom, vec!["РРЦ с НДС (products.rubezh.ru).".into()], None));
    }
    // 3. PERCo
    if req.doors > 0 || req.turnstiles > 0 {
        let p: Vec<&Item> = cat.cat_slice("pc_skud").iter().map(|&i| &cat.items[i]).collect();
        let find = |kw: &str| p.iter().copied().find(|x| x.n.to_lowercase().contains(kw));
        let mut bom = Vec::new();
        if req.turnstiles > 0 { if let Some(x) = find("турникет") { push_item(&mut bom, x, req.turnstiles, "Турникет PERCo"); } }
        if req.doors > 0 {
            if let Some(x) = find("контроллер") { push_item(&mut bom, x, req.doors.div_ceil(2), "Контроллер СКУД"); }
            if let Some(x) = find("считывател") { push_item(&mut bom, x, req.doors * 2, "Считыватели"); }
        }
        kits.push(finalize_kit("sec_pc", "pc", "sec", "PERCo (СКУД и турникеты)", format!("{} дверей · {} турн.", req.doors, req.turnstiles), bom, vec!["Цены с НДС perco.ru.".into()], None));
    }
    SecResp { akb_ah: (akb_ah * 10.0).round() / 10.0, cable_m, pwr_v, kits }
}

#[derive(Debug, Deserialize)]
pub struct NetReq {
    #[serde(default = "d_eth")]
    pub tab: String,
    #[serde(default = "d8")]
    pub rj45: u32,
    #[serde(default = "d2")]
    pub sfp: u32,
    #[serde(default = "d_100")]
    pub speed: String,
    #[serde(default = "d_managed")]
    pub mgmt: String,
    #[serde(default)]
    pub poe: bool,
    #[serde(default = "d_mgate")]
    pub ser_mode: String,
    #[serde(default = "d2")]
    pub ser_ports: u32,
    #[serde(default = "d_true")]
    pub add_psu: bool,
    #[serde(default = "d_mw")]
    pub psu_brand: String,
    #[serde(default = "d6")]
    pub feeders: u32,
    #[serde(default = "d_104")]
    pub proto: String,
    #[serde(default = "d32")]
    pub tm_di: u32,
    #[serde(default = "d16")]
    pub tm_do: u32,
    #[serde(default = "d_true")]
    pub add_enmi: bool,
    #[serde(default = "d_mx")]
    pub tm_switch: String,
}
fn d_eth() -> String { "eth".into() }
fn d2() -> u32 { 2 }
fn d16() -> u32 { 16 }
fn d32() -> u32 { 32 }
fn d_100() -> String { "100".into() }
fn d_managed() -> String { "managed".into() }
fn d_mgate() -> String { "mgate".into() }
fn d_mw() -> String { "mw".into() }
fn d_104() -> String { "104".into() }
fn d_mx() -> String { "mx".into() }

fn pick_din_psu<'a>(cat: &'a Catalog, brand: &str) -> Option<&'a Item> {
    if brand == "mw" {
        if let Some(mw) = cat.find_bs("mw", "HDR-60-24").or_else(|| cat.find_bs("mw", "NDR-120-24")) {
            return Some(mw);
        }
    }
    ["o_comm", "psu"].iter().flat_map(|c| cat.cat_slice(c).iter().map(|&i| &cat.items[i]))
        .filter(|x| x.p.is_some() && x.n.to_lowercase().contains("24") && x.n.to_lowercase().contains("din"))
        .min_by(|a, b| a.p.unwrap_or(1e12).total_cmp(&b.p.unwrap_or(1e12)))
}

pub fn calc_net(cat: &Catalog, req: &NetReq) -> Vec<Kit> {
    if req.tab == "tm" {
        let p: Vec<&Item> = cat.cat_slice("es_tm").iter().map(|&i| &cat.items[i]).collect();
        let find = |kw: &str| p.iter().copied().find(|x| x.n.to_lowercase().contains(kw));
        let mut bom = Vec::new();
        let proto_lbl = match req.proto.as_str() {
            "61850" => "МЭК 61850",
            "modbus" => "Modbus TCP",
            _ => "МЭК 60870-5-104",
        };
        if let Some(x) = find("энип-2") { push_item(&mut bom, x, req.feeders.max(1), "Преобразователь ЭНИП-2"); }
        if req.tm_di > 0 || req.tm_do > 0 {
            if let Some(x) = find("энмв-1") {
                push_item(&mut bom, x, req.tm_di.max(req.tm_do * 2).div_ceil(16).max(1), "Модуль ТС/ТУ ЭНМВ-1");
            }
        }
        if req.proto == "modbus" {
            if let Some(gw) = cat.cat_slice("mx_com").iter().map(|&i| &cat.items[i]).find(|x| format!("{} {}", x.n, x.s).to_lowercase().contains("mgate")) {
                push_item(&mut bom, gw, 1, "Шлюз Modbus RTU → Modbus TCP");
            } else if let Some(x) = find("энкс-3").or_else(|| find("энкм-3")) {
                push_item(&mut bom, x, 1, format!("УСПД {proto_lbl}"));
            }
        } else if let Some(x) = find("энкс-3").or_else(|| find("энкм-3")) {
            push_item(&mut bom, x, 1, format!("УСПД {proto_lbl}"));
        }
        if req.add_enmi { if let Some(x) = find("энми") { push_item(&mut bom, x, 1, "Панельный индикатор ЭНМИ"); } }
        let sw_b = match req.tm_switch.as_str() { "ky" => "ky", "qt" => "qt", _ => "mx" };
        let sw_c = match sw_b { "ky" => "ky_eth", "qt" => "qt_eth", _ => "mx_eth" };
        if let Some(sw) = cat.cat_slice(sw_c).iter().map(|&i| &cat.items[i]).find(|x| {
            let t = format!("{} {}", x.n, x.s).to_lowercase();
            match sw_b {
                "ky" => t.contains("sicom3000"),
                "qt" => t.contains("qsw-2130") || t.contains("qsw-2100"),
                _ => t.contains("eds-408") || t.contains("eds-508"),
            }
        }) {
            push_item(&mut bom, sw, 1, format!("Пром. коммутатор {}", crate::meta::brand_name(sw_b)));
        }
        if let Some(psu) = pick_din_psu(cat, &req.psu_brand) {
            push_item(&mut bom, psu, 1, if psu.b == "mw" { "БП Mean Well =24 В" } else { "БП =24 В DIN" });
        }
        return vec![finalize_kit(
            "tm_es", "es", "tm",
            format!("Энергосервис + {} (шкаф ТМ)", crate::meta::brand_name(sw_b)),
            format!("{} фид. · {} DI / {} DO · {proto_lbl}", req.feeders, req.tm_di, req.tm_do),
            bom, vec!["Оборудование ИЦ «Энергосервис» (enip2.ru), цены по запросу.".into()], None,
        )];
    }

    let mut kits = Vec::new();
    for b in ["mx", "ky", "qt"] {
        let pool: Vec<&Item> = cat.cat_slice(match b { "mx" => "mx_eth", "ky" => "ky_eth", _ => "qt_eth" }).iter().map(|&i| &cat.items[i]).collect();
        let com: Vec<&Item> = cat.cat_slice(if b == "mx" { "mx_com" } else { "ky_eth" }).iter().map(|&i| &cat.items[i]).collect();
        let mut bom = Vec::new();
        let sw = pool.iter().copied().find(|x| {
            let t = format!("{} {}", x.n, x.s).to_lowercase();
            if t.starts_with("sfp") || t.starts_with("igsfp") || t.contains("трансивер") { return false; }
            let is_unm = t.contains("неуправл") || t.contains("unmanaged") || t.contains("opal") || t.contains("eds-20");
            if req.mgmt == "managed" && is_unm { return false; }
            if req.mgmt == "unmanaged" && !is_unm { return false; }
            if req.poe && !t.contains("poe") { return false; }
            if req.speed == "1000" && !(t.contains("1000") || t.contains("гигабит")) { return false; }
            t.contains("eds-") || t.contains("sicom") || t.contains("opal") || t.contains("kien") || t.contains("коммутатор")
        }).or_else(|| pool.iter().copied().find(|x| !x.s.to_lowercase().contains("sfp")));
        if let Some(s) = sw { push_item(&mut bom, s, 1, "Пром. коммутатор Ethernet"); }
        if req.sfp > 0 {
            if let Some(sfp) = pool.iter().copied().find(|x| {
                let t = format!("{} {}", x.n, x.s).to_lowercase();
                t.contains("sfp") && !t.contains("коммутатор") && !t.contains("40g") && !t.contains("qsfp")
            }) {
                push_item(&mut bom, sfp, req.sfp, "Оптический модуль SFP");
            }
        }
        if req.ser_mode != "none" && req.ser_ports > 0 {
            let kw = if b == "mx" { if req.ser_mode == "mgate" { "mgate" } else { "nport" } } else { "kps" };
            if let Some(sr) = com.iter().copied().find(|x| format!("{} {}", x.n, x.s).to_lowercase().contains(kw)) {
                push_item(&mut bom, sr, 1, format!("Шлюз RS-485 → Ethernet ({} порт.)", req.ser_ports));
            }
        }
        if req.add_psu {
            if let Some(psu) = pick_din_psu(cat, &req.psu_brand) {
                push_item(&mut bom, psu, 1, if psu.b == "mw" { "БП Mean Well =24 В (DIN)" } else { "БП =24 В (DIN)" });
            }
        }
        kits.push(finalize_kit(
            format!("net_{b}"), b, "net",
            if b == "mx" { "Moxa (EDS / NPort / MGate)" } else { "Kyland (SICOM / Opal / KPS)" },
            format!("{}×RJ45 + {}×SFP · {} Мбит/с{}", req.rj45, req.sfp, req.speed, if req.poe { " · PoE" } else { "" }),
            bom, vec!["Цены сетевого оборудования формируются по проектному запросу.".into()], None,
        ));
    }
    kits
}
