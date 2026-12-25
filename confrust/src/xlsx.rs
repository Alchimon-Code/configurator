use crate::meta::brand_name;
use crate::models::ExportXlsxRequest;
use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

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

fn cell_str(r: usize, col: &str, s: &str, style: u8) -> String {
    format!(
        r#"<c r="{col}{r}" t="inlineStr" s="{style}"><is><t xml:space="preserve">{}</t></is></c>"#,
        xml_esc(s)
    )
}

fn cell_num(r: usize, col: &str, v: f64, style: u8) -> String {
    format!(r#"<c r="{col}{r}" s="{style}"><v>{v}</v></c>"#)
}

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
  <Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/>
</Types>"#;

        let rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>"#;

        let sheet_name = xml_esc(&req.title.chars().take(31).collect::<String>());
        let workbook = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <sheets><sheet name="{}" sheetId="1" r:id="rId1"/></sheets>
</workbook>"#,
            if sheet_name.is_empty() { "Спецификация" } else { &sheet_name }
        );

        let wb_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
</Relationships>"#;

        let styles = r##"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
  <numFmts count="1"><numFmt numFmtId="164" formatCode="#,##0.00"/></numFmts>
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
    <border>
      <left style="thin"><color rgb="FFCBD5E1"/></left>
      <right style="thin"><color rgb="FFCBD5E1"/></right>
      <top style="thin"><color rgb="FFCBD5E1"/></top>
      <bottom style="thin"><color rgb="FFCBD5E1"/></bottom>
    </border>
  </borders>
  <cellXfs count="5">
    <xf numFmtId="0" fontId="0" fillId="0" borderId="1" applyBorder="1"/>
    <xf numFmtId="0" fontId="1" fillId="2" borderId="1" applyFont="1" applyFill="1" applyBorder="1"><alignment vertical="center"/></xf>
    <xf numFmtId="164" fontId="0" fillId="0" borderId="1" applyNumberFormat="1" applyBorder="1"/>
    <xf numFmtId="0" fontId="2" fillId="3" borderId="1" applyFont="1" applyFill="1" applyBorder="1"/>
    <xf numFmtId="164" fontId="2" fillId="3" borderId="1" applyFont="1" applyFill="1" applyNumberFormat="1" applyBorder="1"/>
  </cellXfs>
</styleSheet>"##;

        let mut rows_xml = String::new();
        rows_xml.push_str(r#"<row r="1" ht="24" customHeight="1">"#);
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
            rows_xml.push_str(&cell_str(1, col, h, 1));
        }
        rows_xml.push_str("</row>\n");

        let mut last_row = 1usize;
        for (idx, row) in req.rows.iter().enumerate() {
            let r = idx + 2;
            last_row = r;
            let unit = row.p.map(|v| (v * mult * 100.0).round() / 100.0);
            rows_xml.push_str(&format!(r#"<row r="{r}">"#));
            rows_xml.push_str(&cell_num(r, "A", (idx + 1) as f64, 0));
            rows_xml.push_str(&cell_str(r, "B", brand_name(&row.b), 0));
            rows_xml.push_str(&cell_str(r, "C", &row.s, 0));
            rows_xml.push_str(&cell_str(r, "D", &row.n, 0));
            rows_xml.push_str(&cell_str(r, "E", &row.role, 0));
            rows_xml.push_str(&cell_num(r, "F", row.q, 0));
            if let Some(p) = unit {
                rows_xml.push_str(&cell_num(r, "G", p, 2));
                rows_xml.push_str(&format!(
                    r#"<c r="H{r}" s="2"><f>F{r}*G{r}</f><v>{}</v></c>"#,
                    (p * row.q * 100.0).round() / 100.0
                ));
            } else {
                rows_xml.push_str(&cell_str(r, "G", "по запросу", 0));
                rows_xml.push_str(&cell_str(r, "H", "", 0));
            }
            rows_xml.push_str(&cell_str(r, "I", &row.u, 0));
            rows_xml.push_str("</row>\n");
        }

        let tr = last_row + 1;
        let tot_val: f64 = req
            .rows
            .iter()
            .filter_map(|row| row.p.map(|v| ((v * mult * 100.0).round() / 100.0) * row.q))
            .sum();
        rows_xml.push_str(&format!(r#"<row r="{tr}" ht="22" customHeight="1">"#));
        rows_xml.push_str(&cell_str(tr, "A", "", 3));
        rows_xml.push_str(&cell_str(tr, "B", "", 3));
        rows_xml.push_str(&cell_str(tr, "C", "", 3));
        let lbl = if (mult - 1.0).abs() > 0.001 {
            format!("ИТОГО (коэф. {:.3}):", mult)
        } else {
            "ИТОГО с НДС:".to_string()
        };
        rows_xml.push_str(&cell_str(tr, "D", &lbl, 3));
        rows_xml.push_str(&cell_str(tr, "E", "", 3));
        if last_row >= 2 {
            rows_xml.push_str(&format!(r#"<c r="F{tr}" s="3"><f>SUM(F2:F{last_row})</f></c>"#));
            rows_xml.push_str(&cell_str(tr, "G", "", 3));
            rows_xml.push_str(&format!(
                r#"<c r="H{tr}" s="4"><f>SUM(H2:H{last_row})</f><v>{}</v></c>"#,
                (tot_val * 100.0).round() / 100.0
            ));
        } else {
            rows_xml.push_str(&cell_num(tr, "F", 0.0, 3));
            rows_xml.push_str(&cell_str(tr, "G", "", 3));
            rows_xml.push_str(&cell_num(tr, "H", 0.0, 4));
        }
        rows_xml.push_str(&cell_str(tr, "I", "", 3));
        rows_xml.push_str("</row>");

        let sheet = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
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
  <sheetData>{rows_xml}</sheetData>
</worksheet>"#
        );

        for (name, content) in [
            ("[Content_Types].xml", content_types),
            ("_rels/.rels", rels),
            ("xl/workbook.xml", &workbook),
            ("xl/_rels/workbook.xml.rels", wb_rels),
            ("xl/styles.xml", styles),
            ("xl/worksheets/sheet1.xml", &sheet),
        ] {
            zw.start_file(name, opt).map_err(|e| e.to_string())?;
            zw.write_all(content.as_bytes())
                .map_err(|e| e.to_string())?;
        }
        zw.finish().map_err(|e| e.to_string())?;
    }
    Ok(buf.into_inner())
}
