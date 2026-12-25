use crate::analogs::find_item_analogs;
use crate::catalog::Catalog;
use crate::meta::{brand_info, brand_name};
use crate::models::{ExportRow, Item};
use crate::wizards::meter_cab::{calc_cabinet, CabinetReq};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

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
