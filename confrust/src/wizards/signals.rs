use crate::catalog::Catalog;
use crate::models::Item;
use crate::wizards::{finalize_kit, push_bs, push_item, BomRow, Channels, Kit};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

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

fn owen_by_w<'a>(cat: &'a Catalog, w: &str) -> Option<&'a Value> {
    cat.plc
        .controllers
        .iter()
        .chain(cat.plc.io.iter())
        .chain(cat.plc.psus.iter())
        .chain(cat.plc.extras.iter())
        .find(|v| v.get("w").and_then(|x| x.as_str()) == Some(w))
}

fn v_u32(v: &Value, k: &str) -> u32 {
    v.get(k).and_then(|x| x.as_u64()).unwrap_or(0) as u32
}
fn v_f64(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(|x| x.as_f64()).unwrap_or(0.0)
}
fn v_str<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(|x| x.as_str()).unwrap_or("")
}

#[derive(Clone)]
struct DpMod {
    w: String,
    s: String,
    di: u32,
    d_o: u32,
    p: f64,
}

struct DiscSol {
    mods: Vec<(String, String, u32, u32, u32)>, // (w, s, qty, di_tot, do_tot)
    di: u32,
    d_o: u32,
    cost: f64,
}

fn solve_owen_discrete_dp(cat: &Catalog, rem_di: u32, rem_do: u32, out_type: &str, bus: &str, max16: bool) -> DiscSol {
    let mut mods: Vec<DpMod> = Vec::new();
    let mut add_m = |w: &str, di: u32, d_o: u32| {
        if let Some(rec) = owen_by_w(cat, w) {
            let s = v_str(rec, "s").to_string();
            if s.is_empty() { return; }
            let p = v_f64(rec, "p");
            mods.push(DpMod {
                w: w.to_string(),
                s,
                di,
                d_o,
                p: if p > 0.0 { p } else { 20000.0 },
            });
        }
    };
    if bus == "eth" {
        add_m("МВ210-204", 20, 0);
        if !max16 { add_m("МВ210-212", 24, 0); }
        if out_type == "relay" {
            add_m("МУ210-401", 0, 8);
            add_m("МУ210-412", 0, 16);
            add_m("МК210-301", 6, 8);
            add_m("МК210-302", 12, 4);
        } else {
            add_m("МУ210-402", 0, 16);
            if !max16 { add_m("МУ210-403", 0, 24); }
            add_m("МК210-311", 6, 8);
            add_m("МК210-312", 12, 4);
        }
    } else {
        add_m("МВ110-224.8ДФ", 8, 0);
        add_m("МВ110-224.16ДН", 16, 0);
        if !max16 { add_m("МВ110-24.32ДН", 32, 0); }
        if out_type == "relay" {
            add_m("МУ110-224.8Р", 0, 8);
            add_m("МУ110-224.16Р", 0, 16);
            if !max16 { add_m("МУ110-24.32Р", 0, 32); }
            add_m("МК110-224.8ДН.4Р", 8, 4);
        } else {
            add_m("МУ110-224.8К", 0, 8);
            add_m("МУ110-224.16К", 0, 16);
        }
    }

    if mods.is_empty() {
        return DiscSol { mods: Vec::new(), di: 0, d_o: 0, cost: 0.0 };
    }

    let mut counts: BTreeMap<usize, u32> = BTreeMap::new();
    let mut d = rem_di as usize;
    let mut o = rem_do as usize;

    // Снять кратные эффективные модули на больших массивах для мгновенного DP
    if let Some((bi, bm)) = mods.iter().enumerate()
        .filter(|(_, m)| m.di > 0 && m.d_o == 0)
        .min_by(|a, b| (a.1.p / a.1.di as f64).total_cmp(&(b.1.p / b.1.di as f64)))
    {
        if d > 64 {
            let take = (d - 48) / (bm.di as usize);
            if take > 0 {
                *counts.entry(bi).or_insert(0) += take as u32;
                d -= take * (bm.di as usize);
            }
        }
    }
    if let Some((bi, bm)) = mods.iter().enumerate()
        .filter(|(_, m)| m.d_o > 0 && m.di == 0)
        .min_by(|a, b| (a.1.p / a.1.d_o as f64).total_cmp(&(b.1.p / b.1.d_o as f64)))
    {
        if o > 64 {
            let take = (o - 48) / (bm.d_o as usize);
            if take > 0 {
                *counts.entry(bi).or_insert(0) += take as u32;
                o -= take * (bm.d_o as usize);
            }
        }
    }

    if d > 0 || o > 0 {
        let w_stride = o + 1;
        let inf = 1e15_f64;
        let mut dp = vec![inf; (d + 1) * w_stride];
        let mut pick = vec![-1i32; (d + 1) * w_stride];
        dp[0] = 0.0;
        for i in 0..=d {
            for j in 0..=o {
                if i == 0 && j == 0 { continue; }
                let mut best = inf;
                let mut bi = -1i32;
                for (mi, md) in mods.iter().enumerate() {
                    let pi = i.saturating_sub(md.di as usize);
                    let pj = j.saturating_sub(md.d_o as usize);
                    if pi == i && pj == j { continue; }
                    let cost = dp[pi * w_stride + pj] + md.p;
                    if cost < best {
                        best = cost;
                        bi = mi as i32;
                    }
                }
                dp[i * w_stride + j] = best;
                pick[i * w_stride + j] = bi;
            }
        }
        let (mut ci, mut cj) = (d, o);
        while ci > 0 || cj > 0 {
            let m = pick[ci * w_stride + cj];
            if m < 0 { break; }
            let mi = m as usize;
            *counts.entry(mi).or_insert(0) += 1;
            ci = ci.saturating_sub(mods[mi].di as usize);
            cj = cj.saturating_sub(mods[mi].d_o as usize);
        }
    }

    let mut out = Vec::new();
    let (mut prov_di, mut prov_do, mut cost) = (0u32, 0u32, 0.0);
    for (mi, q) in counts {
        let md = &mods[mi];
        prov_di += md.di * q;
        prov_do += md.d_o * q;
        cost += md.p * (q as f64);
        out.push((md.w.clone(), md.s.clone(), q, md.di * q, md.d_o * q));
    }
    DiscSol { mods: out, di: prov_di, d_o: prov_do, cost }
}

struct AnalogSol {
    mods: Vec<(String, u32, &'static str)>, // (sku, qty, role)
    ai: u32,
    ait: u32,
    ao: u32,
    cost: f64,
}

fn solve_owen_analog(cat: &Catalog, req_ai: u32, req_ait: u32, req_ao: u32, bus: &str) -> AnalogSol {
    let mut mods = Vec::new();
    let (mut p_ai, mut p_ait, mut p_ao, mut cost) = (0u32, 0u32, 0u32, 0.0);
    let mut push_w = |w: &str, q: u32, role: &'static str| {
        if q == 0 { return; }
        if let Some(r) = owen_by_w(cat, w) {
            let s = v_str(r, "s").to_string();
            if !s.is_empty() {
                cost += v_f64(r, "p") * (q as f64);
                mods.push((s, q, role));
            }
        }
    };
    let tot_ai = req_ai + req_ait;
    if bus == "eth" {
        if tot_ai > 0 {
            let n = ceil_div(tot_ai, 8);
            if req_ait == 0 {
                push_w("МВ210-102", n, "AI (4–20 мА / В)");
                p_ai = n * 8;
            } else {
                push_w("МВ210-101", n, "AI универсальный (ток/В/ТС/ТП)");
                p_ait = req_ait.min(n * 8);
                p_ai = n * 8 - p_ait;
            }
        }
        if req_ao > 0 {
            let n = ceil_div(req_ao, 8);
            push_w("МУ210-502", n, "AO (4–20 мА / 0–10 В)");
            p_ao = n * 8;
        }
    } else {
        if tot_ai > 0 {
            let n8 = tot_ai / 8;
            let r8 = tot_ai % 8;
            let w_main = if req_ait == 0 { "МВ110-24.8АС" } else { "МВ110-224.8А" };
            let role_main = if req_ait == 0 { "AI (4–20 мА / В)" } else { "AI универсальный (ТС/ТП/ток)" };
            push_w(w_main, n8, role_main);
            let mut cap = n8 * 8;
            if r8 > 2 {
                push_w(w_main, 1, role_main);
                cap += 8;
            } else if r8 > 0 {
                push_w("МВ110-224.2А", 1, "AI универсальный (2 кан.)");
                cap += 2;
            }
            p_ait = req_ait.min(cap);
            p_ai = cap - p_ait;
        }
        if req_ao > 0 {
            let n = ceil_div(req_ao, 8);
            push_w("МУ110-224.8И", n, "AO (4–20 мА)");
            p_ao = n * 8;
        }
    }
    AnalogSol { mods, ai: p_ai, ait: p_ait, ao: p_ao, cost }
}

fn size_owen_psu<'a>(cat: &'a Catalog, watts_need: f64) -> Vec<(&'a Value, u32)> {
    let w = (watts_need * 1.3).max(8.0);
    let mut out = Vec::new();
    let mut add = |name: &str, q: u32| {
        if q == 0 { return; }
        if let Some(r) = owen_by_w(cat, name) { out.push((r, q)); }
    };
    if w <= 22.0 { add("БП30Б-Д3-24", 1); }
    else if w <= 48.0 { add("БП60Б-Д4-24", 1); }
    else if w <= 96.0 { add("БП120К-24", 1); }
    else {
        let n240 = (w / 190.0).floor() as u32;
        let rem = w - (n240 as f64) * 190.0;
        add("БП240К-24", n240);
        if rem > 96.0 { add("БП240К-24", 1); }
        else if rem > 48.0 { add("БП120К-24", 1); }
        else if rem > 0.0 { add("БП60Б-Д4-24", 1); }
    }
    if out.is_empty() {
        if let Some(last) = cat.plc.psus.last() { out.push((last, 1)); }
    }
    out
}

struct PrmSol<'a> {
    mods: Vec<&'a Value>,
    di: u32,
    d_o: u32,
    ai: u32,
    ao: u32,
    cost: f64,
}

fn solve_prm_expansion<'a>(cat: &'a Catalog, rem_di: u32, rem_do: u32, rem_ai: u32, rem_ao: u32, out_type: &str) -> Option<PrmSol<'a>> {
    let d_id = if out_type == "trans" { "ПРМ-24.2" } else { "ПРМ-24.1" };
    let cands: [Option<&Value>; 4] = [None, owen_by_w(cat, d_id), owen_by_w(cat, "ПРМ-24.3"), owen_by_w(cat, "ПРМ-24.6")];
    let mut best: Option<PrmSol> = None;
    for i in 0..cands.len() {
        for j in i..cands.len() {
            let pair: Vec<&Value> = [cands[i], cands[j]].into_iter().flatten().collect();
            let di: u32 = pair.iter().map(|m| v_u32(m, "di")).sum();
            let d_o: u32 = pair.iter().map(|m| v_u32(m, "do")).sum();
            let ai: u32 = pair.iter().map(|m| v_u32(m, "ai")).sum();
            let ao: u32 = pair.iter().map(|m| v_u32(m, "ao")).sum();
            if di >= rem_di && d_o >= rem_do && ai >= rem_ai && ao >= rem_ao {
                let cost: f64 = pair.iter().map(|m| v_f64(m, "p")).sum();
                if best.as_ref().map(|b| cost < b.cost).unwrap_or(true) {
                    best = Some(PrmSol { mods: pair, di, d_o, ai, ao, cost });
                }
            }
        }
    }
    best
}

fn calc_owen(cat: &Catalog, t: &Channels, req: &SignalsReq) -> Kit {
    let mut bom = Vec::new();
    let mut notes = Vec::new();
    let cpu_q = if req.red { 2 } else { 1 };
    if req.red {
        notes.push("Аппаратное горячее резервирование ЦПУ у ОВЕН ПЛК210 не предусмотрено — добавлен 2-й ПЛК в холодный резерв (ЗИП).".into());
    }

    if req.owen_arch == "pr" {
        let mut best_pr: Option<(&Value, PrmSol)> = None;
        for c in &cat.plc.controllers {
            if v_str(c, "kind") != "pr" { continue; }
            let prm_max = c.get("prm_max").and_then(|x| x.as_u64()).unwrap_or(0) as usize;
            let c_fdi = v_u32(c, "fdi");
            let c_di = v_u32(c, "di");
            let c_do = v_u32(c, "do");
            let c_ai = v_u32(c, "ai");
            let c_ao = v_u32(c, "ao");
            if req.onboard && c_fdi < t.fdi { continue; }
            if req.out == "trans" && c_do > 0 && !v_str(c, "out_t").contains("Транз") && t.d_o > 0 && req.onboard { continue; }
            let on_di = if req.onboard { c_di + c_fdi.saturating_sub(t.fdi) } else { 0 };
            let on_do = if req.onboard { c_do } else { 0 };
            let on_ai = if req.onboard { c_ai } else { 0 };
            let on_ao = if req.onboard { c_ao } else { 0 };
            if let Some(exp) = solve_prm_expansion(
                cat,
                t.di.saturating_sub(on_di),
                t.d_o.saturating_sub(on_do),
                (t.ai + t.ait).saturating_sub(on_ai),
                t.ao.saturating_sub(on_ao),
                &req.out,
            ) {
                if exp.mods.len() > prm_max { continue; }
                let tot_cost = v_f64(c, "p") * (cpu_q as f64) + exp.cost;
                if best_pr.as_ref().map(|(bc, be)| tot_cost < v_f64(bc, "p") * (cpu_q as f64) + be.cost).unwrap_or(true) {
                    best_pr = Some((c, exp));
                }
            }
        }
        if let Some((c, exp)) = best_pr {
            let cs = v_str(c, "s");
            push_bs(cat, &mut bom, "o", cs, cpu_q, format!("Программируемое реле ({})", v_str(c, "env")));
            for m in &exp.mods {
                push_bs(cat, &mut bom, "o", v_str(m, "s"), 1, "Модуль расширения ПРМ");
            }
            if v_str(c, "pwr").contains("24") {
                for (ps, q) in size_owen_psu(cat, 8.0 + (exp.mods.len() as f64) * 4.0) {
                    push_bs(cat, &mut bom, "o", v_str(ps, "s"), q * cpu_q, "Питание =24 В");
                }
            }
            let p_di = (if req.onboard { v_u32(c, "di") + v_u32(c, "fdi").saturating_sub(t.fdi) } else { 0 }) + exp.di;
            let p_fdi = if req.onboard { v_u32(c, "fdi") } else { 0 };
            let p_do = (if req.onboard { v_u32(c, "do") } else { 0 }) + exp.d_o;
            let p_tot_ai = (if req.onboard { v_u32(c, "ai") } else { 0 }) + exp.ai;
            let p_ait = t.ait.min(p_tot_ai);
            let p_ai = p_tot_ai - p_ait;
            let p_ao = (if req.onboard { v_u32(c, "ao") } else { 0 }) + exp.ao;
            notes.push(format!("Серия {} (Owen Logic) — расширение до {}×ПРМ по внутренней шине.", v_str(c, "w"), v_u32(c, "prm_max")));
            return finalize_kit(
                "owen", "o", "priced", "ОВЕН · ПР + ПРМ", "Owen Logic · компактное решение",
                bom, notes, Some(Channels { di: p_di, d_o: p_do, ai: p_ai, ait: p_ait, ao: p_ao, fdi: p_fdi }),
            );
        }
        notes.push("Заданное число сигналов превышает предел ПР + 2×ПРМ — автоматически переключено на ПЛК210 + Мх210.".into());
    }

    let bus = if req.owen_arch == "485" { "485" } else { "eth" };
    let cpu_pool: &[&str] = if bus == "eth" {
        if req.onboard {
            &["ПЛК210-12-CS", "ПЛК210-13-CS", "ПЛК210-11-CS", "ПЛК210-14-CS", "ПЛК200-02-CS", "ПЛК200-03-CS", "ПЛК200-04-CS", "ПЛК210-02-CS", "ПЛК210-03-CS"]
        } else {
            &["ПЛК200-01-CS", "ПЛК210-11-CS", "ПЛК210-12-CS"]
        }
    } else if req.onboard {
        &["ПЛК110-24.60.К-М", "ПЛК110-24.60.Р-М", "ПЛК110-24.30.К-М", "ПЛК110-24.30.Р-М", "ПЛК160-24.У-М"]
    } else {
        &["ПЛК110-24.30.Р-М", "ПЛК110-24.30.К-М"]
    };

    let mut best: Option<(f64, &Value, DiscSol, AnalogSol, Vec<(&Value, u32)>, u32, u32, u32, u32, u32, u32)> = None;
    for &w in cpu_pool {
        let Some(c) = owen_by_w(cat, w) else { continue };
        let on_fdi = if req.onboard { v_u32(c, "fdi") } else { 0 };
        let used_fdi = t.fdi.min(on_fdi);
        let rem_fdi = t.fdi.saturating_sub(on_fdi);
        let on_di = if req.onboard { v_u32(c, "di") + on_fdi.saturating_sub(used_fdi) } else { 0 };
        let do_ok = t.d_o == 0 || !req.onboard || if req.out == "trans" { v_str(c, "out_t").contains("Транз") } else { v_str(c, "out_t").contains("Реле") };
        let on_do = if req.onboard && do_ok { v_u32(c, "do") } else { 0 };
        let on_ai = if req.onboard { v_u32(c, "ai") } else { 0 };
        let on_ao = if req.onboard { v_u32(c, "ao") } else { 0 };

        let rem_di = t.di.saturating_sub(on_di) + rem_fdi;
        let rem_do = t.d_o.saturating_sub(on_do);
        let rem_ait = t.ait.saturating_sub(t.ait.min(on_ai));
        let rem_ai = t.ai.saturating_sub(on_ai.saturating_sub(t.ait));
        let rem_ao = t.ao.saturating_sub(on_ao);

        let disc = solve_owen_discrete_dp(cat, rem_di, rem_do, &req.out, bus, req.max16);
        let an = solve_owen_analog(cat, rem_ai, rem_ait, rem_ao, bus);
        let io_cnt: u32 = disc.mods.iter().map(|m| m.2).sum::<u32>() + an.mods.iter().map(|m| m.1).sum::<u32>();
        let psus = size_owen_psu(cat, 10.0 + (io_cnt as f64) * 4.5);
        let psu_cost: f64 = psus.iter().map(|(p, q)| v_f64(p, "p") * (*q as f64)).sum();
        let tot_cost = v_f64(c, "p") * (cpu_q as f64) + disc.cost + an.cost + psu_cost;

        if best.as_ref().map(|b| tot_cost < b.0).unwrap_or(true) {
            best = Some((tot_cost, c, disc, an, psus, on_di, on_do, on_ai, on_ao, on_fdi, used_fdi));
        }
    }

    let mut prov = Channels::default();
    if let Some((_, c, disc, an, psus, on_di, on_do, on_ai, on_ao, on_fdi, used_fdi)) = best {
        push_bs(cat, &mut bom, "o", v_str(c, "s"), cpu_q, format!("Контроллер ({}, {})", v_str(c, "env"), if bus == "eth" { "Ethernet" } else { "RS-485" }));
        for (_, sku, q, di_t, do_t) in &disc.mods {
            let role = if *di_t > 0 && *do_t > 0 { "Комб. DI/DO" } else if *di_t > 0 { "Дискретный ввод DI" } else if req.out == "relay" { "Дискр. вывод DO (реле)" } else { "Дискр. вывод DO (транз.)" };
            push_bs(cat, &mut bom, "o", sku, *q, role);
        }
        for (sku, q, role) in &an.mods {
            push_bs(cat, &mut bom, "o", sku, *q, *role);
        }
        for (ps, q) in &psus {
            push_bs(cat, &mut bom, "o", v_str(ps, "s"), q * cpu_q, "Блок питания =24 В");
        }
        prov = Channels {
            di: on_di + disc.di,
            d_o: on_do + disc.d_o,
            ai: on_ai.saturating_sub(t.ait.min(on_ai)) + an.ai,
            ait: t.ait.min(on_ai) + an.ait,
            ao: on_ao + an.ao,
            fdi: on_fdi,
        };
        if req.onboard && (on_di > 0 || on_do > 0 || on_ai > 0 || on_ao > 0) {
            notes.push(format!(
                "Учтены встроенные каналы {} (DP-оптимизация Мх{}): {on_di} DI{} {on_do} DO {on_ai} AI {on_ao} AO.",
                v_str(c, "w"),
                if bus == "eth" { "210" } else { "110" },
                if used_fdi > 0 { format!(" + {used_fdi} FDI,") } else { ",".into() }
            ));
        }
    }
    if bus == "eth" {
        notes.push("Подключение модулей Мх210 по Ethernet (Modbus TCP / авто-байпас). Цены с НДС owen.ru.".into());
    } else {
        notes.push("Подключение модулей Мх110 по RS-485 (Modbus RTU, до 32 модулей без повторителя). Цены с НДС owen.ru.".into());
    }
    finalize_kit(
        "owen", "o", "priced",
        if bus == "eth" { "ОВЕН · ПЛК210 / 200 + Мх210" } else { "ОВЕН · ПЛК110 + Мх110" },
        if bus == "eth" { "CODESYS V3.5 · Ethernet" } else { "CODESYS V2.3 · RS-485" },
        bom, notes, Some(prov),
    )
}

fn calc_regul(cat: &Catalog, t: &Channels, req: &SignalsReq) -> Kit {
    let mut bom = Vec::new();
    let mut notes = Vec::new();
    let mult = if req.red { 2 } else { 1 };
    let mode = req.regul_mode.as_str();

    if mode == "r050" {
        push_bs(cat, &mut bom, "r", "R050 CU 00 051", mult, "ЦПУ Regul R050");
        let di16 = ceil_div(t.di, 16);
        let (do16, do8) = if t.d_o == 0 { (0, 0) } else if req.out == "relay" { (0, ceil_div(t.d_o, 8)) } else { (ceil_div(t.d_o, 16), 0) };
        let ai8 = ceil_div(t.ai, 8);
        let ait4 = ceil_div(t.ait, 4);
        let ao2 = ceil_div(t.ao, 2);
        let fdi1 = t.fdi;
        push_bs(cat, &mut bom, "r", "R050 DI 16 011", di16, "16 DI =24 В");
        push_bs(cat, &mut bom, "r", "R050 DO 16 011", do16, "16 DO (транз.)");
        push_bs(cat, &mut bom, "r", "R050 DO 08 021", do8, "8 DO (реле)");
        push_bs(cat, &mut bom, "r", "R050 AI 08 011", ai8, "8 AI (ток/напр.)");
        push_bs(cat, &mut bom, "r", "R050 AI 04 131", ait4, "4 AI (ТС/ТП)");
        push_bs(cat, &mut bom, "r", "R050 AO 02 031", ao2, "2 AO (ток/напр.)");
        push_bs(cat, &mut bom, "r", "R050 DA 01 011", fdi1, "1 FDI счётный");
        let io_cnt = di16 + do16 + do8 + ai8 + ait4 + ao2 + fdi1;
        let racks = ceil_div(io_cnt, 16).max(1);
        push_bs(cat, &mut bom, "r", "R050 PP 00 011", racks * mult, "Модуль питания =24 В");
        if racks > 1 { push_bs(cat, &mut bom, "r", "R050 ST 00 011", racks - 1, "Расширение шины R050"); }
        notes.push(format!("Компактная серия Regul R050 ({io_cnt} мод. I/O, {racks} корз.). Цены по запросу."));
        return finalize_kit("regul", "r", "asu", "Regul R050", "РЕГЛАБ · компактная серия", bom, notes,
            Some(Channels { di: di16 * 16, d_o: do16 * 16 + do8 * 8, ai: ai8 * 8, ait: ait4 * 4, ao: ao2 * 2, fdi: fdi1 }));
    }
    if mode == "r200" {
        push_bs(cat, &mut bom, "r", "R200 CU 00 011", mult, "ЦПУ Regul R200");
        let mut di16 = t.di / 16; let mut di8 = 0;
        if req.max16 { di16 = ceil_div(t.di, 16); } else { let r = t.di % 16; if r > 8 { di16 += 1; } else if r > 0 { di8 = 1; } }
        let (mut do16, mut do8, do_sku8) = (0u32, 0u32, if req.out == "relay" { "R200 DO 08 021" } else { "R200 DO 08 011" });
        if t.d_o > 0 {
            if req.out == "relay" { do8 = ceil_div(t.d_o, 8); }
            else { do16 = t.d_o / 16; let r = t.d_o % 16; if r > 8 { do16 += 1; } else if r > 0 { do8 = 1; } }
        }
        let ai8 = ceil_div(t.ai, 8);
        let ait4 = ceil_div(t.ait, 4);
        let mut ao4 = t.ao / 4; let mut ao2 = 0;
        let ar = t.ao % 4; if ar > 2 { ao4 += 1; } else if ar > 0 { ao2 = 1; }
        let fdi1 = t.fdi;
        push_bs(cat, &mut bom, "r", "R200 DI 16 011", di16, "16 DI =24 В");
        push_bs(cat, &mut bom, "r", "R200 DI 08 011", di8, "8 DI =24 В");
        push_bs(cat, &mut bom, "r", "R200 DO 16 011", do16, "16 DO (транз.)");
        push_bs(cat, &mut bom, "r", do_sku8, do8, if req.out == "relay" { "8 DO (реле)" } else { "8 DO (транз.)" });
        push_bs(cat, &mut bom, "r", "R200 AI 08 011", ai8, "8 AI (ток/напр.)");
        push_bs(cat, &mut bom, "r", "R200 AI 04 031", ait4, "4 AI (ТС/ТП)");
        push_bs(cat, &mut bom, "r", "R200 AO 04 011", ao4, "4 AO");
        push_bs(cat, &mut bom, "r", "R200 AO 02 011", ao2, "2 AO");
        push_bs(cat, &mut bom, "r", "R200 DA 01 011", fdi1, "1 FDI счётный");
        let io_cnt = di16 + di8 + do16 + do8 + ai8 + ait4 + ao4 + ao2 + fdi1;
        push_bs(cat, &mut bom, "r", "R200 PP 00 011", ceil_div(io_cnt, 16).max(1) * mult, "Модуль питания =24 В");
        notes.push("Внимание: выпуск Regul R200 завершён — для новых проектов рекомендуется R500, R400 или R050.".into());
        return finalize_kit("regul", "r", "asu", "Regul R200 (архив)", "РЕГЛАБ · архивная серия", bom, notes,
            Some(Channels { di: di16 * 16 + di8 * 8, d_o: do16 * 16 + do8 * 8, ai: ai8 * 8, ait: ait4 * 4, ao: ao4 * 4 + ao2 * 2, fdi: fdi1 }));
    }

    // R500 / R400 + R500
    let (mut di32, mut di16) = (0u32, 0u32);
    if t.di > 0 {
        if req.max16 { di16 = ceil_div(t.di, 16); }
        else { di32 = t.di / 32; let r = t.di % 32; if r > 16 { di32 += 1; } else if r > 0 { di16 = 1; } }
    }
    let (mut do32, mut do16) = (0u32, 0u32);
    if t.d_o > 0 {
        if req.out == "relay" || req.max16 { do16 = ceil_div(t.d_o, 16); }
        else { do32 = t.d_o / 32; let r = t.d_o % 32; if r > 16 { do32 += 1; } else if r > 0 { do16 = 1; } }
    }
    let (mut ai16, mut ai8) = (0u32, 0u32);
    if t.ai > 0 {
        if req.max16 { ai8 = ceil_div(t.ai, 8); }
        else { ai16 = t.ai / 16; let r = t.ai % 16; if r > 8 { ai16 += 1; } else if r > 0 { ai8 = 1; } }
    }
    let ait8 = ceil_div(t.ait, 8);
    let ao8 = ceil_div(t.ao, 8);
    let fdi3 = ceil_div(t.fdi, 3);
    let io_cnt = di32 + di16 + do32 + do16 + ai16 + ai8 + ait8 + ao8 + fdi3;
    let racks = ceil_div(io_cnt, 12).max(1);
    let pp_total = racks * mult;

    if mode == "r400" {
        push_bs(cat, &mut bom, "r", "R400 CU 00 071", mult, "Панельный ПЛК 7\" IP66");
    } else {
        push_bs(cat, &mut bom, "r", if req.red { "R500 CU 00 061" } else { "R500 CU 00 051" }, mult, if req.red { "ЦПУ с резервированием" } else { "ЦПУ Regul R500" });
    }
    push_bs(cat, &mut bom, "r", if req.red { "R500 PP 00 051" } else { "R500 PP 00 011" }, pp_total, format!("Питание =24 В ({racks} корз.)"));
    push_bs(cat, &mut bom, "r", "R500 DI 32 013", di32, "32 DI =24 В");
    push_bs(cat, &mut bom, "r", "R500 DI 16 021", di16, "16 DI =24 В");
    push_bs(cat, &mut bom, "r", "R500 DO 32 013", do32, "32 DO (транз.)");
    push_bs(cat, &mut bom, "r", "R500 DO 16 021", do16, "16 DO (реле, 2 А)");
    push_bs(cat, &mut bom, "r", "R500 AI 16 012", ai16, "16 AI (4–20 мА)");
    push_bs(cat, &mut bom, "r", "R500 AI 08 061", ai8, "8 AI универсальный");
    push_bs(cat, &mut bom, "r", "R500 AI 08 031", ait8, "8 AI (ТС/ТП)");
    push_bs(cat, &mut bom, "r", "R500 AO 08 011", ao8, "8 AO (ток/напр.)");
    push_bs(cat, &mut bom, "r", "R500 DA 03 011", fdi3, "3 FDI (счёт/частота)");

    if mode == "r500" && req.red {
        push_bs(cat, &mut bom, "r", "R500 CH 02 033", 1, "Шасси 2-слот. для резерв. ЦПУ");
        push_bs(cat, &mut bom, "r", "R500 CH 02 012", pp_total, "Шасси резервируемых БП");
        push_bs(cat, &mut bom, "r", "R500 CH 01 011", io_cnt, "Шасси 1-слот. для I/O");
    } else {
        let cpu_ch = if mode == "r400" { 0 } else { 1 };
        push_bs(cat, &mut bom, "r", "R500 CH 01 011", cpu_ch + pp_total + io_cnt, "Шасси 1-слот. (по 1 на мод.)");
    }
    push_bs(cat, &mut bom, "r", "R500 ST 00 001", 1, "Оконечный модуль шины");
    if racks > 1 {
        push_bs(cat, &mut bom, "r", "R500 ST 01 023", racks - 1, "Расширитель шины OUT (RJ45)");
        push_bs(cat, &mut bom, "r", "R500 ST 01 013", racks - 1, "Расширитель шины IN (RJ45)");
    }
    notes.push(format!("Расчёт: {io_cnt} мод. I/O, {racks} корз., шасси CH и терминатор ST включены. Цены по запросу (reglab.ru)."));
    finalize_kit(
        "regul", "r", "asu",
        if mode == "r400" { "Regul R400 + R500" } else { "Regul R500" },
        "Astra.IDE · РЕГЛАБ / Прософт-Системы",
        bom, notes,
        Some(Channels { di: di32 * 32 + di16 * 16, d_o: do32 * 32 + do16 * 16, ai: ai16 * 16 + ai8 * 8, ait: ait8 * 8, ao: ao8 * 8, fdi: fdi3 * 3 }),
    )
}

fn calc_abak(cat: &Catalog, t: &Channels, req: &SignalsReq, k3: bool) -> Kit {
    let mut bom = Vec::new();
    let mut notes = Vec::new();
    let mult = if req.red { 2 } else { 1 };
    if !k3 {
        let di16 = ceil_div(t.di, 16);
        let do16 = ceil_div(t.d_o, 16);
        let ai8 = ceil_div(t.ai + t.ait, 8);
        let ao8 = ceil_div(t.ao, 8);
        let fdi8 = ceil_div(t.fdi, 8);
        let io_cnt = di16 + do16 + ai8 + ao8 + fdi8;
        let cpu_cnt = ceil_div(io_cnt, 100).max(1) * mult;
        let tm_cnt = ceil_div(io_cnt, 16).max(1) * mult;
        push_bs(cat, &mut bom, "b", "K2.CPU.00.00.00", cpu_cnt, if req.red { "ЦПУ K2 (резерв)" } else { "ЦПУ АБАК К2" });
        push_bs(cat, &mut bom, "b", "K2.TM.03.02.00", tm_cnt, "Питание шины TBUS");
        push_bs(cat, &mut bom, "b", "K2.DI.00.16.00", di16, "16 DI =24 В");
        push_bs(cat, &mut bom, "b", "K2.DO.00.16.00", do16, "16 DO (транз.)");
        if req.out == "relay" && do16 > 0 { push_bs(cat, &mut bom, "b", "ATB.DO.16.20.01", do16, "Релейная кросс-плата 16 DO"); }
        push_bs(cat, &mut bom, "b", "K2.AI.00.08.01", ai8, "8 AI универсальный");
        push_bs(cat, &mut bom, "b", "K2.AO.00.08.00", ao8, "8 AO (4–20 мА)");
        push_bs(cat, &mut bom, "b", "K2.FM.00.08.00", fdi8, "8 FDI (частота/имп.)");
        notes.push(format!("Официальные коды incomsystem.ru. {io_cnt} мод. I/O, {tm_cnt}×TBUS. Цены по запросу."));
        return finalize_kit("abak2", "b", "asu", "АБАК ПЛК K2", "Инкомсистем · CODESYS V3.5", bom, notes,
            Some(Channels { di: di16 * 16, d_o: do16 * 16, ai: (ai8 * 8).saturating_sub(t.ait), ait: t.ait.min(ai8 * 8), ao: ao8 * 8, fdi: fdi8 * 8 }));
    }

    let paz = req.paz;
    let (mut di32, mut di16) = (0u32, 0u32);
    if t.di > 0 {
        if paz || req.max16 { di16 = ceil_div(t.di, 16); }
        else { di32 = t.di / 32; let r = t.di % 32; if r > 16 { di32 += 1; } else if r > 0 { di16 = 1; } }
    }
    let (mut do32, mut do16) = (0u32, 0u32);
    if t.d_o > 0 {
        if paz || req.max16 || req.out == "relay" { do16 = ceil_div(t.d_o, 16); }
        else { do32 = t.d_o / 32; let r = t.d_o % 32; if r > 16 { do32 += 1; } else if r > 0 { do16 = 1; } }
    }
    let (mut ai16, mut ai8) = (0u32, 0u32);
    if t.ai > 0 {
        if paz || req.max16 { ai8 = ceil_div(t.ai, 8); }
        else { ai16 = t.ai / 16; let r = t.ai % 16; if r > 8 { ai16 += 1; } else if r > 0 { ai8 = 1; } }
    }
    let ait8 = ceil_div(t.ait, 8);
    let (ao8, ao4) = if paz { (0, ceil_div(t.ao, 4)) } else { (ceil_div(t.ao, 8), 0) };
    let fdi8 = ceil_div(t.fdi, 8);
    let io_cnt = di32 + di16 + do32 + do16 + ai16 + ai8 + ait8 + ao8 + ao4 + fdi8;
    let cpu_cnt = ceil_div(io_cnt, 100).max(1) * mult;
    let tm_cnt = ceil_div(io_cnt, 16).max(1) * mult;

    push_bs(cat, &mut bom, "b", if paz { "K3.CPU.11.00.00 (ПАЗ)" } else if req.red { "K3.CPU.11.00.00" } else { "K3.CPU.10.00.00" }, cpu_cnt, if paz { "ЦПУ ПАЗ (SIL2/SIL3)" } else { "ЦПУ АБАК K3" });
    push_bs(cat, &mut bom, "b", if paz { "K3.TM.12.00.00 (ПАЗ)" } else if req.red { "K3.TM.12.00.00" } else { "K3.TM.11.00.00" }, tm_cnt, "Питание шины TBUS");
    push_bs(cat, &mut bom, "b", "K3.DI.12.32.00", di32, "32 DI =24 В");
    push_bs(cat, &mut bom, "b", if paz { "K3.DI.10.16.00 (ПАЗ)" } else { "K3.DI.10.16.00" }, di16, if paz { "16 DI ПАЗ (SIL)" } else { "16 DI =24 В" });
    push_bs(cat, &mut bom, "b", "K3.DO.11.32.00", do32, "32 DO (транз.)");
    push_bs(cat, &mut bom, "b", if paz { "K3.DO.20.16.00 (ПАЗ)" } else { "K3.DO.10.16.00" }, do16, if paz { "16 DO ПАЗ (SIL)" } else { "16 DO (транз.)" });
    if req.out == "relay" && !paz && do16 > 0 { push_bs(cat, &mut bom, "b", "ATB.DO.16.20.01", do16, "Релейная кросс-плата 16 DO"); }
    push_bs(cat, &mut bom, "b", "K3.AI.14.16.00", ai16, "16 AI (ток/напр.)");
    push_bs(cat, &mut bom, "b", "K3.AI.12.08.00", ai8, "8 AI (ток/напр.)");
    push_bs(cat, &mut bom, "b", if paz { "K3.AI.10.08.00 (ПАЗ)" } else { "K3.AI.10.08.00" }, ait8, if paz { "8 AI ТС ПАЗ (SIL)" } else { "8 AI ТС" });
    push_bs(cat, &mut bom, "b", "K3.AO.11.08.00", ao8, "8 AO (4–20 мА)");
    push_bs(cat, &mut bom, "b", "K3.AO.10.04.00 (ПАЗ)", ao4, "4 AO ПАЗ (SIL)");
    push_bs(cat, &mut bom, "b", "K3.FM.12.08.00", fdi8, "8 FDI (частота/имп.)");

    notes.push(format!("Официальные коды НИЦ «Инкомсистем» (incomsystem.ru). {io_cnt} мод. I/O, {tm_cnt}×TBUS. Цены по запросу."));
    finalize_kit(
        "abak3", "b", "asu",
        if paz { "АБАК ПЛК K3 ПАЗ (SIL)" } else { "АБАК ПЛК K3" },
        "Инкомсистем · CODESYS V3.5", bom, notes,
        Some(Channels { di: di32 * 32 + di16 * 16, d_o: do32 * 32 + do16 * 16, ai: ai16 * 16 + ai8 * 8, ait: ait8 * 8, ao: ao8 * 8 + ao4 * 4, fdi: fdi8 * 8 }),
    )
}

fn calc_siemens(cat: &Catalog, t: &Channels, req: &SignalsReq) -> Option<Kit> {
    let bad = ["разъем", "кабель", "шина", "монтажн", "крышк", "заглушк", "лиценз", "карта памяти", "аксессуар"];
    let pool: Vec<&Item> = cat
        .cat_slice("si_plc")
        .iter()
        .map(|&i| &cat.items[i])
        .filter(|x| { let nl = x.n.to_lowercase(); !bad.iter().any(|w| nl.contains(w)) })
        .collect();
    if pool.is_empty() { return None; }
    let pick = |pred: &dyn Fn(&Item) -> bool| -> Option<&Item> {
        pool.iter().copied().filter(|x| pred(x)).min_by_key(|x| (x.p.is_none(), x.p.unwrap_or(1e12) as u64))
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
            if let Some(cpu) = pick(&|x| x.s.starts_with("6ES7511-1AK02")).or_else(|| pick(&|x| x.s.starts_with("6ES7511") || x.s.starts_with("6ES7513"))) {
                push_item(&mut bom, cpu, if req.red { 2 } else { 1 }, "CPU S7-1500 (PROFINET)");
            }
            if r_di > 0 {
                if let Some(m) = pick(&|x| x.s.starts_with("6ES7521-1BL00")).or_else(|| pick(&|x| x.s.starts_with("6ES7521"))) {
                    let cap = if m.n.contains("32") { 32 } else { 16 };
                    let n = ceil_div(r_di, cap);
                    push_item(&mut bom, m, n, format!("Модуль DI ({cap} кан.)"));
                    prov.di += n * cap;
                }
            }
            if r_do > 0 {
                let m = if want_rel { pick(&|x| x.s.starts_with("6ES7522-5HF00")) } else { pick(&|x| x.s.starts_with("6ES7522-1BL01")) }
                    .or_else(|| pick(&|x| x.s.starts_with("6ES7522")));
                if let Some(m) = m {
                    let cap = if m.n.contains("32") { 32 } else if m.n.contains('8') { 8 } else { 16 };
                    let n = ceil_div(r_do, cap);
                    push_item(&mut bom, m, n, format!("Модуль DQ ({cap} кан.)"));
                    prov.d_o += n * cap;
                }
            }
            if r_ai + r_ait > 0 {
                if let Some(m) = pick(&|x| x.s.starts_with("6ES7531-7KF00")).or_else(|| pick(&|x| x.s.starts_with("6ES7531"))) {
                    let cap = m.attr_f64("ai").unwrap_or(8.0) as u32;
                    let n = ceil_div(r_ai + r_ait, cap.max(1));
                    push_item(&mut bom, m, n, format!("Модуль AI ({cap} кан.)"));
                    prov.ai += (n * cap).min(r_ai);
                    prov.ait += (n * cap).saturating_sub(prov.ai);
                }
            }
            if r_ao > 0 {
                if let Some(m) = pick(&|x| x.s.starts_with("6ES7532-5HD00")).or_else(|| pick(&|x| x.s.starts_with("6ES7532"))) {
                    let cap = m.attr_f64("ao").unwrap_or(4.0) as u32;
                    let n = ceil_div(r_ao, cap.max(1));
                    push_item(&mut bom, m, n, format!("Модуль AQ ({cap} кан.)"));
                    prov.ao += n * cap;
                }
            }
            ("Siemens SIMATIC S7-1500", "TIA Portal · АСУ ТП (парал. импорт)")
        }
        "logo" => {
            if let Some(cpu) = pick(&|x| x.s.starts_with("6ED1052-1MD08")).or_else(|| pick(&|x| x.s.starts_with("6ED1052"))) {
                push_item(&mut bom, cpu, 1, "Логический модуль LOGO! 8 (8 DI / 4 DO)");
                if req.onboard {
                    prov.di += 8; prov.d_o += 4;
                    r_di = r_di.saturating_sub(8);
                    r_do = r_do.saturating_sub(4);
                }
            }
            if r_di > 0 || r_do > 0 {
                if let Some(dm) = pick(&|x| x.s.starts_with("6ED1055-1NB10")).or_else(|| pick(&|x| x.s.starts_with("6ED1055-1MB00"))).or_else(|| pick(&|x| x.s.starts_with("6ED1055"))) {
                    let d_cap = dm.attr_f64("di").unwrap_or(8.0) as u32;
                    let o_cap = dm.attr_f64("do").unwrap_or(8.0) as u32;
                    let n = ceil_div(r_di, d_cap.max(1)).max(ceil_div(r_do, o_cap.max(1))).min(8);
                    if n > 0 {
                        push_item(&mut bom, dm, n, format!("Модуль LOGO! DM ({d_cap} DI / {o_cap} DO)"));
                        prov.di += n * d_cap; prov.d_o += n * o_cap;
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
                notes.push("Превышен лимит одного LOGO! 8 (24 DI / 20 DO) — выберите S7-1200.".into());
            }
            ("Siemens LOGO! 8", "LOGO! Soft Comfort · малая автоматика")
        }
        _ => {
            let cpu = if want_rel { pick(&|x| x.s.starts_with("6ES7214-1HG40-0XB0")) } else { pick(&|x| x.s.starts_with("6ES7214-1AG40-0XB0")) }
                .or_else(|| pick(&|x| x.s.starts_with("6ES7214-1") || x.s.starts_with("6ES7215-1")));
            if let Some(c) = cpu {
                push_item(&mut bom, c, 1, "CPU 1214C (встр. 14 DI / 10 DO / 2 AI)");
                mods += 1;
                if req.onboard {
                    let bd = c.attr_f64("di").unwrap_or(14.0) as u32;
                    let bo = c.attr_f64("do").unwrap_or(10.0) as u32;
                    let ba = c.attr_f64("ai").unwrap_or(2.0) as u32;
                    prov.di += bd; prov.d_o += bo; prov.ai += r_ai.min(ba);
                    r_di = r_di.saturating_sub(bd);
                    r_do = r_do.saturating_sub(bo);
                    r_ai = r_ai.saturating_sub(ba);
                }
            }
            if r_di > 0 {
                let m = if !req.max16 && r_di >= 24 { pick(&|x| x.s.starts_with("6ES7221-1BL32")) } else { None }
                    .or_else(|| pick(&|x| x.s.starts_with("6ES7221-1BH32-0XB0")))
                    .or_else(|| pick(&|x| x.s.starts_with("6ES7221")));
                if let Some(m) = m {
                    let cap = if m.n.contains("32") { 32 } else { 16 };
                    let n = ceil_div(r_di, cap);
                    push_item(&mut bom, m, n, format!("SM 1221 ({cap} DI =24 В)"));
                    prov.di += n * cap; mods += n;
                }
            }
            if r_do > 0 {
                let m = if want_rel { pick(&|x| x.s.starts_with("6ES7222-1HF32-0XB0")) } else { pick(&|x| x.s.starts_with("6ES7222-1BH32-0XB0")) }
                    .or_else(|| pick(&|x| x.s.starts_with("6ES7222")));
                if let Some(m) = m {
                    let cap = if m.n.contains("16") { 16 } else { 8 };
                    let n = ceil_div(r_do, cap);
                    push_item(&mut bom, m, n, format!("SM 1222 ({cap} DO)"));
                    prov.d_o += n * cap; mods += n;
                }
            }
            if r_ai > 0 {
                let m = if r_ai > 4 { pick(&|x| x.s.starts_with("6ES7231-4HF32-0XB0")) } else { None }
                    .or_else(|| pick(&|x| x.s.starts_with("6ES7231-4HD32-0XB0")))
                    .or_else(|| pick(&|x| x.s.starts_with("6ES7231-4")));
                if let Some(m) = m {
                    let cap = m.attr_f64("ai").unwrap_or(4.0) as u32;
                    let n = ceil_div(r_ai, cap.max(1));
                    push_item(&mut bom, m, n, format!("SM 1231 ({cap} AI U/I)"));
                    prov.ai += n * cap; mods += n;
                }
            }
            if r_ait > 0 {
                if let Some(m) = pick(&|x| x.s.starts_with("6ES7231-5PD32-0XB0")).or_else(|| pick(&|x| x.s.starts_with("6ES7231-5"))) {
                    let cap = m.attr_f64("ai").unwrap_or(4.0) as u32;
                    let n = ceil_div(r_ait, cap.max(1));
                    push_item(&mut bom, m, n, format!("SM 1231 RTD ({cap} AI)"));
                    prov.ait += n * cap; mods += n;
                }
            }
            if r_ao > 0 {
                if let Some(m) = pick(&|x| x.s.starts_with("6ES7232-4HD32-0XB0")).or_else(|| pick(&|x| x.s.starts_with("6ES7232"))) {
                    let cap = m.attr_f64("ao").unwrap_or(4.0) as u32;
                    let n = ceil_div(r_ao, cap.max(1));
                    push_item(&mut bom, m, n, format!("SM 1232 ({cap} AO)"));
                    prov.ao += n * cap; mods += n;
                }
            }
            if mods > 9 { notes.push("У CPU 1214C макс. 8 модулей SM справа — выберите S7-1500.".into()); }
            ("Siemens SIMATIC S7-1200", "TIA Portal · параллельный импорт РФ")
        }
    };

    if let Some(psu) = cat.find_bs("si", "6EP1333-2BA20")
        .or_else(|| cat.cat_slice("si_drv").iter().map(|&i| &cat.items[i]).find(|x| x.s.starts_with("6EP133")))
        .or_else(|| cat.find_bs("mw", "NDR-120-24"))
    {
        push_item(&mut bom, psu, if req.red { 2 } else { 1 }, if psu.b == "si" { "БП SITOP =24 В" } else { "БП Mean Well =24 В" });
    }
    notes.push("Параллельный импорт в РФ (Симэкс, Электрозип, Siemens-Pro; ориентир цен — siemens-pro.ru, 3–10 нед.).".into());
    Some(finalize_kit("siemens", "si", "import", title, sub, bom, notes, Some(prov)))
}

fn calc_oni(cat: &Catalog, t: &Channels, req: &SignalsReq) -> Option<Kit> {
    let cpu = cat.oni_plc.get("cpu")?;
    let cpu_s = v_str(cpu, "s");
    if cpu_s.is_empty() { return None; }
    let mut bom = Vec::new();
    let mut notes = Vec::new();
    let mut prov = Channels::default();
    push_bs(cat, &mut bom, "m", cpu_s, if req.red { 2 } else { 1 }, "ЦПУ ONI PLC-430 (=24 В)");

    let on_di = if req.onboard { v_u32(cpu, "di") } else { 0 };
    let on_do = if req.onboard { v_u32(cpu, "do") } else { 0 };
    let on_ai = if req.onboard { v_u32(cpu, "ai") } else { 0 };
    let on_ao = if req.onboard { v_u32(cpu, "ao") } else { 0 };
    let mut rem_di = (t.di + t.fdi).saturating_sub(on_di);
    let mut rem_do = t.d_o.saturating_sub(on_do);
    let mut rem_ai = (t.ai + t.ait).saturating_sub(on_ai);
    let rem_ao = t.ao.saturating_sub(on_ao);
    prov.di += on_di; prov.d_o += on_do; prov.ai += on_ai; prov.ao += on_ao;
    let mut exp_mods = 0u32;

    if let Some(ios) = cat.oni_plc.get("io").and_then(|v| v.as_array()) {
        let valid: Vec<&Value> = ios.iter()
            .filter(|m| !v_str(m, "s").starts_with("PLR-S-") && v_str(m, "pwr") != "~230 В")
            .collect();
        let find_io = |pred: &dyn Fn(&Value) -> bool| -> Option<&Value> {
            valid.iter().copied().filter(|m| pred(m)).min_by_key(|m| v_f64(m, "p") as u64)
        };
        if rem_di > 0 && rem_do > 0 {
            let m_mix = if req.out == "trans" {
                find_io(&|m| v_u32(m, "di") >= 4 && v_u32(m, "do") >= 8 && v_str(m, "out_t").contains("Транз"))
            } else {
                find_io(&|m| v_u32(m, "di") >= 4 && v_u32(m, "do") >= 8 && v_str(m, "out_t").contains("Реле"))
            }.or_else(|| find_io(&|m| v_u32(m, "di") >= 4 && v_u32(m, "do") >= 8));
            if let Some(m) = m_mix {
                let (mdi, mdo, mai) = (v_u32(m, "di"), v_u32(m, "do"), v_u32(m, "ai"));
                let n = ceil_div(rem_di, mdi.max(1)).min(ceil_div(rem_do, mdo.max(1)));
                if n > 0 {
                    push_bs(cat, &mut bom, "m", v_str(m, "s"), n, "Комб. модуль I/O ONI (=24 В)");
                    prov.di += mdi * n; prov.d_o += mdo * n; prov.ai += mai * n; exp_mods += n;
                    rem_di = rem_di.saturating_sub(mdi * n);
                    rem_do = rem_do.saturating_sub(mdo * n);
                    rem_ai = rem_ai.saturating_sub(mai * n);
                }
            }
        }
        if rem_di > 0 {
            if let Some(m) = find_io(&|m| v_u32(m, "di") >= 12 && v_u32(m, "do") == 0) {
                let cap = v_u32(m, "di");
                let n = ceil_div(rem_di, cap.max(1));
                push_bs(cat, &mut bom, "m", v_str(m, "s"), n, format!("Дискретный ввод ({cap} DI, =24 В)"));
                prov.di += cap * n; exp_mods += n;
            }
        }
        if rem_do > 0 {
            if let Some(m) = find_io(&|m| v_u32(m, "do") >= 16 && v_u32(m, "di") == 0) {
                let cap = v_u32(m, "do");
                let n = ceil_div(rem_do, cap.max(1));
                push_bs(cat, &mut bom, "m", v_str(m, "s"), n, format!("Дискретный вывод ({cap} DO, =24 В)"));
                prov.d_o += cap * n; exp_mods += n;
            }
        }
        if rem_ai > 0 {
            if let Some(m) = find_io(&|m| v_u32(m, "ai") >= 4 && v_u32(m, "di") == 0 && v_u32(m, "do") == 0) {
                let cap = v_u32(m, "ai");
                let n = ceil_div(rem_ai, cap.max(1));
                push_bs(cat, &mut bom, "m", v_str(m, "s"), n, format!("Аналоговый ввод ({cap} AI, =24 В)"));
                prov.ai += cap * n; exp_mods += n;
            }
        }
    }
    let p_ait = t.ait.min(prov.ai);
    prov.ai = prov.ai.saturating_sub(p_ait);
    prov.ait = p_ait;
    if exp_mods > 16 { notes.push(format!("PLC-430 поддерживает до 16 модулей расширения (подобрано {exp_mods}).")); }
    if rem_ao > 0 { notes.push(format!("В прайсе ONI не найден отдельный модуль AO ({rem_ao} кан.).")); }
    if let Some(psu) = owen_by_w(cat, "БП60Б-Д4-24") {
        push_bs(cat, &mut bom, "o", v_str(psu, "s"), 1, "Внешний БП =24 В (кросс-бренд)");
    }
    notes.push("Линейка ONI PLC-430 (IEK Group, модули =24 В), цены с НДС oni-system.com.".into());
    Some(finalize_kit("oni", "m", "hvac", "ONI · PLC-430 / PLR-430", "IEK Group · Modbus TCP/RTU", bom, notes, Some(prov)))
}

fn calc_wb(cat: &Catalog, t: &Channels, req: &SignalsReq) -> Option<Kit> {
    let cpu_s = v_str(cat.wb_plc.get("cpu")?, "s");
    if cpu_s.is_empty() { return None; }
    let mut bom = Vec::new();
    let mut prov = Channels::default();
    push_bs(cat, &mut bom, "w", cpu_s, if req.red { 2 } else { 1 }, "Контроллер Wiren Board 8 (Linux)");
    let mut wbio_mods = 0u32;

    if let Some(m) = cat.wb_plc.get("di").and_then(|v| v.as_array()).and_then(|a| a.first()) {
        let cap = v_u32(m, "di").max(8);
        if t.di + t.fdi > 0 {
            let n = ceil_div(t.di + t.fdi, cap);
            push_bs(cat, &mut bom, "w", v_str(m, "s"), n, v_str(m, "role"));
            prov.di += n * cap; wbio_mods += n;
        }
    }
    let do_key = if req.out == "trans" { "do_t" } else { "do_r" };
    if let Some(m) = cat.wb_plc.get(do_key).or_else(|| cat.wb_plc.get("do_r")).and_then(|v| v.as_array()).and_then(|a| a.first()) {
        let cap = v_u32(m, "do").max(8);
        if t.d_o > 0 {
            let n = ceil_div(t.d_o, cap);
            push_bs(cat, &mut bom, "w", v_str(m, "s"), n, v_str(m, "role"));
            prov.d_o += n * cap; wbio_mods += n;
        }
    }
    if t.ai + t.ait > 0 {
        if let Some(ai_m) = cat.wb_plc.get("ai") {
            let n = ceil_div(t.ai + t.ait, 6);
            push_bs(cat, &mut bom, "w", v_str(ai_m, "s"), n, "6 AI (4–20 мА / 0–10 В / ТС) RS-485");
            prov.ait = t.ait.min(n * 6);
            prov.ai = (n * 6).saturating_sub(prov.ait);
        }
    }
    if t.ao > 0 {
        if let Some(ao_m) = cat.wb_plc.get("ao") {
            let n = ceil_div(t.ao, 4);
            push_bs(cat, &mut bom, "w", v_str(ao_m, "s"), n, "4 AO (0–10 В / 4–20 мА) RS-485");
            prov.ao = n * 4;
        }
    }
    if wbio_mods > 4 {
        if let Some(mio) = cat.wb_plc.get("mio") {
            push_bs(cat, &mut bom, "w", v_str(mio, "s"), ceil_div(wbio_mods - 4, 4), "Мост RS-485 ↔ WBIO (по 4 мод.)");
        }
    }
    let psu = if wbio_mods > 6 { cat.wb_plc.get("psu_big").or_else(|| cat.wb_plc.get("psu")) } else { cat.wb_plc.get("psu") };
    if let Some(p) = psu {
        push_bs(cat, &mut bom, "w", v_str(p, "s"), if req.red { 2 } else { 1 }, "Блок питания =24 В (DIN)");
    }
    Some(finalize_kit(
        "wb", "w", "hvac", "Wiren Board 8 + WBIO", "Диспетчеризация · RS-485 / MQTT", bom,
        vec!["До 4 модулей WBIO напрямую, далее через WB-MIO по RS-485. Цены wirenboard.com.".into()], Some(prov),
    ))
}

fn calc_segnetics(cat: &Catalog, t: &Channels, req: &SignalsReq) -> Kit {
    let mut bom = Vec::new();
    let mut prov = Channels::default();
    push_bs(cat, &mut bom, "g", "SMH4", if req.red { 2 } else { 1 }, "Панельный контроллер SMH4 (SMLogix)");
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
    let p_ait = t.ait.min(prov.ai);
    prov.ai = prov.ai.saturating_sub(p_ait);
    prov.ait = p_ait;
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
    if let Some(s) = calc_siemens(cat, &target, req) { kits.push(s); }
    if let Some(o) = calc_oni(cat, &target, req) { kits.push(o); }
    if let Some(w) = calc_wb(cat, &target, req) { kits.push(w); }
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
    #[serde(default = "d_all")]
    pub scr: String,
    #[serde(default = "d_all")]
    pub out: String,
    #[serde(default)]
    pub di: u32,
    #[serde(default, rename = "do")]
    pub d_o: u32,
    #[serde(default)]
    pub ai: u32,
    #[serde(default)]
    pub ao: u32,
    #[serde(default)]
    pub fdi: u32,
    #[serde(default)]
    pub eth: bool,
    #[serde(default)]
    pub rs485: bool,
    #[serde(default)]
    pub rs2: bool,
    #[serde(default)]
    pub web: bool,
    #[serde(default = "d_true")]
    pub expand: bool,
    #[serde(default = "d_true")]
    pub add_psu: bool,
    #[serde(default)]
    pub add_pm: bool,
}
fn d_all() -> String { "all".into() }

pub fn calc_owen_plc(cat: &Catalog, req: &OwenPlcReq) -> Vec<Kit> {
    let mut out = Vec::new();
    for c in &cat.plc.controllers {
        let kind = v_str(c, "kind");
        let env = v_str(c, "env");
        let pwr = v_str(c, "pwr");
        let out_t = v_str(c, "out_t");
        let eth = v_u32(c, "eth");
        let rs485 = v_u32(c, "rs485");
        let has_scr = c.get("scr").map(|x| match x {
            Value::Bool(b) => *b,
            Value::Number(n) => n.as_u64().unwrap_or(0) > 0,
            Value::String(s) => !s.is_empty() && s != "0" && s != "false",
            _ => false,
        }).unwrap_or(false);
        let has_web = c.get("web").and_then(|x| x.as_bool()).unwrap_or(false);

        if req.kind != "all" && kind != req.kind { continue; }
        if req.env != "all" && env != req.env { continue; }
        if req.pwr != "all" && pwr != req.pwr { continue; }
        if req.scr == "yes" && !has_scr { continue; }
        if req.scr == "no" && has_scr { continue; }
        let cdo = v_u32(c, "do");
        if req.out != "all" && cdo > 0 {
            if req.out == "relay" && !out_t.contains("Реле") { continue; }
            if req.out == "trans" && !out_t.contains("Транз") { continue; }
        }
        if req.eth && eth == 0 { continue; }
        if req.rs485 && rs485 == 0 { continue; }
        if req.rs2 && rs485 < 2 { continue; }
        if req.web && !has_web { continue; }

        let s = v_str(c, "s");
        if s.is_empty() { continue; }
        let w = { let ww = v_str(c, "w"); if ww.is_empty() { s } else { ww } };
        let cdi = v_u32(c, "di");
        let cfdi = v_u32(c, "fdi");
        let cai = v_u32(c, "ai");
        let cao = v_u32(c, "ao");

        let used_fdi = req.fdi.min(cfdi);
        let rem_fdi = req.fdi.saturating_sub(cfdi);
        let avail_di = cdi + cfdi.saturating_sub(used_fdi);
        let rem_di = req.di.saturating_sub(avail_di) + rem_fdi;
        let rem_do = req.d_o.saturating_sub(cdo);
        let rem_ai = req.ai.saturating_sub(cai);
        let rem_ao = req.ao.saturating_sub(cao);
        let need_exp = rem_di > 0 || rem_do > 0 || rem_ai > 0 || rem_ao > 0;
        if need_exp && !req.expand { continue; }

        let mut bom: Vec<BomRow> = Vec::new();
        let mut notes = Vec::new();
        push_bs(cat, &mut bom, "o", s, 1, format!("{env} · {pwr}"));

        if need_exp {
            let out_sel = if req.out == "trans" { "trans" } else { "relay" };
            if kind == "pr" {
                let prm_max = v_u32(c, "prm_max") as usize;
                let Some(exp) = solve_prm_expansion(cat, rem_di, rem_do, rem_ai, rem_ao, out_sel) else { continue };
                if exp.mods.len() > prm_max { continue; }
                for m in &exp.mods {
                    push_bs(cat, &mut bom, "o", v_str(m, "s"), 1, "Расширение ПРМ");
                }
                notes.push(format!("Автодобор {}×ПРМ (внутренняя шина).", exp.mods.len()));
            } else {
                let bus = if eth > 0 { "eth" } else { "485" };
                let disc = solve_owen_discrete_dp(cat, rem_di, rem_do, out_sel, bus, false);
                let an = solve_owen_analog(cat, rem_ai, 0, rem_ao, bus);
                for (_, sku, q, di_t, do_t) in &disc.mods {
                    push_bs(cat, &mut bom, "o", sku, *q, if *di_t > 0 && *do_t > 0 { "Комб. DI/DO" } else if *di_t > 0 { "DI" } else { "DO" });
                }
                for (sku, q, role) in &an.mods {
                    push_bs(cat, &mut bom, "o", sku, *q, *role);
                }
                notes.push(format!("Автодобор {} (DP).", if bus == "eth" { "Мх210 Ethernet" } else { "Мх110 RS-485" }));
            }
        }
        if req.add_psu && pwr.contains("24") {
            let io_cnt = bom.len().saturating_sub(1);
            for (ps, q) in size_owen_psu(cat, 10.0 + (io_cnt as f64) * 4.5) {
                push_bs(cat, &mut bom, "o", v_str(ps, "s"), q, "Блок питания =24 В");
            }
        }
        if req.add_pm {
            let pm_name = if pwr.contains("24") { "ПМ210-24" } else { "ПМ210-230" };
            if let Some(pm) = owen_by_w(cat, pm_name) {
                push_bs(cat, &mut bom, "o", v_str(pm, "s"), 1, "Шлюз OwenCloud (4G/Ethernet)");
            }
        }
        let sub = format!("{cdi}+{cfdi} DI · {cdo} DO · {cai} AI · {cao} AO · {eth}×Eth · {rs485}×RS-485{}", if has_scr { " · экран" } else { "" });
        out.push(finalize_kit(format!("oplc:{s}"), "o", kind, w, sub, bom, notes, None));
    }
    out.sort_by(|a, b| a.sum.total_cmp(&b.sum));
    out.truncate(24);
    out
}
