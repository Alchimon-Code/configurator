use crate::catalog::Catalog;
use crate::models::ProjectMeta;
use crate::wizards::avr::{calc_avr, AvrReq};
use crate::wizards::grounding::{calc_grounding, GroundingReq};
use crate::wizards::layout::{compute_door_cutouts, compute_layout_plan, LayoutReq};
use crate::wizards::sld::{calc_sld, SldReq};
use crate::wizards::terminals::{calc_terminals, TerminalsReq};
use std::fmt::Write;

/// Чистый генератор AutoCAD R2010 (AC1024, UTF-8, мм) DXF без внешних зависимостей.
/// Полностью валиден в AutoCAD, nanoCAD, BricsCAD, LibreCAD и ezdxf.
struct DxfDoc {
    entities: String,
    next_handle: u32,
}

impl DxfDoc {
    fn new() -> Self {
        Self {
            entities: String::with_capacity(32768),
            next_handle: 0x100,
        }
    }

    fn alloc_h(&mut self) -> u32 {
        let h = self.next_handle;
        self.next_handle += 1;
        h
    }

    fn clean_text(s: &str) -> String {
        s.replace(['\r', '\n', '\t'], " ")
    }

    fn line(&mut self, layer: &str, x1: f64, y1: f64, x2: f64, y2: f64, color: Option<u8>) {
        let h = self.alloc_h();
        let _ = writeln!(self.entities, "0\nLINE\n5\n{h:X}\n330\n1F\n100\nAcDbEntity\n8\n{layer}");
        if let Some(c) = color {
            let _ = writeln!(self.entities, "62\n{c}");
        }
        let _ = writeln!(
            self.entities,
            "100\nAcDbLine\n10\n{x1:.3}\n20\n{y1:.3}\n30\n0.0\n11\n{x2:.3}\n21\n{y2:.3}\n31\n0.0"
        );
    }

    fn rect(&mut self, layer: &str, x: f64, y: f64, w: f64, h: f64, color: Option<u8>) {
        let hd = self.alloc_h();
        let _ = writeln!(self.entities, "0\nLWPOLYLINE\n5\n{hd:X}\n330\n1F\n100\nAcDbEntity\n8\n{layer}");
        if let Some(c) = color {
            let _ = writeln!(self.entities, "62\n{c}");
        }
        let _ = writeln!(
            self.entities,
            "100\nAcDbPolyline\n90\n4\n70\n1\n10\n{x:.3}\n20\n{y:.3}\n10\n{:.3}\n20\n{y:.3}\n10\n{:.3}\n20\n{:.3}\n10\n{x:.3}\n20\n{:.3}",
            x + w, x + w, y + h, y + h
        );
    }

    fn circle(&mut self, layer: &str, cx: f64, cy: f64, r: f64, color: Option<u8>) {
        let h = self.alloc_h();
        let _ = writeln!(self.entities, "0\nCIRCLE\n5\n{h:X}\n330\n1F\n100\nAcDbEntity\n8\n{layer}");
        if let Some(c) = color {
            let _ = writeln!(self.entities, "62\n{c}");
        }
        let _ = writeln!(
            self.entities,
            "100\nAcDbCircle\n10\n{cx:.3}\n20\n{cy:.3}\n30\n0.0\n40\n{r:.3}"
        );
    }

    /// halign: 0=left, 1=center, 2=right
    fn text(&mut self, layer: &str, x: f64, y: f64, height: f64, txt: &str, halign: u8, rot_deg: f64, color: Option<u8>) {
        let h = self.alloc_h();
        let clean = Self::clean_text(txt);
        let _ = writeln!(self.entities, "0\nTEXT\n5\n{h:X}\n330\n1F\n100\nAcDbEntity\n8\n{layer}");
        if let Some(c) = color {
            let _ = writeln!(self.entities, "62\n{c}");
        }
        let _ = writeln!(
            self.entities,
            "100\nAcDbText\n10\n{x:.3}\n20\n{y:.3}\n30\n0.0\n40\n{height:.2}\n1\n{clean}\n7\nGOST_TEXT"
        );
        if rot_deg.abs() > 0.01 {
            let _ = writeln!(self.entities, "50\n{rot_deg:.1}");
        }
        if halign != 0 {
            let _ = writeln!(self.entities, "72\n{halign}\n11\n{x:.3}\n21\n{y:.3}\n31\n0.0\n100\nAcDbText\n73\n2");
        } else {
            let _ = writeln!(self.entities, "100\nAcDbText");
        }
    }

    /// Рамка ГОСТ 2.301 и основная надпись ГОСТ 2.104 (Форма 1: 185×55 мм) на листе W×H мм.
    fn draw_gost_frame(&mut self, sheet_w: f64, sheet_h: f64, title: &str, doc_code: &str, meta: &ProjectMeta) {
        // Внешний контур листа
        self.rect("FRAME", 0.0, 0.0, sheet_w, sheet_h, Some(8));
        // Внутренняя рамка (20 мм слева, по 5 мм сверху/справа/снизу)
        let ix = 20.0;
        let iy = 5.0;
        let iw = sheet_w - 25.0;
        let ih = sheet_h - 10.0;
        self.rect("FRAME", ix, iy, iw, ih, Some(7));

        // Основная надпись (Форма 1, 185 × 55 мм в правом нижнем углу)
        let tx = ix + iw - 185.0;
        let ty = iy;
        self.rect("TITLEBLOCK", tx, ty, 185.0, 55.0, Some(7));
        // Горизонтальные разделители штампа
        self.line("TITLEBLOCK", tx, ty + 15.0, tx + 185.0, ty + 15.0, None);
        self.line("TITLEBLOCK", tx, ty + 35.0, tx + 185.0, ty + 35.0, None);
        self.line("TITLEBLOCK", tx, ty + 45.0, tx + 65.0, ty + 45.0, None);
        // Вертикальные разделители штампа
        self.line("TITLEBLOCK", tx + 65.0, ty, tx + 65.0, ty + 55.0, None);
        self.line("TITLEBLOCK", tx + 135.0, ty, tx + 135.0, ty + 35.0, None);
        self.line("TITLEBLOCK", tx + 20.0, ty, tx + 20.0, ty + 45.0, None);

        let proj = if meta.project.trim().is_empty() { doc_code } else { meta.project.trim() };
        let author = if meta.author.trim().is_empty() { "ConfRust" } else { meta.author.trim() };
        let cust = if meta.customer.trim().is_empty() { "НКУ / АСУ ТП" } else { meta.customer.trim() };

        let title_h = if title.chars().count() > 22 { 2.5 } else { 3.0 };
        self.text("TEXT", tx + 125.0, ty + 44.0, 4.0, proj, 1, 0.0, None);
        self.text("TEXT", tx + 100.0, ty + 25.0, title_h, title, 1, 0.0, None);
        self.text("TEXT", tx + 100.0, ty + 7.5, 3.0, cust, 1, 0.0, None);
        self.text("TEXT", tx + 160.0, ty + 25.0, 2.8, "Лист 1", 1, 0.0, None);
        self.text("TEXT", tx + 160.0, ty + 7.5, 2.5, &format!("ConfRust v{}", env!("CARGO_PKG_VERSION")), 1, 0.0, None);
        self.text("TEXT", tx + 2.0, ty + 37.0, 2.4, "Разраб.", 0, 0.0, None);
        self.text("TEXT", tx + 22.0, ty + 37.0, 2.5, author, 0, 0.0, None);
        self.text("TEXT", tx + 2.0, ty + 27.0, 2.4, "Пров.", 0, 0.0, None);
        self.text("TEXT", tx + 2.0, ty + 18.0, 2.4, "Н.контр.", 0, 0.0, None);
        self.text("TEXT", tx + 2.0, ty + 6.0, 2.4, "Утв.", 0, 0.0, None);
    }

    fn finish(self) -> String {
        let handseed = format!("{:X}", self.next_handle + 16);
        let layers: &[(&str, &str, u8, &str)] = &[
            ("10", "0", 7, "Continuous"),
            ("30", "FRAME", 7, "Continuous"),
            ("31", "TITLEBLOCK", 7, "Continuous"),
            ("32", "CABINET", 7, "Continuous"),
            ("33", "DIN_RAILS", 8, "Continuous"),
            ("34", "DUCTS", 9, "DASHED"),
            ("35", "DEVICES", 5, "Continuous"),
            ("36", "WIRES_POWER", 1, "Continuous"),
            ("37", "WIRES_N", 5, "Continuous"),
            ("38", "WIRES_PE", 3, "DASHED"),
            ("39", "WIRES_CTRL", 4, "Continuous"),
            ("3A", "SYMBOLS", 7, "Continuous"),
            ("3B", "DIMS", 2, "Continuous"),
            ("3C", "TEXT", 7, "Continuous"),
        ];

        let mut out = String::with_capacity(self.entities.len() + 8192);
        let _ = write!(
            out,
            "0\nSECTION\n2\nHEADER\n\
             9\n$ACADVER\n1\nAC1024\n\
             9\n$DWGCODEPAGE\n3\nANSI_1251\n\
             9\n$INSUNITS\n70\n4\n\
             9\n$MEASUREMENT\n70\n1\n\
             9\n$HANDSEED\n5\n{handseed}\n\
             0\nENDSEC\n\
             0\nSECTION\n2\nCLASSES\n0\nENDSEC\n\
             0\nSECTION\n2\nTABLES\n\
             0\nTABLE\n2\nVPORT\n5\n8\n330\n0\n100\nAcDbSymbolTable\n70\n0\n0\nENDTAB\n\
             0\nTABLE\n2\nLTYPE\n5\n5\n330\n0\n100\nAcDbSymbolTable\n70\n4\n\
             0\nLTYPE\n5\n14\n330\n5\n100\nAcDbSymbolTableRecord\n100\nAcDbLinetypeTableRecord\n2\nByBlock\n70\n0\n3\n\n72\n65\n73\n0\n40\n0.0\n\
             0\nLTYPE\n5\n15\n330\n5\n100\nAcDbSymbolTableRecord\n100\nAcDbLinetypeTableRecord\n2\nByLayer\n70\n0\n3\n\n72\n65\n73\n0\n40\n0.0\n\
             0\nLTYPE\n5\n16\n330\n5\n100\nAcDbSymbolTableRecord\n100\nAcDbLinetypeTableRecord\n2\nContinuous\n70\n0\n3\nSolid line\n72\n65\n73\n0\n40\n0.0\n\
             0\nLTYPE\n5\n17\n330\n5\n100\nAcDbSymbolTableRecord\n100\nAcDbLinetypeTableRecord\n2\nDASHED\n70\n0\n3\nDashed __ __\n72\n65\n73\n2\n40\n6.0\n49\n4.0\n74\n0\n49\n-2.0\n74\n0\n\
             0\nENDTAB\n\
             0\nTABLE\n2\nLAYER\n5\n2\n330\n0\n100\nAcDbSymbolTable\n70\n{}\n",
            layers.len()
        );
        for &(h, name, col, lt) in layers {
            let _ = write!(
                out,
                "0\nLAYER\n5\n{h}\n330\n2\n100\nAcDbSymbolTableRecord\n100\nAcDbLayerTableRecord\n2\n{name}\n70\n0\n62\n{col}\n6\n{lt}\n370\n-3\n390\nF\n"
            );
        }
        let _ = write!(
            out,
            "0\nENDTAB\n\
             0\nTABLE\n2\nSTYLE\n5\n3\n330\n0\n100\nAcDbSymbolTable\n70\n2\n\
             0\nSTYLE\n5\n11\n330\n3\n100\nAcDbSymbolTableRecord\n100\nAcDbTextStyleTableRecord\n2\nStandard\n70\n0\n40\n0.0\n41\n1.0\n50\n0.0\n71\n0\n42\n2.5\n3\ntxt\n4\n\n\
             0\nSTYLE\n5\n12\n330\n3\n100\nAcDbSymbolTableRecord\n100\nAcDbTextStyleTableRecord\n2\nGOST_TEXT\n70\n0\n40\n0.0\n41\n0.85\n50\n0.0\n71\n0\n42\n3.5\n3\narial.ttf\n4\n\n\
             0\nENDTAB\n\
             0\nTABLE\n2\nVIEW\n5\n6\n330\n0\n100\nAcDbSymbolTable\n70\n0\n0\nENDTAB\n\
             0\nTABLE\n2\nUCS\n5\n7\n330\n0\n100\nAcDbSymbolTable\n70\n0\n0\nENDTAB\n\
             0\nTABLE\n2\nAPPID\n5\n9\n330\n0\n100\nAcDbSymbolTable\n70\n1\n\
             0\nAPPID\n5\n13\n330\n9\n100\nAcDbSymbolTableRecord\n100\nAcDbRegAppTableRecord\n2\nACAD\n70\n0\n\
             0\nENDTAB\n\
             0\nTABLE\n2\nDIMSTYLE\n5\nA\n330\n0\n100\nAcDbSymbolTable\n70\n0\n100\nAcDbDimStyleTable\n71\n0\n0\nENDTAB\n\
             0\nTABLE\n2\nBLOCK_RECORD\n5\n1\n330\n0\n100\nAcDbSymbolTable\n70\n2\n\
             0\nBLOCK_RECORD\n5\n1F\n330\n1\n100\nAcDbSymbolTableRecord\n100\nAcDbBlockTableRecord\n2\n*Model_Space\n\
             0\nBLOCK_RECORD\n5\n1B\n330\n1\n100\nAcDbSymbolTableRecord\n100\nAcDbBlockTableRecord\n2\n*Paper_Space\n\
             0\nENDTAB\n\
             0\nENDSEC\n\
             0\nSECTION\n2\nBLOCKS\n\
             0\nBLOCK\n5\n20\n330\n1F\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockBegin\n2\n*Model_Space\n70\n0\n10\n0.0\n20\n0.0\n30\n0.0\n3\n*Model_Space\n1\n\n\
             0\nENDBLK\n5\n21\n330\n1F\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockEnd\n\
             0\nBLOCK\n5\n1C\n330\n1B\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockBegin\n2\n*Paper_Space\n70\n0\n10\n0.0\n20\n0.0\n30\n0.0\n3\n*Paper_Space\n1\n\n\
             0\nENDBLK\n5\n1D\n330\n1B\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockEnd\n\
             0\nENDSEC\n\
             0\nSECTION\n2\nENTITIES\n{}\
             0\nENDSEC\n\
             0\nSECTION\n2\nOBJECTS\n\
             0\nDICTIONARY\n5\nC\n330\n0\n100\nAcDbDictionary\n281\n1\n3\nACAD_GROUP\n350\nD\n3\nACAD_PLOTSTYLENAME\n350\nE\n\
             0\nDICTIONARY\n5\nD\n330\nC\n100\nAcDbDictionary\n281\n1\n\
             0\nACDBDICTIONARYWDFLT\n5\nE\n330\nC\n100\nAcDbDictionary\n281\n1\n3\nNormal\n350\nF\n100\nAcDbDictionaryWithDefault\n340\nF\n\
             0\nACDBPLACEHOLDER\n5\nF\n330\nE\n\
             0\nENDSEC\n0\nEOF\n",
            self.entities
        );
        out
    }
}

/// 1. Экспорт 2D-компоновки шкафа НКУ в AutoCAD R2010 DXF (лист А3 альбомный, масштаб подобран автоматически).
pub fn build_layout_dxf(cat: &Catalog, req: &LayoutReq, meta: &ProjectMeta) -> String {
    let plan = compute_layout_plan(cat, req);
    let mut doc = DxfDoc::new();
    let (sw, sh) = (420.0, 297.0); // А3 альбомный
    let title = format!("Компоновка шкафа {:.0}x{:.0}x{:.0}", plan.cab_h, plan.cab_w, plan.cab_d);
    doc.draw_gost_frame(sw, sh, &title, "НКУ-КМ-01", meta);

    // Рабочая область чертежа (слева от штампа + выше штампа)
    let area_x = 34.0;
    let area_y = 66.0;
    let area_w = 225.0;
    let area_h = 212.0;
    let scale = ((area_w / plan.cab_w).min(area_h / plan.cab_h)).min(0.45);
    let dw = plan.cab_w * scale;
    let dh = plan.cab_h * scale;
    let ox = area_x + (area_w - dw) / 2.0;
    let oy = area_y + (area_h - dh) / 2.0;

    // Заголовок и ТТ справа
    doc.text("TEXT", 272.0, 278.0, 4.0, "ТЕХНИЧЕСКИЕ ДАННЫЕ ШКАФА", 0, 0.0, None);
    let notes = [
        format!("1. Габариты корпуса: В{:.0} x Ш{:.0} x Г{:.0} мм ({})", plan.cab_h, plan.cab_w, plan.cab_d, req.ip),
        format!("2. DIN-реек TH35: {} шт., заполнение: {:.1}%", plan.rails.len(), plan.rail_fill_pct),
        format!("3. Аппаратов на панели: {} шт.", plan.devices_count),
        format!("4. Тепловыделение: {:.1} Вт (отвод: {:.1} Вт)", plan.total_heat_w, plan.nat_cooling_w),
        if plan.needs_fan {
            "5. Охлаждение: ТРЕБУЕТСЯ фильтр-вентилятор + термостат!".into()
        } else {
            "5. Охлаждение: естественная конвекция (норма).".into()
        },
        format!("6. Масштаб чертежа: 1:{:.1}", 1.0 / scale),
    ];
    for (i, line) in notes.iter().enumerate() {
        doc.text("TEXT", 272.0, 266.0 - (i as f64) * 7.0, 2.7, line, 0, 0.0, None);
    }

    // Габарит корпуса и монтажная панель
    doc.rect("CABINET", ox, oy, dw, dh, Some(7));
    let px = ox + 24.0 * scale;
    let py = oy + 24.0 * scale;
    let pw = (plan.cab_w - 48.0) * scale;
    let ph = (plan.cab_h - 48.0) * scale;
    doc.rect("CABINET", px, py, pw, ph, Some(8));

    // Размерные линии (Ш сверху, В слева)
    doc.line("DIMS", ox, oy + dh + 8.0, ox + dw, oy + dh + 8.0, Some(2));
    doc.line("DIMS", ox, oy + dh + 2.0, ox, oy + dh + 11.0, Some(2));
    doc.line("DIMS", ox + dw, oy + dh + 2.0, ox + dw, oy + dh + 11.0, Some(2));
    doc.text("DIMS", ox + dw / 2.0, oy + dh + 10.5, 3.2, &format!("Ш {:.0} мм", plan.cab_w), 1, 0.0, Some(2));

    doc.line("DIMS", ox - 8.0, oy, ox - 8.0, oy + dh, Some(2));
    doc.line("DIMS", ox - 11.0, oy, ox - 2.0, oy, Some(2));
    doc.line("DIMS", ox - 11.0, oy + dh, ox - 2.0, oy + dh, Some(2));
    doc.text("DIMS", ox - 11.5, oy + dh / 2.0, 3.2, &format!("В {:.0} мм", plan.cab_h), 1, 90.0, Some(2));

    // Боковые перфокороба
    let duct_w = if req.add_ducts { 28.0 * scale } else { 0.0 };
    if req.add_ducts {
        doc.rect("DUCTS", px + 4.0 * scale, py + 8.0 * scale, duct_w, ph - 16.0 * scale, Some(9));
        doc.rect("DUCTS", px + pw - duct_w - 4.0 * scale, py + 8.0 * scale, duct_w, ph - 16.0 * scale, Some(9));
    }

    let inner_x = px + duct_w + 10.0 * scale;
    let inner_w = pw - duct_w * 2.0 - 20.0 * scale;
    let rows_n = plan.rails.len().max(1) as f64;
    let term_zone = if req.add_terminals { 76.0 * scale } else { 16.0 * scale };
    let avail_h = (ph - term_zone - 24.0 * scale).max(60.0 * scale);
    let step_y = avail_h / rows_n;

    for (ri, rail) in plan.rails.iter().enumerate() {
        // В DXF ось Y направлена вверх, поэтому 0-я рейка сверху!
        let cy = py + ph - 18.0 * scale - (ri as f64 + 0.5) * step_y;
        if req.add_ducts && ri > 0 {
            let dy = cy + step_y * 0.5 - 12.0 * scale;
            doc.rect("DUCTS", inner_x, dy, inner_w, 24.0 * scale, Some(9));
        }
        // DIN-рейка TH35
        doc.rect("DIN_RAILS", inner_x, cy - 17.5 * scale, inner_w, 35.0 * scale, Some(8));

        let mut x = inner_x + 8.0 * scale;
        for b in rail {
            let bw = b.width_mm * scale;
            let bh = b.height_mm * scale;
            let by = cy - bh / 2.0;
            let aci = match b.prefix {
                "QF" => 5,
                "QFD" => 30,
                "UZ" => 6,
                "G" => 2,
                "A" => 3,
                "U" => 4,
                "K" | "KV" => 1,
                _ => 5,
            };
            doc.rect("DEVICES", x, by, bw, bh, Some(aci));
            let th = (bw * 0.28).clamp(1.6, 2.8);
            doc.text("TEXT", x + bw / 2.0, cy + 1.5, th, &b.tag, 1, 0.0, Some(7));
            if bw >= 9.0 {
                doc.text("TEXT", x + bw / 2.0, cy - 2.6, (th * 0.78).max(1.4), &b.short, 1, 0.0, Some(8));
            }
            x += bw + 5.0 * scale;
        }
    }

    if req.add_terminals {
        let ty = py + 24.0 * scale;
        doc.rect("DIN_RAILS", inner_x, ty, inner_w, 32.0 * scale, Some(8));
        doc.text("TEXT", inner_x + inner_w / 2.0, ty + 16.0 * scale, 2.6, "Клеммный ряд XT1 (DIN TH35)", 1, 0.0, Some(7));
    }

    doc.finish()
}

/// 2. Экспорт однолинейной схемы ГОСТ 2.702 в AutoCAD R2010 DXF (лист А3 альбомный).
pub fn build_sld_dxf(cat: &Catalog, req: &SldReq, meta: &ProjectMeta) -> String {
    let sld = calc_sld(cat, req);
    let mut doc = DxfDoc::new();
    let (sw, sh) = (420.0, 297.0);
    doc.draw_gost_frame(sw, sh, &format!("Схема однолинейная {}", sld.title), "Э3-01", meta);

    let cx = 210.0;
    let top_y = 278.0;
    let bus_y = 212.0;

    // Шапка параметров ввода
    doc.text(
        "TEXT",
        28.0,
        283.0,
        3.5,
        &format!(
            "Ввод: {} ({}) | Кабель: {} | Pуст={:.1} кВт | Pр={:.1} кВт | Iр={:.1} А",
            if sld.supply == "1P230" { "1~ 230В 50Гц" } else { "3~ 400В 50Гц" },
            sld.earthing,
            sld.incomer_cable,
            sld.p_inst_kw,
            sld.p_calc_kw,
            sld.i_calc_a
        ),
        0,
        0.0,
        None,
    );

    // Вводная линия и УГО вводного автомата QF1/QS1
    doc.circle("WIRES_POWER", cx, top_y, 1.2, Some(1));
    doc.line("WIRES_POWER", cx, top_y, cx, 260.0, Some(1));
    // УГО выключателя
    doc.line("SYMBOLS", cx - 2.0, 262.0, cx + 2.0, 258.0, Some(7));
    doc.line("SYMBOLS", cx - 2.0, 258.0, cx + 2.0, 262.0, Some(7));
    doc.line("SYMBOLS", cx, 260.0, cx - 5.0, 245.0, Some(7));
    doc.circle("SYMBOLS", cx, 244.0, 0.9, Some(7));
    doc.line("WIRES_POWER", cx, 244.0, cx, bus_y, Some(1));
    doc.text("TEXT", cx + 6.0, 256.0, 3.2, &sld.incomer.tag, 0, 0.0, Some(1));
    doc.text(
        "TEXT",
        cx + 6.0,
        249.0,
        2.5,
        &format!("{}P {}{:.0}А ({})", sld.incomer.poles, sld.incomer.curve, sld.incomer.cur_a, sld.incomer.sku),
        0,
        0.0,
        None,
    );

    if sld.has_meter {
        doc.line("WIRES_CTRL", cx - 32.0, 232.0, cx, 232.0, Some(4));
        doc.rect("SYMBOLS", cx - 50.0, 226.0, 18.0, 12.0, Some(7));
        doc.text("TEXT", cx - 41.0, 232.0, 3.0, "WH", 1, 0.0, None);
    }
    if sld.has_spd {
        doc.line("WIRES_POWER", cx, 230.0, cx + 30.0, 230.0, Some(1));
        doc.rect("SYMBOLS", cx + 30.0, 224.0, 16.0, 12.0, Some(2));
        doc.text("TEXT", cx + 38.0, 230.0, 3.0, "FV", 1, 0.0, None);
        doc.line("WIRES_PE", cx + 38.0, 224.0, cx + 38.0, 217.0, Some(3));
        doc.line("WIRES_PE", cx + 34.0, 217.0, cx + 42.0, 217.0, Some(3));
        doc.line("WIRES_PE", cx + 35.5, 215.5, cx + 40.5, 215.5, Some(3));
    }

    // Главная шина L1-L3, N, PE
    let n = sld.feeders.len().max(1).min(12);
    let col_w = (364.0 / (n as f64)).min(44.0);
    let total_w = col_w * (n as f64);
    let bus_l = (cx - total_w / 2.0 - 8.0).max(32.0);
    let bus_r = (cx + total_w / 2.0 + 8.0).min(406.0);
    doc.line("WIRES_POWER", bus_l, bus_y, bus_r, bus_y, Some(1));
    doc.line("WIRES_POWER", bus_l, bus_y + 0.6, bus_r, bus_y + 0.6, Some(1));
    doc.text("TEXT", bus_l - 2.0, bus_y, 2.5, "L1-L3", 2, 0.0, Some(1));
    doc.line("WIRES_N", bus_l, bus_y - 5.0, bus_r, bus_y - 5.0, Some(5));
    doc.text("TEXT", bus_l - 2.0, bus_y - 5.0, 2.4, "N", 2, 0.0, Some(5));
    doc.line("WIRES_PE", bus_l, bus_y - 10.0, bus_r, bus_y - 10.0, Some(3));
    doc.text("TEXT", bus_l - 2.0, bus_y - 10.0, 2.4, "PE", 2, 0.0, Some(3));

    // Фидеры и табличная сетка нагрузок снизу (y = 66..148)
    let start_x = cx - total_w / 2.0 + col_w / 2.0;
    let tbl_top = 152.0;
    let tbl_bot = 68.0;
    let row_ys = [152.0, 141.0, 128.0, 114.0, 99.0, 84.0, 68.0];
    // Подписи строк таблицы слева
    if bus_l >= 32.0 {
        let lbls = ["Группа", "Аппарат", "Номинал", "Фаза/P,кВт", "Кабель", "Нагрузка"];
        for (i, lb) in lbls.iter().enumerate() {
            let ym = (row_ys[i] + row_ys[i + 1]) / 2.0;
            doc.text("TEXT", 22.0, ym, 2.1, lb, 0, 0.0, Some(8));
        }
    }
    for (idx, f) in sld.feeders.iter().take(n).enumerate() {
        let fx = start_x + (idx as f64) * col_w;
        doc.circle("WIRES_POWER", fx, bus_y, 1.0, Some(1));
        doc.line("WIRES_POWER", fx, bus_y, fx, 188.0, Some(1));

        // УГО фидера
        if matches!(f.kind.as_str(), "vfd" | "psu" | "plc") {
            doc.rect("SYMBOLS", fx - 6.0, 174.0, 12.0, 14.0, Some(6));
            let sym = if f.kind == "vfd" { "ПЧ" } else if f.kind == "psu" { "~ / =" } else { "ПЛК" };
            doc.text("TEXT", fx, 181.0, 2.6, sym, 1, 0.0, None);
        } else {
            doc.line("SYMBOLS", fx, 188.0, fx - 4.0, 175.0, Some(7));
            doc.circle("SYMBOLS", fx, 174.0, 0.8, Some(7));
            if f.kind == "rcd" {
                doc.circle("SYMBOLS", fx, 169.0, 2.6, Some(30));
            }
        }
        doc.line("WIRES_POWER", fx, 174.0, fx, tbl_top, Some(1));
        let tag_dx = if matches!(f.kind.as_str(), "vfd" | "psu" | "plc") { 7.6 } else { 4.5 };
        doc.text("TEXT", fx + tag_dx, 182.0, 2.5, &f.tag, 0, 0.0, None);

        // Колонка таблицы фидера
        let xl = fx - col_w / 2.0;
        doc.rect("TITLEBLOCK", xl, tbl_bot, col_w, tbl_top - tbl_bot, Some(8));
        for &ry in &row_ys[1..row_ys.len() - 1] {
            doc.line("TITLEBLOCK", xl, ry, xl + col_w, ry, Some(8));
        }
        let nom = if let Some(lk) = f.leak_ma {
            format!("{}P {}{:.0}A {}мА", f.poles, f.curve, f.cur_a, lk)
        } else {
            format!("{}P {}{:.0}A", f.poles, f.curve, f.cur_a)
        };
        let cells = [
            format!("Гр.{}", idx + 1),
            f.tag.clone(),
            nom,
            format!("{} / {:.1}кВт", f.phase, f.kw),
            f.cable.clone(),
            f.role.chars().take(14).collect::<String>(),
        ];
        for (ri, val) in cells.iter().enumerate() {
            let ym = (row_ys[ri] + row_ys[ri + 1]) / 2.0;
            doc.text("TEXT", fx, ym, 2.0, val, 1, 0.0, None);
        }
    }

    // Примечания ГОСТ внизу слева
    doc.text(
        "TEXT",
        26.0,
        52.0,
        2.5,
        &format!(
            "Распределение фаз: L1={:.1} кВт, L2={:.1} кВт, L3={:.1} кВт (перекос {:.1}%)",
            sld.phase_l1_kw, sld.phase_l2_kw, sld.phase_l3_kw, sld.imbalance_pct
        ),
        0,
        0.0,
        None,
    );
    doc.text("TEXT", 26.0, 44.0, 2.4, "Примечание: Монтаж выполнить по ПУЭ-7, ГОСТ Р 50571 и ГОСТ 2.702.", 0, 0.0, None);

    doc.finish()
}

/// 3. Экспорт клеммной рейки DIN TH35 в AutoCAD R2010 DXF (лист А4 альбомный).
pub fn build_terminals_dxf(cat: &Catalog, req: &TerminalsReq, meta: &ProjectMeta) -> String {
    let resp = calc_terminals(cat, req);
    let mut doc = DxfDoc::new();
    let (sw, sh) = (297.0, 210.0); // А4 альбомный
    doc.draw_gost_frame(
        sw,
        sh,
        &format!("Клеммник DIN XT ({} бл., {:.1} мм)", resp.total_blocks, resp.total_width_mm),
        "XT1-01",
        meta,
    );

    let rail_x = 34.0;
    let rail_w = 248.0;
    let rail_y = 122.0;
    // DIN-рейка TH35
    doc.rect("DIN_RAILS", rail_x, rail_y, rail_w, 16.0, Some(8));
    // Размерная линия сверху
    doc.line("DIMS", rail_x, 178.0, rail_x + rail_w, 178.0, Some(2));
    doc.line("DIMS", rail_x, 174.0, rail_x, 182.0, Some(2));
    doc.line("DIMS", rail_x + rail_w, 174.0, rail_x + rail_w, 182.0, Some(2));
    doc.text(
        "DIMS",
        rail_x + rail_w / 2.0,
        182.0,
        3.4,
        &format!("L = {:.1} мм (DIN-реек TH35: {})", resp.total_width_mm, resp.rails_needed),
        1,
        0.0,
        Some(2),
    );

    // Отрисовка клемм из первого комплекта (с разбивкой по группам)
    let mut x = rail_x + 8.0;
    // Левый стопор
    doc.rect("DEVICES", x, rail_y - 10.0, 5.0, 36.0, Some(7));
    x += 6.5;

    let mut row_toggle = 0usize;
    if let Some(kit) = resp.kits.first() {
        let block_rows: Vec<_> = kit
            .bom
            .iter()
            .filter(|r| !r.role.contains("крышк") && !r.role.contains("стопор") && !r.role.contains("Перемыч") && !r.role.contains("Маркир"))
            .collect();
        let total_show: u32 = block_rows.iter().map(|r| r.q.min(12)).sum::<u32>().max(1);
        let bw = ((rail_w - 30.0) / (total_show as f64)).clamp(2.8, 7.5);
        for r in block_rows {
            let cnt = r.q.min(12);
            let aci = if r.role.contains("PE") || r.n.contains("PE") {
                3
            } else if r.role.contains("0 В") || r.role.contains("Нейтраль") || r.n.contains("синяя") {
                5
            } else if r.role.contains("предохр") {
                2
            } else if r.role.contains("размык") {
                4
            } else {
                7
            };
            let g0 = x;
            for _ in 0..cnt {
                if x + bw > rail_x + rail_w - 14.0 {
                    break;
                }
                doc.rect("DEVICES", x, rail_y - 12.0, bw - 0.3, 40.0, Some(aci));
                x += bw;
            }
            let mid = (g0 + x) / 2.0;
            let ly = if row_toggle % 2 == 0 { 164.0 } else { 156.0 };
            row_toggle += 1;
            doc.line("DIMS", mid, rail_y + 28.0, mid, ly - 1.5, Some(8));
            doc.text("TEXT", mid, ly, 2.3, &format!("{} x{}", r.s, r.q), 1, 0.0, Some(aci));
            x += 1.5;
        }
    }
    // Правый стопор
    let rx = x.min(rail_x + rail_w - 12.0);
    doc.rect("DEVICES", rx, rail_y - 10.0, 5.0, 36.0, Some(7));

    // Сводка внизу слева (над штампом)
    doc.text(
        "TEXT",
        26.0,
        92.0,
        2.8,
        &format!(
            "Итого блоков: {} | Крышек: {} | Стопоров: {} | Перемычек: {} | Предохр. 5x20: {}",
            resp.total_blocks,
            resp.end_plates,
            resp.end_stops,
            resp.jumpers_10 + resp.jumpers_2,
            resp.fuses_5x20
        ),
        0,
        0.0,
        None,
    );
    if let Some(k) = resp.kits.first() {
        doc.text("TEXT", 26.0, 84.0, 2.6, &format!("Базовый комплект: {} ({})", k.title, k.sub), 0, 0.0, None);
    }

    doc.finish()
}

/// 4. Экспорт фасада двери шкафа НКУ с вырезами (HMI, приборы, кнопки Ø22.5, вентиляция) в AutoCAD R2010 DXF (А3).
pub fn build_door_dxf(cat: &Catalog, req: &LayoutReq, meta: &ProjectMeta) -> String {
    let plan = compute_layout_plan(cat, req);
    let cutouts = compute_door_cutouts(cat, req, plan.cab_w, plan.cab_h, plan.needs_fan);
    let mut doc = DxfDoc::new();
    let (sw, sh) = (420.0, 297.0);
    let title = format!("Фасад двери {:.0}x{:.0} ({} выр.)", plan.cab_h, plan.cab_w, cutouts.len());
    doc.draw_gost_frame(sw, sh, &title, "НКУ-ФД-01", meta);

    let area_x = 34.0;
    let area_y = 66.0;
    let area_w = 225.0;
    let area_h = 212.0;
    let scale = ((area_w / plan.cab_w).min(area_h / plan.cab_h)).min(0.45);
    let dw = plan.cab_w * scale;
    let dh = plan.cab_h * scale;
    let ox = area_x + (area_w - dw) / 2.0;
    let oy = area_y + (area_h - dh) / 2.0;

    // Габариты корпуса и полотна двери
    doc.rect("CABINET", ox, oy, dw, dh, Some(7));
    doc.rect("CABINET", ox + 14.0 * scale, oy + 14.0 * scale, dw - 28.0 * scale, dh - 28.0 * scale, Some(8));
    // Замок справа
    doc.rect("DEVICES", ox + dw - 34.0 * scale, oy + dh * 0.52 - 29.0 * scale, 16.0 * scale, 58.0 * scale, Some(7));

    // Размерные линии
    doc.line("DIMS", ox, oy + dh + 8.0, ox + dw, oy + dh + 8.0, Some(2));
    doc.text("DIMS", ox + dw / 2.0, oy + dh + 10.5, 3.2, &format!("Ш {:.0} мм", plan.cab_w), 1, 0.0, Some(2));
    doc.line("DIMS", ox - 8.0, oy, ox - 8.0, oy + dh, Some(2));
    doc.text("DIMS", ox - 11.5, oy + dh / 2.0, 3.2, &format!("В {:.0} мм", plan.cab_h), 1, 90.0, Some(2));

    // Таблица вырезов справа
    doc.text("TEXT", 272.0, 278.0, 3.8, "ТАБЛИЦА ВЫРЕЗОВ ДВЕРИ", 0, 0.0, None);
    for (i, c) in cutouts.iter().enumerate() {
        let cx = ox + c.cx_mm * scale;
        let cy = oy + (plan.cab_h - c.cy_mm) * scale; // Y вверх в DXF
        if c.shape == "circle" {
            let r = (c.w_mm / 2.0) * scale;
            doc.circle("DEVICES", cx, cy, r.max(2.0), Some(3));
            doc.text("TEXT", cx, cy + r + 3.0, 2.2, &c.tag, 1, 0.0, Some(7));
        } else {
            let cw = c.w_mm * scale;
            let ch = c.h_mm * scale;
            doc.rect("DEVICES", cx - cw / 2.0, cy - ch / 2.0, cw, ch, Some(5));
            doc.text("TEXT", cx, cy + 2.0, 2.5, &c.tag, 1, 0.0, Some(7));
            doc.text("TEXT", cx, cy - 2.5, 2.0, &format!("{:.0}x{:.0}", c.w_mm, c.h_mm), 1, 0.0, Some(8));
        }
        if i < 16 {
            let dim_s = if c.shape == "circle" { format!("Ø{:.1} мм", c.w_mm) } else { format!("{:.0}x{:.0} мм", c.w_mm, c.h_mm) };
            doc.text(
                "TEXT",
                272.0,
                266.0 - (i as f64) * 6.5,
                2.4,
                &format!("{}. {} ({}) — X={:.0}, Y={:.0}", i + 1, c.tag, dim_s, c.cx_mm, c.cy_mm),
                0,
                0.0,
                None,
            );
        }
    }

    doc.finish()
}

/// 5. Экспорт однолинейной схемы АВР (ГОСТ 2.702) в AutoCAD R2010 DXF (А3).
pub fn build_avr_dxf(cat: &Catalog, req: &AvrReq, meta: &ProjectMeta) -> String {
    let resp = calc_avr(cat, req);
    let mut doc = DxfDoc::new();
    let (sw, sh) = (420.0, 297.0);
    let title = format!("Схема АВР {} {:.0}А", resp.poles, resp.current_a);
    doc.draw_gost_frame(sw, sh, &title, "АВР-Э3-01", meta);

    let x1 = 125.0;
    let x2 = 295.0;
    let xm = 210.0;
    let is_sec = resp.scheme == "2to2";
    let is_gen = resp.scheme == "grid_gen";
    let sw_pfx = match resp.arch_used.as_str() {
        "contactor" => "KM",
        "ats" => "QS",
        _ => "QF-M",
    };

    doc.text("TEXT", 28.0, 280.0, 3.6, &format!("{} · ~400 В {} · Iн={:.0} А (до {:.1} кВт)", resp.scheme_title, resp.poles, resp.current_a, resp.p_max_kw), 0, 0.0, None);

    // Источники
    doc.rect("DEVICES", x1 - 36.0, 252.0, 72.0, 14.0, Some(5));
    doc.text("TEXT", x1, 259.0, 2.8, "ВВОД 1 (Основной)", 1, 0.0, Some(7));
    doc.rect("DEVICES", x2 - 36.0, 252.0, 72.0, 14.0, Some(if is_gen { 2 } else { 5 }));
    doc.text("TEXT", x2, 259.0, 2.8, if is_gen { "ДГУ ~400В (Резерв)" } else { "ВВОД 2 (Резерв)" }, 1, 0.0, Some(7));

    // Две силовые ветви: QF1/QF2 + KV1/KV2 + KM1/KM2
    for (idx, &x) in [x1, x2].iter().enumerate() {
        let n = idx + 1;
        doc.line("WIRES_POWER", x, 252.0, x, 232.0, Some(1));
        // УГО QF
        doc.line("DEVICES", x, 232.0, x - 6.0, 214.0, Some(7));
        doc.line("DEVICES", x - 2.0, 230.0, x + 2.0, 234.0, Some(7));
        doc.line("DEVICES", x - 2.0, 234.0, x + 2.0, 230.0, Some(7));
        doc.text("TEXT", x + 8.0, 224.0, 2.8, &format!("QF{n} {} {:.0}А", resp.poles, resp.current_a), 0, 0.0, None);
        doc.line("WIRES_POWER", x, 214.0, x, 186.0, Some(1));

        // РКФ KV1 / KV2
        let kx = if idx == 0 { x - 52.0 } else { x + 22.0 };
        let tx = if idx == 0 { kx + 30.0 } else { kx };
        doc.line("WIRES_CTRL", x, 200.0, tx, 200.0, Some(4));
        doc.rect("DEVICES", kx, 193.0, 30.0, 14.0, Some(4));
        doc.text("TEXT", kx + 15.0, 200.0, 2.5, &format!("KV{n} РКФ"), 1, 0.0, None);

        // Коммутатор KM / QS / QF-M
        doc.rect("DEVICES", x - 11.0, 162.0, 22.0, 24.0, Some(5));
        doc.line("DEVICES", x, 184.0, x - 5.0, 165.0, Some(5));
        doc.text("TEXT", x + 14.0, 180.5, 2.7, &format!("{sw_pfx}{n} {:.0}А", resp.current_a), 0, 0.0, None);
        doc.line("WIRES_POWER", x, 162.0, x, 128.0, Some(1));
    }

    // Механическая блокировка (разрыв на значке M, чтобы линия не пересекала букву)
    doc.line("WIRES_CTRL", x1 + 11.0, 174.0, xm - 8.0, 174.0, Some(1));
    doc.line("WIRES_CTRL", xm + 8.0, 174.0, x2 - 11.0, 174.0, Some(1));
    doc.rect("DEVICES", xm - 8.0, 168.0, 16.0, 12.0, Some(1));
    doc.text("TEXT", xm, 174.0, 2.6, "M", 1, 0.0, Some(1));
    doc.text("TEXT", xm, 183.5, 2.2, "Мех. блокировка", 1, 0.0, Some(1));

    // Контроллер АВР A1
    doc.rect("DEVICES", xm - 34.0, 210.0, 68.0, 24.0, Some(3));
    doc.text("TEXT", xm, 225.0, 2.8, "A1 Контроллер АВР", 1, 0.0, Some(3));
    doc.text("TEXT", xm, 217.0, 2.2, if req.ctrl == "plc" { "ОВЕН ПР200" } else { "РКФ + Реле" }, 1, 0.0, None);
    if req.ups_ctrl {
        doc.rect("DEVICES", xm - 34.0, 142.0, 68.0, 14.0, Some(4));
        doc.text("TEXT", xm, 149.0, 2.3, "UZ1 ИБП СКАТ-2400 DIN", 1, 0.0, None);
    }

    // Шины нагрузки
    if is_sec {
        doc.line("BUSBARS", 68.0, 128.0, 182.0, 128.0, Some(1));
        doc.line("BUSBARS", 238.0, 128.0, 352.0, 128.0, Some(1));
        doc.rect("DEVICES", 188.0, 120.0, 44.0, 16.0, Some(5));
        doc.line("WIRES_POWER", 182.0, 128.0, 188.0, 128.0, Some(1));
        doc.line("WIRES_POWER", 232.0, 128.0, 238.0, 128.0, Some(1));
        doc.text("TEXT", xm, 128.0, 2.6, &format!("{sw_pfx}3 Секц."), 1, 0.0, None);
        doc.text("TEXT", 72.0, 133.0, 2.6, "СЕКЦИЯ 1", 0, 0.0, None);
        doc.text("TEXT", 348.0, 133.0, 2.6, "СЕКЦИЯ 2", 2, 0.0, None);
    } else {
        doc.line("BUSBARS", 75.0, 128.0, 345.0, 128.0, Some(1));
        doc.text("TEXT", 78.0, 133.0, 2.6, "СБОРНАЯ ШИНА НАГРУЗКИ (L1, L2, L3, N, PE)", 0, 0.0, None);
    }
    for (i, &fx) in [95.0, 150.0, 270.0, 325.0].iter().enumerate() {
        doc.line("WIRES_POWER", fx, 128.0, fx, 98.0, Some(7));
        doc.text("TEXT", fx, 92.0, 2.4, &format!("Гр. {}", i + 1), 1, 0.0, None);
    }

    doc.text("TEXT", 28.0, 74.0, 2.5, &format!("Ввод / шины: {} | Время переключения: ~{} мс", resp.incomer_bus, resp.switch_time_ms), 0, 0.0, None);
    doc.finish()
}

/// 6. Экспорт чертежа контура заземления и молниезащиты (ПУЭ-7 / СО 153-34.21.122) в AutoCAD R2010 DXF (А3).
pub fn build_grounding_dxf(cat: &Catalog, req: &GroundingReq, meta: &ProjectMeta) -> String {
    let resp = calc_grounding(cat, req);
    let mut doc = DxfDoc::new();
    let (sw, sh) = (420.0, 297.0);
    let n = if req.layout == "deep" { 1 } else { req.rod_count.clamp(1, 20) };
    let lv = req.rod_len_m.clamp(1.5, 30.0);
    let a = req.spacing_m.clamp(2.0, 15.0);
    let t0 = req.depth_m.clamp(0.5, 1.5);
    let title = format!("Контур заземления R={:.2} Ом", resp.r_total);
    doc.draw_gost_frame(sw, sh, &title, "ЭГ-01", meta);

    doc.text(
        "TEXT", 28.0, 280.0, 3.6,
        &format!("Контур заземления ПУЭ-7 · RΣ = {:.2} Ом (норма ≤ {:.1} Ом · {})", resp.r_total, resp.target_r, if resp.pass { "OK" } else { "ПРЕВЫШЕНИЕ" }),
        0, 0.0, None,
    );
    doc.text(
        "TEXT", 28.0, 272.0, 2.5,
        &format!("Грунт ρ={:.0} Ом·м · kс,в={:.1} · Штыри: {n}×{lv:.1} м (D{:.0} мм) · Шаг a={a:.1} м · Полоса 40×4 L={:.1} м", req.rho, resp.kc_v, req.rod_dia_mm, resp.strip_len_m),
        0, 0.0, None,
    );

    // Левая зона (x: 28..210, y: 78..258): План контура
    doc.rect("FRAME", 28.0, 78.0, 182.0, 180.0, Some(8));
    doc.text("TEXT", 34.0, 250.0, 3.0, "1. План контура заземления", 0, 0.0, None);
    // Ввод в здание / ГЗШ
    doc.rect("DEVICES", 82.0, 224.0, 74.0, 16.0, Some(5));
    doc.text("TEXT", 119.0, 232.0, 2.6, "Ввод в ВРУ / ГЗШ", 1, 0.0, Some(7));
    doc.line("BUSBARS", 119.0, 224.0, 119.0, 196.0, Some(1));

    let pts: Vec<(f64, f64)> = if req.layout == "deep" || n <= 1 {
        vec![(119.0, 152.0)]
    } else if req.layout == "triangle" && n == 3 {
        vec![(119.0, 196.0), (68.0, 122.0), (170.0, 122.0)]
    } else if req.layout == "triangle" && n >= 4 {
        (0..n.min(12))
            .map(|i| {
                let ang = std::f64::consts::FRAC_PI_2 + 2.0 * std::f64::consts::PI * (i as f64) / (n.min(12) as f64);
                (119.0 + 56.0 * ang.cos(), 154.0 + 42.0 * ang.sin())
            })
            .collect()
    } else {
        let cnt = n.min(8);
        (0..cnt)
            .map(|i| {
                let t = if cnt <= 1 { 0.5 } else { (i as f64) / ((cnt - 1) as f64) };
                (44.0 + t * 150.0, 156.0)
            })
            .collect()
    };

    if pts.len() >= 2 {
        for i in 0..(pts.len() - 1) {
            doc.line("BUSBARS", pts[i].0, pts[i].1, pts[i + 1].0, pts[i + 1].1, Some(1));
        }
        if req.layout == "triangle" && pts.len() >= 3 {
            let last = pts[pts.len() - 1];
            doc.line("BUSBARS", last.0, last.1, pts[0].0, pts[0].1, Some(1));
        }
        doc.line("BUSBARS", 119.0, 196.0, pts[0].0, pts[0].1, Some(1));
    } else if let Some(p0) = pts.first() {
        doc.line("BUSBARS", 119.0, 196.0, p0.0, p0.1, Some(1));
    }
    for (idx, &(px, py)) in pts.iter().enumerate() {
        doc.circle("DEVICES", px, py, 5.5, Some(5));
        doc.circle("DEVICES", px, py, 1.8, Some(1));
        let (lx, ly) = if req.layout == "triangle" && pts.len() >= 4 {
            if idx == 0 {
                (px + 10.5, py + 2.5)
            } else {
                let dx = px - 119.0;
                let dy = py - 154.0;
                let mag = (dx * dx + dy * dy).sqrt().max(1.0);
                (px + dx / mag * 11.5, py + dy / mag * 11.5)
            }
        } else {
            (px, py - 10.5)
        };
        doc.text("TEXT", lx, ly, 2.4, &format!("E{}", idx + 1), 1, 0.0, Some(7));
    }
    doc.text("TEXT", 119.0, 86.0, 2.4, &format!("Полоса 40×4 оцинк./омедн. · Шаг a={a:.1} м"), 1, 0.0, None);

    // Правая зона (x: 222..408, y: 78..258): Разрез в грунте + молниеприёмник
    doc.rect("FRAME", 222.0, 78.0, 186.0, 180.0, Some(8));
    doc.text("TEXT", 228.0, 250.0, 3.0, "2. Разрез заглубления электродов", 0, 0.0, None);
    let gy = if req.add_lps { 180.0 } else { 216.0 };
    doc.line("DIMENSIONS", 232.0, gy, 398.0, gy, Some(3));
    doc.text("TEXT", 234.0, gy + 3.5, 2.4, "Ур. земли 0.000", 0, 0.0, Some(3));

    let sy = gy - 16.0;
    let by = (gy - 86.0).max(96.0);
    let vis_n = n.min(4).max(1);
    if vis_n >= 2 {
        doc.line("BUSBARS", 256.0, sy, 368.0, sy, Some(1));
    }
    for i in 0..vis_n {
        let rx = if vis_n == 1 { 312.0 } else { 256.0 + (i as f64) * 112.0 / ((vis_n - 1) as f64) };
        doc.line("DEVICES", rx, sy, rx, by, Some(5));
        doc.rect("DEVICES", rx - 3.0, sy - 3.0, 6.0, 6.0, Some(7));
    }
    // Размер заглубления справа
    doc.line("DIMENSIONS", 386.0, gy, 386.0, by, Some(7));
    doc.line("DIMENSIONS", 383.0, gy, 389.0, gy, Some(7));
    doc.line("DIMENSIONS", 383.0, by, 389.0, by, Some(7));
    doc.text("TEXT", 382.0, (gy + by) * 0.5, 2.4, &format!("-{:.1} м", t0 + lv), 2, 0.0, Some(7));
    doc.text("TEXT", 234.0, sy - 6.0, 2.2, &format!("t0=-{t0:.1} м"), 0, 0.0, None);

    if req.add_lps {
        let mx = 312.0;
        let top_y = 236.0;
        doc.line("DEVICES", mx, gy, mx, top_y, Some(5));
        doc.line("WIRES_CTRL", mx, top_y, mx - 52.0, gy, Some(4));
        doc.line("WIRES_CTRL", mx, top_y, mx + 52.0, gy, Some(4));
        doc.text("TEXT", mx, top_y + 4.0, 2.3, &format!("Молниеприемник h={:.1}м (rx={:.1}м)", req.lps_mast_h_m, resp.lps_rx_m), 1, 0.0, Some(5));
    }

    doc.text("TEXT", 315.0, 86.0, 2.3, &format!("Штыри ZANDZ D14×1.5 м: {} секций (Cu ≥ 250 мкм)", resp.rod_sections_15m), 1, 0.0, None);
    doc.finish()
}
