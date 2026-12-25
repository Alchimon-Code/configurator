use crate::catalog::Catalog;
use crate::models::Item;
use crate::wizards::{finalize_kit, push_bs, push_item, BomRow, Channels, Kit};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Deserialize)]
pub struct SignalsReq {
    #[serde(default = "d60")]
    pub di: u32,
    #[serde(default, rename = "do")]
    pub d_o: u32,
    #[serde(default)]
    pub ai: u32,
    #[serde(default)]
    pub ait: u32,
    #[serde(default)]
    pub ao: u32,
    #[serde(default)]
    pub fdi: u32,
    #[serde(default)]
    pub res: u32,
    #[serde(default = "d_trans")]
    pub out: String,
    #[serde(default)]
    pub max16: bool,
    #[serde(default = "d_true")]
    pub onboard: bool,
    #[serde(default = "d_eth")]
    pub owen_arch: String,
    #[serde(default = "d_r500")]
    pub regul_mode: String,
    #[serde(default = "d_s1200")]
    pub si_mode: String,
    #[serde(default)]
    pub red: bool,
    #[serde(default)]
    pub paz: bool,
}

fn d60() -> u32 { 60 }
fn d_true() -> bool { true }
fn d_trans() -> String { "trans".into() }
fn d_eth() -> String { "eth".into() }
fn d_r500() -> String { "r500".into() }
fn d_s1200() -> String { "s1200".into() }

#[derive(Debug, Serialize)]
pub struct SignalsResp {
    pub target: Channels,
    pub kits: Vec<Kit>,
}

fn ceil_div(a: u32, b: u32) -> u32 {
    if b == 0 { 0 } else { a.div_ceil(b) }
}

fn apply_res(v: u32, res: u32) -> u32 {
    ((v as f64) * (1.0 + (res as f64) / 100.0)).ceil() as u32
}

fn calc_owen(cat: &Catalog, t: &Channels, req: &SignalsReq) -> Kit {
    let mut bom = Vec::new();
    let mut notes = Vec::new();
    let mut prov = Channels::default();
    let is_pr = req.owen_arch == "pr";
    let bus = if req.owen_arch == "485" { "485" } else { "eth" };
    let want_rel = req.out == "relay";

    let mut r_di = t.di;
    let mut r_fdi = t.fdi;
    let mut r_do = t.d_o;
    let mut r_ai = t.ai;
    let r_ait = t.ait;
    let r_ao = t.ao;
    let mut mod_cnt = 0u32;

    if is_pr {
        let pr_sku = if r_ai + r_ait > 0 || r_ao > 0 { "126115" } else { "113863" };
        if let Some(cpu) = cat.find_bs("o", pr_sku).or_else(|| cat.cat_slice("o_pr").iter().find_map(|&i| {
            let it = &cat.items[i];
            if it.n.contains("ПР200") || it.n.contains("ПР205") { Some(it) } else { None }
        })) {
            push_item(&mut bom, cpu, 1, "Программируемое реле ПР");
            if req.onboard {
                prov.di += 8;
                prov.d_o += 8;
                r_di = r_di.saturating_sub(8);
                r_do = r_do.saturating_sub(8);
            }
            mod_cnt += 1;
        }
        // Расширение ПРМ
        if r_di + r_fdi > 0 || r_do > 0 {
            let n = ceil_div(r_di + r_fdi, 8).max(ceil_div(r_do, 8));
            if let Some(prm) = cat.cat_slice("o_pr").iter().map(|&i| &cat.items[i]).find(|x| x.n.contains("ПРМ-24.1") || x.n.contains("ПРМ-24.2")) {
                push_item(&mut bom, prm, n.min(2), "Модуль расширения ПРМ");
                prov.di += n.min(2) * 8;
                prov.d_o += n.min(2) * 8;
                mod_cnt += n.min(2);
            }
            if n > 2 {
                notes.push("К одному ПР подключается не более 2 модулей ПРМ — для большого числа каналов выберите ПЛК210 + Мх210.".into());
            }
        }
    } else {
        // ПЛК210
        let cpu_sku = if want_rel { "136486" } else { "136485" };
        let cpu = cat.find_bs("o", cpu_sku).or_else(|| cat.find_bs("o", "136486")).or_else(|| {
            cat.cat_slice("o_plc").iter().map(|&i| &cat.items[i]).find(|x| x.n.contains("ПЛК210"))
        });
        if let Some(c) = cpu {
            push_item(&mut bom, c, if req.red { 2 } else { 1 }, "ЦПУ ПЛК210 (CODESYS V3.5)");
            mod_cnt += if req.red { 2 } else { 1 };
            if req.onboard {
                let b_di = 4;
                let b_fdi = 8;
                let b_do = 18;
                prov.di += b_di;
                prov.fdi += b_fdi;
                prov.d_o += b_do;
                let used_fdi = r_fdi.min(b_fdi);
                r_fdi = r_fdi.saturating_sub(used_fdi);
                r_di = r_di.saturating_sub(b_di + (b_fdi - used_fdi));
                r_do = r_do.saturating_sub(b_do);
            }
        }
        let need_di = r_di + r_fdi;
        let io_slice = &cat.plc.io;
        let pick_io = |pred: &dyn Fn(&Value) -> bool| -> Option<(String, u32, String)> {
            io_slice
                .iter()
                .filter(|v| v.get("bus").and_then(|x| x.as_str()) == Some(bus) && pred(v))
                .min_by_key(|v| v.get("p").and_then(|x| x.as_f64()).unwrap_or(1e9) as u64)
                .and_then(|v| {
                    Some((
                        v.get("s")?.as_str()?.to_string(),
                        v.get("ch").and_then(|x| x.as_u64()).unwrap_or(8) as u32,
                        v.get("desc").and_then(|x| x.as_str()).unwrap_or("Модуль I/O").to_string(),
                    ))
                })
        };

        if need_di > 0 {
            let cap_max = if req.max16 { 16 } else { 32 };
            let m = pick_io(&|v| {
                v.get("io_type").and_then(|x| x.as_str()) == Some("DI")
                    && v.get("di").and_then(|x| x.as_u64()).unwrap_or(0) as u32 <= cap_max
            })
            .or_else(|| pick_io(&|v| v.get("io_type").and_then(|x| x.as_str()) == Some("DI")));
            if let Some((sku, ch, desc)) = m {
                let n = ceil_div(need_di, ch.max(1));
                push_bs(cat, &mut bom, "o", &sku, n, desc);
                prov.di += n * ch;
                mod_cnt += n;
            }
        }
        if r_do > 0 {
            let m = pick_io(&|v| {
                v.get("io_type").and_then(|x| x.as_str()) == Some("DO")
                    && if want_rel {
                        v.get("out_t").and_then(|x| x.as_str()).unwrap_or("").contains("Реле")
                    } else {
                        v.get("out_t").and_then(|x| x.as_str()).unwrap_or("").contains("Транз")
                    }
            })
            .or_else(|| pick_io(&|v| v.get("io_type").and_then(|x| x.as_str()) == Some("DO")));
            if let Some((sku, ch, desc)) = m {
                let n = ceil_div(r_do, ch.max(1));
                push_bs(cat, &mut bom, "o", &sku, n, desc);
                prov.d_o += n * ch;
                mod_cnt += n;
            }
        }
        if r_ai + r_ait > 0 {
            let m = pick_io(&|v| v.get("io_type").and_then(|x| x.as_str()).unwrap_or("").starts_with("AI"));
            if let Some((sku, ch, desc)) = m {
                let n = ceil_div(r_ai + r_ait, ch.max(1));
                push_bs(cat, &mut bom, "o", &sku, n, desc);
                let got = n * ch;
                prov.ai += r_ai.min(got);
                prov.ait += got.saturating_sub(r_ai.min(got));
                mod_cnt += n;
            }
        }
        if r_ao > 0 {
            let m = pick_io(&|v| v.get("io_type").and_then(|x| x.as_str()) == Some("AO"));
            if let Some((sku, ch, desc)) = m {
                let n = ceil_div(r_ao, ch.max(1));
                push_bs(cat, &mut bom, "o", &sku, n, desc);
                prov.ao += n * ch;
                mod_cnt += n;
            }
        }
    }

    // БП =24 В ОВЕН
    let watts = 12.0 + (mod_cnt as f64) * 5.0;
    if let Some(psu) = cat.plc.psus.iter().find(|v| v.get("watts").and_then(|x| x.as_f64()).unwrap_or(0.0) >= watts)
        .or_else(|| cat.plc.psus.last())
    {
        if let Some(s) = psu.get("s").and_then(|x| x.as_str()) {
            push_bs(cat, &mut bom, "o", s, if req.red { 2 } else { 1 }, "БП ОВЕН =24 В (DIN)");
        }
    }

    let sub = if is_pr {
        "Owen Logic · ПР + ПРМ"
    } else if bus == "485" {
        "CODESYS V3.5 · Мх110 RS-485"
    } else {
        "CODESYS V3.5 · Мх210 Ethernet"
    };
    notes.push("Цены с НДС из официального прайс-листа owen.ru.".into());
    finalize_kit(
        "owen",
        "o",
        "priced",
        if is_pr { "ОВЕН · ПР200 + ПРМ" } else if bus == "485" { "ОВЕН · ПЛК210 + Мх110" } else { "ОВЕН · ПЛК210 + Мх210" },
        sub,
        bom,
        notes,
        Some(prov),
    )
}

fn calc_regul(cat: &Catalog, t: &Channels, req: &SignalsReq) -> Kit {
    let mut bom = Vec::new();
    let mut prov = Channels::default();
    let mode = req.regul_mode.as_str();
    let (prefix, cpu_sku, pp_sku, di_sku, do_sku, ai_sku, ait_sku, ao_sku, di_cap, do_cap, ai_cap, ao_cap, label) = match mode {
        "r050" => ("R050", "R050 CU 00 051", "R050 PP 00 011", "R050 DI 16 011", "R050 DO 16 011", "R050 AI 08 011", "R050 AI 04 131", "R050 AO 02 031", 16, 16, 8, 2, "Regul R050"),
        "r200" => ("R200", "R200 CU 00 011", "R200 PP 00 011", "R200 DI 16 011", "R200 DO 16 011", "R200 AI 08 011", "R200 AI 04 031", "R200 AO 04 011", 16, 16, 8, 4, "Regul R200"),
        "r400" => ("R400", "R400 CU 00 071", "R500 PP 00 011", "R500 DI 32 013", "R500 DO 32 013", "R500 AI 16 012", "R500 AI 08 031", "R500 AO 08 011", 32, 32, 16, 8, "Regul R400 + R500"),
        _ => ("R500", if req.red { "R500 CU 00 061" } else { "R500 CU 00 051" }, "R500 PP 00 011", if req.max16 { "R500 DI 16 021" } else { "R500 DI 32 013" }, if req.max16 { "R500 DO 16 021" } else { "R500 DO 32 013" }, "R500 AI 16 012", "R500 AI 08 031", "R500 AO 08 011", if req.max16 { 16 } else { 32 }, if req.max16 { 16 } else { 32 }, 16, 8, "Regul R500"),
    };
    let mult = if req.red { 2 } else { 1 };
    push_bs(cat, &mut bom, "r", cpu_sku, mult, "ЦПУ Regul");
    push_bs(cat, &mut bom, "r", pp_sku, mult, "БП шасси Regul");
    let mut mods = 0u32;
    if t.di + t.fdi > 0 {
        let n = ceil_div(t.di + t.fdi, di_cap);
        push_bs(cat, &mut bom, "r", di_sku, n, format!("Модуль DI ({di_cap} кан.)"));
        prov.di += n * di_cap;
        mods += n;
    }
    if t.d_o > 0 {
        let n = ceil_div(t.d_o, do_cap);
        push_bs(cat, &mut bom, "r", do_sku, n, format!("Модуль DO ({do_cap} кан.)"));
        prov.d_o += n * do_cap;
        mods += n;
    }
    if t.ai > 0 {
        let n = ceil_div(t.ai, ai_cap);
        push_bs(cat, &mut bom, "r", ai_sku, n, format!("Модуль AI ({ai_cap} кан.)"));
        prov.ai += n * ai_cap;
        mods += n;
    }
    if t.ait > 0 {
        let n = ceil_div(t.ait, 8);
        push_bs(cat, &mut bom, "r", ait_sku, n, "Модуль AI ТС/ТП");
        prov.ait += n * 8;
        mods += n;
    }
    if t.ao > 0 {
        let n = ceil_div(t.ao, ao_cap);
        push_bs(cat, &mut bom, "r", ao_sku, n, format!("Модуль AO ({ao_cap} кан.)"));
        prov.ao += n * ao_cap;
        mods += n;
    }
    if prefix == "R500" || prefix == "R400" {
        let racks = ceil_div(mods + mult, 8).max(1);
        push_bs(cat, &mut bom, "r", "R500 CH 02 012", racks, "Шасси R500 (крейт)");
        push_bs(cat, &mut bom, "r", "R500 ST 01 013", racks, "Терминатор шины");
    }
    finalize_kit(
        "regul",
        "r",
        "asu",
        label,
        "Astra.IDE · Прософт-Системы",
        bom,
        vec!["Региональная АСУ ТП (prosoftsystems.ru). Цены формируются по проектному запросу.".into()],
        Some(prov),
    )
}

fn calc_abak(cat: &Catalog, t: &Channels, req: &SignalsReq, k3: bool) -> Kit {
    let mut bom = Vec::new();
    let mut prov = Channels::default();
    let mult = if req.red { 2 } else { 1 };
    let (id, title, sub) = if k3 {
        ("abak3", if req.paz { "АБАК ПЛК K3 (ПАЗ)" } else { "АБАК ПЛК K3" }, "Инкомсистем · CODESYS V3.5")
    } else {
        ("abak2", "АБАК ПЛК K2", "Инкомсистем · CODESYS V3.5")
    };
    if k3 {
        let cpu = if req.paz { "K3.CPU.11.00.00 (ПАЗ)" } else if req.red { "K3.CPU.11.00.00" } else { "K3.CPU.10.00.00" };
        push_bs(cat, &mut bom, "b", cpu, mult, "ЦПУ АБАК K3");
        let tm = if req.paz { "K3.TM.12.00.00 (ПАЗ)" } else { "K3.TM.11.00.00" };
        push_bs(cat, &mut bom, "b", tm, 1, "Терминатор / питание шины");
        if t.di + t.fdi > 0 {
            let (sku, cap) = if req.paz || req.max16 { (if req.paz { "K3.DI.10.16.00 (ПАЗ)" } else { "K3.DI.10.16.00" }, 16) } else { ("K3.DI.12.32.00", 32) };
            let n = ceil_div(t.di + t.fdi, cap);
            push_bs(cat, &mut bom, "b", sku, n, format!("Модуль DI ({cap} кан.)"));
            prov.di += n * cap;
        }
        if t.d_o > 0 {
            let (sku, cap) = if req.paz || req.max16 { (if req.paz { "K3.DO.20.16.00 (ПАЗ)" } else { "K3.DO.10.16.00" }, 16) } else { ("K3.DO.11.32.00", 32) };
            let n = ceil_div(t.d_o, cap);
            push_bs(cat, &mut bom, "b", sku, n, format!("Модуль DO ({cap} кан.)"));
            prov.d_o += n * cap;
        }
        if t.ai + t.ait > 0 {
            let (sku, cap) = if req.paz { ("K3.AI.10.08.00 (ПАЗ)", 8) } else { ("K3.AI.14.16.00", 16) };
            let n = ceil_div(t.ai + t.ait, cap);
            push_bs(cat, &mut bom, "b", sku, n, format!("Модуль AI ({cap} кан.)"));
            prov.ai += (n * cap).min(t.ai);
            prov.ait += (n * cap).saturating_sub(prov.ai);
        }
        if t.ao > 0 {
            let (sku, cap) = if req.paz { ("K3.AO.10.04.00 (ПАЗ)", 4) } else { ("K3.AO.11.08.00", 8) };
            let n = ceil_div(t.ao, cap);
            push_bs(cat, &mut bom, "b", sku, n, format!("Модуль AO ({cap} кан.)"));
            prov.ao += n * cap;
        }
    } else {
        push_bs(cat, &mut bom, "b", "K2.CPU.00.00.00", mult, "ЦПУ АБАК K2");
        push_bs(cat, &mut bom, "b", "K2.TM.03.02.00", 1, "Терминатор шины K2");
        if t.di + t.fdi > 0 {
            let n = ceil_div(t.di + t.fdi, 16);
            push_bs(cat, &mut bom, "b", "K2.DI.00.16.00", n, "Модуль DI (16 кан.)");
            prov.di += n * 16;
        }
        if t.d_o > 0 {
            let n = ceil_div(t.d_o, 16);
            push_bs(cat, &mut bom, "b", "K2.DO.00.16.00", n, "Модуль DO (16 кан.)");
            prov.d_o += n * 16;
        }
        if t.ai + t.ait > 0 {
            let n = ceil_div(t.ai + t.ait, 8);
            push_bs(cat, &mut bom, "b", "K2.AI.00.08.01", n, "Модуль AI (8 кан.)");
            prov.ai += (n * 8).min(t.ai);
            prov.ait += (n * 8).saturating_sub(prov.ai);
        }
        if t.ao > 0 {
            let n = ceil_div(t.ao, 8);
            push_bs(cat, &mut bom, "b", "K2.AO.00.08.00", n, "Модуль AO (8 кан.)");
            prov.ao += n * 8;
        }
    }
    finalize_kit(
        id,
        "b",
        "asu",
        title,
        sub,
        bom,
        vec!["Официальная линейка НИЦ «Инкомсистем» (incomsystem.ru). Цены по запросу.".into()],
        Some(prov),
    )
}

fn calc_siemens(cat: &Catalog, t: &Channels, req: &SignalsReq) -> Option<Kit> {
    let bad = ["разъем", "кабель", "шина", "монтажн", "крышк", "заглушк", "лиценз", "карта памяти", "аксессуар"];
    let pool: Vec<&Item> = cat
        .cat_slice("si_plc")
        .iter()
        .map(|&i| &cat.items[i])
        .filter(|x| {
            let nl = x.n.to_lowercase();
            !bad.iter().any(|w| nl.contains(w))
        })
        .collect();
    if pool.is_empty() {
        return None;
    }
    let pick = |pred: &dyn Fn(&Item) -> bool| -> Option<&Item> {
        pool.iter()
            .copied()
            .filter(|x| pred(x))
            .min_by_key(|x| (x.p.is_none(), x.p.unwrap_or(1e12) as u64))
    };

    let mut bom = Vec::new();
    let mut notes = Vec::new();
    let mut prov = Channels::default();
    let mut r_di = t.di + t.fdi;
    let mut r_do = t.d_o;
    let mut r_ai = t.ai;
    let r_ait = t.ait;
    let r_ao = t.ao;
    let want_rel = req.out == "relay";
    let mut mods = 0u32;

    let (title, sub) = match req.si_mode.as_str() {
        "s1500" => {
            if let Some(cpu) = pick(&|x| x.s.starts_with("6ES7511-1AK02"))
                .or_else(|| pick(&|x| x.s.starts_with("6ES7511") || x.s.starts_with("6ES7513")))
            {
                let q = if req.red { 2 } else { 1 };
                push_item(&mut bom, cpu, q, "CPU S7-1500 (PROFINET)");
                mods += q;
            }
            if r_di > 0 {
                if let Some(m) = pick(&|x| x.s.starts_with("6ES7521-1BL00"))
                    .or_else(|| pick(&|x| x.s.starts_with("6ES7521")))
                {
                    let cap = if m.n.contains("32") { 32 } else { 16 };
                    let n = ceil_div(r_di, cap);
                    push_item(&mut bom, m, n, format!("Модуль DI ({cap} кан.)"));
                    prov.di += n * cap;
                    mods += n;
                }
            }
            if r_do > 0 {
                let m = if want_rel {
                    pick(&|x| x.s.starts_with("6ES7522-5HF00"))
                } else {
                    pick(&|x| x.s.starts_with("6ES7522-1BL01"))
                }
                .or_else(|| pick(&|x| x.s.starts_with("6ES7522")));
                if let Some(m) = m {
                    let cap = if m.n.contains("32") { 32 } else if m.n.contains('8') { 8 } else { 16 };
                    let n = ceil_div(r_do, cap);
                    push_item(&mut bom, m, n, format!("Модуль DQ ({cap} кан.)"));
                    prov.d_o += n * cap;
                    mods += n;
                }
            }
            if r_ai + r_ait > 0 {
                if let Some(m) = pick(&|x| x.s.starts_with("6ES7531-7KF00"))
                    .or_else(|| pick(&|x| x.s.starts_with("6ES7531")))
                {
                    let cap = m.attr_f64("ai").unwrap_or(8.0) as u32;
                    let n = ceil_div(r_ai + r_ait, cap.max(1));
                    push_item(&mut bom, m, n, format!("Модуль AI ({cap} кан.)"));
                    prov.ai += (n * cap).min(r_ai);
                    prov.ait += (n * cap).saturating_sub(prov.ai);
                    mods += n;
                }
            }
            if r_ao > 0 {
                if let Some(m) = pick(&|x| x.s.starts_with("6ES7532-5HD00"))
                    .or_else(|| pick(&|x| x.s.starts_with("6ES7532")))
                {
                    let cap = m.attr_f64("ao").unwrap_or(4.0) as u32;
                    let n = ceil_div(r_ao, cap.max(1));
                    push_item(&mut bom, m, n, format!("Модуль AQ ({cap} кан.)"));
                    prov.ao += n * cap;
                    mods += n;
                }
            }
            ("Siemens SIMATIC S7-1500", "TIA Portal · АСУ ТП (парал. импорт)")
        }
        "logo" => {
            if let Some(cpu) = pick(&|x| x.s.starts_with("6ED1052-1MD08"))
                .or_else(|| pick(&|x| x.s.starts_with("6ED1052")))
            {
                push_item(&mut bom, cpu, 1, "Логический модуль LOGO! 8 (8 DI / 4 DO)");
                mods += 1;
                if req.onboard {
                    prov.di += 8;
                    prov.d_o += 4;
                    r_di = r_di.saturating_sub(8);
                    r_do = r_do.saturating_sub(4);
                }
            }
            if r_di > 0 || r_do > 0 {
                if let Some(dm) = pick(&|x| x.s.starts_with("6ED1055-1NB10"))
                    .or_else(|| pick(&|x| x.s.starts_with("6ED1055-1MB00")))
                    .or_else(|| pick(&|x| x.s.starts_with("6ED1055")))
                {
                    let d_cap = dm.attr_f64("di").unwrap_or(8.0) as u32;
                    let o_cap = dm.attr_f64("do").unwrap_or(8.0) as u32;
                    let n = ceil_div(r_di, d_cap.max(1)).max(ceil_div(r_do, o_cap.max(1))).min(8);
                    if n > 0 {
                        push_item(&mut bom, dm, n, format!("Модуль LOGO! DM ({d_cap} DI / {o_cap} DO)"));
                        prov.di += n * d_cap;
                        prov.d_o += n * o_cap;
                        mods += n;
                    }
                }
            }
            if r_ai + r_ait > 0 {
                if let Some(am) = pick(&|x| x.s.starts_with("6ED1055-1MA00")) {
                    let n = ceil_div(r_ai + r_ait, 2);
                    push_item(&mut bom, am, n, "Аналоговый модуль AM2 (2 AI)");
                    prov.ai += n * 2;
                }
            }
            if r_ao > 0 {
                if let Some(aq) = pick(&|x| x.s.starts_with("6ED1055-1MM00")) {
                    let n = ceil_div(r_ao, 2);
                    push_item(&mut bom, aq, n, "Аналоговый выход AM2 AQ (2 AO)");
                    prov.ao += n * 2;
                }
            }
            if r_di > 24 || r_do > 20 {
                notes.push("Превышен лимит входов/выходов одного LOGO! 8 (24 DI / 20 DO) — выберите S7-1200.".into());
            }
            ("Siemens LOGO! 8", "LOGO! Soft Comfort · малая автоматика")
        }
        _ => {
            let cpu = if want_rel {
                pick(&|x| x.s.starts_with("6ES7214-1HG40-0XB0"))
            } else {
                pick(&|x| x.s.starts_with("6ES7214-1AG40-0XB0"))
            }
            .or_else(|| pick(&|x| x.s.starts_with("6ES7214-1") || x.s.starts_with("6ES7215-1")));
            if let Some(c) = cpu {
                push_item(&mut bom, c, 1, "CPU 1214C (встр. 14 DI / 10 DO / 2 AI)");
                mods += 1;
                if req.onboard {
                    let bd = c.attr_f64("di").unwrap_or(14.0) as u32;
                    let bo = c.attr_f64("do").unwrap_or(10.0) as u32;
                    let ba = c.attr_f64("ai").unwrap_or(2.0) as u32;
                    prov.di += bd;
                    prov.d_o += bo;
                    prov.ai += r_ai.min(ba);
                    r_di = r_di.saturating_sub(bd);
                    r_do = r_do.saturating_sub(bo);
                    r_ai = r_ai.saturating_sub(ba);
                }
            }
            if r_di > 0 {
                let m = if !req.max16 && r_di >= 24 {
                    pick(&|x| x.s.starts_with("6ES7221-1BL32"))
                } else {
                    None
                }
                .or_else(|| pick(&|x| x.s.starts_with("6ES7221-1BH32-0XB0")))
                .or_else(|| pick(&|x| x.s.starts_with("6ES7221")));
                if let Some(m) = m {
                    let cap = if m.n.contains("32") { 32 } else { 16 };
                    let n = ceil_div(r_di, cap);
                    push_item(&mut bom, m, n, format!("SM 1221 ({cap} DI =24 В)"));
                    prov.di += n * cap;
                    mods += n;
                }
            }
            if r_do > 0 {
                let m = if want_rel {
                    pick(&|x| x.s.starts_with("6ES7222-1HF32-0XB0"))
                } else {
                    pick(&|x| x.s.starts_with("6ES7222-1BH32-0XB0"))
                }
                .or_else(|| pick(&|x| x.s.starts_with("6ES7222")));
                if let Some(m) = m {
                    let cap = if m.n.contains("16") { 16 } else { 8 };
                    let n = ceil_div(r_do, cap);
                    push_item(&mut bom, m, n, format!("SM 1222 ({cap} DO)"));
                    prov.d_o += n * cap;
                    mods += n;
                }
            }
            if r_ai > 0 {
                let m = if r_ai > 4 {
                    pick(&|x| x.s.starts_with("6ES7231-4HF32-0XB0"))
                } else {
                    None
                }
                .or_else(|| pick(&|x| x.s.starts_with("6ES7231-4HD32-0XB0")))
                .or_else(|| pick(&|x| x.s.starts_with("6ES7231-4")));
                if let Some(m) = m {
                    let cap = m.attr_f64("ai").unwrap_or(4.0) as u32;
                    let n = ceil_div(r_ai, cap.max(1));
                    push_item(&mut bom, m, n, format!("SM 1231 ({cap} AI U/I)"));
                    prov.ai += n * cap;
                    mods += n;
                }
            }
            if r_ait > 0 {
                if let Some(m) = pick(&|x| x.s.starts_with("6ES7231-5PD32-0XB0"))
                    .or_else(|| pick(&|x| x.s.starts_with("6ES7231-5")))
                {
                    let cap = m.attr_f64("ai").unwrap_or(4.0) as u32;
                    let n = ceil_div(r_ait, cap.max(1));
                    push_item(&mut bom, m, n, format!("SM 1231 RTD ({cap} AI)"));
                    prov.ait += n * cap;
                    mods += n;
                }
            }
            if r_ao > 0 {
                if let Some(m) = pick(&|x| x.s.starts_with("6ES7232-4HD32-0XB0"))
                    .or_else(|| pick(&|x| x.s.starts_with("6ES7232")))
                {
                    let cap = m.attr_f64("ao").unwrap_or(4.0) as u32;
                    let n = ceil_div(r_ao, cap.max(1));
                    push_item(&mut bom, m, n, format!("SM 1232 ({cap} AO)"));
                    prov.ao += n * cap;
                    mods += n;
                }
            }
            if mods > 9 {
                notes.push("У CPU 1214C макс. 8 модулей SM справа — выберите S7-1500.".into());
            }
            ("Siemens SIMATIC S7-1200", "TIA Portal · параллельный импорт РФ")
        }
    };

    if let Some(psu) = cat
        .find_bs("si", "6EP1333-2BA20")
        .or_else(|| cat.cat_slice("si_drv").iter().map(|&i| &cat.items[i]).find(|x| x.s.starts_with("6EP133")))
        .or_else(|| cat.find_bs("mw", "NDR-120-24"))
    {
        let role = if psu.b == "si" { "БП SITOP =24 В" } else { "БП Mean Well =24 В" };
        push_item(&mut bom, psu, if req.red { 2 } else { 1 }, role);
    }

    notes.push("Параллельный импорт в РФ (Симэкс, Электрозип, Siemens-Pro, Симатик-Маркет; ориентир цен — siemens-pro.ru, срок 3–10 нед.).".into());
    Some(finalize_kit("siemens", "si", "import", title, sub, bom, notes, Some(prov)))
}

fn calc_oni(cat: &Catalog, t: &Channels, req: &SignalsReq) -> Option<Kit> {
    let cpu = cat.oni_plc.get("cpu")?;
    let cpu_s = cpu.get("s")?.as_str()?;
    let mut bom = Vec::new();
    let mut prov = Channels::default();
    push_bs(cat, &mut bom, "m", cpu_s, 1, "ЦПУ ONI PLC-430 (=24 В)");
    let mut r_di = t.di + t.fdi;
    let mut r_do = t.d_o;
    let mut r_ai = t.ai + t.ait;
    let r_ao = t.ao;
    if req.onboard {
        prov.di += 4; prov.d_o += 4; prov.ai += 4;
        r_di = r_di.saturating_sub(4);
        r_do = r_do.saturating_sub(4);
        r_ai = r_ai.saturating_sub(4);
    }
    if let Some(ios) = cat.oni_plc.get("io").and_then(|v| v.as_array()) {
        let pick_m = |kind: &str| -> Option<(&str, u32)> {
            ios.iter()
                .find(|v| v.get("io_type").and_then(|x| x.as_str()).unwrap_or("").contains(kind))
                .and_then(|v| Some((v.get("s")?.as_str()?, v.get("ch").and_then(|x| x.as_u64()).unwrap_or(8) as u32)))
        };
        if r_di > 0 {
            if let Some((s, ch)) = pick_m("DI") {
                let n = ceil_div(r_di, ch.max(1));
                push_bs(cat, &mut bom, "m", s, n, format!("Модуль DI ({ch} кан.)"));
                prov.di += n * ch;
            }
        }
        if r_do > 0 {
            if let Some((s, ch)) = pick_m("DO") {
                let n = ceil_div(r_do, ch.max(1));
                push_bs(cat, &mut bom, "m", s, n, format!("Модуль DO ({ch} кан.)"));
                prov.d_o += n * ch;
            }
        }
        if r_ai > 0 {
            if let Some((s, ch)) = pick_m("AI") {
                let n = ceil_div(r_ai, ch.max(1));
                push_bs(cat, &mut bom, "m", s, n, format!("Модуль AI ({ch} кан.)"));
                prov.ai += (n * ch).min(t.ai);
                prov.ait += (n * ch).saturating_sub(prov.ai);
            }
        }
        if r_ao > 0 {
            if let Some((s, ch)) = pick_m("AO") {
                let n = ceil_div(r_ao, ch.max(1));
                push_bs(cat, &mut bom, "m", s, n, format!("Модуль AO ({ch} кан.)"));
                prov.ao += n * ch;
            }
        }
    }
    Some(finalize_kit(
        "oni", "m", "hvac", "ONI · PLC-430", "IEK Group · с НДС", bom,
        vec!["Актуальные цены с НДС (oni-system.com).".into()], Some(prov),
    ))
}

fn calc_wb(cat: &Catalog, t: &Channels, req: &SignalsReq) -> Option<Kit> {
    let cpu_s = cat.wb_plc.get("cpu")?.get("s")?.as_str()?;
    let mut bom = Vec::new();
    let mut prov = Channels::default();
    push_bs(cat, &mut bom, "w", cpu_s, 1, "Контроллер Wiren Board 8 (Linux)");
    let pick_arr = |key: &str| -> Option<(&str, u32)> {
        cat.wb_plc.get(key)?.as_array()?.first().and_then(|v| {
            Some((v.get("s")?.as_str()?, v.get("ch").and_then(|x| x.as_u64()).unwrap_or(8) as u32))
        })
    };
    if t.di + t.fdi > 0 {
        if let Some((s, ch)) = pick_arr("di") {
            let n = ceil_div(t.di + t.fdi, ch.max(1));
            push_bs(cat, &mut bom, "w", s, n, format!("Модуль DI ({ch} кан.)"));
            prov.di += n * ch;
        }
    }
    if t.d_o > 0 {
        let key = if req.out == "relay" { "do_r" } else { "do_t" };
        if let Some((s, ch)) = pick_arr(key).or_else(|| pick_arr("do_r")) {
            let n = ceil_div(t.d_o, ch.max(1));
            push_bs(cat, &mut bom, "w", s, n, format!("Модуль DO ({ch} кан.)"));
            prov.d_o += n * ch;
        }
    }
    if t.ai + t.ait > 0 {
        if let Some((s, ch)) = pick_arr("ai") {
            let n = ceil_div(t.ai + t.ait, ch.max(1));
            push_bs(cat, &mut bom, "w", s, n, format!("Модуль AI ({ch} кан.)"));
            prov.ai += (n * ch).min(t.ai);
            prov.ait += (n * ch).saturating_sub(prov.ai);
        }
    }
    if t.ao > 0 {
        if let Some((s, ch)) = pick_arr("ao") {
            let n = ceil_div(t.ao, ch.max(1));
            push_bs(cat, &mut bom, "w", s, n, format!("Модуль AO ({ch} кан.)"));
            prov.ao += n * ch;
        }
    }
    Some(finalize_kit(
        "wb", "w", "hvac", "Wiren Board 8 + WBIO", "Диспетчеризация · Linux / MQTT", bom,
        vec!["Цены с НДС из официального каталога wirenboard.com.".into()], Some(prov),
    ))
}

fn calc_segnetics(cat: &Catalog, t: &Channels, req: &SignalsReq) -> Kit {
    let mut bom = Vec::new();
    let mut prov = Channels::default();
    push_bs(cat, &mut bom, "g", "SMH4", 1, "Контроллер SMH4 (SMLogix)");
    let mut r_di = t.di + t.fdi;
    let mut r_do = t.d_o;
    let mut r_ai = t.ai + t.ait;
    let r_ao = t.ao;
    if r_ao > 0 {
        let n = ceil_div(r_ao, 4);
        push_bs(cat, &mut bom, "g", "FMR-1021-10-4", n, "8 DI, 6 DO, 8 AI, 4 AO");
        prov.di += n * 8; prov.d_o += n * 6; prov.ai += n * 8; prov.ao += n * 4;
        r_di = r_di.saturating_sub(n * 8);
        r_do = r_do.saturating_sub(n * 6);
        r_ai = r_ai.saturating_sub(n * 8);
    }
    if r_ai > 0 {
        let n = ceil_div(r_ai, 16);
        push_bs(cat, &mut bom, "g", "FMR-1010-10-4", n, "16 AI унив., 8 DO реле");
        prov.ai += n * 16; prov.d_o += n * 8;
        r_do = r_do.saturating_sub(n * 8);
    }
    if r_di > 0 && r_do > 0 {
        let sku = if req.out == "trans" { "FMR-3422-10-4" } else { "FMR-3022-10-4" };
        let n = ceil_div(r_di, 16).min(ceil_div(r_do, 12));
        if n > 0 {
            push_bs(cat, &mut bom, "g", sku, n, "16 DI, 12 DO");
            prov.di += n * 16; prov.d_o += n * 12;
            r_di = r_di.saturating_sub(n * 16);
            r_do = r_do.saturating_sub(n * 12);
        }
    }
    if r_di > 0 {
        let n = ceil_div(r_di, 32);
        push_bs(cat, &mut bom, "g", "FMR-2222-10-4", n, "32 DI (RS-485)");
        prov.di += n * 32;
    }
    if r_do > 0 {
        let n = ceil_div(r_do, 24);
        push_bs(cat, &mut bom, "g", "FMR-3030-10-4", n, "24 DO реле");
        prov.d_o += n * 24;
    }
    finalize_kit(
        "seg", "g", "hvac", "Segnetics SMH4 + FMR", "ОВиК и ИТП · SMLogix", bom,
        vec!["Линейка SMH4 + FMR (segnetics.com). Цены по запросу.".into()], Some(prov),
    )
}

pub fn calc_signals(cat: &Catalog, req: &SignalsReq) -> SignalsResp {
    let target = Channels {
        di: apply_res(req.di, req.res),
        d_o: apply_res(req.d_o, req.res),
        ai: apply_res(req.ai, req.res),
        ait: apply_res(req.ait, req.res),
        ao: apply_res(req.ao, req.res),
        fdi: apply_res(req.fdi, req.res),
    };
    let mut kits = vec![
        calc_owen(cat, &target, req),
        calc_regul(cat, &target, req),
        calc_abak(cat, &target, req, false),
        calc_abak(cat, &target, req, true),
    ];
    if let Some(s) = calc_siemens(cat, &target, req) {
        kits.push(s);
    }
    if let Some(o) = calc_oni(cat, &target, req) {
        kits.push(o);
    }
    if let Some(w) = calc_wb(cat, &target, req) {
        kits.push(w);
    }
    kits.push(calc_segnetics(cat, &target, req));
    SignalsResp { target, kits }
}

#[derive(Debug, Deserialize)]
pub struct OwenPlcReq {
    #[serde(default = "d_all")]
    pub kind: String,
    #[serde(default = "d_all")]
    pub env: String,
    #[serde(default = "d_all")]
    pub pwr: String,
    #[serde(default)]
    pub di: u32,
    #[serde(default, rename = "do")]
    pub d_o: u32,
    #[serde(default)]
    pub ai: u32,
    #[serde(default)]
    pub ao: u32,
    #[serde(default)]
    pub eth: bool,
    #[serde(default)]
    pub rs485: bool,
    #[serde(default = "d_true")]
    pub add_psu: bool,
}
fn d_all() -> String { "all".into() }

pub fn calc_owen_plc(cat: &Catalog, req: &OwenPlcReq) -> Vec<Kit> {
    let mut out = Vec::new();
    for c in &cat.plc.controllers {
        let kind = c.get("kind").and_then(|v| v.as_str()).unwrap_or("");
        let env = c.get("env").and_then(|v| v.as_str()).unwrap_or("");
        let pwr = c.get("pwr").and_then(|v| v.as_str()).unwrap_or("");
        let eth = c.get("eth").and_then(|v| v.as_u64()).unwrap_or(0);
        let rs485 = c.get("rs485").and_then(|v| v.as_u64()).unwrap_or(0);
        if req.kind != "all" && kind != req.kind { continue; }
        if req.env != "all" && env != req.env { continue; }
        if req.pwr != "all" && pwr != req.pwr { continue; }
        if req.eth && eth == 0 { continue; }
        if req.rs485 && rs485 == 0 { continue; }

        let s = match c.get("s").and_then(|v| v.as_str()) { Some(x) => x, None => continue };
        let w = c.get("w").and_then(|v| v.as_str()).unwrap_or(s);
        let cdi = c.get("di").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        let cfdi = c.get("fdi").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        let cdo = c.get("do").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        let cai = c.get("ai").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        let cao = c.get("ao").and_then(|v| v.as_u64()).unwrap_or(0) as u32;

        let mut bom: Vec<BomRow> = Vec::new();
        push_bs(cat, &mut bom, "o", s, 1, format!("{env} · {pwr}"));
        let rem_di = req.di.saturating_sub(cdi + cfdi);
        let rem_do = req.d_o.saturating_sub(cdo);
        let rem_ai = req.ai.saturating_sub(cai);
        let rem_ao = req.ao.saturating_sub(cao);
        let mut notes = Vec::new();
        if rem_di > 0 || rem_do > 0 || rem_ai > 0 || rem_ao > 0 {
            let bus = if eth > 0 { "eth" } else { "485" };
            let pick = |tp: &str| {
                cat.plc.io.iter().find(|v| {
                    v.get("bus").and_then(|x| x.as_str()) == Some(bus)
                        && v.get("io_type").and_then(|x| x.as_str()).unwrap_or("").starts_with(tp)
                })
            };
            if rem_di > 0 {
                if let Some(m) = pick("DI") {
                    let ch = m.get("ch").and_then(|x| x.as_u64()).unwrap_or(16) as u32;
                    let ms = m.get("s").and_then(|x| x.as_str()).unwrap_or("");
                    push_bs(cat, &mut bom, "o", ms, ceil_div(rem_di, ch.max(1)), "Автодобор DI");
                }
            }
            if rem_do > 0 {
                if let Some(m) = pick("DO") {
                    let ch = m.get("ch").and_then(|x| x.as_u64()).unwrap_or(8) as u32;
                    let ms = m.get("s").and_then(|x| x.as_str()).unwrap_or("");
                    push_bs(cat, &mut bom, "o", ms, ceil_div(rem_do, ch.max(1)), "Автодобор DO");
                }
            }
            if rem_ai > 0 {
                if let Some(m) = pick("AI") {
                    let ch = m.get("ch").and_then(|x| x.as_u64()).unwrap_or(8) as u32;
                    let ms = m.get("s").and_then(|x| x.as_str()).unwrap_or("");
                    push_bs(cat, &mut bom, "o", ms, ceil_div(rem_ai, ch.max(1)), "Автодобор AI");
                }
            }
            if rem_ao > 0 {
                if let Some(m) = pick("AO") {
                    let ch = m.get("ch").and_then(|x| x.as_u64()).unwrap_or(4) as u32;
                    let ms = m.get("s").and_then(|x| x.as_str()).unwrap_or("");
                    push_bs(cat, &mut bom, "o", ms, ceil_div(rem_ao, ch.max(1)), "Автодобор AO");
                }
            }
            notes.push(format!("Добавлены модули расширения ({bus})."));
        }
        if req.add_psu && pwr.contains("24") {
            push_bs(cat, &mut bom, "o", "96441", 1, "БП =24 В");
        }
        let sub = format!("{} DI · {} DO · {} AI · {} AO · {}×Eth · {}×RS-485", cdi + cfdi, cdo, cai, cao, eth, rs485);
        out.push(finalize_kit(format!("oplc:{s}"), "o", kind, w, sub, bom, notes, None));
    }
    out.sort_by(|a, b| a.sum.total_cmp(&b.sum));
    out.truncate(24);
    out
}
