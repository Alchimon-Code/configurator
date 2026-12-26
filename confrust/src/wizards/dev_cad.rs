use crate::models::{ExportRow, Item};
use serde::Serialize;

/// Тип внешнего инженерного чертежа (вид спереди в масштабе 1:1 мм).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum VisualKind {
    Mcb,
    Rcd,
    Mccb,
    LoadSwitch,
    Spd,
    Contactor,
    Meter,
    PsuHdr,
    PsuNdr,
    PlcCpu,
    PlcIo,
    Vfd,
    EthSwitch,
    RelaySlim,
    RelayPlug,
    ExiBarrier,
    Ssr,
}

/// Паспортные габариты и монтажные требования реального устройства (в мм).
#[derive(Debug, Clone, Serialize)]
pub struct DeviceCadSpec {
    pub prefix: &'static str,
    pub width_mm: f64,
    pub height_mm: f64,
    pub depth_mm: f64,
    pub top_clear_mm: f64,
    pub bot_clear_mm: f64,
    pub side_clear_mm: f64,
    pub heat_w: f64,
    pub poles: u8,
    pub mount_type: &'static str, // "din" | "plate"
    pub visual: VisualKind,
    pub zone: u8, // 0=ввод/учёт/УЗИП, 1=распред/контакторы, 2=ПЛК/ввод-вывод/Exi/связь/реле, 3=БП/ПЧ
    pub fill: &'static str,
    pub stroke: &'static str,
    pub cad_ref: String,
}

pub fn xml_esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn trunc_chars(s: &str, max_c: usize) -> String {
    if max_c == 0 {
        return String::new();
    }
    if s.chars().count() <= max_c {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_c.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

fn parse_poles(db: Option<&Item>, nl: &str, sku_l: &str) -> u8 {
    if let Some(p) = db.and_then(|x| x.attr_str("poles")) {
        if p.contains('4') || p.contains("3+N") || p.contains("3P+N") {
            return 4;
        }
        if p.contains('3') {
            return 3;
        }
        if p.contains('2') || p.contains("1+N") || p.contains("1P+N") {
            return 2;
        }
        return 1;
    }
    if nl.contains("4p") || nl.contains("4п") || nl.contains("3p+n") || sku_l.contains("-4c") || sku_l.contains("-4b") || sku_l.contains("4p") {
        4
    } else if nl.contains("3p") || nl.contains("3п") || nl.contains("3-пол") || sku_l.contains("-3c") || sku_l.contains("-3b") || sku_l.contains("3p") {
        3
    } else if nl.contains("2p") || nl.contains("2п") || nl.contains("1p+n") || nl.contains("2-пол") || sku_l.contains("-2c") || sku_l.contains("2p") {
        2
    } else {
        1
    }
}

fn extract_power_w(db: Option<&Item>, nl: &str, sku_l: &str) -> f64 {
    if let Some(w) = db.and_then(|x| x.attr_f64("pw").or_else(|| x.attr_f64("w_pwr"))) {
        if w > 1.0 && w < 5000.0 {
            return w;
        }
    }
    for (pat, val) in [
        ("480", 480.0),
        ("360", 360.0),
        ("240", 240.0),
        ("150", 150.0),
        ("120", 120.0),
        ("100", 100.0),
        ("75", 75.0),
        ("60", 60.0),
        ("45", 45.0),
        ("30", 30.0),
        ("15", 15.0),
    ] {
        if sku_l.contains(&format!("-{pat}")) || sku_l.contains(&format!("бп{pat}")) || nl.contains(&format!("{pat} вт")) || nl.contains(&format!("{pat}вт")) {
            return val;
        }
    }
    60.0
}

fn extract_vfd_kw(db: Option<&Item>, nl: &str, sku_l: &str) -> f64 {
    if let Some(kw) = db.and_then(|x| x.attr_f64("kw")) {
        if kw > 0.1 {
            return kw;
        }
    }
    for (pat, kw) in [
        ("553", 55.0), ("223", 22.0), ("113", 11.0), ("752", 7.5), ("552", 5.5), ("402", 4.0),
        ("222", 2.2), ("152", 1.5), ("751", 0.75), ("371", 0.37),
        ("e110", 11.0), ("e075", 7.5), ("e040", 4.0), ("e022", 2.2), ("e015", 1.5), ("e15tm", 15.0),
        ("075", 75.0), ("055", 55.0), ("045", 45.0), ("037", 37.0), ("030", 30.0),
        ("022", 22.0), ("018", 18.5), ("015", 15.0), ("011", 11.0), ("7r5", 7.5),
        ("5r5", 5.5), ("004", 4.0), ("2r2", 2.2), ("1r5", 1.5), ("0r7", 0.75),
        ("7к5", 7.5), ("5к5", 5.5), ("4к0", 4.0), ("2к2", 2.2), ("1к5", 1.5), ("к75", 0.75),
    ] {
        if sku_l.contains(pat) {
            return kw;
        }
    }
    crate::wizards::parse_num_before_units(nl, &["квт", "kw"]).unwrap_or(2.2)
}

fn extract_cur_a(db: Option<&Item>, nl: &str) -> f64 {
    if let Some(c) = db.and_then(|x| x.attr_f64("cur")) {
        if c > 0.1 {
            return c;
        }
    }
    crate::wizards::parse_num_before_units(nl, &["а", "a"]).unwrap_or(16.0)
}

/// Возвращает глубину выступа элемента двери внутрь шкафа и наружу от полотна двери (мм).
pub fn door_cutout_depths(kind: &str) -> (f64, f64) {
    match kind {
        "hmi" => (44.0, 8.0),
        "meter" => (52.0, 10.0),
        "fan" => (55.0, 18.0),
        "grille" => (22.0, 16.0),
        "lamp" => (35.0, 14.0),
        _ => (35.0, 15.0), // button / selector Ø22.5
    }
}

/// Инженерный порядок расстановки слева направо внутри функциональной зоны шкафа НКУ.
pub fn logical_sort_key(visual: VisualKind, prefix: &str) -> u8 {
    match visual {
        VisualKind::LoadSwitch => 0,
        VisualKind::Mccb => 1,
        VisualKind::Meter => 2,
        VisualKind::Spd => 3,
        VisualKind::Mcb => 10,
        VisualKind::Rcd => 11,
        VisualKind::Contactor => 12,
        VisualKind::Ssr => 13,
        VisualKind::PsuHdr => 20,
        VisualKind::PlcCpu => 21,
        VisualKind::PlcIo => 22,
        VisualKind::ExiBarrier => 23,
        VisualKind::EthSwitch => 24,
        VisualKind::RelayPlug => 25,
        VisualKind::RelaySlim => if prefix == "KV" { 14 } else { 26 },
        VisualKind::Vfd => 30,
        VisualKind::PsuNdr => 31,
    }
}

/// Разрешает реальные паспортные габариты (Ш×В×Г мм), тепловые/дуговые зазоры и тип чертежа устройства.
pub fn resolve_device_cad(db: Option<&Item>, row: &ExportRow) -> Option<DeviceCadSpec> {
    let nl = row.n.to_lowercase();
    let sku_l = row.s.to_lowercase();
    let cid = db.map(|x| x.c.as_str()).unwrap_or("");

    // Пропускаем шкафы, кабели, лотки, клеммы, HMI-двери, полевые датчики/светильники/арматуру КВТ/РОСМА/ГОРЭЛТЕХ
    if matches!(
        cid,
        "p_cab" | "dk_enc" | "sd_cab" | "enc" | "x_cab" | "rt_cab" | "fn_clim" | "sg_clim" | "gt_ex"
            | "c_power" | "c_ctrl" | "c_lug" | "t_gland" | "u_pipe" | "u_tray" | "u_chan"
            | "o_term" | "cw_term" | "st_term" | "kl_term" | "dg_term" | "mt_term" | "px_term" | "wg_term" | "wm_term"
            | "tk_sens" | "wt_hmi" | "o_hmi" | "m_hmi" | "zz_gnd" | "tl_heat" | "sv_led" | "vt_led" | "sp_cab" | "rm_kip"
    ) || nl.contains("шкаф")
        || nl.contains("корпус щмп")
        || nl.contains("кабель")
        || nl.contains("провод ")
        || nl.contains("наконеч")
        || nl.contains("гильз")
        || nl.contains("кабельный ввод")
        || nl.contains("сальник")
        || nl.contains("термоусад")
        || nl.contains("гофротруб")
        || nl.contains("лоток")
        || nl.contains("термопаст")
        || nl.contains("крышка")
        || nl.contains("перемычк")
        || nl.contains("маркиров")
        || nl.contains("светильник")
        || nl.contains("датчик")
        || nl.contains("термопреобразовател")
        || nl.contains("преобразователь давлен")
        || nl.contains("расходомер")
        || nl.contains("манометр")
        || nl.contains("термометр")
        || nl.contains("панель оператора")
        || sku_l.starts_with("etg-")
        || sku_l.starts_with("аир-")
        || sku_l.starts_with("тсп-")
        || sku_l.starts_with("тха-")
        || sku_l.starts_with("ддм-")
        || sku_l.starts_with("рд-2")
        || sku_l.starts_with("рд-016")
        || sku_l.starts_with("сду-")
        || sku_l.starts_with("эм-профи")
        || sku_l.starts_with("эрсв-")
        || sku_l.starts_with("урсв-")
        || sku_l.contains("тпс-")
        || sku_l.starts_with("дтк-")
        || sku_l.starts_with("дтн-")
        || sku_l.starts_with("ншив")
        || sku_l.starts_with("ншви")
        || sku_l.starts_with("тмл-")
        || sku_l.starts_with("гмл-")
        || sku_l.starts_with("тут-")
        || sku_l.starts_with("din-th35")
        || sku_l.starts_with("шни-")
    {
        return None;
    }

    let poles = parse_poles(db, &nl, &sku_l);
    let cur = extract_cur_a(db, &nl);

    // 1. Силовые автоматические выключатели в литом корпусе (MCCB / ACB) — реальные габариты серий!
    if matches!(cid, "mccb" | "acb" | "k_power" | "kn_pwr" | "hy_pwr")
        || nl.contains("литом корпусе")
        || nl.contains("силовой автомат")
        || sku_l.contains("ва88")
        || sku_l.contains("optimat d")
        || sku_l.contains("ва-99")
        || sku_l.contains("nm8")
        || sku_l.contains("nsx")
        || sku_l.contains("tmax")
    {
        let p4 = poles >= 4;
        let (w, h, d, arc_t, heat, series): (f64, f64, f64, f64, f64, &str) =
            if sku_l.contains("ва88-32") || (cur <= 125.0 && sku_l.contains("ва88")) {
                (if p4 { 98.0 } else { 76.0 }, 120.0, 92.0, 50.0, 9.0, "IEK ВА88-32")
            } else if sku_l.contains("ва88-35") || (cur <= 250.0 && sku_l.contains("ва88")) {
                (if p4 { 140.0 } else { 105.0 }, 170.0, 135.0, 65.0, 14.0, "IEK ВА88-35")
            } else if sku_l.contains("ва88-37") || (cur <= 400.0 && sku_l.contains("ва88")) {
                (if p4 { 184.0 } else { 140.0 }, 254.0, 135.0, 80.0, 22.0, "IEK ВА88-37")
            } else if sku_l.contains("ва88-40") || sku_l.contains("ва88") {
                (if p4 { 280.0 } else { 210.0 }, 268.0, 155.0, 90.0, 32.0, "IEK ВА88-40")
            } else if sku_l.contains("optimat d") || nl.contains("optimat d") {
                if cur <= 250.0 {
                    (if p4 { 140.0 } else { 105.0 }, 162.5, 108.0, 60.0, 13.0, "КЭАЗ OptiMat D100/250")
                } else {
                    (if p4 { 185.0 } else { 140.0 }, 256.0, 138.0, 80.0, 24.0, "КЭАЗ OptiMat D400/630")
                }
            } else if cur <= 125.0 {
                (if p4 { 100.0 } else { 76.0 }, 130.0, 92.0, 50.0, 9.5, "MCCB габарит 100/125А")
            } else if cur <= 250.0 {
                (if p4 { 140.0 } else { 105.0 }, 165.0, 112.0, 65.0, 14.0, "MCCB габарит 160/250А")
            } else if cur <= 400.0 {
                (if p4 { 185.0 } else { 140.0 }, 255.0, 135.0, 80.0, 22.0, "MCCB габарит 400А")
            } else {
                (if p4 { 210.0 } else { 185.0 }, 270.0, 155.0, 95.0, 30.0, "MCCB габарит 630А")
            };
        return Some(DeviceCadSpec {
            prefix: "QF",
            width_mm: w,
            height_mm: h,
            depth_mm: d,
            top_clear_mm: arc_t,
            bot_clear_mm: 40.0,
            side_clear_mm: 10.0,
            heat_w: heat,
            poles: poles.max(3),
            mount_type: "plate",
            visual: VisualKind::Mccb,
            zone: 0,
            fill: "#fee2e2",
            stroke: "#991b1b",
            cad_ref: format!("{series} · {w:.0}×{h:.0}×{d:.0} мм"),
        });
    }

    // 2. Преобразователи частоты (ПЧ / VFD) — реальные габариты по типоразмерам кВт + 100 мм охл.!
    if matches!(cid, "v_vfd" | "v_mcd" | "o_drive" | "m_drive" | "eh_drv" | "in_drv" | "iv_drv" | "si_drv" | "dl_drv" | "vs_drv" | "rd_drv")
        || nl.contains("преобразователь частоты")
        || nl.contains("пчв")
        || sku_l.contains("gd20")
        || sku_l.contains("vf-51")
        || sku_l.contains("vf-101")
        || sku_l.starts_with("isd")
        || sku_l.starts_with("ibd")
        || sku_l.starts_with("itd")
        || sku_l.starts_with("a650")
        || sku_l.starts_with("m680")
    {
        let kw = extract_vfd_kw(db, &nl, &sku_l);
        let (w, h, d, series) = if sku_l.starts_with("isd") || (row.b == "iv" && sku_l.contains("isd")) {
            if kw <= 0.75 { (72.0, 141.0, 125.0, "INNOVERT ISD mini Plus") }
            else if kw <= 2.2 { (82.0, 151.0, 138.0, "INNOVERT ISD mini Plus") }
            else { (100.0, 175.0, 150.0, "INNOVERT ISD") }
        } else if sku_l.starts_with("ibd") || (row.b == "iv" && sku_l.contains("ibd")) {
            if kw <= 2.2 { (85.0, 155.0, 142.0, "INNOVERT IBD") }
            else if kw <= 7.5 { (125.0, 215.0, 165.0, "INNOVERT IBD") }
            else { (150.0, 265.0, 180.0, "INNOVERT IBD") }
        } else if sku_l.starts_with("itd") || (row.b == "iv" && sku_l.contains("itd")) {
            if kw <= 15.0 { (165.0, 295.0, 188.0, "INNOVERT ITD") }
            else if kw <= 30.0 { (195.0, 345.0, 210.0, "INNOVERT ITD") }
            else { (240.0, 415.0, 238.0, "INNOVERT ITD") }
        } else if sku_l.starts_with("a650") || sku_l.starts_with("m680") || (row.b == "m" && cid == "m_drive") {
            let ser = if sku_l.starts_with("m680") { "ONI M680" } else { "ONI A650" };
            if kw <= 2.2 { (85.0, 142.0, 125.0, ser) }
            else if kw <= 7.5 { (100.0, 185.0, 152.0, ser) }
            else if kw <= 15.0 { (145.0, 260.0, 175.0, ser) }
            else { (185.0, 320.0, 205.0, ser) }
        } else if sku_l.contains("пчв1") {
            if kw <= 0.75 { (65.0, 177.0, 148.0, "ОВЕН ПЧВ1-Т1") }
            else if kw <= 2.2 { (75.0, 202.0, 163.0, "ОВЕН ПЧВ1-Т2") }
            else if kw <= 7.5 { (130.0, 320.0, 161.0, "ОВЕН ПЧВ1-Т3") }
            else { (170.0, 342.5, 183.0, "ОВЕН ПЧВ1-Т4") }
        } else if sku_l.contains("пчв3") {
            if kw <= 2.2 { (76.0, 200.0, 155.0, "ОВЕН ПЧВ3-Т1") }
            else if kw <= 7.5 { (100.0, 242.0, 155.0, "ОВЕН ПЧВ3-Т2") }
            else { (116.0, 320.0, 175.0, "ОВЕН ПЧВ3-Т3") }
        } else if kw <= 2.2 {
            (80.0, 185.0, 141.0, "ПЧ 0.4–2.2 кВт")
        } else if kw <= 7.5 {
            (126.0, 220.0, 166.0, "ПЧ 4–7.5 кВт")
        } else if kw <= 15.0 {
            (146.0, 256.0, 182.0, "ПЧ 11–15 кВт")
        } else if kw <= 30.0 {
            (185.0, 310.0, 205.0, "ПЧ 18.5–30 кВт")
        } else {
            (225.0, 390.0, 235.0, "ПЧ 37–75 кВт")
        };
        return Some(DeviceCadSpec {
            prefix: "UZ",
            width_mm: w,
            height_mm: h,
            depth_mm: d,
            top_clear_mm: 100.0,
            bot_clear_mm: 100.0,
            side_clear_mm: 20.0,
            heat_w: (kw * 32.0).max(25.0),
            poles: if kw >= 3.0 { 3 } else { 1 },
            mount_type: "plate",
            visual: VisualKind::Vfd,
            zone: 3,
            fill: "#ede9fe",
            stroke: "#5b21b6",
            cad_ref: format!("{series} ({kw} кВт) · {w:.0}×{h:.0}×{d:.0} мм"),
        });
    }

    // 3. Барьеры искрозащиты Exi (КонтрАвт КА5000Ex 12.5×114.5×112.5 мм, ЭЛЕМЕР-БРИЗ 17.5×114.5×99 мм)
    if cid == "ka_exi"
        || nl.contains("барьер искро")
        || sku_l.contains("бриз")
        || (sku_l.contains("ка5") && sku_l.contains("ex"))
    {
        let (w, h, d, heat, cref) = if sku_l.contains("бриз") || row.b == "el" {
            (17.5, 114.5, 99.0, 1.8, "ЭЛЕМЕР-БРИЗ (Exi) · 17.5×114.5×99 мм")
        } else {
            (12.5, 114.5, 112.5, 1.5, "КонтрАвт КА5000Ex · 12.5×114.5×112.5 мм")
        };
        return Some(DeviceCadSpec {
            prefix: "A",
            width_mm: w,
            height_mm: h,
            depth_mm: d,
            top_clear_mm: 30.0,
            bot_clear_mm: 30.0,
            side_clear_mm: 0.0,
            heat_w: heat,
            poles: 1,
            mount_type: "din",
            visual: VisualKind::ExiBarrier,
            zone: 2,
            fill: "#e0f2fe",
            stroke: "#0284c7",
            cad_ref: cref.into(),
        });
    }

    // 4. Модули ввода-вывода ПЛК (ОВЕН МВ210/МУ210/МК210, Siemens SM, Regul, АБАК, МЗТА Контар MD/MR/ME, ONI)
    if matches!(cid, "o_io" | "r_io" | "b_io" | "w_io")
        || nl.contains("модуль ввода")
        || nl.contains("модуль вывода")
        || nl.contains("модуль дискрет")
        || nl.contains("модуль аналог")
        || nl.contains("модуль расширен")
        || sku_l.contains("мв210")
        || sku_l.contains("му210")
        || sku_l.contains("мк210")
        || sku_l.contains("мв110")
        || sku_l.contains("му110")
        || sku_l.contains("sm 12")
        || sku_l.contains("cm 12")
        || sku_l.contains("wbio")
        || sku_l.starts_with("md8")
        || sku_l.starts_with("mr8")
        || sku_l.starts_with("me8")
        || (sku_l.starts_with("plc-m-") && !sku_l.contains("cpu"))
        || (sku_l.starts_with("plr-s-e"))
    {
        let (w, h, d, clr, series) = if sku_l.contains("мв210") || sku_l.contains("му210") || sku_l.contains("мк210") {
            let wide = sku_l.contains("-214") || sku_l.contains("-403") || nl.contains("32");
            (if wide { 82.0 } else { 42.0 }, 124.0, 83.0, 50.0, "ОВЕН Mx210")
        } else if sku_l.contains("мв110") || sku_l.contains("му110") {
            (63.0, 110.0, 73.0, 40.0, "ОВЕН Mx110")
        } else if sku_l.starts_with("md8") || sku_l.starts_with("mr8") || sku_l.starts_with("me8") || row.b == "mz" {
            (70.0, 90.0, 65.0, 35.0, "МЗТА Контар I/O")
        } else if sku_l.starts_with("plc-m-") || sku_l.starts_with("plr-s-e") {
            (35.6, 90.0, 68.0, 35.0, "ONI I/O DIN")
        } else if sku_l.contains("sm 12") || sku_l.contains("cm 12") || row.b == "si" {
            let wide = nl.contains("16di/16do") || nl.contains("16/16") || nl.contains("32");
            (if wide { 70.0 } else { 45.0 }, 100.0, 75.0, 25.0, "Siemens S7-1200 SM")
        } else if row.b == "r" || nl.contains("regul") {
            if sku_l.contains("r050") { (14.0, 100.0, 76.0, 30.0, "Regul R050 IO") }
            else { (40.0, 180.0, 145.0, 50.0, "Regul R500 IO") }
        } else if row.b == "b" || nl.contains("абак") {
            (35.0, 145.0, 130.0, 40.0, "АБАК К2/К3 IO")
        } else {
            (42.0, 120.0, 83.0, 40.0, "Модуль в/в DIN")
        };
        return Some(DeviceCadSpec {
            prefix: "A",
            width_mm: w,
            height_mm: h,
            depth_mm: d,
            top_clear_mm: clr,
            bot_clear_mm: clr,
            side_clear_mm: 0.0,
            heat_w: 4.0,
            poles: 1,
            mount_type: "din",
            visual: VisualKind::PlcIo,
            zone: 2,
            fill: "#d1fae5",
            stroke: "#047857",
            cad_ref: format!("{series} · {w:.0}×{h:.0}×{d:.0} мм"),
        });
    }

    // 5. ПЛК / Программируемые реле / Блоки автоматики (ОВЕН, ONI PLR-S/PLC-M, МЗТА Контар, ПРОМА БЗК/СУ, Siemens, Regul, АБАК)
    if matches!(cid, "o_plc" | "r_plc" | "b_plc" | "m_plc" | "w_plc" | "g_plc" | "si_plc" | "dl_plc" | "td_auto" | "mz_plc" | "pm_kip")
        || nl.contains("плк")
        || nl.contains("пр200")
        || nl.contains("пр103")
        || sku_l.starts_with("plr-")
        || sku_l.starts_with("plc-m")
        || sku_l.starts_with("plc-430")
        || sku_l.starts_with("mc8")
        || sku_l.starts_with("mc12")
        || sku_l.starts_with("komega")
        || sku_l.starts_with("бзк-")
        || sku_l.starts_with("су-01")
        || sku_l.contains("cpu 12")
        || sku_l.contains("cpu 15")
        || nl.contains("контроллер")
        || nl.contains("сигнализатор уровн")
        || nl.contains("блок защит")
        || nl.contains("буэп")
    {
        let (w, h, d, clr, series): (f64, f64, f64, f64, &str) = if sku_l.starts_with("plr-s-cpu-10") {
            (71.2, 90.0, 58.0, 35.0, "ONI PLR-S (4M)")
        } else if sku_l.starts_with("plr-s") || sku_l.starts_with("plr-m") {
            (124.6, 90.0, 58.0, 35.0, "ONI PLR-S/M (7M)")
        } else if sku_l.starts_with("plc-m-cpu-14") {
            (70.0, 90.0, 75.0, 40.0, "ONI PLC-M-14")
        } else if sku_l.starts_with("plc-m") || sku_l.starts_with("plc-430") {
            (110.0, 90.0, 75.0, 40.0, "ONI PLC-M/430")
        } else if sku_l.starts_with("mc8") || sku_l.starts_with("mc12") {
            (140.0, 90.0, 65.0, 40.0, "МЗТА Контар MC8/12")
        } else if sku_l.starts_with("komega-pro") {
            (140.0, 90.0, 65.0, 40.0, "МЗТА KOMEGA-Pro")
        } else if sku_l.starts_with("komega") || row.b == "mz" {
            (105.0, 90.0, 65.0, 40.0, "МЗТА Контар / KOMEGA")
        } else if sku_l.starts_with("бзк-") {
            (105.0, 90.0, 65.0, 35.0, "ПРОМА БЗК-М")
        } else if sku_l.starts_with("су-01") || row.b == "pm" {
            (70.0, 90.0, 65.0, 35.0, "ПРОМА СУ-01")
        } else if sku_l.contains("плк210") {
            (105.0, 124.0, 83.0, 50.0, "ОВЕН ПЛК210")
        } else if sku_l.contains("плк200") {
            (105.0, 124.0, 83.0, 50.0, "ОВЕН ПЛК200")
        } else if sku_l.contains("пр200") || sku_l.contains("пр205") {
            (123.0, 90.0, 58.0, 35.0, "ОВЕН ПР200 (7M)")
        } else if sku_l.contains("плк110") {
            if sku_l.contains("-60") { (208.0, 114.0, 83.0, 45.0, "ОВЕН ПЛК110-60 [М02]") }
            else { (140.0, 114.0, 83.0, 45.0, "ОВЕН ПЛК110-30 [М02]") }
        } else if sku_l.contains("1215") || sku_l.contains("1217") {
            (130.0, 100.0, 75.0, 25.0, "Siemens S7-1200 CPU 1215C")
        } else if sku_l.contains("1214") {
            (110.0, 100.0, 75.0, 25.0, "Siemens S7-1200 CPU 1214C")
        } else if sku_l.contains("1212") || sku_l.contains("1211") {
            (90.0, 100.0, 75.0, 25.0, "Siemens S7-1200 CPU 1212C")
        } else if row.b == "r" || nl.contains("regul") {
            (40.0, 180.0, 145.0, 50.0, "Regul R500 CPU")
        } else if row.b == "b" || nl.contains("абак") {
            (60.0, 145.0, 140.0, 45.0, "АБАК ПЛК К2/К3")
        } else {
            (105.0, 120.0, 83.0, 40.0, "ПЛК DIN")
        };
        let w_str = if (w - w.round()).abs() < 0.05 {
            format!("{w:.0}")
        } else {
            format!("{w:.1}")
        };
        return Some(DeviceCadSpec {
            prefix: "A",
            width_mm: w,
            height_mm: h,
            depth_mm: d,
            top_clear_mm: clr,
            bot_clear_mm: clr,
            side_clear_mm: 0.0,
            heat_w: 8.5,
            poles: 1,
            mount_type: "din",
            visual: VisualKind::PlcCpu,
            zone: 2,
            fill: "#dcfce7",
            stroke: "#15803d",
            cad_ref: format!("{series} · {w_str}×{h:.0}×{d:.0} мм"),
        });
    }

    // 5b. Стабилизаторы ИнСтаб и ИБП ГК «Штиль» (настенные / панельные / стоечные — реальные габариты и охл.!)
    if cid == "sl_ups"
        || row.b == "sl"
        || sku_l.starts_with("is550")
        || sku_l.starts_with("is1000")
        || sku_l.starts_with("is1500")
        || sku_l.starts_with("is3500")
        || sku_l.starts_with("is5000")
        || sku_l.starts_with("is10000")
        || sku_l.starts_with("is3310")
        || sku_l.starts_with("st110")
        || sku_l.starts_with("st3310")
        || sku_l.starts_with("bmt-")
    {
        let (w, h, d, clr, heat, mnt, series): (f64, f64, f64, f64, f64, &'static str, &str) =
            if sku_l.starts_with("is550") {
                (155.0, 245.0, 82.0, 50.0, 22.0, "plate", "Штиль ИнСтаб IS550")
            } else if sku_l.starts_with("is1000") {
                (165.0, 265.0, 86.0, 60.0, 38.0, "plate", "Штиль ИнСтаб IS1000")
            } else if sku_l.starts_with("is1500") {
                (195.0, 300.0, 96.0, 70.0, 55.0, "plate", "Штиль ИнСтаб IS1500")
            } else if sku_l.starts_with("is3500") {
                (220.0, 375.0, 115.0, 80.0, 95.0, "plate", "Штиль ИнСтаб IS3500")
            } else if sku_l.starts_with("is5000") {
                (270.0, 430.0, 140.0, 100.0, 130.0, "plate", "Штиль ИнСтаб IS5000")
            } else if sku_l.starts_with("is10000") {
                (440.0, 132.0, 395.0, 100.0, 210.0, "plate", "Штиль ИнСтаб IS10000 (3U)")
            } else if sku_l.starts_with("is3310") {
                (440.0, 176.0, 480.0, 100.0, 240.0, "plate", "Штиль ИнСтаб IS3310RT (4U)")
            } else if sku_l.starts_with("st1101") {
                (144.0, 215.0, 336.0, 80.0, 75.0, "plate", "Штиль ИБП ST1101L")
            } else if sku_l.starts_with("st1102") || sku_l.starts_with("st1103") {
                (190.0, 318.0, 369.0, 100.0, 140.0, "plate", "Штиль ИБП ST1102L/1103L")
            } else if sku_l.starts_with("st1106") {
                (190.0, 368.0, 442.0, 100.0, 220.0, "plate", "Штиль ИБП ST1106L")
            } else if sku_l.starts_with("st3310") {
                (250.0, 530.0, 580.0, 100.0, 340.0, "plate", "Штиль ИБП ST3310L")
            } else if sku_l.starts_with("bmt-") {
                (190.0, 318.0, 369.0, 60.0, 15.0, "plate", "Штиль БМ АКБ BMT")
            } else {
                (165.0, 265.0, 90.0, 60.0, 40.0, "plate", "ГК Штиль ИБП/Стаб.")
            };
        return Some(DeviceCadSpec {
            prefix: "G",
            width_mm: w,
            height_mm: h,
            depth_mm: d,
            top_clear_mm: clr,
            bot_clear_mm: clr,
            side_clear_mm: 15.0,
            heat_w: heat,
            poles: if sku_l.contains("3310") { 3 } else { 1 },
            mount_type: mnt,
            visual: VisualKind::PsuNdr,
            zone: 3,
            fill: "#fef3c7",
            stroke: "#92400e",
            cad_ref: format!("{series} · {w:.0}×{h:.0}×{d:.0} мм"),
        });
    }

    // 6. Блоки питания DIN (Mean Well HDR / NDR / SDR / ОВЕН БП60Б / БП120К / SITOP)
    if matches!(cid, "mw_din" | "mw_psu" | "psu" | "o_comm" | "ar_psu" | "ba_ups" | "im_ups")
        || nl.contains("блок питания")
        || sku_l.contains("hdr-")
        || sku_l.contains("ndr-")
        || sku_l.contains("sdr-")
        || sku_l.contains("edr-")
        || sku_l.contains("бп60")
        || sku_l.contains("бп120")
        || sku_l.contains("бп30")
    {
        let pw = extract_power_w(db, &nl, &sku_l);
        if sku_l.contains("hdr-") || sku_l.contains("бп60") || sku_l.contains("бп30") || sku_l.contains("бп15") {
            let (w, h, d, series) = if sku_l.contains("бп60") {
                (72.0, 90.0, 58.0, "ОВЕН БП60Б-Д4")
            } else if pw <= 15.0 {
                (17.5, 90.0, 54.5, "Mean Well HDR-15 (1M)")
            } else if pw <= 30.0 {
                (35.0, 90.0, 54.5, "Mean Well HDR-30 (2M)")
            } else if pw <= 60.0 {
                (52.5, 90.0, 54.5, "Mean Well HDR-60 (3M)")
            } else if pw <= 100.0 {
                (70.0, 90.0, 54.5, "Mean Well HDR-100 (4M)")
            } else {
                (105.0, 90.0, 54.5, "Mean Well HDR-150 (6M)")
            };
            return Some(DeviceCadSpec {
                prefix: "G",
                width_mm: w,
                height_mm: h,
                depth_mm: d,
                top_clear_mm: 40.0,
                bot_clear_mm: 40.0,
                side_clear_mm: 5.0,
                heat_w: (pw * 0.14).max(4.0),
                poles: 1,
                mount_type: "din",
                visual: VisualKind::PsuHdr,
                zone: 2,
                fill: "#fef3c7",
                stroke: "#b45309",
                cad_ref: format!("{series} · {w:.1}×{h:.0}×{d:.1} мм"),
            });
        } else {
            let (w, h, d, series) = if sku_l.contains("бп120") {
                (52.5, 124.0, 84.0, "ОВЕН БП120К")
            } else if pw <= 75.0 {
                (32.0, 125.2, 102.0, "Mean Well NDR-75")
            } else if pw <= 120.0 {
                (40.0, 125.2, 113.5, "Mean Well NDR-120")
            } else if pw <= 240.0 {
                (63.0, 125.2, 113.5, "Mean Well NDR-240")
            } else {
                (85.5, 125.2, 128.5, "Mean Well NDR-480")
            };
            return Some(DeviceCadSpec {
                prefix: "G",
                width_mm: w,
                height_mm: h,
                depth_mm: d,
                top_clear_mm: 50.0,
                bot_clear_mm: 50.0,
                side_clear_mm: 10.0,
                heat_w: (pw * 0.12).max(10.0),
                poles: 1,
                mount_type: "din",
                visual: VisualKind::PsuNdr,
                zone: 3,
                fill: "#fef3c7",
                stroke: "#92400e",
                cad_ref: format!("{series} · {w:.1}×{h:.1}×{d:.1} мм"),
            });
        }
    }

    // 7. Промышленные Ethernet-коммутаторы (Moxa EDS / Kyland / QTECH)
    if matches!(cid, "mx_eth" | "ky_eth" | "qt_eth" | "mx_com")
        || nl.contains("коммутатор")
        || sku_l.contains("eds-")
        || sku_l.contains("sicom")
        || sku_l.contains("qsw-")
        || sku_l.contains("mgate")
    {
        let (w, h, d, series) = if sku_l.contains("eds-205") || nl.contains("5-порт") || nl.contains("5 порт") {
            (25.0, 100.0, 86.5, "Moxa EDS-205")
        } else if sku_l.contains("eds-408") || sku_l.contains("sicom") || nl.contains("управляемый") {
            (53.6, 135.0, 105.0, "Коммутатор упр. DIN")
        } else {
            (40.0, 100.0, 86.5, "Moxa EDS-208")
        };
        return Some(DeviceCadSpec {
            prefix: "U",
            width_mm: w,
            height_mm: h,
            depth_mm: d,
            top_clear_mm: 35.0,
            bot_clear_mm: 35.0,
            side_clear_mm: 5.0,
            heat_w: 6.5,
            poles: 1,
            mount_type: "din",
            visual: VisualKind::EthSwitch,
            zone: 2,
            fill: "#e0f2fe",
            stroke: "#0369a1",
            cad_ref: format!("{series} · {w:.1}×{h:.0}×{d:.1} мм"),
        });
    }

    // 8. Счётчики, тепловычислители Взлёт ТСРВ и технологические регистраторы ЭЛЕМЕР РМТ
    if matches!(cid, "q_meter" | "mr_meter" | "vz_kip")
        || nl.contains("счетчик")
        || nl.contains("счётчик")
        || sku_l.contains("тсрв")
        || nl.contains("тепловычислител")
        || sku_l.starts_with("рмт-")
        || sku_l.starts_with("рмт ")
    {
        let (w, h, d, mnt, pref, heat, series): (f64, f64, f64, &'static str, &'static str, f64, &str) =
            if sku_l.contains("тсрв-024") {
                (205.0, 165.0, 78.0, "plate", "P", 4.0, "Взлёт ТСРВ-024М")
            } else if sku_l.contains("тсрв") || row.b == "vz" {
                (175.0, 140.0, 68.0, "plate", "P", 3.5, "Взлёт ТСРВ-043/042")
            } else if sku_l.contains("рмт-69") || sku_l.contains("рмт 69") {
                (144.0, 144.0, 155.0, "plate", "PR", 14.0, "ЭЛЕМЕР РМТ-69L")
            } else if sku_l.starts_with("рмт-") || sku_l.starts_with("рмт ") {
                (144.0, 144.0, 135.0, "plate", "PR", 12.0, "ЭЛЕМЕР РМТ-59М")
            } else if sku_l.contains("234") {
                (174.0, 288.5, 78.0, "plate", "WH", 2.0, "Меркурий 234")
            } else if sku_l.contains("230") {
                (170.0, 258.0, 75.0, "plate", "WH", 2.0, "Меркурий 230")
            } else if sku_l.contains("231") {
                if sku_l.contains("ш") { (120.0, 91.0, 66.0, "din", "WH", 2.0, "Меркурий 231Ш") }
                else { (157.0, 142.0, 74.0, "din", "WH", 2.0, "Меркурий 231") }
            } else if sku_l.contains("ce301") || sku_l.contains("се301") || nl.contains("3-фаз") || nl.contains("трёхфаз") {
                (143.0, 113.0, 72.5, "din", "WH", 2.0, "Энергомера CE301 R33")
            } else {
                (89.0, 110.0, 72.5, "din", "WH", 2.0, "Энергомера CE102M R5")
            };
        return Some(DeviceCadSpec {
            prefix: pref,
            width_mm: w,
            height_mm: h,
            depth_mm: d,
            top_clear_mm: 35.0,
            bot_clear_mm: 40.0,
            side_clear_mm: 10.0,
            heat_w: heat,
            poles: if pref == "WH" && w > 110.0 { 3 } else { 1 },
            mount_type: mnt,
            visual: VisualKind::Meter,
            zone: 0,
            fill: "#f1f5f9",
            stroke: "#334155",
            cad_ref: format!("{series} · {w:.0}×{h:.0}×{d:.0} мм"),
        });
    }

    // 9. Твердотельные реле SSR с радиатором
    if (cid == "kp_ssr" && nl.contains("твердотельн"))
        || nl.contains("твердотельн")
        || sku_l.starts_with("hd-")
        || sku_l.starts_with("ht-")
    {
        return Some(DeviceCadSpec {
            prefix: "K",
            width_mm: 45.0,
            height_mm: 100.0,
            depth_mm: 105.0,
            top_clear_mm: 50.0,
            bot_clear_mm: 50.0,
            side_clear_mm: 10.0,
            heat_w: 18.0,
            poles: 1,
            mount_type: "din",
            visual: VisualKind::Ssr,
            zone: 1,
            fill: "#ffe4e6",
            stroke: "#be123c",
            cad_ref: "ТТР с радиатором DIN · 45×100×105 мм".into(),
        });
    }

    // 10. УЗО / АВДТ (IEK АВДТ32 36×80×74 мм, 4P 72×80×74 мм)
    if matches!(cid, "uzo" | "avdt" | "sd_uzo") || nl.contains("узо") || nl.contains("авдт") || nl.contains("дифавтом") {
        let p = poles.max(2);
        let w = (p as f64) * 18.0;
        let h = 81.0;
        let d = 74.0;
        return Some(DeviceCadSpec {
            prefix: "QFD",
            width_mm: w,
            height_mm: h,
            depth_mm: d,
            top_clear_mm: 25.0,
            bot_clear_mm: 25.0,
            side_clear_mm: 0.0,
            heat_w: (p as f64) * 1.6,
            poles: p,
            mount_type: "din",
            visual: VisualKind::Rcd,
            zone: 1,
            fill: "#ffedd5",
            stroke: "#c2410c",
            cad_ref: format!("АВДТ/УЗО {p}P ({p}M) · {w:.0}×{h:.0}×{d:.0} мм"),
        });
    }

    // 11. УЗИП (ОПС1 1–4M: 18×90×65 мм на модуль)
    if cid == "surge" || nl.contains("узип") || sku_l.contains("опс1") {
        let p = poles.max(2);
        let w = (p as f64) * 18.0;
        return Some(DeviceCadSpec {
            prefix: "FV",
            width_mm: w,
            height_mm: 90.0,
            depth_mm: 65.0,
            top_clear_mm: 25.0,
            bot_clear_mm: 25.0,
            side_clear_mm: 0.0,
            heat_w: 0.5,
            poles: p,
            mount_type: "din",
            visual: VisualKind::Spd,
            zone: 0,
            fill: "#fef9c3",
            stroke: "#a16207",
            cad_ref: format!("УЗИП {p}P ({p}M) · {w:.0}×90×65 мм"),
        });
    }

    // 12. Выключатели нагрузки / рубильники (ВН-32, ВР32)
    if matches!(cid, "vn" | "k_switch") || nl.contains("выключатель нагрузки") || nl.contains("рубильник") {
        let p = poles.max(2);
        let (w, h, d, mnt, series) = if cur >= 100.0 || sku_l.contains("вр32") {
            (115.0, 140.0, 105.0, "plate", "Рубильник ВР32")
        } else {
            ((p as f64) * 18.0, 81.0, 74.0, "din", "ВН-32 DIN")
        };
        return Some(DeviceCadSpec {
            prefix: "QS",
            width_mm: w,
            height_mm: h,
            depth_mm: d,
            top_clear_mm: 30.0,
            bot_clear_mm: 30.0,
            side_clear_mm: 0.0,
            heat_w: (p as f64) * 1.2,
            poles: p,
            mount_type: mnt,
            visual: VisualKind::LoadSwitch,
            zone: 0,
            fill: "#f1f5f9",
            stroke: "#334155",
            cad_ref: format!("{series} {p}P · {w:.0}×{h:.0}×{d:.0} мм"),
        });
    }

    // 13. Контакторы и пускатели (IEK КМИ / EKF КМЭ / LC1D — 4 габарита по току!)
    if cid == "km" || nl.contains("контактор") || nl.contains("пускатель") || sku_l.contains("кми-") || sku_l.contains("кмэ-") || sku_l.contains("lc1d") {
        let (w, h, d, heat, grp) = if cur <= 18.0 {
            (45.0, 75.0, 82.0, 3.5, "КМИ/LC1D 9–18А")
        } else if cur <= 32.0 {
            (56.0, 84.0, 93.0, 4.8, "КМИ/LC1D 25–32А")
        } else if cur <= 65.0 {
            (75.0, 128.0, 114.0, 8.0, "КМИ/LC1D 40–65А")
        } else {
            (86.0, 128.0, 125.0, 12.0, "КМИ/LC1D 80–95А")
        };
        return Some(DeviceCadSpec {
            prefix: "KM",
            width_mm: w,
            height_mm: h,
            depth_mm: d,
            top_clear_mm: 30.0,
            bot_clear_mm: 30.0,
            side_clear_mm: 2.0,
            heat_w: heat,
            poles: 3,
            mount_type: "din",
            visual: VisualKind::Contactor,
            zone: 1,
            fill: "#dbeafe",
            stroke: "#1d4ed8",
            cad_ref: format!("{grp} · {w:.0}×{h:.0}×{d:.0} мм"),
        });
    }

    // 14. Реле промежуточные, узкие модули СТЭЗ РПМ (6.2 мм), Меандр УЗМ-51М (35 мм), Finder/Shenler/Omron
    if matches!(cid, "relay" | "sh_rel" | "st_rel" | "fn_rel" | "k_rel" | "z_prot" | "nv_rel" | "om_auto" | "ra_rel")
        || nl.contains("реле")
        || nl.contains("узм")
        || sku_l.contains("рпм")
        || sku_l.contains("рнл-")
    {
        if sku_l.contains("рпм-1") || nl.contains("6.2 мм") || nl.contains("6,2 мм") || nl.contains("узкое реле") {
            return Some(DeviceCadSpec {
                prefix: "K",
                width_mm: 6.2,
                height_mm: 80.0,
                depth_mm: 94.0,
                top_clear_mm: 20.0,
                bot_clear_mm: 20.0,
                side_clear_mm: 0.0,
                heat_w: 0.6,
                poles: 1,
                mount_type: "din",
                visual: VisualKind::RelaySlim,
                zone: 2,
                fill: "#fae8ff",
                stroke: "#86198f",
                cad_ref: "СТЭЗ РПМ-1 (узкое) · 6.2×80×94 мм".into(),
            });
        } else if sku_l.contains("узм") || nl.contains("реле напряжения") || nl.contains("контроля фаз") || sku_l.contains("рнпп") {
            let w = if nl.contains("3-фаз") || nl.contains("ркф") || sku_l.contains("рнпп") { 52.5 } else { 35.0 };
            return Some(DeviceCadSpec {
                prefix: "KV",
                width_mm: w,
                height_mm: 85.0,
                depth_mm: 66.0,
                top_clear_mm: 25.0,
                bot_clear_mm: 25.0,
                side_clear_mm: 0.0,
                heat_w: 1.5,
                poles: if w > 40.0 { 3 } else { 2 },
                mount_type: "din",
                visual: VisualKind::RelaySlim,
                zone: 1,
                fill: "#f3e8ff",
                stroke: "#7e22ce",
                cad_ref: format!("Реле контроля DIN · {w:.0}×85×66 мм"),
            });
        } else {
            let (w, h, d, series) = if sku_l.contains("55.34") || sku_l.contains("rke4") || sku_l.contains("my4") {
                (27.0, 78.0, 74.0, "Реле 4CO на колодке DIN")
            } else {
                (15.8, 78.0, 72.0, "Реле 1–2CO на колодке DIN")
            };
            return Some(DeviceCadSpec {
                prefix: "K",
                width_mm: w,
                height_mm: h,
                depth_mm: d,
                top_clear_mm: 20.0,
                bot_clear_mm: 20.0,
                side_clear_mm: 0.0,
                heat_w: 1.0,
                poles: 1,
                mount_type: "din",
                visual: VisualKind::RelayPlug,
                zone: 2,
                fill: "#fae8ff",
                stroke: "#86198f",
                cad_ref: format!("{series} · {w:.1}×{h:.0}×{d:.0} мм"),
            });
        }
    }

    // 15. Модульные автоматические выключатели (MCB 1P–4P: IEK ВА47-29 17.8×79×73.6 мм / ABB S200 / SE Acti9)
    let w = (poles as f64) * 17.8;
    let h = 81.0;
    let d = 74.0;
    Some(DeviceCadSpec {
        prefix: "QF",
        width_mm: w,
        height_mm: h,
        depth_mm: d,
        top_clear_mm: 25.0,
        bot_clear_mm: 25.0,
        side_clear_mm: 0.0,
        heat_w: (poles as f64) * 1.5,
        poles,
        mount_type: "din",
        visual: VisualKind::Mcb,
        zone: 1,
        fill: "#eff6ff",
        stroke: "#1d4ed8",
        cad_ref: format!("АВ {poles}P ({poles}M) · {w:.1}×{h:.0}×{d:.0} мм"),
    })
}

/// Рисует масштабированный (1:1 мм) реалистичный вид спереди устройства в SVG.
#[allow(clippy::too_many_arguments)]
pub fn render_device_svg(
    svg: &mut String,
    id_key: &str,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    visual: VisualKind,
    poles: u8,
    tag: &str,
    short: &str,
    sku: &str,
    stroke: &str,
    top_clear_mm: f64,
    bot_clear_mm: f64,
) {
    let cx = x + w / 2.0;
    let cy = y + h / 2.0;

    // Для ПЧ и силовых MCCB показываем пунктирную зону теплового / дугового зазора!
    if matches!(visual, VisualKind::Vfd | VisualKind::Mccb) {
        let z_top = top_clear_mm.min(60.0);
        let z_col = if visual == VisualKind::Vfd { "#8b5cf6" } else { "#ef4444" };
        let z_lbl = if visual == VisualKind::Vfd {
            format!("↑ охл. {:.0} мм", top_clear_mm)
        } else {
            format!("↑ дуга {:.0} мм", top_clear_mm)
        };
        svg.push_str(&format!(
            r##"<rect x="{x:.1}" y="{:.1}" width="{w:.1}" height="{z_top:.1}" fill="{z_col}" fill-opacity="0.06" stroke="{z_col}" stroke-width="0.7" stroke-dasharray="3 2"/>
            <text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-size="6.8" fill="{z_col}" font-weight="600">{z_lbl}</text>"##,
            y - z_top,
            y - z_top * 0.42
        ));
        if visual == VisualKind::Vfd {
            let z_bot = bot_clear_mm.min(54.0);
            svg.push_str(&format!(
                r##"<rect x="{x:.1}" y="{:.1}" width="{w:.1}" height="{z_bot:.1}" fill="{z_col}" fill-opacity="0.06" stroke="{z_col}" stroke-width="0.7" stroke-dasharray="3 2"/>
                <text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-size="6.8" fill="{z_col}" font-weight="600">↑ приток {:.0} мм</text>"##,
                y + h,
                y + h + z_bot * 0.56,
                bot_clear_mm
            ));
        }
    }

    svg.push_str(&format!(
        r##"<g><clipPath id="dc_{id_key}"><rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="2"/></clipPath>"##
    ));

    match visual {
        VisualKind::Mcb | VisualKind::Rcd | VisualKind::LoadSwitch => {
            let p = poles.max(1) as usize;
            let pw = w / (p as f64);
            let esc_h = h * 0.56;
            let esc_y = cy - esc_h / 2.0;
            // Основной корпус + ступень 45 мм
            svg.push_str(&format!(
                r##"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="1.6" fill="#f8fafc" stroke="#334155" stroke-width="1.2"/>
                <rect x="{:.1}" y="{esc_y:.1}" width="{:.1}" height="{esc_h:.1}" fill="#ffffff" stroke="#64748b" stroke-width="0.8"/>"##,
                x + 0.8, w - 1.6
            ));
            // Разделители полюсов + винты верхних/нижних клемм
            for i in 0..p {
                let px = x + (i as f64) * pw;
                let pcx = px + pw / 2.0;
                if i > 0 {
                    svg.push_str(&format!(
                        r##"<line x1="{px:.1}" y1="{y:.1}" x2="{px:.1}" y2="{:.1}" stroke="#94a3b8" stroke-width="0.6"/>"##,
                        y + h
                    ));
                }
                let r_sc = (pw * 0.22).clamp(2.0, 3.4);
                svg.push_str(&format!(
                    r##"<circle cx="{pcx:.1}" cy="{:.1}" r="{r_sc:.1}" fill="#e2e8f0" stroke="#475569" stroke-width="0.7"/>
                    <line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#475569" stroke-width="0.6"/>
                    <circle cx="{pcx:.1}" cy="{:.1}" r="{r_sc:.1}" fill="#e2e8f0" stroke="#475569" stroke-width="0.7"/>
                    <line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#475569" stroke-width="0.6"/>"##,
                    y + 7.5, pcx - r_sc * 0.7, y + 7.5, pcx + r_sc * 0.7, y + 7.5,
                    y + h - 7.5, pcx - r_sc * 0.7, y + h - 7.5, pcx + r_sc * 0.7, y + h - 7.5
                ));
            }
            // Рычаг включения (у ВН — красный, у АВДТ — синий/оранжевый, у АВ — графит/синий)
            let tog_col = match visual {
                VisualKind::LoadSwitch => "#dc2626",
                VisualKind::Rcd => "#ea580c",
                _ => "#1e293b",
            };
            let tog_w = if visual == VisualKind::Rcd && p >= 2 { (w * 0.44).max(11.0) } else { (w - 6.0).max(8.0) };
            let tog_x = if visual == VisualKind::Rcd && p >= 2 { x + 3.0 } else { cx - tog_w / 2.0 };
            svg.push_str(&format!(
                r##"<rect x="{tog_x:.1}" y="{:.1}" width="{tog_w:.1}" height="8.5" rx="1.4" fill="{tog_col}"/>
                <rect x="{:.1}" y="{:.1}" width="5" height="2.6" rx="0.6" fill="#22c55e"/>"##,
                cy + 2.0,
                tog_x + tog_w / 2.0 - 2.5,
                cy - 2.2
            ));
            // Кнопка ТЕСТ на УЗО / АВДТ
            if visual == VisualKind::Rcd && w >= 28.0 {
                let bx = x + w - 13.5;
                svg.push_str(&format!(
                    r##"<rect x="{bx:.1}" y="{:.1}" width="10.5" height="9.0" rx="1.5" fill="#2563eb" stroke="#1e40af" stroke-width="0.7"/>
                    <text x="{:.1}" y="{:.1}" text-anchor="middle" font-size="6.4" font-weight="700" fill="#ffffff">T</text>"##,
                    cy - 10.0, bx + 5.25, cy - 3.3
                ));
            }
        }
        VisualKind::Mccb => {
            // Силовой литой корпус MCCB (клеммные ламели сверху/снизу, перегородки фаз, рукоятка, регулятор расцепителя)
            let p = poles.max(3) as usize;
            let pw = (w - 10.0) / (p as f64);
            svg.push_str(&format!(
                r##"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="3.5" fill="#334155" stroke="#0f172a" stroke-width="1.6"/>
                <rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="2" fill="#e2e8f0" stroke="#475569" stroke-width="0.9"/>"##,
                x + 5.0, y + 14.0, w - 10.0, h - 28.0
            ));
            // Межфазные перегородки и силовые выводы
            for i in 0..p {
                let lx = x + 5.0 + (i as f64) * pw + pw / 2.0;
                svg.push_str(&format!(
                    r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="10" fill="#b45309" stroke="#78350f" stroke-width="0.6"/>
                    <circle cx="{lx:.1}" cy="{:.1}" r="2.6" fill="#fef3c7" stroke="#78350f" stroke-width="0.6"/>
                    <rect x="{:.1}" y="{:.1}" width="{:.1}" height="10" fill="#b45309" stroke="#78350f" stroke-width="0.6"/>
                    <circle cx="{lx:.1}" cy="{:.1}" r="2.6" fill="#fef3c7" stroke="#78350f" stroke-width="0.6"/>"##,
                    lx - pw * 0.28, y + 2.0, pw * 0.56, y + 7.0,
                    lx - pw * 0.28, y + h - 12.0, pw * 0.56, y + h - 7.0
                ));
            }
            // Ниша рукоятки + красный/чёрный рычаг + регулятор Ir
            let hw = (w * 0.34).clamp(22.0, 44.0);
            svg.push_str(&format!(
                r##"<rect x="{:.1}" y="{:.1}" width="{hw:.1}" height="28" rx="3" fill="#1e293b" stroke="#0f172a"/>
                <rect x="{:.1}" y="{:.1}" width="{:.1}" height="10" rx="2" fill="#dc2626"/>
                <circle cx="{:.1}" cy="{:.1}" r="6.5" fill="#f8fafc" stroke="#334155" stroke-width="0.9"/>
                <line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#dc2626" stroke-width="1.2"/>"##,
                cx - hw / 2.0, cy - 18.0,
                cx - hw * 0.38, cy - 13.0, hw * 0.76,
                x + w * 0.24, cy + 24.0,
                x + w * 0.24, cy + 24.0, x + w * 0.24 + 4.0, cy + 20.5
            ));
        }
        VisualKind::Spd => {
            let p = poles.max(2) as usize;
            let pw = w / (p as f64);
            svg.push_str(&format!(
                r##"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="1.6" fill="#fefce8" stroke="#a16207" stroke-width="1.2"/>"##
            ));
            for i in 0..p {
                let px = x + (i as f64) * pw;
                let pcx = px + pw / 2.0;
                svg.push_str(&format!(
                    r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="1" fill="#ffffff" stroke="#ca8a04" stroke-width="0.8"/>
                    <rect x="{:.1}" y="{:.1}" width="5.5" height="3.2" fill="#22c55e" stroke="#15803d" stroke-width="0.4"/>
                    <circle cx="{pcx:.1}" cy="{:.1}" r="2.6" fill="#e2e8f0" stroke="#475569" stroke-width="0.6"/>
                    <circle cx="{pcx:.1}" cy="{:.1}" r="2.6" fill="#dcfce7" stroke="#15803d" stroke-width="0.6"/>"##,
                    px + 1.5, y + 14.0, pw - 3.0, h - 28.0,
                    pcx - 2.75, y + 18.0,
                    y + 7.0, y + h - 7.0
                ));
            }
        }
        VisualKind::Contactor => {
            svg.push_str(&format!(
                r##"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="2" fill="#e2e8f0" stroke="#1e293b" stroke-width="1.3"/>
                <rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="1.5" fill="#f8fafc" stroke="#475569" stroke-width="0.9"/>
                <rect x="{:.1}" y="{:.1}" width="{:.1}" height="14" rx="1.5" fill="#1d4ed8" fill-opacity="0.16" stroke="#1d4ed8" stroke-width="0.8"/>"##,
                x + 3.0, y + 15.0, w - 6.0, h - 30.0,
                cx - (w * 0.28), cy - 7.0, w * 0.56
            ));
            // 3 силовых полюса + 1 доп. контакт сверху и снизу
            let cols = 4;
            let cw = (w - 6.0) / (cols as f64);
            for i in 0..cols {
                let pcx = x + 3.0 + (i as f64 + 0.5) * cw;
                svg.push_str(&format!(
                    r##"<circle cx="{pcx:.1}" cy="{:.1}" r="2.8" fill="#cbd5e1" stroke="#334155" stroke-width="0.7"/>
                    <circle cx="{pcx:.1}" cy="{:.1}" r="2.8" fill="#cbd5e1" stroke="#334155" stroke-width="0.7"/>"##,
                    y + 8.0, y + h - 8.0
                ));
            }
        }
        VisualKind::Meter => {
            svg.push_str(&format!(
                r##"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="4" fill="#f1f5f9" stroke="#334155" stroke-width="1.5"/>
                <rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="2" fill="#dcfce7" stroke="#0f172a" stroke-width="1.1"/>
                <text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-size="9.5" font-family="Consolas,monospace" font-weight="700" fill="#0f172a">00428.5 кВт·ч</text>
                <circle cx="{:.1}" cy="{:.1}" r="2.4" fill="#ef4444"/>
                <rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="1.5" fill="#cbd5e1" stroke="#475569" stroke-width="0.9"/>"##,
                x + 12.0, y + 16.0, w - 24.0, (h * 0.24).clamp(22.0, 38.0),
                y + 16.0 + (h * 0.24).clamp(22.0, 38.0) * 0.62,
                x + w - 18.0, y + h * 0.52,
                x + 8.0, y + h - 26.0, w - 16.0, 20.0
            ));
        }
        VisualKind::PsuHdr => {
            svg.push_str(&format!(
                r##"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="2" fill="#f8fafc" stroke="#475569" stroke-width="1.3"/>
                <rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" fill="#e2e8f0" stroke="#64748b" stroke-width="0.8"/>"##,
                x + 2.0, y + 14.0, w - 4.0, h - 28.0
            ));
            // Решётка вентиляции сверху и снизу
            let vents = ((w - 8.0) / 5.0).clamp(2.0, 14.0) as usize;
            for i in 0..vents {
                let vx = x + 4.5 + (i as f64) * ((w - 9.0) / (vents as f64));
                svg.push_str(&format!(
                    r##"<line x1="{vx:.1}" y1="{:.1}" x2="{vx:.1}" y2="{:.1}" stroke="#64748b" stroke-width="1.0"/>"##,
                    y + 17.0, y + 25.0
                ));
            }
            // Vadj + DC OK LED
            svg.push_str(&format!(
                r##"<circle cx="{:.1}" cy="{:.1}" r="3.0" fill="#ffffff" stroke="#334155" stroke-width="0.8"/>
                <line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#334155" stroke-width="0.7"/>
                <circle cx="{:.1}" cy="{:.1}" r="2.2" fill="#22c55e"/>
                <rect x="{:.1}" y="{:.1}" width="{:.1}" height="9" fill="#334155"/>
                <rect x="{:.1}" y="{:.1}" width="{:.1}" height="9" fill="#334155"/>"##,
                x + w * 0.32, y + h - 24.0,
                x + w * 0.32 - 2.0, y + h - 24.0, x + w * 0.32 + 2.0, y + h - 24.0,
                x + w * 0.68, y + h - 24.0,
                x + 4.0, y + 3.0, w - 8.0,
                x + 4.0, y + h - 12.0, w - 8.0
            ));
        }
        VisualKind::PsuNdr => {
            svg.push_str(&format!(
                r##"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="2" fill="#cbd5e1" stroke="#334155" stroke-width="1.4"/>
                <rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" fill="#e2e8f0" stroke="#64748b" stroke-width="0.8"/>"##,
                x + 3.0, y + 10.0, w - 6.0, h - 36.0
            ));
            // Перфорация металлического кожуха NDR
            let rows_v = 4;
            for r in 0..rows_v {
                let ry = y + 16.0 + (r as f64) * 6.0;
                svg.push_str(&format!(
                    r##"<line x1="{:.1}" y1="{ry:.1}" x2="{:.1}" y2="{ry:.1}" stroke="#64748b" stroke-width="1.3" stroke-dasharray="3 2"/>"##,
                    x + 6.0, x + w - 6.0
                ));
            }
            svg.push_str(&format!(
                r##"<circle cx="{:.1}" cy="{:.1}" r="2.6" fill="#22c55e"/>
                <circle cx="{:.1}" cy="{:.1}" r="3.4" fill="#f8fafc" stroke="#334155" stroke-width="0.8"/>
                <rect x="{:.1}" y="{:.1}" width="{:.1}" height="18" fill="#1e293b"/>"##,
                x + w * 0.3, y + h - 34.0,
                x + w * 0.68, y + h - 34.0,
                x + 4.0, y + h - 22.0, w - 8.0
            ));
        }
        VisualKind::PlcCpu => {
            svg.push_str(&format!(
                r##"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="2.5" fill="#e2e8f0" stroke="#1e293b" stroke-width="1.4"/>
                <rect x="{:.1}" y="{:.1}" width="{:.1}" height="14" fill="#1e293b"/>
                <rect x="{:.1}" y="{:.1}" width="{:.1}" height="14" fill="#1e293b"/>"##,
                x + 4.0, y + 3.0, w - 8.0,
                x + 4.0, y + h - 17.0, w - 8.0
            ));
            // Клеммы сверху и снизу
            let n_pins = ((w - 14.0) / 7.5).clamp(4.0, 18.0) as usize;
            for i in 0..n_pins {
                let px = x + 7.5 + (i as f64) * ((w - 15.0) / (n_pins.max(1) as f64));
                svg.push_str(&format!(
                    r##"<circle cx="{px:.1}" cy="{:.1}" r="1.7" fill="#94a3b8"/>
                    <circle cx="{px:.1}" cy="{:.1}" r="1.7" fill="#94a3b8"/>"##,
                    y + 10.0, y + h - 10.0
                ));
            }
            // Индикация LED + Ethernet RJ45 порты
            let leds = [("#22c55e", 0.0), ("#22c55e", 7.0), ("#f59e0b", 14.0), ("#94a3b8", 21.0)];
            for (lc, dx) in leds {
                svg.push_str(&format!(
                    r##"<circle cx="{:.1}" cy="{:.1}" r="2.0" fill="{lc}"/>"##,
                    x + 12.0 + dx, y + 26.0
                ));
            }
            // Два порта RJ45 Ethernet внизу слева
            for p_i in 0..2 {
                let rx = x + 10.0 + (p_i as f64) * 16.0;
                if rx + 12.0 < x + w - 8.0 {
                    svg.push_str(&format!(
                        r##"<rect x="{rx:.1}" y="{:.1}" width="12" height="11" rx="1" fill="#334155" stroke="#0f172a" stroke-width="0.7"/>
                        <rect x="{:.1}" y="{:.1}" width="6" height="3" fill="#f59e0b"/>"##,
                        y + h - 32.0, rx + 3.0, y + h - 32.0
                    ));
                }
            }
        }
        VisualKind::PlcIo => {
            svg.push_str(&format!(
                r##"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="2" fill="#ecfdf5" stroke="#047857" stroke-width="1.3"/>
                <rect x="{:.1}" y="{:.1}" width="{:.1}" height="12" fill="#065f46"/>
                <rect x="{:.1}" y="{:.1}" width="{:.1}" height="12" fill="#065f46"/>"##,
                x + 3.0, y + 3.0, w - 6.0,
                x + 3.0, y + h - 15.0, w - 6.0
            ));
            // Столбик 8 канальных LED (ниже маркировочной бирки, без перекрытий!)
            let led_y0 = y + 40.0;
            let led_span = (h - 60.0).max(24.0);
            for i in 0..8 {
                let ly = led_y0 + (i as f64) * (led_span / 8.0);
                let c = if i < 4 { "#22c55e" } else { "#cbd5e1" };
                svg.push_str(&format!(
                    r##"<rect x="{:.1}" y="{ly:.1}" width="5" height="2.6" rx="0.6" fill="{c}" stroke="#475569" stroke-width="0.3"/>"##,
                    x + 5.0
                ));
            }
        }
        VisualKind::Vfd => {
            // Преобразователь частоты: корпус + верхний/нижний радиатор + пульт с 7-сегм. дисплеем + RUN/STOP
            svg.push_str(&format!(
                r##"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="4" fill="#1e293b" stroke="#0f172a" stroke-width="1.6"/>
                <rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="2.5" fill="#f1f5f9" stroke="#475569" stroke-width="1"/>"##,
                x + 5.0, y + 14.0, w - 10.0, h - 28.0
            ));
            // Рёбра радиатора сверху и снизу
            let fins = ((w - 14.0) / 7.0).clamp(4.0, 24.0) as usize;
            for i in 0..fins {
                let fx = x + 7.0 + (i as f64) * ((w - 14.0) / (fins as f64));
                svg.push_str(&format!(
                    r##"<line x1="{fx:.1}" y1="{:.1}" x2="{fx:.1}" y2="{:.1}" stroke="#64748b" stroke-width="1.1"/>
                    <line x1="{fx:.1}" y1="{:.1}" x2="{fx:.1}" y2="{:.1}" stroke="#64748b" stroke-width="1.1"/>"##,
                    y + 3.0, y + 12.0, y + h - 12.0, y + h - 3.0
                ));
            }
            // Панель оператора ПЧ (экран 50.0 Гц + кнопки RUN/STOP + потенциометр)
            let kp_w = (w - 22.0).clamp(38.0, 92.0);
            let kp_h = (h * 0.34).clamp(46.0, 74.0);
            let kp_x = cx - kp_w / 2.0;
            let kp_y = y + 22.0;
            svg.push_str(&format!(
                r##"<rect x="{kp_x:.1}" y="{kp_y:.1}" width="{kp_w:.1}" height="{kp_h:.1}" rx="3" fill="#334155" stroke="#0f172a" stroke-width="1"/>
                <rect x="{:.1}" y="{:.1}" width="{:.1}" height="18" rx="1.5" fill="#090d16"/>
                <text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-size="10" font-family="Consolas,monospace" font-weight="700" fill="#ef4444">50.0 Hz</text>
                <circle cx="{:.1}" cy="{:.1}" r="5.5" fill="#22c55e" stroke="#14532d" stroke-width="0.7"/>
                <circle cx="{:.1}" cy="{:.1}" r="5.5" fill="#ef4444" stroke="#7f1d1d" stroke-width="0.7"/>
                <circle cx="{cx:.1}" cy="{:.1}" r="6.5" fill="#cbd5e1" stroke="#0f172a" stroke-width="0.9"/>
                <rect x="{:.1}" y="{:.1}" width="{:.1}" height="24" rx="1.5" fill="#cbd5e1" stroke="#64748b" stroke-width="0.8"/>"##,
                kp_x + 5.0, kp_y + 5.0, kp_w - 10.0,
                kp_y + 17.5,
                kp_x + 12.0, kp_y + kp_h - 12.0,
                kp_x + kp_w - 12.0, kp_y + kp_h - 12.0,
                kp_y + kp_h - 12.0,
                x + 9.0, y + h - 42.0, w - 18.0
            ));
        }
        VisualKind::EthSwitch => {
            svg.push_str(&format!(
                r##"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="2" fill="#334155" stroke="#0f172a" stroke-width="1.4"/>
                <rect x="{:.1}" y="{:.1}" width="{:.1}" height="10" fill="#0ea5e9" fill-opacity="0.25"/>"##,
                x + 2.0, y + 3.0, w - 4.0
            ));
            // Банк портов RJ45 (4–8 шт.)
            let cols = if w >= 36.0 { 2 } else { 1 };
            let rows_p = 4;
            let pw = 10.5;
            let ph = 10.0;
            let gx0 = cx - (cols as f64) * 6.5;
            for r in 0..rows_p {
                for c in 0..cols {
                    let rx = gx0 + (c as f64) * 13.0;
                    let ry = y + 26.0 + (r as f64) * 14.0;
                    if ry + ph < y + h - 8.0 {
                        svg.push_str(&format!(
                            r##"<rect x="{rx:.1}" y="{ry:.1}" width="{pw:.1}" height="{ph:.1}" rx="1" fill="#0f172a" stroke="#94a3b8" stroke-width="0.7"/>
                            <rect x="{:.1}" y="{:.1}" width="4" height="2" fill="#f59e0b"/>"##,
                            rx + 3.2, ry + 1.0
                        ));
                    }
                }
            }
        }
        VisualKind::ExiBarrier => {
            // КонтрАвт КА5000Ex (12.5 мм) — верхняя голубая Exi зона!
            svg.push_str(&format!(
                r##"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="1.2" fill="#f8fafc" stroke="#0284c7" stroke-width="1.1"/>
                <rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="24" rx="1.2" fill="#38bdf8" stroke="#0284c7" stroke-width="0.8"/>
                <circle cx="{cx:.1}" cy="{:.1}" r="1.8" fill="#22c55e"/>
                <rect x="{x:.1}" y="{:.1}" width="{w:.1}" height="18" fill="#cbd5e1" stroke="#475569" stroke-width="0.6"/>"##,
                y + 32.0, y + h - 18.0
            ));
        }
        VisualKind::RelaySlim | VisualKind::RelayPlug => {
            svg.push_str(&format!(
                r##"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="1.5" fill="#faf5ff" stroke="#7e22ce" stroke-width="1.1"/>
                <rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="1" fill="#ffffff" stroke="#a855f7" stroke-width="0.8"/>
                <circle cx="{cx:.1}" cy="{:.1}" r="1.8" fill="#22c55e"/>"##,
                x + 1.5, y + 14.0, (w - 3.0).max(3.0), h - 28.0,
                y + 20.0
            ));
            if w >= 24.0 {
                svg.push_str(&format!(
                    r##"<rect x="{:.1}" y="{:.1}" width="8" height="8" rx="1" fill="#f97316"/>"##,
                    cx - 4.0, cy + 4.0
                ));
            }
        }
        VisualKind::Ssr => {
            svg.push_str(&format!(
                r##"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="2" fill="#cbd5e1" stroke="#475569" stroke-width="1.2"/>
                <rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="1.5" fill="#fff1f2" stroke="#be123c" stroke-width="1"/>
                <circle cx="{cx:.1}" cy="{:.1}" r="2.2" fill="#ef4444"/>"##,
                x + 7.0, y + 14.0, w - 14.0, h - 28.0,
                cy - 4.0
            ));
        }
    }

    // Аккуратная маркировочная бирка позиции + номинал (без обрезки и наложений!)
    let dark_body = matches!(visual, VisualKind::EthSwitch);
    let badge_y = match visual {
        VisualKind::Vfd => y + h - 38.0,
        VisualKind::Meter => y + h * 0.56,
        VisualKind::Mccb => y + h - 35.0,
        _ => y + 14.5,
    };
    if w >= 20.0 {
        let tag_fs = if w < 30.0 { 7.5 } else if w < 52.0 { 8.8 } else { 10.2 };
        let sub_fs = if w < 34.0 { 6.3 } else { 7.4 };
        let max_c = ((w - 4.0) / (sub_fs * 0.62)).max(4.0) as usize;
        let bg_fill = if dark_body { "#0f172a" } else { "#ffffff" };
        let tag_fill = if dark_body { "#38bdf8" } else { stroke };
        let sub_fill = if dark_body { "#e2e8f0" } else { "#334155" };
        svg.push_str(&format!(
            r##"<g clip-path="url(#dc_{id_key})">
            <rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="1.5" fill="{bg_fill}" fill-opacity="0.88"/>
            <text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-size="{tag_fs:.1}" font-weight="700" fill="{tag_fill}">{}</text>
            <text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-size="{sub_fs:.1}" fill="{sub_fill}">{}</text>
            </g>"##,
            x + 2.0, badge_y - 1.5, (w - 4.0).max(10.0), tag_fs + sub_fs + 5.5,
            badge_y + tag_fs - 1.0, xml_esc(tag),
            badge_y + tag_fs + sub_fs + 1.5, xml_esc(&trunc_chars(if short.is_empty() { sku } else { short }, max_c))
        ));
    } else {
        // Узкие аппараты (1M = 17.8 мм, реле 6.2–15.8 мм, Exi 12.5 мм): вертикальная читаемая подпись!
        let fs = (w * 0.48).clamp(5.2, 8.0);
        svg.push_str(&format!(
            r##"<g clip-path="url(#dc_{id_key})">
            <text x="{cx:.1}" y="{cy:.1}" text-anchor="middle" dominant-baseline="central" font-size="{fs:.1}" font-weight="700" fill="{stroke}" transform="rotate(-90 {cx:.1} {cy:.1})">{}</text>
            </g>"##,
            xml_esc(tag)
        ));
    }
    svg.push_str("</g>");
}
