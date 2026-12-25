use crate::meta::brand_name;
use crate::models::ExportXlsxRequest;
use std::io::{Cursor, Read, Write};
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

fn xml_esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c if (c as u32) < 0x20 && c != '\t' && c != '\n' && c != '\r' => {}
            _ => out.push(c),
        }
    }
    out
}

fn xml_unesc(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

fn cell_str(r: usize, col: &str, s: &str, style: u8) -> String {
    format!(
        r#"<c r="{col}{r}" t="inlineStr" s="{style}"><is><t xml:space="preserve">{}</t></is></c>"#,
        xml_esc(s)
    )
}

fn cell_num(r: usize, col: &str, v: f64, style: u8) -> String {
    format!(r#"<c r="{col}{r}" s="{style}"><v>{v}</v></c>"#)
}

/// Двухлистовый Excel `.xlsx`:
///   1. «Коммерческая (КП)» — шапка метаданных, автофильтр, закрепление шапки, формулы =F*G, =SUM и НДС 20%.
///   2. «ГОСТ 21.1101» — 9-колоночная спецификация оборудования, изделий и материалов (Форма 7).
pub fn build_xlsx(req: &ExportXlsxRequest) -> Result<Vec<u8>, String> {
    let mult = if req.mult.is_finite() && req.mult > 0.0 {
        req.mult
    } else {
        1.0
    };
    let mut buf = Cursor::new(Vec::new());
    {
        let mut zw = ZipWriter::new(&mut buf);
        let opt = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

        let content_types = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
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

        let sheet1_name = {
            let n = req.title.chars().take(28).collect::<String>();
            if n.trim().is_empty() || n == "ConfRust" { "Коммерческая (КП)".to_string() } else { xml_esc(&n) }
        };
        let workbook = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <sheets>
    <sheet name="{sheet1_name}" sheetId="1" r:id="rId1"/>
    <sheet name="ГОСТ 21.1101" sheetId="2" r:id="rId2"/>
  </sheets>
</workbook>"#
        );

        let wb_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet2.xml"/>
  <Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
</Relationships>"#;

        let styles = r##"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
  <numFmts count="1"><numFmt numFmtId="164" formatCode="#,##0.00"/></numFmts>
  <fonts count="4">
    <font><sz val="11"/><name val="Calibri"/></font>
    <font><b/><sz val="11"/><color rgb="FFFFFFFF"/><name val="Calibri"/></font>
    <font><b/><sz val="11"/><name val="Calibri"/></font>
    <font><b/><sz val="12"/><color rgb="FF0F172A"/><name val="Calibri"/></font>
  </fonts>
  <fills count="5">
    <fill><patternFill patternType="none"/></fill>
    <fill><patternFill patternType="gray125"/></fill>
    <fill><patternFill patternType="solid"><fgColor rgb="FF1D4ED8"/></patternFill></fill>
    <fill><patternFill patternType="solid"><fgColor rgb="FFF1F5F9"/></patternFill></fill>
    <fill><patternFill patternType="solid"><fgColor rgb="FFE2E8F0"/></patternFill></fill>
  </fills>
  <borders count="2">
    <border><left/><right/><top/><bottom/><diagonal/></border>
    <border>
      <left style="thin"><color rgb="FFCBD5E1"/></left>
      <right style="thin"><color rgb="FFCBD5E1"/></right>
      <top style="thin"><color rgb="FFCBD5E1"/></top>
      <bottom style="thin"><color rgb="FFCBD5E1"/></bottom>
    </border>
  </borders>
  <cellXfs count="7">
    <xf numFmtId="0" fontId="0" fillId="0" borderId="1" applyBorder="1"/>
    <xf numFmtId="0" fontId="1" fillId="2" borderId="1" applyFont="1" applyFill="1" applyBorder="1"><alignment vertical="center" wrapText="1"/></xf>
    <xf numFmtId="164" fontId="0" fillId="0" borderId="1" applyNumberFormat="1" applyBorder="1"/>
    <xf numFmtId="0" fontId="2" fillId="3" borderId="1" applyFont="1" applyFill="1" applyBorder="1"/>
    <xf numFmtId="164" fontId="2" fillId="3" borderId="1" applyFont="1" applyFill="1" applyNumberFormat="1" applyBorder="1"/>
    <xf numFmtId="0" fontId="3" fillId="0" borderId="0" applyFont="1"/>
    <xf numFmtId="0" fontId="2" fillId="4" borderId="1" applyFont="1" applyFill="1" applyBorder="1"><alignment horizontal="center" vertical="center" wrapText="1"/></xf>
  </cellXfs>
</styleSheet>"##;

        // === Sheet 1: Коммерческая (КП) ===
        let mut s1 = String::new();
        let mut r_idx = 1usize;
        let m = &req.meta;
        if !m.project.trim().is_empty() || !m.object.trim().is_empty() || !m.customer.trim().is_empty() || !m.author.trim().is_empty() {
            let line = [
                if m.project.trim().is_empty() { None } else { Some(format!("Проект: {}", m.project.trim())) },
                if m.object.trim().is_empty() { None } else { Some(format!("Объект: {}", m.object.trim())) },
                if m.customer.trim().is_empty() { None } else { Some(format!("Заказчик: {}", m.customer.trim())) },
                if m.author.trim().is_empty() { None } else { Some(format!("Исполнитель: {}", m.author.trim())) },
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join("  |  ");
            s1.push_str(&format!(r#"<row r="{r_idx}" ht="22" customHeight="1">{}</row>"#, cell_str(r_idx, "A", &line, 5)));
            r_idx += 1;
        }
        let header_row = r_idx;
        s1.push_str(&format!(r#"<row r="{header_row}" ht="24" customHeight="1">"#));
        for (col, h) in [
            ("A", "№"),
            ("B", "Бренд"),
            ("C", "Артикул"),
            ("D", "Наименование"),
            ("E", "Примечание"),
            ("F", "Кол-во"),
            ("G", "Цена с НДС, ₽"),
            ("H", "Сумма, ₽"),
            ("I", "Ссылка"),
        ] {
            s1.push_str(&cell_str(header_row, col, h, 1));
        }
        s1.push_str("</row>\n");

        let data_start = header_row + 1;
        let mut last_row = header_row;
        for (idx, row) in req.rows.iter().enumerate() {
            let r = data_start + idx;
            last_row = r;
            let unit = row.p.map(|v| (v * mult * 100.0).round() / 100.0);
            s1.push_str(&format!(r#"<row r="{r}">"#));
            s1.push_str(&cell_num(r, "A", (idx + 1) as f64, 0));
            s1.push_str(&cell_str(r, "B", brand_name(&row.b), 0));
            s1.push_str(&cell_str(r, "C", &row.s, 0));
            s1.push_str(&cell_str(r, "D", &row.n, 0));
            s1.push_str(&cell_str(r, "E", &row.role, 0));
            s1.push_str(&cell_num(r, "F", row.q, 0));
            if let Some(p) = unit {
                s1.push_str(&cell_num(r, "G", p, 2));
                s1.push_str(&format!(
                    r#"<c r="H{r}" s="2"><f>F{r}*G{r}</f><v>{}</v></c>"#,
                    (p * row.q * 100.0).round() / 100.0
                ));
            } else {
                s1.push_str(&cell_str(r, "G", "по запросу", 0));
                s1.push_str(&cell_str(r, "H", "", 0));
            }
            s1.push_str(&cell_str(r, "I", &row.u, 0));
            s1.push_str("</row>\n");
        }

        let tr = last_row + 1;
        let tot_val: f64 = req
            .rows
            .iter()
            .filter_map(|row| row.p.map(|v| ((v * mult * 100.0).round() / 100.0) * row.q))
            .sum();
        let lbl = if (mult - 1.0).abs() > 0.001 {
            format!("ИТОГО с НДС (коэф. {:.3}):", mult)
        } else {
            "ИТОГО с НДС:".to_string()
        };
        s1.push_str(&format!(r#"<row r="{tr}" ht="22" customHeight="1">"#));
        s1.push_str(&cell_str(tr, "A", "", 3));
        s1.push_str(&cell_str(tr, "B", "", 3));
        s1.push_str(&cell_str(tr, "C", "", 3));
        s1.push_str(&cell_str(tr, "D", &lbl, 3));
        s1.push_str(&cell_str(tr, "E", "", 3));
        if last_row >= data_start {
            s1.push_str(&format!(r#"<c r="F{tr}" s="3"><f>SUM(F{data_start}:F{last_row})</f></c>"#));
            s1.push_str(&cell_str(tr, "G", "", 3));
            s1.push_str(&format!(
                r#"<c r="H{tr}" s="4"><f>SUM(H{data_start}:H{last_row})</f><v>{}</v></c>"#,
                (tot_val * 100.0).round() / 100.0
            ));
        } else {
            s1.push_str(&cell_num(tr, "F", 0.0, 3));
            s1.push_str(&cell_str(tr, "G", "", 3));
            s1.push_str(&cell_num(tr, "H", 0.0, 4));
        }
        s1.push_str(&cell_str(tr, "I", "", 3));
        s1.push_str("</row>\n");

        let vr = tr + 1;
        s1.push_str(&format!(r#"<row r="{vr}" ht="20" customHeight="1">"#));
        s1.push_str(&cell_str(vr, "D", "В т.ч. НДС 20%:", 3));
        s1.push_str(&format!(
            r#"<c r="H{vr}" s="4"><f>H{tr}*20/120</f><v>{}</v></c>"#,
            ((tot_val * 20.0 / 120.0) * 100.0).round() / 100.0
        ));
        s1.push_str("</row>");

        let sheet1 = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
  <sheetViews><sheetView tabSelected="1" workbookViewId="0"><pane ySplit="{header_row}" topLeftCell="A{data_start}" activePane="bottomLeft" state="frozen"/></sheetView></sheetViews>
  <cols>
    <col min="1" max="1" width="5" customWidth="1"/>
    <col min="2" max="2" width="16" customWidth="1"/>
    <col min="3" max="3" width="22" customWidth="1"/>
    <col min="4" max="4" width="52" customWidth="1"/>
    <col min="5" max="5" width="24" customWidth="1"/>
    <col min="6" max="6" width="10" customWidth="1"/>
    <col min="7" max="7" width="16" customWidth="1"/>
    <col min="8" max="8" width="16" customWidth="1"/>
    <col min="9" max="9" width="38" customWidth="1"/>
  </cols>
  <sheetData>{s1}</sheetData>
  <autoFilter ref="A{header_row}:I{last_row}"/>
</worksheet>"#
        );

        // === Sheet 2: ГОСТ 21.1101 (Форма 7) ===
        let mut s2 = String::new();
        s2.push_str(&format!(
            r#"<row r="1" ht="24" customHeight="1">{}</row>"#,
            cell_str(1, "A", "Спецификация оборудования, изделий и материалов (ГОСТ Р 21.1101-2013, Форма 7)", 5)
        ));
        s2.push_str(r#"<row r="2" ht="30" customHeight="1">"#);
        for (col, h) in [
            ("A", "Поз."),
            ("B", "Наименование и техническая характеристика"),
            ("C", "Тип, марка, обозначение документа"),
            ("D", "Код оборудования"),
            ("E", "Завод-изготовитель / поставщик"),
            ("F", "Ед. изм."),
            ("G", "Кол."),
            ("H", "Масса ед., кг"),
            ("I", "Примечание"),
        ] {
            s2.push_str(&cell_str(2, col, h, 6));
        }
        s2.push_str("</row>\n");
        for (idx, row) in req.rows.iter().enumerate() {
            let r = idx + 3;
            let maker = brand_name(&row.b);
            let is_cable = row.n.to_lowercase().contains("кабель") || row.n.to_lowercase().contains("гофротруб");
            s2.push_str(&format!(r#"<row r="{r}">"#));
            s2.push_str(&cell_num(r, "A", (idx + 1) as f64, 0));
            s2.push_str(&cell_str(r, "B", &row.n, 0));
            s2.push_str(&cell_str(r, "C", &format!("{maker} {}", row.s), 0));
            s2.push_str(&cell_str(r, "D", &row.s, 0));
            s2.push_str(&cell_str(r, "E", maker, 0));
            s2.push_str(&cell_str(r, "F", if is_cable { "м" } else { "шт." }, 0));
            s2.push_str(&cell_num(r, "G", row.q, 0));
            s2.push_str(&cell_str(r, "H", "", 0));
            s2.push_str(&cell_str(r, "I", &row.role, 0));
            s2.push_str("</row>\n");
        }
        let sheet2 = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
  <sheetViews><sheetView workbookViewId="0"><pane ySplit="2" topLeftCell="A3" activePane="bottomLeft" state="frozen"/></sheetView></sheetViews>
  <cols>
    <col min="1" max="1" width="6" customWidth="1"/>
    <col min="2" max="2" width="48" customWidth="1"/>
    <col min="3" max="3" width="26" customWidth="1"/>
    <col min="4" max="4" width="20" customWidth="1"/>
    <col min="5" max="5" width="22" customWidth="1"/>
    <col min="6" max="6" width="9" customWidth="1"/>
    <col min="7" max="7" width="9" customWidth="1"/>
    <col min="8" max="8" width="12" customWidth="1"/>
    <col min="9" max="9" width="22" customWidth="1"/>
  </cols>
  <sheetData>{s2}</sheetData>
</worksheet>"#
        );

        for (name, content) in [
            ("[Content_Types].xml", content_types),
            ("_rels/.rels", rels),
            ("xl/workbook.xml", &workbook),
            ("xl/_rels/workbook.xml.rels", wb_rels),
            ("xl/styles.xml", styles),
            ("xl/worksheets/sheet1.xml", &sheet1),
            ("xl/worksheets/sheet2.xml", &sheet2),
        ] {
            zw.start_file(name, opt).map_err(|e| e.to_string())?;
            zw.write_all(content.as_bytes()).map_err(|e| e.to_string())?;
        }
        zw.finish().map_err(|e| e.to_string())?;
    }
    Ok(buf.into_inner())
}

fn col_index_from_ref(cell_ref: &str) -> usize {
    let mut idx = 0usize;
    for b in cell_ref.bytes() {
        if b.is_ascii_alphabetic() {
            idx = idx * 26 + ((b.to_ascii_uppercase() - b'A') as usize + 1);
        } else {
            break;
        }
    }
    idx.saturating_sub(1)
}

fn extract_tag_text(xml: &str, tag: &str) -> String {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let mut out = String::new();
    let mut off = 0usize;
    while let Some(pos) = xml[off..].find(&open) {
        let abs = off + pos;
        let Some(gt) = xml[abs..].find('>') else { break };
        let start = abs + gt + 1;
        let Some(end) = xml[start..].find(&close) else { break };
        out.push_str(&xml_unesc(&xml[start..start + end]));
        off = start + end + close.len();
    }
    out
}

fn parse_shared_strings(xml: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut off = 0usize;
    while let Some(pos) = xml[off..].find("<si") {
        let abs = off + pos;
        let Some(end) = xml[abs..].find("</si>") else { break };
        let chunk = &xml[abs..abs + end + 5];
        out.push(extract_tag_text(chunk, "t"));
        off = abs + end + 5;
    }
    out
}

fn parse_sheet_rows(xml: &str, shared: &[String]) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut off = 0usize;
    while let Some(pos) = xml[off..].find("<row ") {
        let abs = off + pos;
        let Some(end) = xml[abs..].find("</row>") else { break };
        let r_chunk = &xml[abs..abs + end + 6];
        let mut cells: Vec<String> = Vec::new();
        let mut coff = 0usize;
        while let Some(cpos) = r_chunk[coff..].find("<c ") {
            let cabs = coff + cpos;
            let Some(gt) = r_chunk[cabs..].find('>') else { break };
            let head = &r_chunk[cabs..cabs + gt + 1];
            let self_closed = head.ends_with("/>");
            let c_body = if self_closed {
                ""
            } else if let Some(cend) = r_chunk[cabs + gt + 1..].find("</c>") {
                &r_chunk[cabs + gt + 1..cabs + gt + 1 + cend]
            } else {
                ""
            };
            let ref_val = head
                .split("r=\"")
                .nth(1)
                .and_then(|s| s.split('"').next())
                .unwrap_or("");
            let col = col_index_from_ref(ref_val);
            while cells.len() <= col {
                cells.push(String::new());
            }
            let c_type = head
                .split("t=\"")
                .nth(1)
                .and_then(|s| s.split('"').next())
                .unwrap_or("");
            let val = match c_type {
                "s" => {
                    let vtxt = extract_tag_text(c_body, "v");
                    vtxt.trim()
                        .parse::<usize>()
                        .ok()
                        .and_then(|i| shared.get(i))
                        .cloned()
                        .unwrap_or_default()
                }
                "inlineStr" => extract_tag_text(c_body, "t"),
                _ => extract_tag_text(c_body, "v"),
            };
            cells[col] = val.trim().to_string();
            coff = if self_closed {
                cabs + gt + 1
            } else if let Some(cend) = r_chunk[cabs + gt + 1..].find("</c>") {
                cabs + gt + 1 + cend + 4
            } else {
                cabs + gt + 1
            };
        }
        if cells.iter().any(|c| !c.is_empty()) {
            rows.push(cells);
        }
        off = abs + end + 6;
    }
    rows
}

/// Декодирует строку из UTF-8, либо из Windows-1251 (стандартный экспорт русского Excel CSV).
fn decode_csv_bytes(bytes: &[u8]) -> String {
    let stripped = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    if let Ok(s) = std::str::from_utf8(stripped) {
        return s.to_string();
    }
    // Таблица CP1251 для байтов 0xC0..0xFF (А..я) + Ё/ё
    let mut out = String::with_capacity(stripped.len() * 2);
    for &b in stripped {
        let ch = match b {
            0x00..=0x7F => b as char,
            0xA8 => 'Ё',
            0xB8 => 'ё',
            0xC0..=0xFF => char::from_u32(0x0410 + (b - 0xC0) as u32).unwrap_or(' '),
            0xB9 => '№',
            0x96 => '–',
            0x97 => '—',
            0xAB => '«',
            0xBB => '»',
            _ => ' ',
        };
        out.push(ch);
    }
    out
}

fn rows_to_bulk_text(rows: Vec<Vec<String>>) -> String {
    if rows.is_empty() {
        return String::new();
    }
    let mut sku_col: Option<usize> = None;
    let mut qty_col: Option<usize> = None;
    let mut start_row = 0usize;
    let mut best_score = 0u8;
    for (ri, r) in rows.iter().take(15).enumerate() {
        let mut sc: Option<usize> = None;
        let mut qc: Option<usize> = None;
        for (i, h) in r.iter().enumerate() {
            let hl = h.to_lowercase();
            if sc.is_none()
                && (hl.contains("артикул")
                    || hl.contains("код")
                    || hl.contains("sku")
                    || hl.contains("mlfb")
                    || hl.contains("part number")
                    || hl.contains("каталожный"))
            {
                sc = Some(i);
            }
            if qc.is_none() && (hl.contains("кол") || hl.contains("qty") || hl.contains("количеств")) {
                qc = Some(i);
            }
        }
        let score = (if sc.is_some() { 2 } else { 0 }) + (if qc.is_some() { 1 } else { 0 });
        if score > best_score {
            best_score = score;
            sku_col = sc;
            qty_col = qc;
            start_row = ri + 1;
            if score == 3 {
                break;
            }
        }
    }
    let mut out = Vec::new();
    for row in rows.into_iter().skip(start_row) {
        let s = if let Some(c) = sku_col {
            row.get(c).map(|v| v.trim()).filter(|v| !v.is_empty())
        } else {
            row.iter()
                .map(|v| v.trim())
                .find(|v| !v.is_empty() && v.len() >= 3 && v.parse::<f64>().is_err())
        };
        let Some(sku) = s else { continue };
        let q = qty_col
            .and_then(|c| row.get(c))
            .and_then(|v| v.replace(',', ".").replace(' ', "").parse::<f64>().ok())
            .filter(|&v| v > 0.0)
            .unwrap_or(1.0);
        if (sku.to_lowercase().contains("итого")) || sku.to_lowercase().contains("ндс") {
            continue;
        }
        out.push(format!("{sku}\t{}", q.ceil() as u32));
    }
    out.join("\n")
}

/// Разбирает загруженный файл `.xlsx` или `.csv`/`.tsv`/`.txt` в текст вида `артикул\tкол-во` для массового подбора.
pub fn parse_tabular_file(_filename: &str, bytes: &[u8]) -> Result<String, String> {
    if bytes.starts_with(b"PK") {
        let mut za = ZipArchive::new(Cursor::new(bytes))
            .map_err(|e| format!("Не удалось открыть .xlsx: {e}"))?;
        let shared = match za.by_name("xl/sharedStrings.xml") {
            Ok(mut f) => {
                let mut s = String::new();
                let _ = f.read_to_string(&mut s);
                parse_shared_strings(&s)
            }
            Err(_) => Vec::new(),
        };
        let sheet_xml = {
            let mut f = za
                .by_name("xl/worksheets/sheet1.xml")
                .map_err(|_| "Не найден лист xl/worksheets/sheet1.xml в файле .xlsx".to_string())?;
            let mut s = String::new();
            f.read_to_string(&mut s).map_err(|e| e.to_string())?;
            s
        };
        let rows = parse_sheet_rows(&sheet_xml, &shared);
        return Ok(rows_to_bulk_text(rows));
    }

    let text = decode_csv_bytes(bytes);
    let rows: Vec<Vec<String>> = text
        .lines()
        .map(|ln| ln.trim())
        .filter(|ln| !ln.is_empty())
        .map(|ln| {
            let sep = if ln.contains('\t') { '\t' } else if ln.contains(';') { ';' } else { ',' };
            ln.split(sep)
                .map(|c| c.trim().trim_matches('"').replace("\"\"", "\""))
                .collect()
        })
        .collect();
    Ok(rows_to_bulk_text(rows))
}
