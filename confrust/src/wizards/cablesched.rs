use crate::catalog::Catalog;
use crate::models::{ExportRow, ProjectMeta};
use crate::wizards::sld::{calc_sld, SldReq};
use crate::wizards::{finalize_kit, push_item, BomRow, Kit};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

#[derive(Debug, Clone, Deserialize)]
pub struct CableSchedReq {
    #[serde(default)]
    pub rows: Vec<ExportRow>,
    #[serde(default = "d_title")]
    pub title: String,
    #[serde(default = "d_supply")]
    pub supply: String,
    #[serde(default = "d_fire")]
    pub fire: String, // "ls" | "frls" | "hf"
    #[serde(default = "d_mat")]
    pub mat: String, // "cu" | "al"
    #[serde(default = "d_len")]
    pub default_len_m: f64,
    #[serde(default = "d_res")]
    pub reserve_pct: u32,
    #[serde(default)]
    pub lengths: HashMap<String, f64>,
}
fn d_title() -> String { "ЩР-1 / ШУ-1".into() }
fn d_supply() -> String { "3P400".into() }
fn d_fire() -> String { "ls".into() }
fn d_mat() -> String { "cu".into() }
fn d_len() -> f64 { 25.0 }
fn d_res() -> u32 { 10 }

#[derive(Debug, Clone, Serialize)]
pub struct CableLine {
    pub mark_id: String,
    pub from: String,
    pub to: String,
    pub cable_mark: String,
    pub cores: u32,
    pub cs_mm2: f64,
    pub length_m: f64,
    pub i_a: f64,
    pub du_pct: f64,
    pub du_ok: bool,
    pub wire_tags: String,
    pub lugs: String,
    pub conduit: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CableSummary {
    pub cable_mark: String,
    pub lines_count: usize,
    pub net_m: f64,
    pub total_with_reserve_m: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct CableSchedResp {
    pub title: String,
    pub is_demo: bool,
    pub lines: Vec<CableLine>,
    pub summary: Vec<CableSummary>,
    pub total_m: f64,
    pub total_with_reserve_m: f64,
    pub du_warnings: usize,
    pub kit: Kit,
}

fn parse_cores_cs(s: &str) -> (u32, f64) {
    if let Some(idx) = s.find('×') {
        let left = &s[..idx];
        let right = &s[idx + '×'.len_utf8()..];
        let cores = left
            .rsplit(|c: char| !c.is_ascii_digit())
            .find(|t| !t.is_empty())
            .and_then(|t| t.parse::<u32>().ok())
            .unwrap_or(3);
        let cs = right
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == ',')
            .collect::<String>()
            .replace(',', ".")
            .parse::<f64>()
            .unwrap_or(2.5);
        (cores, cs)
    } else {
        (3, 2.5)
    }
}

fn power_prefix(mat: &str, fire: &str) -> &'static str {
    match (mat, fire) {
        ("al", "frls") => "АВВГнг(А)-FRLS",
        ("al", "hf") => "АППГнг(А)-HF",
        ("al", _) => "АВВГнг(А)-LS",
        (_, "frls") => "ВВГнг(А)-FRLS",
        (_, "hf") => "ППГнг(А)-HF",
        _ => "ВВГнг(А)-LS",
    }
}

fn calc_du_pct(is_3p: bool, mat: &str, i_a: f64, len_m: f64, cs_mm2: f64) -> f64 {
    let rho = if mat == "al" { 0.0285 } else { 0.0175 };
    let r0 = rho / cs_mm2.max(0.5);
    let x0 = 0.00008;
    let cos = 0.90_f64;
    let sin = (1.0 - cos * cos).sqrt();
    let (u, du_v) = if is_3p {
        (400.0, 3.0_f64.sqrt() * i_a * len_m * (r0 * cos + x0 * sin))
    } else {
        (230.0, 2.0 * i_a * len_m * (r0 * cos + x0 * sin))
    };
    ((du_v / u * 100.0) * 100.0).round() / 100.0
}

fn conduit_for(cores: u32, cs: f64) -> String {
    let od = (cores as f64).sqrt() * (cs.sqrt() * 1.45 + 1.8) + 2.5;
    let d_pipe = [16u32, 20, 25, 32, 40, 50, 63]
        .into_iter()
        .find(|&d| (d as f64) * 0.85 * 0.63 >= od)
        .unwrap_or(63);
    format!("Гофротруба Ø{d_pipe} мм")
}

fn lugs_for(cores: u32, cs: f64) -> String {
    let qty = cores * 2;
    if cs <= 10.0 {
        format!("НШВИ {cs} × {qty} шт.")
    } else {
        format!("ТМЛ {cs:.0} × {qty} шт.")
    }
}

pub fn calc_cablesched(cat: &Catalog, req: &CableSchedReq) -> CableSchedResp {
    let title = if req.title.trim().is_empty() { "ЩР-1 / ШУ-1" } else { req.title.trim() };
    let def_len = req.default_len_m.clamp(2.0, 500.0);
    let res_k = 1.0 + (req.reserve_pct.min(50) as f64) / 100.0;
    let pfx = power_prefix(&req.mat, &req.fire);

    let sld = calc_sld(
        cat,
        &SldReq {
            rows: req.rows.clone(),
            title: title.into(),
            supply: req.supply.clone(),
            earthing: "TN-S".into(),
            ks: 0.75,
            cos_phi: 0.90,
        },
    );

    let mut lines: Vec<CableLine> = Vec::new();
    let get_len = |id: &str, fb: f64| -> f64 {
        req.lengths.get(id).copied().filter(|v| *v >= 1.0).unwrap_or(fb)
    };

    // W0 — вводной кабель
    let (inc_cores, inc_cs_cu) = parse_cores_cs(&sld.incomer_cable);
    let inc_cs = if req.mat == "al" { (inc_cs_cu * 1.6).max(16.0) } else { inc_cs_cu };
    let inc_len = get_len("W0", (def_len * 0.8).max(10.0));
    let inc_du = calc_du_pct(sld.incomer.poles >= 3, &req.mat, sld.i_calc_a, inc_len, inc_cs);
    lines.push(CableLine {
        mark_id: "W0".into(),
        from: "ВРУ / Питающая сеть".into(),
        to: format!("{title}: {}", sld.incomer.tag),
        cable_mark: format!("{pfx} {inc_cores}×{inc_cs}"),
        cores: inc_cores,
        cs_mm2: inc_cs,
        length_m: inc_len,
        i_a: sld.i_calc_a,
        du_pct: inc_du,
        du_ok: inc_du <= 3.0,
        wire_tags: if inc_cores >= 5 { "L1/L2/L3/N/PE · W0".into() } else { "L/N/PE · W0".into() },
        lugs: lugs_for(inc_cores, inc_cs),
        conduit: conduit_for(inc_cores, inc_cs),
    });

    // W1..Wn — отходящие линии из однолинейной схемы
    for (idx, f) in sld.feeders.iter().enumerate() {
        let mid = format!("W{}", idx + 1);
        let is_sig = f.kind == "plc";
        let (cores, cs_base) = parse_cores_cs(&f.cable);
        let (mark, cs, du, tags, lug) = if is_sig {
            let m = if req.fire == "frls" { "КПСЭнг(А)-FRLS 2×2×0.75" } else { "КИПЭВ 2×2×0.6" };
            (m.to_string(), 0.75, 0.2, format!("A/B/GND · {mid}"), "НШВИ 0.75 × 8 шт.".to_string())
        } else {
            let eff_cs = if req.mat == "al" && cs_base >= 10.0 { cs_base * 1.5 } else { cs_base };
            let use_pfx = if eff_cs < 16.0 { power_prefix("cu", &req.fire) } else { pfx };
            let lm = get_len(&mid, def_len);
            let du_v = calc_du_pct(f.poles >= 3, if eff_cs < 16.0 { "cu" } else { &req.mat }, f.ir_a, lm, eff_cs);
            let tg = if f.poles >= 3 {
                format!("L1/L2/L3/N/PE · {mid}")
            } else {
                format!("{}/N/PE · {mid}", f.phase)
            };
            (format!("{use_pfx} {cores}×{eff_cs}"), eff_cs, du_v, tg, lugs_for(cores, eff_cs))
        };
        let lm = get_len(&mid, if is_sig { 30.0 } else { def_len });
        lines.push(CableLine {
            mark_id: mid,
            from: format!("{title}: {}", f.tag),
            to: f.role.clone(),
            cable_mark: mark,
            cores,
            cs_mm2: cs,
            length_m: lm,
            i_a: f.ir_a,
            du_pct: du,
            du_ok: du <= 5.0,
            wire_tags: tags,
            lugs: lug,
            conduit: conduit_for(cores, cs),
        });
    }

    // Датчики КИПиА и сетевые линии из спецификации
    let mut extra_n = lines.len();
    for r in &req.rows {
        let nl = r.n.to_lowercase();
        let db = cat.find_bs(&r.b, &r.s);
        let c = db.map(|x| x.c.as_str()).unwrap_or("");
        if matches!(c, "tk_sens" | "o_sens" | "el_kip" | "rs_kip" | "eh_kip") {
            let mid = format!("W{extra_n}");
            extra_n += 1;
            let lm = get_len(&mid, 20.0 * r.q.max(1.0).min(8.0));
            let mark = if req.fire == "frls" { "КПСЭнг(А)-FRLS 1×2×0.75" } else { "МКЭШвнг(А)-LS 3×0.75" };
            lines.push(CableLine {
                mark_id: mid.clone(),
                from: format!("{title}: XT1"),
                to: format!("{} (×{:.0})", r.s, r.q.max(1.0)),
                cable_mark: mark.into(),
                cores: 3,
                cs_mm2: 0.75,
                length_m: lm,
                i_a: 0.05,
                du_pct: 0.1,
                du_ok: true,
                wire_tags: format!("+24V/0V/SIG · {mid}"),
                lugs: "НШВИ 0.75 × 6 шт.".into(),
                conduit: "Гофротруба Ø16 мм".into(),
            });
        } else if matches!(c, "mx_eth" | "ky_eth" | "qt_eth" | "wt_hmi" | "o_hmi") && !nl.contains("sfp") {
            let mid = format!("W{extra_n}");
            extra_n += 1;
            let lm = get_len(&mid, 15.0);
            lines.push(CableLine {
                mark_id: mid.clone(),
                from: format!("{title}: U1"),
                to: format!("Ethernet {} ({})", r.s, r.role),
                cable_mark: "Витая пара FTP Cat5e 4×2×0.52".into(),
                cores: 8,
                cs_mm2: 0.2,
                length_m: lm,
                i_a: 0.1,
                du_pct: 0.0,
                du_ok: true,
                wire_tags: format!("RJ45 T568B · {mid}"),
                lugs: "Коннектор RJ45 экранир. × 2 шт.".into(),
                conduit: "Гофротруба Ø16 мм".into(),
            });
        }
    }

    // Сводная ведомость по маркам кабеля
    let mut agg: BTreeMap<String, (usize, f64)> = BTreeMap::new();
    for ln in &lines {
        let e = agg.entry(ln.cable_mark.clone()).or_insert((0, 0.0));
        e.0 += 1;
        e.1 += ln.length_m;
    }
    let summary: Vec<CableSummary> = agg
        .into_iter()
        .map(|(cable_mark, (lines_count, net_m))| CableSummary {
            cable_mark,
            lines_count,
            net_m: (net_m * 10.0).round() / 10.0,
            total_with_reserve_m: (net_m * res_k).ceil(),
        })
        .collect();

    let total_m: f64 = summary.iter().map(|s| s.net_m).sum();
    let total_with_reserve_m: f64 = summary.iter().map(|s| s.total_with_reserve_m).sum();
    let du_warnings = lines.iter().filter(|l| !l.du_ok).count();

    // Подбираем реальный комплект кабелей и наконечников из каталога
    let mut bom: Vec<BomRow> = Vec::new();
    for s in &summary {
        let (cores, cs) = parse_cores_cs(&s.cable_mark);
        let is_ctrl = s.cable_mark.contains("КИП") || s.cable_mark.contains("КПС") || s.cable_mark.contains("МКЭ") || s.cable_mark.contains("FTP");
        let cats: &[&str] = if is_ctrl { &["c_ctrl", "i_cable"] } else { &["c_power", "i_cable"] };
        let found = cats
            .iter()
            .flat_map(|cid| cat.cat_slice(cid).iter().map(|&i| &cat.items[i]))
            .find(|x| {
                let cs_ok = x.attr_f64("cs").map(|v| (v - cs).abs() < 0.35).unwrap_or(false);
                let cor_ok = x.attr_f64("cores").map(|v| (v - (cores as f64)).abs() < 0.6).unwrap_or(is_ctrl);
                cs_ok && cor_ok
            })
            .or_else(|| cats.iter().flat_map(|cid| cat.cat_slice(cid).iter().map(|&i| &cat.items[i])).next());
        if let Some(it) = found {
            push_item(&mut bom, it, s.total_with_reserve_m as u32, format!("{} (с запасом {}%)", s.cable_mark, req.reserve_pct));
        }
    }
    if let Some(lug) = cat.cat_slice("c_lug").iter().map(|&i| &cat.items[i]).find(|x| x.n.to_lowercase().contains("ншви")) {
        push_item(&mut bom, lug, ((lines.len() * 8) as u32).max(20), "Наконечники НШВИ (оконцевание жил)");
    }
    if let Some(pipe) = cat.cat_slice("u_pipe").iter().map(|&i| &cat.items[i]).find(|x| x.n.to_lowercase().contains("гофр") && x.p.is_some()) {
        push_item(&mut bom, pipe, (total_m * 0.6).ceil().max(15.0) as u32, "Защитная гофротруба (м)");
    }

    let kit = finalize_kit(
        "cablesched_kit",
        "y",
        "cablesched",
        format!("Комплект КПП по журналу ({})", title),
        format!("{} линий · {:.0} м с запасом {}%", lines.len(), total_with_reserve_m, req.reserve_pct),
        bom,
        vec![format!("Запас кабеля {}% учтён в ведомости; проверьте трассы с ΔU > 3%.", req.reserve_pct)],
        None,
    );

    CableSchedResp {
        title: title.to_string(),
        is_demo: sld.is_demo,
        lines,
        summary,
        total_m: (total_m * 10.0).round() / 10.0,
        total_with_reserve_m,
        du_warnings,
        kit,
    }
}

fn xml_esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// 2-листовый Excel `.xlsx` кабельного журнала (ГОСТ 21.613 + Сводная ведомость с формулами =SUM).
pub fn build_cablesched_xlsx(cs: &CableSchedResp, meta: &ProjectMeta) -> Result<Vec<u8>, String> {
    let mut buf = Cursor::new(Vec::new());
    {
        let mut zw = ZipWriter::new(&mut buf);
        let opt = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

        let ct = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
  <Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
  <Override PartName="/xl/worksheets/sheet2.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
  <Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/>
</Types>"#;
        let rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>"#;
        let wb = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <sheets>
    <sheet name="Кабельный журнал" sheetId="1" r:id="rId1"/>
    <sheet name="Сводная ведомость" sheetId="2" r:id="rId2"/>
  </sheets>
</workbook>"#;
        let wb_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet2.xml"/>
  <Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
</Relationships>"#;
        let styles = r##"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
  <fonts count="3">
    <font><sz val="11"/><name val="Calibri"/></font>
    <font><b/><sz val="11"/><color rgb="FFFFFFFF"/><name val="Calibri"/></font>
    <font><b/><sz val="11"/><name val="Calibri"/></font>
  </fonts>
  <fills count="4">
    <fill><patternFill patternType="none"/></fill>
    <fill><patternFill patternType="gray125"/></fill>
    <fill><patternFill patternType="solid"><fgColor rgb="FF1D4ED8"/></patternFill></fill>
    <fill><patternFill patternType="solid"><fgColor rgb="FFF1F5F9"/></patternFill></fill>
  </fills>
  <borders count="2">
    <border><left/><right/><top/><bottom/><diagonal/></border>
    <border><left style="thin"><color rgb="FFCBD5E1"/></left><right style="thin"><color rgb="FFCBD5E1"/></right><top style="thin"><color rgb="FFCBD5E1"/></top><bottom style="thin"><color rgb="FFCBD5E1"/></bottom></border>
  </borders>
  <cellXfs count="3">
    <xf numFmtId="0" fontId="0" fillId="0" borderId="1" applyBorder="1"/>
    <xf numFmtId="0" fontId="1" fillId="2" borderId="1" applyFont="1" applyFill="1" applyBorder="1"/>
    <xf numFmtId="0" fontId="2" fillId="3" borderId="1" applyFont="1" applyFill="1" applyBorder="1"/>
  </cellXfs>
</styleSheet>"##;

        let cell_s = |r: usize, col: &str, v: &str, st: u8| -> String {
            format!(r#"<c r="{col}{r}" t="inlineStr" s="{st}"><is><t xml:space="preserve">{}</t></is></c>"#, xml_esc(v))
        };
        let cell_n = |r: usize, col: &str, v: f64, st: u8| -> String {
            format!(r#"<c r="{col}{r}" s="{st}"><v>{v}</v></c>"#)
        };

        // Sheet 1
        let mut s1 = String::new();
        let hdr_title = format!("КАБЕЛЬНЫЙ ЖУРНАЛ — {} {}", cs.title, meta.project);
        s1.push_str(&format!(r#"<row r="1">{}</row>"#, cell_s(1, "A", &hdr_title, 2)));
        let h1 = ["Обозн.", "Откуда", "Куда", "Марка и сечение", "Длина, м", "Ток Iр, А", "ΔU, %", "Маркировка жил", "Наконечники", "Прокладка"];
        let cols = ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J"];
        s1.push_str("<row r=\"2\">");
        for (c, t) in cols.iter().zip(h1.iter()) {
            s1.push_str(&cell_s(2, c, t, 1));
        }
        s1.push_str("</row>");
        for (idx, ln) in cs.lines.iter().enumerate() {
            let r = idx + 3;
            s1.push_str(&format!(
                "<row r=\"{r}\">{}{}{}{}{}{}{}{}{}{}</row>",
                cell_s(r, "A", &ln.mark_id, 0),
                cell_s(r, "B", &ln.from, 0),
                cell_s(r, "C", &ln.to, 0),
                cell_s(r, "D", &ln.cable_mark, 0),
                cell_n(r, "E", ln.length_m, 0),
                cell_n(r, "F", ln.i_a, 0),
                cell_n(r, "G", ln.du_pct, 0),
                cell_s(r, "H", &ln.wire_tags, 0),
                cell_s(r, "I", &ln.lugs, 0),
                cell_s(r, "J", &ln.conduit, 0),
            ));
        }
        let tot_r = cs.lines.len() + 3;
        s1.push_str(&format!(
            r#"<row r="{tot_r}">{}<c r="E{tot_r}" s="2"><f>SUM(E3:E{})</f><v>{}</v></c></row>"#,
            cell_s(tot_r, "D", "Итого чистая длина, м:", 2),
            tot_r - 1,
            cs.total_m
        ));
        let sh1 = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
  <cols><col min="1" max="1" width="9" customWidth="1"/><col min="2" max="3" width="24" customWidth="1"/><col min="4" max="4" width="28" customWidth="1"/><col min="5" max="7" width="11" customWidth="1"/><col min="8" max="10" width="24" customWidth="1"/></cols>
  <sheetData>{s1}</sheetData>
</worksheet>"#
        );

        // Sheet 2: Summary
        let mut s2 = String::new();
        s2.push_str("<row r=\"1\">");
        for (c, t) in ["A", "B", "C", "D"].iter().zip(["Марка и сечение кабеля", "Кол-во линий", "Длина по трассам, м", "Итого с запасом, м"].iter()) {
            s2.push_str(&cell_s(1, c, t, 1));
        }
        s2.push_str("</row>");
        for (idx, sm) in cs.summary.iter().enumerate() {
            let r = idx + 2;
            s2.push_str(&format!(
                "<row r=\"{r}\">{}{}{}{}</row>",
                cell_s(r, "A", &sm.cable_mark, 0),
                cell_n(r, "B", sm.lines_count as f64, 0),
                cell_n(r, "C", sm.net_m, 0),
                cell_n(r, "D", sm.total_with_reserve_m, 0),
            ));
        }
        let tr2 = cs.summary.len() + 2;
        s2.push_str(&format!(
            r#"<row r="{tr2}">{}<c r="C{tr2}" s="2"><f>SUM(C2:C{})</f><v>{}</v></c><c r="D{tr2}" s="2"><f>SUM(D2:D{})</f><v>{}</v></c></row>"#,
            cell_s(tr2, "A", "ИТОГО К ЗАКАЗУ:", 2),
            tr2 - 1, cs.total_m,
            tr2 - 1, cs.total_with_reserve_m
        ));
        let sh2 = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
  <cols><col min="1" max="1" width="34" customWidth="1"/><col min="2" max="4" width="20" customWidth="1"/></cols>
  <sheetData>{s2}</sheetData>
</worksheet>"#
        );

        for (name, data) in [
            ("[Content_Types].xml", ct.as_bytes()),
            ("_rels/.rels", rels.as_bytes()),
            ("xl/workbook.xml", wb.as_bytes()),
            ("xl/_rels/workbook.xml.rels", wb_rels.as_bytes()),
            ("xl/styles.xml", styles.as_bytes()),
            ("xl/worksheets/sheet1.xml", sh1.as_bytes()),
            ("xl/worksheets/sheet2.xml", sh2.as_bytes()),
        ] {
            zw.start_file(name, opt).map_err(|e| e.to_string())?;
            zw.write_all(data).map_err(|e| e.to_string())?;
        }
        zw.finish().map_err(|e| e.to_string())?;
    }
    Ok(buf.into_inner())
}
