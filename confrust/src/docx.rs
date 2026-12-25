use crate::meta::brand_name;
use crate::models::{ExportXlsxRequest, ProjectMeta};
use crate::wizards::wiring::WiringResp;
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

fn w_cell(text: &str, width_dxa: u32, bold: bool, align: &str, bg_hex: Option<&str>) -> String {
    let shd = bg_hex
        .map(|h| format!(r#"<w:shd w:val="clear" w:color="auto" w:fill="{h}"/>"#))
        .unwrap_or_default();
    let b_tag = if bold { "<w:b/>" } else { "" };
    format!(
        r#"<w:tc><w:tcPr><w:tcW w:w="{width_dxa}" w:type="dxa"/>{shd}<w:vAlign w:val="center"/></w:tcPr><w:p><w:pPr><w:spacing w:before="40" w:after="40"/><w:jc w:val="{align}"/></w:pPr><w:r><w:rPr>{b_tag}<w:sz w:val="18"/><w:szCs w:val="18"/></w:rPr><w:t xml:space="preserve">{}</w:t></w:r></w:p></w:tc>"#,
        xml_esc(text)
    )
}

fn w_para(text: &str, size_half_pt: u32, bold: bool) -> String {
    let b_tag = if bold { "<w:b/>" } else { "" };
    format!(
        r#"<w:p><w:pPr><w:spacing w:after="60"/></w:pPr><w:r><w:rPr>{b_tag}<w:sz w:val="{size_half_pt}"/><w:szCs w:val="{size_half_pt}"/></w:rPr><w:t xml:space="preserve">{}</w:t></w:r></w:p>"#,
        xml_esc(text)
    )
}

/// Генерация спецификации оборудования, изделий и материалов по ГОСТ Р 21.1101-2013 (Форма 7) в формате Word `.docx` (альбомная A4).
pub fn build_gost_docx(req: &ExportXlsxRequest) -> Result<Vec<u8>, String> {
    let mut buf = Cursor::new(Vec::new());
    {
        let mut zw = ZipWriter::new(&mut buf);
        let opt = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

        let content_types = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
  <Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>
</Types>"#;

        let rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>"#;

        let doc_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
</Relationships>"#;

        let styles = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:docDefaults>
    <w:rPrDefault><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:cs="Arial"/><w:sz w:val="18"/><w:szCs w:val="18"/></w:rPr></w:rPrDefault>
  </w:docDefaults>
</w:styles>"#;

        // Альбомная A4: 16838 x 11906 dxa, поля слева 20 мм (1134), остальные 10 мм (567) -> ширина таблицы ~15100 dxa
        let widths: [u32; 9] = [720, 4400, 2600, 1750, 1850, 720, 820, 940, 1300];
        let headers: [&str; 9] = [
            "Поз.",
            "Наименование и техническая характеристика",
            "Тип, марка, обозначение документа",
            "Код оборудования, изделия, материала",
            "Поставщик, завод-изготовитель",
            "Ед. изм.",
            "Кол.",
            "Масса ед., кг",
            "Примечание",
        ];

        let mut tbl_rows = String::new();
        tbl_rows.push_str(r#"<w:tr><w:trPr><w:tblHeader/></w:trPr>"#);
        for (h, &w) in headers.iter().zip(widths.iter()) {
            tbl_rows.push_str(&w_cell(h, w, true, "center", Some("E2E8F0")));
        }
        tbl_rows.push_str("</w:tr>");

        for (idx, row) in req.rows.iter().enumerate() {
            let pos = format!("{}", idx + 1);
            let qty = if (row.q.fract()).abs() < 1e-6 {
                format!("{:.0}", row.q)
            } else {
                format!("{:.2}", row.q)
            };
            let is_cable = row.n.to_lowercase().contains("кабель") || row.n.to_lowercase().contains("гофротруб");
            let unit = if is_cable { "м" } else { "шт." };
            let maker = brand_name(&row.b);
            let mark = format!("{} {}", maker, row.s);
            let cols = [
                (pos.as_str(), "center"),
                (row.n.as_str(), "left"),
                (mark.as_str(), "left"),
                (row.s.as_str(), "center"),
                (maker, "center"),
                (unit, "center"),
                (qty.as_str(), "center"),
                ("", "center"),
                (row.role.as_str(), "left"),
            ];
            tbl_rows.push_str("<w:tr>");
            for ((txt, al), &w) in cols.iter().zip(widths.iter()) {
                tbl_rows.push_str(&w_cell(txt, w, false, al, None));
            }
            tbl_rows.push_str("</w:tr>");
        }

        let mut body_head = String::new();
        body_head.push_str(&w_para("СПЕЦИФИКАЦИЯ ОБОРУДОВАНИЯ, ИЗДЕЛИЙ И МАТЕРИАЛОВ (ГОСТ Р 21.1101-2013, Форма 7)", 24, true));
        let m = &req.meta;
        let mut meta_parts = Vec::new();
        if !m.project.trim().is_empty() { meta_parts.push(format!("Шифр/проект: {}", m.project.trim())); }
        if !m.object.trim().is_empty() { meta_parts.push(format!("Объект: {}", m.object.trim())); }
        if !m.customer.trim().is_empty() { meta_parts.push(format!("Заказчик: {}", m.customer.trim())); }
        if !m.author.trim().is_empty() { meta_parts.push(format!("Разработал: {}", m.author.trim())); }
        if !meta_parts.is_empty() {
            body_head.push_str(&w_para(&meta_parts.join("   |   "), 18, false));
        }
        let grid: String = widths.iter().map(|w| format!(r#"<w:gridCol w:w="{w}"/>"#)).collect();

        let document = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    {body_head}
    <w:tbl>
      <w:tblPr>
        <w:tblW w:w="15100" w:type="dxa"/>
        <w:tblBorders>
          <w:top w:val="single" w:sz="6" w:color="111827"/>
          <w:left w:val="single" w:sz="6" w:color="111827"/>
          <w:bottom w:val="single" w:sz="6" w:color="111827"/>
          <w:right w:val="single" w:sz="6" w:color="111827"/>
          <w:insideH w:val="single" w:sz="4" w:color="475569"/>
          <w:insideV w:val="single" w:sz="4" w:color="475569"/>
        </w:tblBorders>
        <w:tblLayout w:type="fixed"/>
      </w:tblPr>
      <w:tblGrid>{grid}</w:tblGrid>
      {tbl_rows}
    </w:tbl>
    <w:p><w:r><w:rPr><w:sz w:val="16"/><w:color w:val="64748B"/></w:rPr><w:t xml:space="preserve">Сформировано в ConfRust v{} · позиций: {}</w:t></w:r></w:p>
    <w:sectPr>
      <w:pgSz w:w="16838" w:h="11906" w:orient="landscape"/>
      <w:pgMar w:top="567" w:right="567" w:bottom="567" w:left="1134" w:header="284" w:footer="284" w:gutter="0"/>
    </w:sectPr>
  </w:body>
</w:document>"#,
            env!("CARGO_PKG_VERSION"),
            req.rows.len()
        );

        for (name, content) in [
            ("[Content_Types].xml", content_types),
            ("_rels/.rels", rels),
            ("word/_rels/document.xml.rels", doc_rels),
            ("word/styles.xml", styles),
            ("word/document.xml", &document),
        ] {
            zw.start_file(name, opt).map_err(|e| e.to_string())?;
            zw.write_all(content.as_bytes()).map_err(|e| e.to_string())?;
        }
        zw.finish().map_err(|e| e.to_string())?;
    }
    Ok(buf.into_inner())
}

/// Паспорт изделия НКУ и Протокол приёмо-сдаточных испытаний (ПСИ) по ГОСТ IEC 61439-1 в формате Word `.docx` (портретная A4).
pub fn build_passport_docx(w: &WiringResp, meta: &ProjectMeta, items_count: usize) -> Result<Vec<u8>, String> {
    let mut buf = Cursor::new(Vec::new());
    {
        let mut zw = ZipWriter::new(&mut buf);
        let opt = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

        let content_types = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
  <Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>
</Types>"#;
        let rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#;
        let doc_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/></Relationships>"#;
        let styles = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:cs="Arial"/><w:sz w:val="18"/><w:szCs w:val="18"/></w:rPr></w:rPrDefault></w:docDefaults></w:styles>"#;

        let mut body = String::new();
        body.push_str(&w_para(&format!("ПАСПОРТ ИЗДЕЛИЯ НКУ И ПРОТОКОЛ ПСИ — {}", w.title), 26, true));
        body.push_str(&w_para("ГОСТ IEC 61439-1-2013 · ПУЭ (7-е изд.) гл. 1.8", 20, false));

        // Таблица 1: Основные технические характеристики
        let p_rows = [
            ("Наименование / обозначение изделия", w.title.clone()),
            ("Шифр проекта / Объект", format!("{} {}", meta.project, meta.object).trim().to_string()),
            ("Заказчик", meta.customer.clone()),
            ("Номинальное напряжение / частота", if w.supply == "1P230" { "~230 В, 50 Гц (1Ф)" } else { "~400/230 В, 50 Гц (3Ф)" }.into()),
            ("Номинальный ток ввода Iн", format!("{:.0} А", w.i_rated_a)),
            ("Степень защиты оболочки", w.ip.clone()),
            ("Состав оборудования / проводов Э4", format!("{items_count} поз. · {} внутр. соединений ({:.0} м ПуГВ)", w.wires.len(), w.total_wire_m)),
        ];
        let mut t1 = String::new();
        for (k, v) in p_rows {
            t1.push_str(&format!("<w:tr>{}{}</w:tr>", w_cell(k, 4200, true, "left", Some("F1F5F9")), w_cell(&v, 5400, false, "left", None)));
        }
        body.push_str(&w_para("1. Основные технические данные", 22, true));
        body.push_str(&format!(
            r#"<w:tbl><w:tblPr><w:tblW w:w="9600" w:type="dxa"/><w:tblBorders><w:top w:val="single" w:sz="6" w:color="111827"/><w:left w:val="single" w:sz="6" w:color="111827"/><w:bottom w:val="single" w:sz="6" w:color="111827"/><w:right w:val="single" w:sz="6" w:color="111827"/><w:insideH w:val="single" w:sz="4" w:color="64748B"/><w:insideV w:val="single" w:sz="4" w:color="64748B"/></w:tblBorders><w:tblLayout w:type="fixed"/></w:tblPr><w:tblGrid><w:gridCol w:w="4200"/><w:gridCol w:w="5400"/></w:tblGrid>{t1}</w:tbl>"#
        ));

        // Таблица 2: Протокол приёмо-сдаточных испытаний (ПСИ)
        body.push_str(&w_para("2. Протокол приёмо-сдаточных испытаний (ПСИ)", 22, true));
        let mut t2 = String::new();
        t2.push_str(&format!(
            "<w:tr><w:trPr><w:tblHeader/></w:trPr>{}{}{}{}{}</w:tr>",
            w_cell("Код", 950, true, "center", Some("E2E8F0")),
            w_cell("Вид проверки / испытания", 3200, true, "left", Some("E2E8F0")),
            w_cell("Норматив", 1850, true, "left", Some("E2E8F0")),
            w_cell("Критерий приёмки", 2500, true, "left", Some("E2E8F0")),
            w_cell("Результат", 1100, true, "center", Some("E2E8F0")),
        ));
        for p in &w.psi_checks {
            t2.push_str(&format!(
                "<w:tr>{}{}{}{}{}</w:tr>",
                w_cell(&p.code, 950, true, "center", None),
                w_cell(&p.check, 3200, false, "left", None),
                w_cell(&p.norm, 1850, false, "left", None),
                w_cell(&p.criterion, 2500, false, "left", None),
                w_cell("ГОДЕН / ___", 1100, false, "center", None),
            ));
        }
        body.push_str(&format!(
            r#"<w:tbl><w:tblPr><w:tblW w:w="9600" w:type="dxa"/><w:tblBorders><w:top w:val="single" w:sz="6" w:color="111827"/><w:left w:val="single" w:sz="6" w:color="111827"/><w:bottom w:val="single" w:sz="6" w:color="111827"/><w:right w:val="single" w:sz="6" w:color="111827"/><w:insideH w:val="single" w:sz="4" w:color="64748B"/><w:insideV w:val="single" w:sz="4" w:color="64748B"/></w:tblBorders><w:tblLayout w:type="fixed"/></w:tblPr><w:tblGrid><w:gridCol w:w="950"/><w:gridCol w:w="3200"/><w:gridCol w:w="1850"/><w:gridCol w:w="2500"/><w:gridCol w:w="1100"/></w:tblGrid>{t2}</w:tbl>"#
        ));

        body.push_str(&w_para("3. Свидетельство о приёмке и гарантийные обязательства", 22, true));
        body.push_str(&w_para("Изделие НКУ соответствует требованиям рабочей документации, ГОСТ IEC 61439-1 и признано годным к эксплуатации. Гарантийный срок: 24 месяца со дня ввода в эксплуатацию.", 18, false));
        body.push_str(&w_para(&format!("Инженер-сборщик / ОТК: _____________________ ({})   Дата: «___» __________ 202__ г.   М.П.", meta.author), 18, false));
        body.push_str(&w_para(&format!("Сформировано в ConfRust v{}", env!("CARGO_PKG_VERSION")), 16, false));

        let document = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>{body}<w:sectPr><w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="850" w:right="850" w:bottom="850" w:left="1134" w:header="284" w:footer="284" w:gutter="0"/></w:sectPr></w:body></w:document>"#
        );

        for (name, content) in [
            ("[Content_Types].xml", content_types),
            ("_rels/.rels", rels),
            ("word/_rels/document.xml.rels", doc_rels),
            ("word/styles.xml", styles),
            ("word/document.xml", &document),
        ] {
            zw.start_file(name, opt).map_err(|e| e.to_string())?;
            zw.write_all(content.as_bytes()).map_err(|e| e.to_string())?;
        }
        zw.finish().map_err(|e| e.to_string())?;
    }
    Ok(buf.into_inner())
}
