use crate::analogs::find_item_analogs;
use crate::catalog::Catalog;
use crate::companion;
use crate::meta::{brand_info, brand_name};
use crate::models::{ExportRow, Item, ProjectMeta};
use crate::wizards::meter_cab::{calc_cabinet, CabinetReq};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Deserialize)]
pub struct SpecAuditReq {
    #[serde(default)]
    pub rows: Vec<ExportRow>,
    #[serde(default = "d_mult")]
    pub mult: f64,
}
fn d_mult() -> f64 {
    1.0
}

#[derive(Debug, Serialize)]
pub struct BrandShare {
    pub brand: String,
    pub brand_name: String,
    pub color: String,
    pub items: usize,
    pub sum: f64,
    pub pct: f64,
}

#[derive(Debug, Serialize)]
pub struct AuditFinding {
    pub severity: String, // "err" | "warn" | "info"
    pub code: String,
    pub title: String,
    pub detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggest_item: Option<Item>,
    pub suggest_qty: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_view: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SpecAuditResp {
    pub total_sum: f64,
    pub priced_rows: usize,
    pub unpriced_rows: usize,
    pub est_din_mods: u32,
    pub est_heat_w: f64,
    pub brand_shares: Vec<BrandShare>,
    pub findings: Vec<AuditFinding>,
}

pub fn audit_spec(cat: &Catalog, req: &SpecAuditReq) -> SpecAuditResp {
    let mult = if req.mult.is_finite() && req.mult > 0.0 { req.mult } else { 1.0 };
    let mut total_sum = 0.0;
    let mut priced_rows = 0usize;
    let mut unpriced_rows = 0usize;
    let mut est_din_mods = 0u32;
    let mut est_heat_w = 0.0;
    let mut plc_qty = 0u32;
    let mut eth_plc_qty = 0u32;
    let mut psu_24_qty = 0u32;
    let mut switch_qty = 0u32;
    let mut cab_qty = 0u32;
    let mut term_qty = 0u32;
    let mut drives_qty = 0u32;
    let mut mccb_qty = 0u32;

    let mut brand_map: HashMap<String, (usize, f64)> = HashMap::new();
    let mut findings: Vec<AuditFinding> = Vec::new();

    for row in &req.rows {
        let q_u = row.q.max(1.0).ceil() as u32;
        let db_it = cat.find_bs(&row.b, &row.s);
        let p_opt = row.p.or_else(|| db_it.and_then(|x| x.p));
        let line_sum = p_opt.map(|p| p * mult * row.q).unwrap_or(0.0);
        if p_opt.is_some() {
            priced_rows += 1;
            total_sum += line_sum;
        } else {
            unpriced_rows += 1;
        }
        let bm = brand_map.entry(row.b.clone()).or_insert((0, 0.0));
        bm.0 += 1;
        bm.1 += line_sum;

        let nl = row.n.to_lowercase();
        let cat_id = db_it.map(|x| x.c.as_str()).unwrap_or("");

        // Классификация для инженерных проверок
        if matches!(cat_id, "mw_din" | "mw_psu" | "psu" | "o_comm" | "ar_psu")
            || (nl.contains("блок питания") || nl.contains("бп") || nl.contains("hdr-") || nl.contains("ndr-") || nl.contains("sitop"))
                && nl.contains("24")
        {
            psu_24_qty += q_u;
            est_din_mods += q_u * 3;
            est_heat_w += 8.0 * (q_u as f64);
        } else if matches!(
            cat_id,
            "o_plc" | "o_io" | "o_pr" | "o_hmi" | "r_plc" | "r_io" | "b_plc" | "b_io"
                | "m_plc" | "m_hmi" | "w_plc" | "w_io" | "g_plc" | "si_plc" | "dl_plc"
        ) || nl.contains("плк")
            || nl.contains("cpu 12")
            || nl.contains("мв210")
            || nl.contains("му210")
            || nl.contains("мк210")
            || nl.contains("wbio")
        {
            plc_qty += q_u;
            if nl.contains("210") || nl.contains("eth") || nl.contains("profinet") || nl.contains("s7-") || nl.contains("r500") || nl.contains("k3.") {
                eth_plc_qty += q_u;
            }
            est_din_mods += q_u * 4;
            est_heat_w += 6.0 * (q_u as f64);
        } else if matches!(cat_id, "mx_eth" | "ky_eth" | "qt_eth") || nl.contains("коммутатор") || nl.contains("eds-") || nl.contains("sicom") || nl.contains("qsw-") {
            switch_qty += q_u;
            est_din_mods += q_u * 3;
            est_heat_w += 7.0 * (q_u as f64);
        } else if matches!(cat_id, "p_cab" | "dk_enc" | "sd_cab" | "enc" | "x_cab") || nl.contains("шкаф") || nl.contains("корпус щр") {
            cab_qty += q_u;
        } else if matches!(cat_id, "o_term" | "cw_term" | "st_term" | "kl_term" | "dg_term" | "mt_term" | "px_term" | "wg_term" | "wm_term") || nl.contains("клемм") {
            term_qty += q_u;
        } else if cat_id == "kp_ssr" && nl.contains("твердотельн") {
            est_din_mods += q_u * 3;
            est_heat_w += 22.0 * (q_u as f64);
        } else if matches!(cat_id, "v_vfd" | "v_mcd" | "o_drive" | "m_drive" | "eh_drv" | "si_drv" | "dl_drv") || nl.contains("преобразователь частоты") || nl.contains("пчв") {
            drives_qty += q_u;
            let kw = db_it.and_then(|x| x.attr_f64("kw")).unwrap_or(2.2);
            est_heat_w += kw * 35.0 * (q_u as f64);
        } else if matches!(cat_id, "mccb" | "acb" | "k_power") || nl.contains("литом корпусе") {
            mccb_qty += q_u;
            est_din_mods += q_u * 6;
            est_heat_w += 9.0 * (q_u as f64);
        } else if matches!(cat_id, "mcb" | "uzo" | "avdt" | "sd_break" | "sd_uzo" | "k_din" | "i_modul" | "surge" | "vn") {
            let poles = db_it
                .and_then(|x| x.attr_str("poles"))
                .map(|p| if p.contains('4') { 4 } else if p.contains('3') { 3 } else if p.contains('2') || p.contains("+N") { 2 } else { 1 })
                .unwrap_or(1);
            est_din_mods += q_u * poles;
            est_heat_w += 1.6 * (poles as f64) * (q_u as f64);
        } else if !nl.contains("кабель") && !nl.contains("наконеч") && !nl.contains("лоток") && !nl.contains("труба") {
            est_din_mods += q_u;
            est_heat_w += 1.0 * (q_u as f64);
        }

        // Проверка снятых / проблемных позиций
        if let Some(it) = db_it {
            let gone = it.st.as_deref().unwrap_or("").to_lowercase().contains("снят");
            let has_err = it.f.iter().any(|(l, _)| l == "err");
            if gone || has_err {
                let rep = it
                    .rep
                    .first()
                    .and_then(|(s2, _)| cat.find_bs(&it.b, s2).cloned())
                    .or_else(|| find_item_analogs(cat, &it.b, &it.s, Some("best_priced"), 1).into_iter().next().map(|h| h.item));
                findings.push(AuditFinding {
                    severity: if gone { "err".into() } else { "warn".into() },
                    code: if gone { "DISCONTINUED".into() } else { "ITEM_FLAG".into() },
                    title: if gone {
                        format!("Позиция снята с производства: {}", it.s)
                    } else {
                        format!("Есть замечание в каталоге: {}", it.s)
                    },
                    detail: if let Some(ref r) = rep {
                        format!("Рекомендуемая замена: {} ({}).", r.s, r.n)
                    } else {
                        "Проверьте актуальность и доступность позиции у поставщика.".into()
                    },
                    suggest_item: rep,
                    suggest_qty: q_u,
                    action_view: None,
                });
            }
        }
    }

    // 2. Нет блока питания =24 В при наличии ПЛК / I/O
    if plc_qty > 0 && psu_24_qty == 0 {
        let need_w = 12.0 + (plc_qty as f64) * 5.0;
        let sku = if need_w <= 48.0 {
            "HDR-60-24"
        } else if need_w <= 96.0 {
            "NDR-120-24"
        } else {
            "NDR-240-24"
        };
        let sug = cat
            .find_bs("mw", sku)
            .or_else(|| cat.find_bs("o", "96441"))
            .cloned();
        findings.push(AuditFinding {
            severity: "err".into(),
            code: "MISSING_PSU_24V".into(),
            title: "Не добавлен блок питания =24 В для ПЛК / модулей I/O".into(),
            detail: format!("В спецификации {plc_qty} шт. модулей АСУ ТП (оценка нагрузки ~{need_w:.0} Вт). Без БП =24 В шкаф неработоспособен."),
            suggest_item: sug,
            suggest_qty: 1,
            action_view: None,
        });
    }

    // 3. Нет промышленного Ethernet-коммутатора
    if eth_plc_qty >= 3 && switch_qty == 0 {
        let sug = cat
            .cat_slice("ky_eth")
            .iter()
            .chain(cat.cat_slice("mx_eth").iter())
            .map(|&i| &cat.items[i])
            .find(|x| {
                let t = x.n.to_lowercase();
                (t.contains("коммутатор") || t.contains("opal") || t.contains("eds-20")) && !t.contains("sfp")
            })
            .cloned();
        findings.push(AuditFinding {
            severity: "warn".into(),
            code: "MISSING_SWITCH".into(),
            title: "Рекомендуется промышленный Ethernet-коммутатор".into(),
            detail: format!("В спецификации {eth_plc_qty} шт. сетевых устройств (ПЛК/I/O) — добавьте коммутатор для объединения по Ethernet."),
            suggest_item: sug,
            suggest_qty: 1,
            action_view: Some("net".into()),
        });
    }

    // 4. Нет корпуса / шкафа
    if est_din_mods >= 6 && cab_qty == 0 {
        let cab_r = calc_cabinet(
            cat,
            &CabinetReq {
                src: "fill".into(),
                h: 600.0,
                w: 400.0,
                d: 200.0,
                mod18: est_din_mods,
                plc_mods: 0,
                drives: drives_qty,
                mccb: mccb_qty,
                spare: 25,
                tol: "fit".into(),
                mat: "all".into(),
                ip: "IP54".into(),
                brand: String::new(),
            },
        );
        let sug = cab_r
            .kits
            .first()
            .and_then(|k| k.bom.first())
            .and_then(|r| cat.find_bs(&r.b, &r.s).cloned());
        findings.push(AuditFinding {
            severity: "warn".into(),
            code: "MISSING_CABINET".into(),
            title: "Не подобран шкаф / корпус НКУ".into(),
            detail: format!(
                "Ориентировочная загрузка: ~{est_din_mods} мод. DIN. Рекомендуемый габарит с запасом 25%: {:.0}×{:.0}×{:.0} мм (IP54).",
                cab_r.rec_h, cab_r.rec_w, cab_r.rec_d
            ),
            suggest_item: sug,
            suggest_qty: 1,
            action_view: Some("layout".into()),
        });
    }

    // 5. Нет клеммного ряда
    if est_din_mods >= 8 && term_qty == 0 {
        let sug = cat
            .cat_slice("o_term")
            .iter()
            .map(|&i| &cat.items[i])
            .find(|x| x.p.is_some() && x.n.to_lowercase().contains("проходн"))
            .or_else(|| cat.cat_slice("o_term").first().map(|&i| &cat.items[i]))
            .cloned();
        let qty = (est_din_mods.max(10)).min(80);
        findings.push(AuditFinding {
            severity: "info".into(),
            code: "MISSING_TERMINALS".into(),
            title: "Нет клеммных блоков на DIN-рейку".into(),
            detail: "Для аккуратного подключения отходящих линий и датчиков добавьте проходные клеммы XT.".into(),
            suggest_item: sug,
            suggest_qty: qty,
            action_view: None,
        });
    }

    // 6. Позиции без цены
    if unpriced_rows > 0 {
        findings.push(AuditFinding {
            severity: "info".into(),
            code: "UNPRICED_ROWS".into(),
            title: format!("Позиций без цены: {unpriced_rows}"),
            detail: "Откройте «Аналоги РФ» для автоматического подбора более выгодных позиций с ценами в наличии или отправьте запрос поставщику.".into(),
            suggest_item: None,
            suggest_qty: 0,
            action_view: Some("analogs".into()),
        });
    }

    let mut brand_shares: Vec<BrandShare> = brand_map
        .into_iter()
        .map(|(b, (cnt, sum))| BrandShare {
            brand_name: brand_name(&b).to_string(),
            color: brand_info(&b).map(|i| i.color).unwrap_or("#64748b").to_string(),
            brand: b,
            items: cnt,
            sum: (sum * 100.0).round() / 100.0,
            pct: if total_sum > 0.0 { ((sum / total_sum) * 1000.0).round() / 10.0 } else { 0.0 },
        })
        .collect();
    brand_shares.sort_by(|a, b| b.sum.total_cmp(&a.sum).then_with(|| b.items.cmp(&a.items)));

    findings.sort_by_key(|f| match f.severity.as_str() {
        "err" => 0,
        "warn" => 1,
        _ => 2,
    });

    SpecAuditResp {
        total_sum: (total_sum * 100.0).round() / 100.0,
        priced_rows,
        unpriced_rows,
        est_din_mods,
        est_heat_w: (est_heat_w * 10.0).round() / 10.0,
        brand_shares,
        findings,
    }
}

/* ---------- BOM Revision Diff (v1.0.0) ---------- */

#[derive(Debug, Deserialize)]
pub struct BomDiffReq {
    #[serde(default)]
    pub base_name: String,
    #[serde(default)]
    pub curr_name: String,
    #[serde(default)]
    pub base_rows: Vec<ExportRow>,
    #[serde(default)]
    pub curr_rows: Vec<ExportRow>,
    #[serde(default = "d_mult")]
    pub base_mult: f64,
    #[serde(default = "d_mult")]
    pub curr_mult: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiffRow {
    pub kind: String, // "added" | "removed" | "changed"
    pub b: String,
    pub brand_name: String,
    pub s: String,
    pub n: String,
    pub old_q: f64,
    pub new_q: f64,
    pub old_sum: f64,
    pub new_sum: f64,
    pub delta_sum: f64,
}

#[derive(Debug, Serialize)]
pub struct BomDiffResp {
    pub base_name: String,
    pub curr_name: String,
    pub base_count: usize,
    pub curr_count: usize,
    pub added: Vec<DiffRow>,
    pub removed: Vec<DiffRow>,
    pub changed: Vec<DiffRow>,
    pub unchanged_count: usize,
    pub base_total: f64,
    pub curr_total: f64,
    pub delta_total: f64,
    pub delta_pct: f64,
    pub summary_text: String,
}

pub fn diff_bom(cat: &Catalog, req: &BomDiffReq) -> BomDiffResp {
    let bm = if req.base_mult.is_finite() && req.base_mult > 0.0 { req.base_mult } else { 1.0 };
    let cm = if req.curr_mult.is_finite() && req.curr_mult > 0.0 { req.curr_mult } else { 1.0 };

    let agg = |rows: &[ExportRow], m: f64| -> BTreeMap<(String, String), (String, f64, f64)> {
        let mut map: BTreeMap<(String, String), (String, f64, f64)> = BTreeMap::new();
        for r in rows {
            let q = r.q.max(0.0);
            let unit_p = r.p.or_else(|| cat.find_bs(&r.b, &r.s).and_then(|it| it.p)).unwrap_or(0.0) * m;
            let entry = map
                .entry((r.b.clone(), r.s.clone()))
                .or_insert_with(|| (r.n.clone(), 0.0, 0.0));
            entry.1 += q;
            entry.2 += unit_p * q;
        }
        map
    };

    let bmap = agg(&req.base_rows, bm);
    let cmap = agg(&req.curr_rows, cm);

    let mut added = Vec::new();
    let mut removed = Vec::new();
    let mut changed = Vec::new();
    let mut unchanged_count = 0usize;

    let base_total: f64 = bmap.values().map(|x| x.2).sum();
    let curr_total: f64 = cmap.values().map(|x| x.2).sum();

    for (key, (cn, cq, csum)) in &cmap {
        if let Some((_, bq, bsum)) = bmap.get(key) {
            if (cq - bq).abs() > 1e-4 || (csum - bsum).abs() > 0.5 {
                changed.push(DiffRow {
                    kind: "changed".into(),
                    brand_name: brand_name(&key.0).to_string(),
                    b: key.0.clone(),
                    s: key.1.clone(),
                    n: cn.clone(),
                    old_q: (bq * 100.0).round() / 100.0,
                    new_q: (cq * 100.0).round() / 100.0,
                    old_sum: (bsum * 100.0).round() / 100.0,
                    new_sum: (csum * 100.0).round() / 100.0,
                    delta_sum: ((csum - bsum) * 100.0).round() / 100.0,
                });
            } else {
                unchanged_count += 1;
            }
        } else {
            added.push(DiffRow {
                kind: "added".into(),
                brand_name: brand_name(&key.0).to_string(),
                b: key.0.clone(),
                s: key.1.clone(),
                n: cn.clone(),
                old_q: 0.0,
                new_q: (cq * 100.0).round() / 100.0,
                old_sum: 0.0,
                new_sum: (csum * 100.0).round() / 100.0,
                delta_sum: (csum * 100.0).round() / 100.0,
            });
        }
    }
    for (key, (bn, bq, bsum)) in &bmap {
        if !cmap.contains_key(key) {
            removed.push(DiffRow {
                kind: "removed".into(),
                brand_name: brand_name(&key.0).to_string(),
                b: key.0.clone(),
                s: key.1.clone(),
                n: bn.clone(),
                old_q: (bq * 100.0).round() / 100.0,
                new_q: 0.0,
                old_sum: (bsum * 100.0).round() / 100.0,
                new_sum: 0.0,
                delta_sum: (-bsum * 100.0).round() / 100.0,
            });
        }
    }

    let delta_total = ((curr_total - base_total) * 100.0).round() / 100.0;
    let delta_pct = if base_total > 0.01 {
        ((delta_total / base_total) * 1000.0).round() / 10.0
    } else {
        0.0
    };
    let bname = if req.base_name.trim().is_empty() { "Базовая ревизия".into() } else { req.base_name.trim().to_string() };
    let cname = if req.curr_name.trim().is_empty() { "Текущая спецификация".into() } else { req.curr_name.trim().to_string() };

    let mut summary = format!(
        "Сравнение спецификаций: «{bname}» → «{cname}»\nИтого: {:.2} ₽ → {:.2} ₽ ({:+.2} ₽, {:+.1}%)\n+ Добавлено: {} | − Удалено: {} | Δ Изменено: {} | Без изменений: {}\n",
        base_total, curr_total, delta_total, delta_pct, added.len(), removed.len(), changed.len(), unchanged_count
    );
    for r in &added {
        summary.push_str(&format!("  [+] {} {} × {} ({:+.0} ₽)\n", r.brand_name, r.s, r.new_q, r.delta_sum));
    }
    for r in &removed {
        summary.push_str(&format!("  [-] {} {} × {} ({:+.0} ₽)\n", r.brand_name, r.s, r.old_q, r.delta_sum));
    }
    for r in &changed {
        summary.push_str(&format!("  [Δ] {} {}: {} → {} шт. ({:+.0} ₽)\n", r.brand_name, r.s, r.old_q, r.new_q, r.delta_sum));
    }

    BomDiffResp {
        base_name: bname,
        curr_name: cname,
        base_count: bmap.len(),
        curr_count: cmap.len(),
        added,
        removed,
        changed,
        unchanged_count,
        base_total: (base_total * 100.0).round() / 100.0,
        curr_total: (curr_total * 100.0).round() / 100.0,
        delta_total,
        delta_pct,
        summary_text: summary,
    }
}

/* ---------- Project Readiness Dashboard (v1.0.0) ---------- */

#[derive(Debug, Deserialize)]
pub struct ProjectDashboardReq {
    #[serde(default)]
    pub rows: Vec<ExportRow>,
    #[serde(default = "d_mult")]
    pub mult: f64,
    #[serde(default)]
    pub meta: ProjectMeta,
}

#[derive(Debug, Serialize)]
pub struct DashCheck {
    pub id: String,
    pub title: String,
    pub status: &'static str, // "ok" | "warn" | "err"
    pub detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_view: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ProjectDashboardResp {
    pub score: u32,
    pub grade: String,
    pub total_rows: usize,
    pub total_sum: f64,
    pub priced_pct: f64,
    pub rf_share_pct: f64,
    pub parallel_count: usize,
    pub est_din_mods: u32,
    pub est_heat_w: f64,
    pub errors_count: usize,
    pub warnings_count: usize,
    pub brand_shares: Vec<BrandShare>,
    pub checks: Vec<DashCheck>,
    pub bundle_files: Vec<(&'static str, &'static str)>,
}

pub fn project_dashboard(cat: &Catalog, req: &ProjectDashboardReq) -> ProjectDashboardResp {
    let aud = audit_spec(cat, &SpecAuditReq { rows: req.rows.clone(), mult: req.mult });
    let hints = companion::analyze_spec_hints(cat, &req.rows);
    let parallel_brands = ["si", "se", "mx", "px", "wg", "wm", "fn", "ab", "rt", "lg", "sg", "om", "ea", "wi"];

    let total_rows = req.rows.len();
    let priced_pct = if total_rows > 0 {
        ((aud.priced_rows as f64 / total_rows as f64) * 1000.0).round() / 10.0
    } else {
        0.0
    };
    let parallel_count = req.rows.iter().filter(|r| parallel_brands.contains(&r.b.as_str())).count();
    let rf_share_pct = if total_rows > 0 {
        (((total_rows - parallel_count) as f64 / total_rows as f64) * 1000.0).round() / 10.0
    } else {
        100.0
    };

    let err_aud = aud.findings.iter().filter(|f| f.severity == "err").count();
    let warn_aud = aud.findings.iter().filter(|f| f.severity == "warn").count();
    let err_h = hints.iter().filter(|h| h.severity == "err").count();
    let warn_h = hints.iter().filter(|h| h.severity == "warn").count();
    let errors_count = err_aud + err_h;
    let warnings_count = warn_aud + warn_h;

    let mut score: i32 = 0;
    let mut checks = Vec::new();

    // 1. Наполнение спецификации (20 баллов)
    if total_rows >= 3 {
        score += 20;
        checks.push(DashCheck {
            id: "bom".into(), title: "Состав спецификации".into(), status: "ok",
            detail: format!("{total_rows} поз. · ~{} мод. DIN · ~{:.0} Вт", aud.est_din_mods, aud.est_heat_w),
            action_view: None,
        });
    } else if total_rows > 0 {
        score += 10;
        checks.push(DashCheck {
            id: "bom".into(), title: "Состав спецификации".into(), status: "warn",
            detail: format!("Только {total_rows} поз. — дополните обвязкой, шкафом и клеммами."),
            action_view: Some("catalog".into()),
        });
    } else {
        checks.push(DashCheck {
            id: "bom".into(), title: "Состав спецификации".into(), status: "err",
            detail: "Спецификация пуста — добавьте позиции из каталога или одного из 26 мастеров.".into(),
            action_view: Some("signals".into()),
        });
    }

    // 2. Полнота цен (15 баллов)
    if total_rows > 0 && aud.unpriced_rows == 0 {
        score += 15;
        checks.push(DashCheck {
            id: "pricing".into(), title: "Полнота ценообразования".into(), status: "ok",
            detail: format!("100% позиций с ценой ({:.0} ₽ с НДС).", aud.total_sum),
            action_view: None,
        });
    } else if total_rows > 0 && priced_pct >= 70.0 {
        score += 9;
        checks.push(DashCheck {
            id: "pricing".into(), title: "Полнота ценообразования".into(), status: "warn",
            detail: format!("{priced_pct:.0}% с ценой (без цены: {}). Подберите аналоги с ценой или загрузите прайс.", aud.unpriced_rows),
            action_view: Some("analogs".into()),
        });
    } else {
        checks.push(DashCheck {
            id: "pricing".into(), title: "Полнота ценообразования".into(), status: if total_rows == 0 { "warn" } else { "err" },
            detail: format!("Без цены: {} из {total_rows} поз.", aud.unpriced_rows),
            action_view: Some("analogs".into()),
        });
    }

    // 3. Умный контроль Co-Pilot (25 баллов)
    if total_rows > 0 && err_h == 0 && warn_h == 0 {
        score += 25;
        checks.push(DashCheck {
            id: "copilot".into(), title: "Умный контроль Co-Pilot (18 правил)".into(), status: "ok",
            detail: "Замечаний по комплектности, БП =24В, ИБП, УЗО, радиаторам, клеммам, КВТ, ИТП и Exi нет.".into(),
            action_view: None,
        });
    } else if err_h == 0 {
        score += 15;
        checks.push(DashCheck {
            id: "copilot".into(), title: "Умный контроль Co-Pilot (18 правил)".into(), status: "warn",
            detail: format!("Предупреждений: {warn_h} — нажмите кнопки «＋» в правой панели."),
            action_view: None,
        });
    } else {
        score += 5;
        checks.push(DashCheck {
            id: "copilot".into(), title: "Умный контроль Co-Pilot (18 правил)".into(), status: "err",
            detail: format!("Критичных пропусков: {err_h}, предупреждений: {warn_h}."),
            action_view: None,
        });
    }

    // 4. Инженерный аудит НКУ (15 баллов)
    if total_rows > 0 && err_aud == 0 && warn_aud == 0 {
        score += 15;
        checks.push(DashCheck {
            id: "audit".into(), title: "Инженерный аудит НКУ".into(), status: "ok",
            detail: "Шкаф, питание, коммутация и тепловой режим согласованы.".into(),
            action_view: Some("layout".into()),
        });
    } else if err_aud == 0 {
        score += 9;
        checks.push(DashCheck {
            id: "audit".into(), title: "Инженерный аудит НКУ".into(), status: "warn",
            detail: format!("Рекомендаций аудита: {warn_aud} (проверьте шкаф и схему 1-лин.)."),
            action_view: Some("sld".into()),
        });
    } else {
        checks.push(DashCheck {
            id: "audit".into(), title: "Инженерный аудит НКУ".into(), status: "err",
            detail: format!("Ошибок аудита: {err_aud} (например, снятые позиции или нет БП 24В)."),
            action_view: Some("analogs".into()),
        });
    }

    // 5. Импортозамещение / РФ-доступность (15 баллов)
    if parallel_count == 0 {
        score += 15;
        checks.push(DashCheck {
            id: "rf".into(), title: "Доступность в РФ / Импортозамещение".into(), status: "ok",
            detail: "100% оборудования доступно по официальным каналам в РФ.".into(),
            action_view: None,
        });
    } else {
        score += if rf_share_pct >= 70.0 { 10 } else { 5 };
        checks.push(DashCheck {
            id: "rf".into(), title: "Доступность в РФ / Импортозамещение".into(), status: "warn",
            detail: format!("Параллельный импорт: {parallel_count} поз. (РФ-доля {rf_share_pct:.0}%). Доступна замена в 1 клик."),
            action_view: Some("analogs".into()),
        });
    }

    // 6. Реквизиты проекта и штампа ЕСКД (10 баллов)
    let filled_meta = [!req.meta.project.trim().is_empty(), !req.meta.object.trim().is_empty(), !req.meta.customer.trim().is_empty(), !req.meta.author.trim().is_empty()]
        .into_iter().filter(|&x| x).count();
    if filled_meta >= 3 {
        score += 10;
        checks.push(DashCheck {
            id: "meta".into(), title: "Реквизиты штампа ГОСТ / КП".into(), status: "ok",
            detail: format!("Заполнено {filled_meta}/4 полей штампа ({}).", req.meta.project.trim()),
            action_view: None,
        });
    } else {
        score += (filled_meta as i32) * 2;
        checks.push(DashCheck {
            id: "meta".into(), title: "Реквизиты штампа ГОСТ / КП".into(), status: "warn",
            detail: format!("Заполнено {filled_meta}/4 полей — укажите Шифр, Объект и Заказчика в «КП / ГОСТ .docx»."),
            action_view: None,
        });
    }

    let final_score = score.clamp(0, 100) as u32;
    let grade = if total_rows == 0 {
        "Черновик (добавьте позиции)".into()
    } else if final_score >= 85 && errors_count == 0 {
        "Готов к выдаче заказчику".into()
    } else if final_score >= 60 {
        "Почти готов — закройте замечания".into()
    } else {
        "Требуется инженерная доработка".into()
    };

    ProjectDashboardResp {
        score: final_score,
        grade,
        total_rows,
        total_sum: aud.total_sum,
        priced_pct,
        rf_share_pct,
        parallel_count,
        est_din_mods: aud.est_din_mods,
        est_heat_w: aud.est_heat_w,
        errors_count,
        warnings_count,
        brand_shares: aud.brand_shares,
        checks,
        bundle_files: vec![
            ("01_Specifikaciya_KP_GOST.xlsx", "КП + ГОСТ 21.1101 (2 листа Excel)"),
            ("02_Specifikaciya_GOST_21_1101.docx", "Спецификация ГОСТ Word (.docx)"),
            ("03_Komponovka_Shkafa_2D.dxf", "Монтажная панель 2D (AutoCAD R2010)"),
            ("04_Fasad_Dveri_Shkafa.dxf", "Фасад двери с вырезами (AutoCAD R2010)"),
            ("05_Odnolineynaya_Shema_GOST.dxf", "Однолинейная схема ГОСТ 2.702 (.dxf)"),
            ("06_Kabelnyy_Zhurnal.xlsx", "Кабельный журнал ГОСТ 21.613 (.xlsx)"),
            ("07_Audit_i_Poyasnitelnaya.txt", "Пояснительная записка + Аудит"),
            ("08_Tablica_Soedineniy_E4.xlsx", "Таблица соединений Э4 + ПуГВ (.xlsx)"),
            ("09_Pasport_NKU_i_Protokol_PSI.docx", "Паспорт НКУ + Протокол ПСИ (.docx)"),
            ("10_Kontur_Zazemleniya_GOST.dxf", "Контур заземления ПУЭ-7 (AutoCAD R2010)"),
            ("11_Svodka_Ssylok_Postavshchikam.csv", "Сводка прямых ссылок поставщикам (Excel CSV UTF-8)"),
        ],
    }
}
