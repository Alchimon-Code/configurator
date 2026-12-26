use crate::catalog::Catalog;
use crate::models::ProjectMeta;
use crate::wizards::avr::{calc_avr, AvrReq};
use crate::wizards::dev_cad::{trunc_chars, VisualKind};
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

    fn arc(&mut self, layer: &str, cx: f64, cy: f64, r: f64, start_deg: f64, end_deg: f64, color: Option<u8>) {
        let h = self.alloc_h();
        let _ = writeln!(self.entities, "0\nARC\n5\n{h:X}\n330\n1F\n100\nAcDbEntity\n8\n{layer}");
        if let Some(c) = color {
            let _ = writeln!(self.entities, "62\n{c}");
        }
        let _ = writeln!(
            self.entities,
            "100\nAcDbCircle\n10\n{cx:.3}\n20\n{cy:.3}\n30\n0.0\n40\n{r:.3}\n100\nAcDbArc\n50\n{start_deg:.1}\n51\n{end_deg:.1}"
        );
    }

    fn polyline(&mut self, layer: &str, pts: &[(f64, f64)], closed: bool, color: Option<u8>) {
        let hd = self.alloc_h();
        let _ = writeln!(self.entities, "0\nLWPOLYLINE\n5\n{hd:X}\n330\n1F\n100\nAcDbEntity\n8\n{layer}");
        if let Some(c) = color {
            let _ = writeln!(self.entities, "62\n{c}");
        }
        let _ = writeln!(self.entities, "100\nAcDbPolyline\n90\n{}\n70\n{}", pts.len(), if closed { 1 } else { 0 });
        for &(x, y) in pts {
            let _ = writeln!(self.entities, "10\n{x:.3}\n20\n{y:.3}");
        }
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

        let ch_n = title.chars().count().max(1) as f64;
        let title_h = (64.0 / (ch_n * 0.68)).clamp(1.75, 3.0);
        self.text("TEXT", tx + 125.0, ty + 44.0, 4.0, proj, 1, 0.0, None);
        self.text("TEXT", tx + 100.0, ty + 25.0, title_h, &trunc_chars(title, 38), 1, 0.0, None);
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
            ("3B", "DIMS", 4, "Continuous"),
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

/// Детализированный 2D-чертёж (вид спереди) устройства в DXF по типу корпуса (VisualKind).
#[allow(clippy::too_many_arguments)]
fn draw_device_dxf(
    doc: &mut DxfDoc,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    visual: VisualKind,
    poles: u8,
    aci: u8,
    scale: f64,
    top_clear_mm: f64,
    bot_clear_mm: f64,
) {
    let cx = x + w / 2.0;
    let cy = y + h / 2.0;

    // Внешний контур корпуса
    doc.rect("DEVICES", x, y, w, h, Some(aci));

    match visual {
        VisualKind::Mcb | VisualKind::Rcd | VisualKind::LoadSwitch => {
            let p = poles.max(1) as usize;
            let pw = w / (p as f64);
            // Ступень 45 мм
            let eh = h * 0.54;
            doc.rect("DEVICES", x + 0.3, cy - eh / 2.0, (w - 0.6).max(0.5), eh, Some(8));
            for i in 0..p {
                let px = x + (i as f64) * pw;
                let pcx = px + pw / 2.0;
                if i > 0 {
                    doc.line("DEVICES", px, y, px, y + h, Some(8));
                }
                let r = (pw * 0.19).clamp(0.45, 1.1);
                doc.circle("DEVICES", pcx, y + h - 2.2 * scale.max(0.25), r, Some(8));
                doc.circle("DEVICES", pcx, y + 2.2 * scale.max(0.25), r, Some(8));
            }
            // Рычаг включения
            let tw = if visual == VisualKind::Rcd && p >= 2 { w * 0.44 } else { (w - 1.2).max(1.0) };
            let tx = if visual == VisualKind::Rcd && p >= 2 { x + 0.6 } else { cx - tw / 2.0 };
            let tcol = if visual == VisualKind::LoadSwitch { 1 } else { aci };
            doc.rect("DEVICES", tx, cy - h * 0.14, tw, h * 0.13, Some(tcol));
            if visual == VisualKind::Rcd && w >= 4.5 {
                doc.rect("DEVICES", x + w - 2.6, cy + h * 0.04, 2.0, 2.0, Some(5));
            }
        }
        VisualKind::Mccb => {
            // Силовой литой корпус + клеммные ламели + рукоятка + дугогасительная зона сверху
            doc.rect("DEVICES", x + 1.0, y + h * 0.11, (w - 2.0).max(2.0), h * 0.78, Some(8));
            let p = poles.max(3) as usize;
            let pw = (w - 2.0) / (p as f64);
            for i in 0..p {
                let lx = x + 1.0 + (i as f64 + 0.5) * pw;
                doc.circle("DEVICES", lx, y + h - h * 0.055, (pw * 0.18).clamp(0.6, 1.4), Some(1));
                doc.circle("DEVICES", lx, y + h * 0.055, (pw * 0.18).clamp(0.6, 1.4), Some(1));
            }
            let hw = (w * 0.34).max(3.5);
            doc.rect("DEVICES", cx - hw / 2.0, cy - h * 0.10, hw, h * 0.24, Some(1));
            doc.circle("DEVICES", x + w * 0.26, cy - h * 0.20, (w * 0.07).clamp(0.8, 1.8), Some(8));
            let arc_h = top_clear_mm.min(60.0) * scale;
            if arc_h > 2.0 {
                doc.rect("DUCTS", x, y + h, w, arc_h, Some(1));
            }
        }
        VisualKind::Vfd => {
            // ПЧ: радиатор, пульт оператора с дисплеем, кнопки RUN/STOP, зоны обдува 100 мм!
            doc.rect("DEVICES", x + 1.0, y + h * 0.08, (w - 2.0).max(2.0), h * 0.84, Some(8));
            let kp_w = (w - 3.6).max(4.0);
            let kp_h = h * 0.34;
            let kp_x = cx - kp_w / 2.0;
            let kp_y = y + h * 0.50;
            doc.rect("DEVICES", kp_x, kp_y, kp_w, kp_h, Some(aci));
            doc.rect("DEVICES", kp_x + 1.0, kp_y + kp_h * 0.52, (kp_w - 2.0).max(2.0), kp_h * 0.34, Some(7));
            doc.circle("DEVICES", kp_x + kp_w * 0.25, kp_y + kp_h * 0.24, (kp_w * 0.09).clamp(0.6, 1.4), Some(3));
            doc.circle("DEVICES", kp_x + kp_w * 0.75, kp_y + kp_h * 0.24, (kp_w * 0.09).clamp(0.6, 1.4), Some(1));
            // Зоны охлаждения 100 мм сверху и снизу
            let zt = top_clear_mm.min(60.0) * scale;
            let zb = bot_clear_mm.min(54.0) * scale;
            if zt > 2.0 {
                doc.rect("DUCTS", x, y + h, w, zt, Some(6));
            }
            if zb > 2.0 {
                doc.rect("DUCTS", x, y - zb, w, zb, Some(6));
            }
        }
        VisualKind::PlcCpu | VisualKind::PlcIo => {
            // Верхние и нижние клеммные колодки + RJ45 / линейка LED
            doc.rect("DEVICES", x + 0.6, y + h - h * 0.13, (w - 1.2).max(1.0), h * 0.11, Some(8));
            doc.rect("DEVICES", x + 0.6, y + h * 0.02, (w - 1.2).max(1.0), h * 0.11, Some(8));
            if visual == VisualKind::PlcCpu && w > 8.0 {
                doc.rect("DEVICES", x + 1.8, y + h * 0.16, 2.8, 2.4, Some(7));
                doc.rect("DEVICES", x + 5.4, y + h * 0.16, 2.8, 2.4, Some(7));
            } else {
                for i in 0..6 {
                    let ly = y + h * 0.22 + (i as f64) * (h * 0.09);
                    doc.line("DEVICES", x + 1.0, ly, x + 2.4, ly, Some(3));
                }
            }
        }
        VisualKind::PsuHdr | VisualKind::PsuNdr => {
            doc.rect("DEVICES", x + 0.6, y + h * 0.12, (w - 1.2).max(1.0), h * 0.76, Some(8));
            doc.circle("DEVICES", x + w * 0.35, y + h * 0.22, (w * 0.08).clamp(0.45, 1.0), Some(3));
            doc.circle("DEVICES", x + w * 0.68, y + h * 0.22, (w * 0.09).clamp(0.5, 1.1), Some(7));
        }
        VisualKind::Meter => {
            // Дисплей ЖК + клеммная крышка снизу
            doc.rect("DEVICES", x + w * 0.12, y + h * 0.62, w * 0.76, h * 0.24, Some(3));
            doc.rect("DEVICES", x + w * 0.08, y + h * 0.05, w * 0.84, h * 0.18, Some(8));
        }
        VisualKind::EthSwitch => {
            // Банк портов RJ45
            let cols = if w >= 6.5 { 2 } else { 1 };
            let gx = cx - (cols as f64) * 1.4;
            for r in 0..4 {
                for c in 0..cols {
                    doc.rect("DEVICES", gx + (c as f64) * 2.8, y + h * 0.16 + (r as f64) * (h * 0.16), 2.1, 2.0, Some(7));
                }
            }
        }
        VisualKind::Contactor => {
            doc.rect("DEVICES", x + 0.7, y + h * 0.15, (w - 1.4).max(1.0), h * 0.70, Some(8));
            for i in 0..3 {
                let pcx = x + (i as f64 + 0.5) * (w / 3.0);
                doc.circle("DEVICES", pcx, y + h * 0.92, (w * 0.06).clamp(0.45, 1.0), Some(8));
                doc.circle("DEVICES", pcx, y + h * 0.08, (w * 0.06).clamp(0.45, 1.0), Some(8));
            }
        }
        VisualKind::Spd | VisualKind::ExiBarrier | VisualKind::RelaySlim | VisualKind::RelayPlug | VisualKind::Ssr => {
            doc.rect("DEVICES", x + 0.5, y + h * 0.14, (w - 1.0).max(0.8), h * 0.72, Some(8));
        }
    }
}

/// 1. Экспорт 2D-компоновки шкафа НКУ в AutoCAD R2010 DXF (лист А3, реальные габариты В×Ш×Г, вид сбоку и экспликация).
pub fn build_layout_dxf(cat: &Catalog, req: &LayoutReq, meta: &ProjectMeta) -> String {
    let plan = compute_layout_plan(cat, req);
    let mut doc = DxfDoc::new();
    let (sw, sh) = (420.0, 297.0); // А3 альбомный
    let title = format!("Компоновка шкафа {:.0}x{:.0}x{:.0}", plan.cab_h, plan.cab_w, plan.cab_d);
    doc.draw_gost_frame(sw, sh, &title, "НКУ-КМ-01", meta);

    // Рабочая область слева (главный вид + вид сбоку для контроля глубины Г)
    let area_x = 32.0;
    let area_y = 66.0;
    let area_w = 224.0;
    let area_h = 208.0;
    let gap_mm = 70.0;
    let total_mm_w = plan.cab_w + gap_mm + plan.cab_d;
    let scale = ((area_w / total_mm_w).min(area_h / plan.cab_h)).min(0.32);
    let dw = plan.cab_w * scale;
    let dh = plan.cab_h * scale;
    let side_dw = plan.cab_d * scale;
    let gap_s = gap_mm * scale;
    let ox = area_x + (area_w - (dw + gap_s + side_dw)) / 2.0;
    let oy = area_y + (area_h - dh) / 2.0;

    // Правая колонка: ТТ + Таблица экспликации с паспортными габаритами (выше штампа y > 62!)
    doc.text("TEXT", 268.0, 282.0, 3.6, "ТЕХНИЧЕСКИЕ ДАННЫЕ И ГАБАРИТЫ", 0, 0.0, None);
    let notes = [
        format!("Корпус: В{:.0}xШ{:.0}xГ{:.0} мм ({}) | М 1:{:.1}", plan.cab_h, plan.cab_w, plan.cab_d, req.ip, 1.0 / scale),
        format!("Рядов: {} | Аппаратов: {} | Заполнение: {:.1}%", plan.rows.len(), plan.devices_count, plan.rail_fill_pct),
        format!("Глубина макс.: {:.0} мм ({}) | Зазор до двери: {:.0} мм", plan.max_dev_depth_mm, plan.deepest_tag, plan.depth_clearance_mm),
        format!(
            "Тепло: {:.0} Вт (отвод {:.0} Вт) — {}",
            plan.total_heat_w,
            plan.nat_cooling_w,
            if plan.needs_fan { "нужен вентилятор!" } else { "естеств. норма" }
        ),
    ];
    for (i, line) in notes.iter().enumerate() {
        doc.text("TEXT", 268.0, 273.0 - (i as f64) * 5.8, 2.3, line, 0, 0.0, None);
    }

    // Таблица позиций оборудования (x = 268..412, y = 66..244)
    let tx0 = 268.0;
    let tw_cols = [18.0, 48.0, 36.0, 42.0]; // Поз. | Артикул | ШxВxГ мм | Монтаж/охл
    let tbl_w: f64 = tw_cols.iter().sum();
    let ty_top = 244.0;
    let rh = 6.6;
    let mut flat_devs = Vec::new();
    for r in &plan.rows {
        for b in &r.blocks {
            flat_devs.push(b);
        }
    }
    let show_n = flat_devs.len().min(25);
    let tbl_h = (show_n as f64 + 1.0) * rh;
    doc.rect("TITLEBLOCK", tx0, ty_top - tbl_h, tbl_w, tbl_h, Some(7));
    let mut cx_t = tx0;
    for cw in &tw_cols[..tw_cols.len() - 1] {
        cx_t += cw;
        doc.line("TITLEBLOCK", cx_t, ty_top, cx_t, ty_top - tbl_h, Some(8));
    }
    let hdrs = ["Поз.", "Артикул", "ШxВxГ, мм", "Монт./охл."];
    cx_t = tx0;
    for (ci, h_lbl) in hdrs.iter().enumerate() {
        doc.text("TEXT", cx_t + tw_cols[ci] / 2.0, ty_top - rh / 2.0, 2.1, h_lbl, 1, 0.0, Some(7));
        cx_t += tw_cols[ci];
    }
    for (ri, b) in flat_devs.iter().take(show_n).enumerate() {
        let y_row = ty_top - ((ri + 1) as f64) * rh;
        doc.line("TITLEBLOCK", tx0, y_row, tx0 + tbl_w, y_row, Some(8));
        let ym = y_row - rh / 2.0;
        let mnt = if b.mount_type == "plate" { format!("Панель/{:.0}", b.top_clear_mm) } else { format!("DIN/{:.0}", b.top_clear_mm) };
        let vals = [
            b.tag.clone(),
            trunc_chars(&b.sku, 16),
            format!("{:.0}x{:.0}x{:.0}", b.width_mm, b.height_mm, b.depth_mm),
            mnt,
        ];
        cx_t = tx0;
        for (ci, v) in vals.iter().enumerate() {
            doc.text("TEXT", cx_t + tw_cols[ci] / 2.0, ym, 1.9, v, 1, 0.0, None);
            cx_t += tw_cols[ci];
        }
    }

    // Главный вид: корпус и монтажная панель
    doc.rect("CABINET", ox, oy, dw, dh, Some(7));
    let px = ox + 24.0 * scale;
    let py = oy + 24.0 * scale;
    let pw = (plan.cab_w - 48.0) * scale;
    let ph = (plan.cab_h - 48.0) * scale;
    doc.rect("CABINET", px, py, pw, ph, Some(8));

    // Размерные линии (Ш сверху, В слева) — контрастный цвет ACI 4 (бирюзовый/тёмно-синий на белом)
    doc.line("DIMS", ox, oy + dh + 7.0, ox + dw, oy + dh + 7.0, Some(4));
    doc.line("DIMS", ox, oy + dh + 1.5, ox, oy + dh + 10.0, Some(4));
    doc.line("DIMS", ox + dw, oy + dh + 1.5, ox + dw, oy + dh + 10.0, Some(4));
    doc.text("DIMS", ox + dw / 2.0, oy + dh + 9.8, 2.9, &format!("Ш {:.0} мм", plan.cab_w), 1, 0.0, Some(4));

    doc.line("DIMS", ox - 7.0, oy, ox - 7.0, oy + dh, Some(4));
    doc.line("DIMS", ox - 10.0, oy, ox - 1.5, oy, Some(4));
    doc.line("DIMS", ox - 10.0, oy + dh, ox - 1.5, oy + dh, Some(4));
    doc.text("DIMS", ox - 10.5, oy + dh / 2.0, 2.9, &format!("В {:.0} мм", plan.cab_h), 1, 90.0, Some(4));

    // Боковые и верхний перфокороба
    let duct_w = if req.add_ducts { 36.0 * scale } else { 0.0 };
    let inner_x = px + duct_w + 10.0 * scale;
    let inner_w = pw - duct_w * 2.0 - 20.0 * scale;
    if req.add_ducts {
        doc.rect("DUCTS", px + 4.0 * scale, py + 10.0 * scale, duct_w, ph - 20.0 * scale, Some(9));
        doc.rect("DUCTS", px + pw - duct_w - 4.0 * scale, py + 10.0 * scale, duct_w, ph - 20.0 * scale, Some(9));
        doc.rect("DUCTS", inner_x, py + ph - 42.0 * scale, inner_w, 28.0 * scale, Some(9));
    }

    // Отрисовка рядов по реальным координатам center_y_mm (в DXF Y направлен вверх!)
    for r in &plan.rows {
        let cy = py + ph - r.center_y_mm * scale;
        if let Some(dy_rel) = r.duct_above_y_mm {
            let dy = py + ph - (dy_rel + 28.0) * scale;
            doc.rect("DUCTS", inner_x, dy, inner_w, 28.0 * scale, Some(9));
        }
        if r.mount_type == "din" {
            doc.rect("DIN_RAILS", inner_x, cy - 17.5 * scale, inner_w, 35.0 * scale, Some(8));
        }

        let mut x = inner_x + 6.0 * scale;
        for (bi, b) in r.blocks.iter().enumerate() {
            if bi > 0 {
                let prev = &r.blocks[bi - 1];
                let base: f64 = if matches!(b.visual, VisualKind::Mcb | VisualKind::Rcd | VisualKind::Spd | VisualKind::PlcIo | VisualKind::ExiBarrier | VisualKind::RelaySlim)
                    && prev.visual == b.visual
                {
                    1.5
                } else {
                    4.0
                };
                x += base.max(prev.side_clear_mm.max(b.side_clear_mm)) * scale;
            }
            let bw = b.width_mm * scale;
            let bh = b.height_mm * scale;
            let by = cy - bh / 2.0;
            let aci = match b.prefix {
                "QF" => 5,
                "QFD" => 30,
                "UZ" => 6,
                "G" | "FV" => 30,
                "A" => 3,
                "U" => 4,
                "K" | "KV" => 1,
                _ => 7,
            };
            draw_device_dxf(&mut doc, x, by, bw, bh, b.visual, b.poles, aci, scale, b.top_clear_mm, b.bot_clear_mm);
            let th = (bw * 0.28).clamp(1.4, 2.4);
            let lbl_y = match b.visual {
                VisualKind::Vfd => by + bh * 0.28,
                VisualKind::Mccb => by + bh * 0.22,
                VisualKind::Meter => by + bh * 0.44,
                _ => cy + 1.2,
            };
            if bw >= 5.0 {
                doc.text("TEXT", x + bw / 2.0, lbl_y, th, &b.tag, 1, 0.0, Some(7));
                if bw >= 11.0 {
                    doc.text("TEXT", x + bw / 2.0, lbl_y - 3.0, (th * 0.74).max(1.2), &trunc_chars(&b.short, 10), 1, 0.0, Some(8));
                }
            } else {
                doc.text("TEXT", x + bw / 2.0, cy, 1.35, &b.tag, 1, 90.0, Some(7));
            }
            x += bw;
        }
    }

    if req.add_terminals {
        let ty = py + 24.0 * scale;
        doc.rect("DIN_RAILS", inner_x, ty, inner_w * 0.68, 32.0 * scale, Some(8));
        doc.text("TEXT", inner_x + inner_w * 0.34, ty + 16.0 * scale, 2.2, "XT1 (DIN)", 1, 0.0, Some(7));
        let bx = inner_x + inner_w * 0.72;
        let bw = inner_w * 0.28;
        doc.rect("WIRES_N", bx, ty + 18.0 * scale, bw, 12.0 * scale, Some(5));
        doc.rect("WIRES_PE", bx, ty + 2.0 * scale, bw, 12.0 * scale, Some(3));
        doc.text("TEXT", bx + bw / 2.0, ty + 24.0 * scale, 1.8, "N", 1, 0.0, Some(5));
        doc.text("TEXT", bx + bw / 2.0, ty + 8.0 * scale, 1.8, "PE", 1, 0.0, Some(3));
    }

    // Вид сбоку (контроль глубины Г и зазора до двери!)
    let sx = ox + dw + gap_s;
    doc.rect("CABINET", sx, oy, side_dw, dh, Some(7));
    let bp_x = sx + 22.0 * scale;
    doc.line("CABINET", bp_x, py, bp_x, py + ph, Some(8));
    doc.line("DIMS", sx, oy + dh + 7.0, sx + side_dw, oy + dh + 7.0, Some(4));
    doc.line("DIMS", sx, oy + dh + 1.5, sx, oy + dh + 10.0, Some(4));
    doc.line("DIMS", sx + side_dw, oy + dh + 1.5, sx + side_dw, oy + dh + 10.0, Some(4));
    doc.text("DIMS", sx + side_dw / 2.0, oy + dh + 9.8, 2.7, &format!("Г {:.0} мм", plan.cab_d), 1, 0.0, Some(4));
    for r in &plan.rows {
        let cy = py + ph - r.center_y_mm * scale;
        let rh_s = r.max_h * scale;
        let max_d = r.blocks.iter().map(|b| b.depth_mm + if b.mount_type == "din" { 15.0 } else { 0.0 }).fold(70.0_f64, f64::max);
        let draw_d = (max_d * scale).min(side_dw - 26.0 * scale);
        doc.rect("DEVICES", bp_x, cy - rh_s / 2.0, draw_d, rh_s, Some(5));
    }
    let door_x = sx + side_dw - (12.0 + plan.door_protrusion_mm) * scale;
    doc.rect("DUCTS", door_x, oy + dh * 0.50, plan.door_protrusion_mm * scale, dh * 0.22, Some(30));
    doc.text(
        "TEXT",
        sx + side_dw / 2.0,
        oy - 5.5,
        2.1,
        &format!("Зазор Δ={:.0}мм", plan.depth_clearance_mm),
        1,
        0.0,
        Some(if plan.depth_ok { 3 } else { 1 }),
    );

    doc.finish()
}

/// УГО автоматического выключателя QF по ГОСТ 2.755-87 в DXF (верхний контакт у y_top, нижний шарнир у y_top - 12).
fn dxf_ugo_qf(doc: &mut DxfDoc, x: f64, y_top: f64, with_releases: bool, col: Option<u8>) {
    let yc = y_top - 2.5;
    let yh = y_top - 11.5;
    let bx = x - 4.2;
    let by = yc - 0.8;
    doc.line("SYMBOLS", x, y_top, x, yc, col);
    // Крестик «×» на неподвижном контакте (автоматическое отключение под нагрузкой)
    doc.line("SYMBOLS", x - 1.3, yc - 1.3, x + 1.3, yc + 1.3, col);
    doc.line("SYMBOLS", x - 1.3, yc + 1.3, x + 1.3, yc - 1.3, col);
    // Подвижный нож (влево) и нижний шарнир
    doc.line("SYMBOLS", x, yh, bx, by, col);
    doc.circle("SYMBOLS", x, yh, 0.7, col);
    if with_releases {
        let mx = (x + bx) / 2.0;
        let my = (yh + by) / 2.0;
        let rx = mx - 4.8;
        // Пунктирная связь к расцепителям (слой DUCTS имеет linetype DASHED)
        doc.line("DUCTS", mx, my, rx, my, col);
        // Тепловой расцепитель ⊓ (сверху)
        doc.polyline("SYMBOLS", &[(rx, my + 2.8), (rx - 1.6, my + 2.8), (rx - 1.6, my + 0.5), (rx, my + 0.5)], false, col);
        // Электромагнитный расцепитель ⊃ (снизу)
        doc.arc("SYMBOLS", rx, my - 1.8, 1.4, 90.0, 270.0, col);
    }
}

/// УГО выключателя нагрузки / рубильника QS по ГОСТ 2.755-87 в DXF (⊥ + круг, без расцепителей).
fn dxf_ugo_qs(doc: &mut DxfDoc, x: f64, y_top: f64, col: Option<u8>) {
    let yc = y_top - 2.5;
    let yh = y_top - 11.5;
    doc.line("SYMBOLS", x, y_top, x, yc, col);
    doc.line("SYMBOLS", x - 2.0, yc, x + 2.0, yc, col);
    doc.circle("SYMBOLS", x, yc - 1.1, 0.9, col);
    doc.line("SYMBOLS", x, yh, x - 4.2, yc - 0.8, col);
    doc.circle("SYMBOLS", x, yh, 0.7, col);
}

/// УГО контактора KM по ГОСТ 2.755-87 (полукруглая дуга на верхнем контакте).
fn dxf_ugo_km(doc: &mut DxfDoc, x: f64, y_top: f64, col: Option<u8>) {
    let yc = y_top - 2.0;
    let yh = y_top - 9.5;
    doc.line("SYMBOLS", x, y_top, x, yc, col);
    doc.arc("SYMBOLS", x - 0.3, yc - 0.8, 1.5, 10.0, 150.0, col);
    doc.line("SYMBOLS", x, yh, x - 3.4, yc - 0.8, col);
    doc.circle("SYMBOLS", x, yh, 0.65, col);
}

/// УГО теплового реле KK (прямоугольный изгиб ⊓ на линии).
fn dxf_ugo_kk(doc: &mut DxfDoc, x: f64, y_top: f64, col: Option<u8>) {
    doc.polyline(
        "SYMBOLS",
        &[(x, y_top), (x, y_top - 1.2), (x - 2.4, y_top - 1.2), (x - 2.4, y_top - 4.2), (x, y_top - 4.2), (x, y_top - 5.4)],
        false,
        col,
    );
}

/// УГО защитного заземления PE по ГОСТ 2.721-74 (3 убывающих штриха).
fn dxf_ugo_gnd(doc: &mut DxfDoc, x: f64, y_top: f64) {
    let y1 = y_top - 3.8;
    doc.line("WIRES_PE", x, y_top, x, y1, Some(3));
    doc.line("WIRES_PE", x - 3.2, y1, x + 3.2, y1, Some(3));
    doc.line("WIRES_PE", x - 2.1, y1 - 1.3, x + 2.1, y1 - 1.3, Some(3));
    doc.line("WIRES_PE", x - 1.0, y1 - 2.6, x + 1.0, y1 - 2.6, Some(3));
}

/// Засечка числа жил по ГОСТ 2.702 (косая черта + цифра).
fn dxf_wire_count(doc: &mut DxfDoc, x: f64, y: f64, cnt: u8) {
    doc.line("SYMBOLS", x - 1.6, y - 1.6, x + 1.6, y + 1.6, Some(7));
    doc.text("TEXT", x + 2.4, y + 0.8, 2.0, &cnt.to_string(), 0, 0.0, Some(7));
}

/// 2. Экспорт однолинейной схемы ГОСТ 2.702-2011 / ГОСТ 2.755-87 в AutoCAD R2010 DXF (лист А3 альбомный).
pub fn build_sld_dxf(cat: &Catalog, req: &SldReq, meta: &ProjectMeta) -> String {
    let sld = calc_sld(cat, req);
    let mut doc = DxfDoc::new();
    let (sw, sh) = (420.0, 297.0);
    doc.draw_gost_frame(sw, sh, &format!("Схема однолинейная {}", sld.title), "Э3-01", meta);

    let is_3p = sld.supply != "1P230";
    let hdr_w = 40.0;
    let n = sld.feeders.len().max(1).min(10);
    let tbl_x0 = 24.0;
    let feed_x0 = tbl_x0 + hdr_w;
    let col_w = ((408.0 - feed_x0) / (n as f64)).min(46.0);
    let feed_total_w = col_w * (n as f64);
    let tbl_x1 = feed_x0 + feed_total_w;
    let cx = feed_x0 + feed_total_w / 2.0;

    let top_y = 278.0;
    let bus_y = 224.0;
    let bus_n_y = bus_y - 4.5;
    let bus_pe_y = bus_y - 9.0;

    // Шапка параметров ввода
    doc.text(
        "TEXT",
        24.0,
        285.0,
        3.2,
        &format!(
            "Ввод: {} ({}) | Кабель: {} | Pуст={:.2} кВт | Pр={:.2} кВт | Iр={:.1} А",
            if is_3p { "3~ 400/230В 50Гц" } else { "1~ 230В 50Гц" },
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

    // Ввод сверху + засечка числа жил + УГО вводного QF1/QS1 по ГОСТ 2.755-87
    let inc_wires: u8 = match (is_3p, sld.earthing.as_str()) {
        (true, "TN-C-S") => 4,
        (true, _) => 5,
        (false, _) => 3,
    };
    doc.circle("WIRES_POWER", cx, top_y, 1.0, Some(1));
    doc.line("WIRES_POWER", cx, top_y, cx, 266.0, Some(1));
    dxf_wire_count(&mut doc, cx, 272.0, inc_wires);
    if sld.incomer.tag.starts_with("QS") {
        dxf_ugo_qs(&mut doc, cx, 266.0, Some(7));
    } else {
        dxf_ugo_qf(&mut doc, cx, 266.0, true, Some(7));
    }
    doc.line("WIRES_POWER", cx, 254.5, cx, bus_y, Some(1));
    doc.text("TEXT", cx + 5.5, 263.5, 3.0, &sld.incomer.tag, 0, 0.0, Some(1));
    doc.text(
        "TEXT",
        cx + 5.5,
        258.5,
        2.3,
        &format!("{}P {}{:.0}А ({})", sld.incomer.poles, sld.incomer.curve, sld.incomer.cur_a, trunc_chars(&sld.incomer.sku, 18)),
        0,
        0.0,
        None,
    );

    // Счётчик WH1 по ГОСТ 2.721 (+ ТТ TA1 при I >= 100 А)
    if sld.has_meter {
        let wy = 240.0;
        if sld.incomer.cur_a >= 100.0 {
            let ct_n = ((sld.incomer.cur_a / 50.0).ceil() as u32 * 50).max(100);
            doc.circle("SYMBOLS", cx, wy, 2.8, Some(7));
            doc.line("WIRES_CTRL", cx - 2.8, wy, cx - 26.0, wy, Some(4));
            doc.text("TEXT", cx - 14.0, wy + 3.8, 2.1, &format!("TA1 {ct_n}/5А"), 1, 0.0, None);
        } else {
            doc.circle("WIRES_POWER", cx, wy, 0.8, Some(1));
            doc.line("WIRES_CTRL", cx, wy, cx - 26.0, wy, Some(4));
        }
        doc.rect("SYMBOLS", cx - 44.0, wy - 7.5, 18.0, 15.0, Some(7));
        doc.line("SYMBOLS", cx - 44.0, wy + 3.5, cx - 26.0, wy + 3.5, Some(7));
        doc.text("TEXT", cx - 35.0, wy + 5.5, 2.0, "WH1", 1, 0.0, Some(8));
        doc.text("TEXT", cx - 35.0, wy - 2.0, 3.0, "Wh", 1, 0.0, Some(7));
    }

    // УЗИП FV1 (варистор _/ соединённый с шиной PE — контрастный янтарный ACI 30!)
    if sld.has_spd {
        let fx_s = cx + 44.0;
        let fy_t = 242.0;
        doc.circle("WIRES_POWER", cx, fy_t, 0.9, Some(1));
        doc.line("WIRES_POWER", cx, fy_t, fx_s, fy_t, Some(1));
        doc.line("WIRES_POWER", fx_s, fy_t, fx_s, 238.0, Some(1));
        doc.rect("SYMBOLS", fx_s - 3.5, 227.0, 7.0, 11.0, Some(30));
        doc.polyline("SYMBOLS", &[(fx_s - 2.4, 228.5), (fx_s - 0.8, 228.5), (fx_s + 2.0, 236.5)], false, Some(30));
        doc.line("WIRES_PE", fx_s, 227.0, fx_s, bus_pe_y, Some(3));
        doc.circle("WIRES_PE", fx_s, bus_pe_y, 0.9, Some(3));
        doc.text("TEXT", fx_s + 5.0, 233.0, 2.5, "FV1 (УЗИП)", 0, 0.0, Some(30));
    }

    // Главная шина L1-L3, N, PE + знак заземления ГОСТ 2.721 (+ перемычка PEN для TN-C-S)
    let bus_l = feed_x0 - 8.0;
    let bus_r = tbl_x1 - 4.0;
    doc.line("WIRES_POWER", bus_l, bus_y, bus_r, bus_y, Some(1));
    doc.line("WIRES_POWER", bus_l, bus_y + 0.6, bus_r, bus_y + 0.6, Some(1));
    doc.text("TEXT", bus_l - 2.0, bus_y, 2.4, if is_3p { "L1-L3" } else { "L" }, 2, 0.0, Some(1));
    doc.line("WIRES_N", bus_l, bus_n_y, bus_r, bus_n_y, Some(5));
    doc.text("TEXT", bus_l - 2.0, bus_n_y, 2.3, "N", 2, 0.0, Some(5));
    doc.line("WIRES_PE", bus_l, bus_pe_y, bus_r, bus_pe_y, Some(3));
    doc.text("TEXT", bus_l - 2.0, bus_pe_y, 2.3, "PE", 2, 0.0, Some(3));
    dxf_ugo_gnd(&mut doc, bus_l + 4.0, bus_pe_y);
    if sld.earthing == "TN-C-S" {
        let jx = bus_l + 11.0;
        doc.line("SYMBOLS", jx, bus_n_y, jx, bus_pe_y, Some(7));
        doc.circle("WIRES_N", jx, bus_n_y, 0.8, Some(5));
        doc.circle("WIRES_PE", jx, bus_pe_y, 0.8, Some(3));
        doc.text("TEXT", jx + 1.8, bus_pe_y - 3.2, 1.8, "PEN", 0, 0.0, Some(7));
    }

    // Единая таблица нагрузок по ГОСТ 21.613 (y = 66..148 — строго выше штампа y = 5..60!)
    let row_ys = [148.0, 137.0, 124.0, 111.0, 97.0, 82.0, 66.0];
    let tbl_top = row_ys[0];
    let tbl_bot = *row_ys.last().unwrap();
    // Левый блок заголовков строк
    doc.rect("TITLEBLOCK", tbl_x0, tbl_bot, hdr_w, tbl_top - tbl_bot, Some(7));
    for &ry in &row_ys[1..row_ys.len() - 1] {
        doc.line("TITLEBLOCK", tbl_x0, ry, tbl_x1, ry, Some(8));
    }
    let lbls = ["Группа / Поз.", "Потребитель", "Аппарат / уст.", "Кабель (рек.)", "Pу / Iр", "Фаза / бренд"];
    for (i, lb) in lbls.iter().enumerate() {
        let ym = (row_ys[i] + row_ys[i + 1]) / 2.0;
        doc.text("TEXT", tbl_x0 + 2.0, ym, 2.1, lb, 0, 0.0, Some(7));
    }

    // Отходящие фидеры (строгие УГО ГОСТ 2.755-87 / 2.721-74)
    for (idx, f) in sld.feeders.iter().take(n).enumerate() {
        let col_x0 = feed_x0 + (idx as f64) * col_w;
        let fx = col_x0 + col_w / 2.0;
        doc.circle("WIRES_POWER", fx, bus_y, 0.9, Some(1));
        doc.line("WIRES_POWER", fx, bus_y, fx, 206.0, Some(1));

        let line_bot: f64;
        match f.kind.as_str() {
            "rcd" => {
                dxf_ugo_qf(&mut doc, fx, 206.0, true, Some(30));
                doc.line("WIRES_POWER", fx, 194.5, fx, 186.0, Some(1));
                doc.circle("SYMBOLS", fx, 189.5, 2.4, Some(30));
                doc.polyline("DUCTS", &[(fx - 2.4, 189.5), (fx - 7.0, 189.5), (fx - 7.0, 199.5), (fx - 2.1, 199.5)], false, Some(30));
                line_bot = 186.0;
            }
            "km" => {
                dxf_ugo_qf(&mut doc, fx, 206.0, false, Some(7));
                dxf_ugo_km(&mut doc, fx, 194.5, Some(5));
                dxf_ugo_kk(&mut doc, fx, 185.0, Some(5));
                doc.line("WIRES_POWER", fx, 179.6, fx, 169.0, Some(1));
                doc.circle("SYMBOLS", fx, 163.0, 6.0, Some(5));
                doc.text("TEXT", fx, 164.0, 3.0, "M", 1, 0.0, Some(5));
                doc.text("TEXT", fx, 160.0, 1.9, if f.poles >= 3 { "3~" } else { "1~" }, 1, 0.0, Some(5));
                doc.line("WIRES_PE", fx + 6.0, 163.0, fx + 9.0, 163.0, Some(3));
                dxf_ugo_gnd(&mut doc, fx + 9.0, 163.0);
                line_bot = 157.0;
            }
            "vfd" => {
                dxf_ugo_qf(&mut doc, fx, 206.0, false, Some(7));
                doc.line("WIRES_POWER", fx, 194.5, fx, 190.0, Some(1));
                doc.rect("SYMBOLS", fx - 5.5, 178.0, 11.0, 12.0, Some(6));
                doc.line("SYMBOLS", fx - 5.5, 178.0, fx + 5.5, 190.0, Some(6));
                doc.text("TEXT", fx - 2.5, 186.5, 2.2, "~", 1, 0.0, Some(6));
                doc.text("TEXT", fx + 2.2, 181.2, 2.1, "f~", 1, 0.0, Some(6));
                doc.line("WIRES_POWER", fx, 178.0, fx, 169.0, Some(1));
                doc.circle("SYMBOLS", fx, 163.0, 6.0, Some(6));
                doc.text("TEXT", fx, 164.0, 3.0, "M", 1, 0.0, Some(6));
                doc.text("TEXT", fx, 160.0, 1.9, "3~", 1, 0.0, Some(6));
                doc.line("WIRES_PE", fx + 6.0, 163.0, fx + 9.0, 163.0, Some(3));
                dxf_ugo_gnd(&mut doc, fx + 9.0, 163.0);
                line_bot = 157.0;
            }
            "psu" => {
                dxf_ugo_qf(&mut doc, fx, 206.0, false, Some(7));
                doc.line("WIRES_POWER", fx, 194.5, fx, 189.0, Some(1));
                doc.rect("SYMBOLS", fx - 5.5, 177.0, 11.0, 12.0, Some(30));
                doc.line("SYMBOLS", fx - 5.5, 177.0, fx + 5.5, 189.0, Some(30));
                doc.text("TEXT", fx - 2.5, 185.5, 2.2, "~", 1, 0.0, Some(30));
                doc.text("TEXT", fx + 2.4, 180.2, 2.4, "=", 1, 0.0, Some(30));
                doc.text("TEXT", fx + 6.8, 179.0, 1.9, "=24В", 0, 0.0, Some(30));
                line_bot = 177.0;
            }
            "plc" => {
                doc.rect("SYMBOLS", fx - 6.5, 192.0, 13.0, 14.0, Some(3));
                doc.text("TEXT", fx, 200.5, 2.5, "ПЛК", 1, 0.0, Some(3));
                doc.text("TEXT", fx, 195.5, 1.8, "=24В", 1, 0.0, Some(3));
                line_bot = 192.0;
            }
            _ => {
                dxf_ugo_qf(&mut doc, fx, 206.0, true, Some(7));
                line_bot = 194.5;
            }
        }

        doc.line("WIRES_POWER", fx, line_bot, fx, tbl_top, Some(1));
        if line_bot - tbl_top > 18.0 && f.kind != "plc" {
            let wc: u8 = if f.poles >= 3 { 5 } else { 3 };
            dxf_wire_count(&mut doc, fx, (line_bot + tbl_top) / 2.0, wc);
        }
        doc.circle("SYMBOLS", fx, tbl_top + 1.4, 1.0, Some(7));

        let tag_dx = if matches!(f.kind.as_str(), "vfd" | "psu" | "plc") { 7.4 } else { 4.2 };
        doc.text("TEXT", fx + tag_dx, 201.5, 2.4, &f.tag, 0, 0.0, Some(7));

        // Колонка таблицы фидера
        doc.rect("TITLEBLOCK", col_x0, tbl_bot, col_w, tbl_top - tbl_bot, Some(8));
        let nom = if let Some(lk) = f.leak_ma {
            format!("{}P {}{:.0}A/{}мА", f.poles, f.curve, f.cur_a, lk)
        } else if f.kind == "vfd" {
            format!("ПЧ {:.1}кВт+QF", f.kw)
        } else if f.kind == "km" {
            format!("QF+KM{:.0}A+KK", f.cur_a)
        } else {
            format!("{}P {}{:.0}A", f.poles, f.curve, f.cur_a)
        };
        let max_ch = (col_w / 2.3).max(10.0) as usize;
        let cells = [
            format!("Гр.{} ({})", idx + 1, f.tag),
            trunc_chars(&f.role, max_ch),
            trunc_chars(&nom, max_ch),
            trunc_chars(&f.cable, max_ch + 2),
            format!("{:.2}кВт / {:.1}А", f.kw, f.ir_a),
            format!("{} · {}", f.phase, trunc_chars(&f.brand, 10)),
        ];
        for (ri, val) in cells.iter().enumerate() {
            let ym = (row_ys[ri] + row_ys[ri + 1]) / 2.0;
            doc.text("TEXT", fx, ym, 1.9, val, 1, 0.0, None);
        }
    }

    // Примечания ГОСТ в левом нижнем углу (x = 24..224, y = 14..56 — слева от штампа!)
    doc.text("TEXT", 24.0, 52.0, 2.6, "ПРИМЕЧАНИЯ (ГОСТ 2.702-2011, ГОСТ 2.755-87):", 0, 0.0, Some(7));
    doc.text("TEXT", 24.0, 44.0, 2.2, "1. УГО выполнены по ГОСТ 2.755-87, ГОСТ 2.721-74 и ГОСТ 2.710-81.", 0, 0.0, None);
    doc.text(
        "TEXT",
        24.0,
        37.0,
        2.2,
        &format!(
            "2. Нагрузка фаз: L1={:.2} кВт, L2={:.2} кВт, L3={:.2} кВт (перекос {:.1}%).",
            sld.phase_l1_kw, sld.phase_l2_kw, sld.phase_l3_kw, sld.imbalance_pct
        ),
        0,
        0.0,
        None,
    );
    doc.text(
        "TEXT",
        24.0,
        30.0,
        2.2,
        &format!("3. Система заземления: {}. Проводники PE подключить к шине PE.", sld.earthing),
        0,
        0.0,
        None,
    );
    doc.text("TEXT", 24.0, 23.0, 2.2, "4. Монтаж выполнить в соответствии с ПУЭ-7 и ГОСТ Р 50571.", 0, 0.0, None);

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
