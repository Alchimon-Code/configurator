use crate::catalog::Catalog;
use crate::wizards::{finalize_kit, push_bs, BomRow, Kit};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct TerminalsReq {
    /// "strip" | "plc_xt" | "dist"
    #[serde(default = "d_strip")]
    pub mode: String,
    /// "screw" | "pushin" | "all"
    #[serde(default = "d_all")]
    pub tech: String,
    #[serde(default = "d_4f")]
    pub power_cs: f64,
    #[serde(default = "d_3")]
    pub power_l: u32,
    #[serde(default = "d_2")]
    pub power_n: u32,
    #[serde(default = "d_2")]
    pub power_pe: u32,
    #[serde(default = "d_6")]
    pub dc_pairs: u32,
    #[serde(default = "d_12")]
    pub sig_feed: u32,
    #[serde(default)]
    pub sig_2lvl: bool,
    #[serde(default = "d_2")]
    pub sig_fuse: u32,
    #[serde(default = "d_2")]
    pub sig_disc: u32,
    #[serde(default = "d_20")]
    pub spare_pct: u32,
    // PLC / KIP mode
    #[serde(default = "d_16")]
    pub di: u32,
    #[serde(default = "d_8")]
    pub do_ch: u32,
    #[serde(default = "d_4")]
    pub ai_2w: u32,
    #[serde(default = "d_2")]
    pub ai_rtd: u32,
    #[serde(default = "d_2")]
    pub ao: u32,
    // Power distribution mode
    #[serde(default = "d_100")]
    pub in_cur: u32,
    #[serde(default = "d_4")]
    pub poles: u32,
    #[serde(default = "d_8")]
    pub out_feeders: u32,
    #[serde(default = "d_4f")]
    pub out_cs: f64,
}
fn d_strip() -> String { "strip".into() }
fn d_all() -> String { "all".into() }
fn d_4f() -> f64 { 4.0 }
fn d_2() -> u32 { 2 }
fn d_3() -> u32 { 3 }
fn d_4() -> u32 { 4 }
fn d_6() -> u32 { 6 }
fn d_8() -> u32 { 8 }
fn d_12() -> u32 { 12 }
fn d_16() -> u32 { 16 }
fn d_20() -> u32 { 20 }
fn d_100() -> u32 { 100 }

#[derive(Debug, Serialize)]
pub struct TerminalsResp {
    pub total_blocks: u32,
    pub total_width_mm: f64,
    pub rails_needed: u32,
    pub end_plates: u32,
    pub end_stops: u32,
    pub jumpers_10: u32,
    pub jumpers_2: u32,
    pub fuses_5x20: u32,
    pub svg: String,
    pub kits: Vec<Kit>,
}

struct BrandTermMap {
    brand: &'static str,
    title: &'static str,
    tech_label: &'static str,
    is_pushin: bool,
    feed_25: &'static str,
    feed_25_bu: &'static str,
    pe_25: &'static str,
    feed_4: &'static str,
    feed_4_bu: &'static str,
    pe_4: &'static str,
    feed_6: &'static str,
    pe_6: &'static str,
    feed_10: &'static str,
    pe_10: &'static str,
    feed_16: &'static str,
    feed_35: &'static str,
    lvl2: &'static str,
    fuse24: &'static str,
    disc: &'static str,
    ep_main: &'static str,
    ep_pwr: &'static str,
    stop: &'static str,
    jmp10: &'static str,
    jmp2: &'static str,
    mark: &'static str,
}

const BRAND_MAPS: &[BrandTermMap] = &[
    BrandTermMap {
        brand: "cw", title: "Connectwell · CTS (винтовые)", tech_label: "Винтовой", is_pushin: false,
        feed_25: "CTS2.5UN", feed_25_bu: "CTS2.5UNBU", pe_25: "CGT4U",
        feed_4: "CTS4UN", feed_4_bu: "CTS4UNBU", pe_4: "CGT4U",
        feed_6: "CTS6U", pe_6: "CGT6N", feed_10: "CTS10U", pe_10: "CGT10U",
        feed_16: "CTS16U", feed_35: "CTS35UN",
        lvl2: "CDL4UN", fuse24: "CSFL4U", disc: "CDTTU",
        ep_main: "EP2.5/4UN", ep_pwr: "EP6/10U", stop: "CA702",
        jmp10: "JX2.5/10", jmp2: "JX2.5/2", mark: "CA509/K5",
    },
    BrandTermMap {
        brand: "cw", title: "Connectwell · CP (Push-in)", tech_label: "Push-in", is_pushin: true,
        feed_25: "CP2.5", feed_25_bu: "CP2.5BU", pe_25: "CPG2.5",
        feed_4: "CP4", feed_4_bu: "CP4BU", pe_4: "CPG4",
        feed_6: "CP6", pe_6: "CPG6", feed_10: "CP10", pe_10: "CGT10U",
        feed_16: "CTS16U", feed_35: "CTS35UN",
        lvl2: "CPDL2.5", fuse24: "CSFL4U", disc: "CDTTU",
        ep_main: "EPCP2.5", ep_pwr: "EPCP4", stop: "CA702",
        jmp10: "JX2.5/10", jmp2: "JX2.5/2", mark: "CA509/K5",
    },
    BrandTermMap {
        brand: "st", title: "СТЭЗ (РФ) · КНВ (винтовые)", tech_label: "Винтовой", is_pushin: false,
        feed_25: "КНВ 2,5-2", feed_25_bu: "КНВ 2,5-2-С", pe_25: "КНВ 2,5-2-РЕ",
        feed_4: "КНВ 4-2", feed_4_bu: "КНВ 4-2-С", pe_4: "КНВ 4-2-РЕ",
        feed_6: "КНВ 6-2", pe_6: "КНВ 6-2-РЕ", feed_10: "КНВ 10-2", pe_10: "КНВ 10-2-РЕ",
        feed_16: "КНВ 16-2", feed_35: "КНВ 35-2",
        lvl2: "КНВ 2,5-2У", fuse24: "КНВ 4-П24", disc: "КНИВ 6-2",
        ep_main: "11000015", ep_pwr: "11000015", stop: "15100000",
        jmp10: "ПС 10-5", jmp2: "ПС 2-5", mark: "МПК-5",
    },
    BrandTermMap {
        brand: "st", title: "СТЭЗ (РФ) · PTU (Push-in)", tech_label: "Push-in", is_pushin: true,
        feed_25: "PTU 2,5", feed_25_bu: "PTU 2,5-BU", pe_25: "PTU 2,5-PE",
        feed_4: "PTU 4", feed_4_bu: "КНВ 4-2-С", pe_4: "PTU 4-PE",
        feed_6: "PTU 6", pe_6: "КНВ 6-2-РЕ", feed_10: "КНВ 10-2", pe_10: "КНВ 10-2-РЕ",
        feed_16: "КНВ 16-2", feed_35: "КНВ 35-2",
        lvl2: "КНВ 2,5-2У", fuse24: "КНВ 4-П24", disc: "КНИВ 6-2",
        ep_main: "13000015", ep_pwr: "11000015", stop: "15100000",
        jmp10: "ПС 10-5", jmp2: "ПС 2-5", mark: "МПК-5",
    },
    BrandTermMap {
        brand: "kl", title: "Klemsan · AVK (винтовые)", tech_label: "Винтовой", is_pushin: false,
        feed_25: "304120", feed_25_bu: "304121", pe_25: "304410",
        feed_4: "304130", feed_4_bu: "304131", pe_4: "304420",
        feed_6: "304140", pe_6: "304430", feed_10: "304150", pe_10: "304440",
        feed_16: "304160", feed_35: "304180",
        lvl2: "305000", fuse24: "354120", disc: "304270",
        ep_main: "444120", ep_pwr: "444160", stop: "495049",
        jmp10: "476229", jmp2: "474122", mark: "506010",
    },
    BrandTermMap {
        brand: "kl", title: "Klemsan · PYK (Push-in)", tech_label: "Push-in", is_pushin: true,
        feed_25: "307109", feed_25_bu: "307119", pe_25: "336500",
        feed_4: "307110", feed_4_bu: "307111", pe_4: "336510",
        feed_6: "307120", pe_6: "304430", feed_10: "307139", pe_10: "304440",
        feed_16: "304160", feed_35: "304180",
        lvl2: "305000", fuse24: "354120", disc: "304270",
        ep_main: "446109", ep_pwr: "446110", stop: "495089",
        jmp10: "480129", jmp2: "480122", mark: "506010",
    },
    BrandTermMap {
        brand: "dg", title: "DEGSON · DS (Push-in)", tech_label: "Push-in", is_pushin: true,
        feed_25: "DS2.5", feed_25_bu: "DS2.5-BU", pe_25: "DS2.5-PE",
        feed_4: "DS4", feed_4_bu: "DS4-BU", pe_4: "DS4-PE",
        feed_6: "DS6", pe_6: "DS6-PE", feed_10: "DS10", pe_10: "DS6-PE",
        feed_16: "DS16", feed_35: "ZT10",
        lvl2: "DS2.5-2L", fuse24: "DS4-F24", disc: "DS4-MT",
        ep_main: "D-DS2.5", ep_pwr: "D-DS4", stop: "11060000127",
        jmp10: "FB-DS2.5-10P", jmp2: "FB-DS2.5-2P", mark: "ZB5-DG",
    },
    BrandTermMap {
        brand: "mt", title: "MEYERTEC (ОВЕН) · MTU", tech_label: "Винтовой", is_pushin: false,
        feed_25: "MTU-2.5", feed_25_bu: "MTU-2.5BL", pe_25: "MTU-2.5PE",
        feed_4: "MTU-4", feed_4_bu: "MTU-4BL", pe_4: "MTU-4PE",
        feed_6: "MTU-6", pe_6: "MTU-6PE", feed_10: "MTU-10", pe_10: "MTU-10PE",
        feed_16: "MTU-16", feed_35: "MTU-35",
        lvl2: "MTU-2.5D", fuse24: "MTU-4F24", disc: "MTU-6T",
        ep_main: "MTU-P", ep_pwr: "MTU-P16", stop: "MTU-BS",
        jmp10: "MTU-J2.5-10", jmp2: "MTU-J2.5-2", mark: "MTU-M5",
    },
];

fn width_for_cs(cs: f64) -> f64 {
    if cs <= 2.5 { 5.2 } else if cs <= 4.0 { 6.2 } else if cs <= 6.0 { 8.2 } else if cs <= 10.0 { 10.2 } else if cs <= 16.0 { 12.2 } else { 16.0 }
}

struct StripSlice {
    label: &'static str,
    count: u32,
    w_mm: f64,
    fill: &'static str,
    stroke: &'static str,
    stripe: Option<&'static str>,
    jumper_color: Option<&'static str>,
}

fn render_strip_svg(slices: &[StripSlice], total_w_mm: f64, rails_needed: u32) -> String {
    let draw_slices: Vec<&StripSlice> = slices.iter().filter(|s| s.count > 0).collect();
    let max_show_w: f64 = draw_slices
        .iter()
        .map(|s| (s.count.min(18) as f64) * (s.w_mm.max(6.5)))
        .sum::<f64>()
        + 90.0;
    let vb_w = max_show_w.max(640.0).min(1100.0);
    let scale = ((vb_w - 84.0) / max_show_w.max(1.0)).clamp(0.65, 1.8);
    let rail_x = 24.0;
    let rail_w = vb_w - 48.0;
    let rail_y = 90.0;

    let mut svg = String::with_capacity(6144);
    svg.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {vb_w:.0} 214" width="100%" style="max-height:255px;background:#f8fafc;border-radius:8px;font-family:Segoe UI,Arial,sans-serif">
        <defs><pattern id="tgrid" width="20" height="20" patternUnits="userSpaceOnUse"><path d="M 20 0 L 0 0 0 20" fill="none" stroke="#e2e8f0" stroke-width="0.6"/></pattern></defs>
        <rect x="0" y="0" width="{vb_w:.0}" height="214" fill="url(#tgrid)"/>"##
    ));

    // Размерная линия
    svg.push_str(&format!(
        r##"<line x1="{rail_x:.0}" y1="22" x2="{:.0}" y2="22" stroke="#334155" stroke-width="1.2"/>
        <line x1="{rail_x:.0}" y1="14" x2="{rail_x:.0}" y2="30" stroke="#334155"/>
        <line x1="{:.0}" y1="14" x2="{:.0}" y2="30" stroke="#334155"/>
        <text x="{:.0}" y="17" text-anchor="middle" font-size="12" font-weight="700" fill="#0f172a">Длина клеммного ряда: {total_w_mm:.1} мм (DIN-реек TH35: {rails_needed})</text>"##,
        rail_x + rail_w, rail_x + rail_w, rail_x + rail_w, rail_x + rail_w / 2.0
    ));

    // DIN-рейка TH35
    svg.push_str(&format!(
        r##"<rect x="{rail_x:.0}" y="{rail_y:.0}" width="{rail_w:.0}" height="35" fill="#94a3b8" stroke="#475569" stroke-width="1"/>
        <rect x="{rail_x:.0}" y="{:.0}" width="{rail_w:.0}" height="17" fill="#cbd5e1"/>"##,
        rail_y + 9.0
    ));

    let mut x = rail_x + 18.0;
    // Левый стопор
    svg.push_str(&format!(
        r##"<rect x="{x:.1}" y="62" width="12" height="90" rx="2" fill="#334155" stroke="#0f172a"/>
        <text x="{:.1}" y="165" text-anchor="middle" font-size="9" font-weight="600" fill="#334155">Стопор</text>"##,
        x + 6.0
    ));
    x += 14.0;

    let mut last_x_row = [-1000.0_f64, -1000.0_f64];
    for s in &draw_slices {
        let show_n = s.count.min(18);
        let bw = (s.w_mm.max(6.5) * scale).max(6.0);
        let grp_start = x;
        for i in 0..show_n {
            svg.push_str(&format!(
                r##"<rect x="{x:.1}" y="60" width="{:.1}" height="94" rx="1.5" fill="{}" stroke="{}" stroke-width="0.9"/>"##,
                bw - 0.8, s.fill, s.stroke
            ));
            // Винт / отверстие сверху и снизу
            svg.push_str(&format!(
                r##"<circle cx="{:.1}" cy="70" r="1.7" fill="#334155" opacity="0.55"/>
                <circle cx="{:.1}" cy="144" r="1.7" fill="#334155" opacity="0.55"/>"##,
                x + bw / 2.0, x + bw / 2.0
            ));
            if let Some(st_col) = s.stripe {
                svg.push_str(&format!(
                    r##"<rect x="{:.1}" y="90" width="{:.1}" height="34" fill="{st_col}" opacity="0.85"/>"##,
                    x + 1.0, (bw - 2.8).max(2.0)
                ));
            }
            if i == show_n - 1 {
                // Торцевая крышка справа от секции
                svg.push_str(&format!(
                    r##"<rect x="{:.1}" y="59" width="2.2" height="96" fill="#475569"/>"##,
                    x + bw - 0.5
                ));
            }
            x += bw;
        }
        let grp_end = x;
        if let Some(jc) = s.jumper_color {
            svg.push_str(&format!(
                r##"<rect x="{:.1}" y="82" width="{:.1}" height="6" rx="2" fill="{jc}" opacity="0.9"/>"##,
                grp_start + 2.0, (grp_end - grp_start - 4.0).max(4.0)
            ));
        }
        let mid = (grp_start + grp_end) / 2.0;
        let lbl = if s.count > 18 {
            format!("{} (×{})", s.label, s.count)
        } else {
            format!("{} ×{}", s.label, s.count)
        };
        let row = if mid - last_x_row[0] >= 56.0 {
            0
        } else if mid - last_x_row[1] >= 56.0 {
            1
        } else if last_x_row[0] <= last_x_row[1] {
            0
        } else {
            1
        };
        last_x_row[row] = mid;
        let ly = if row == 0 { 41.0 } else { 53.0 };
        svg.push_str(&format!(
            r##"<line x1="{mid:.1}" y1="{:.1}" x2="{mid:.1}" y2="59" stroke="{}" stroke-width="0.8" opacity="0.45"/>
            <text x="{mid:.1}" y="{ly:.1}" text-anchor="middle" font-size="9.5" font-weight="700" fill="{}">{lbl}</text>"##,
            ly + 2.5, s.stroke, s.stroke
        ));
        x += 4.0;
    }

    // Правый стопор
    let right_x = x.min(rail_x + rail_w - 28.0);
    svg.push_str(&format!(
        r##"<rect x="{right_x:.1}" y="62" width="12" height="90" rx="2" fill="#334155" stroke="#0f172a"/>
        <text x="{:.1}" y="165" text-anchor="middle" font-size="9" font-weight="600" fill="#334155">Стопор</text>"##,
        right_x + 6.0
    ));

    // Двухрядная векторная легенда с цветными образцами
    svg.push_str(
        r##"<rect x="24" y="175" width="10" height="10" rx="2" fill="#e2e8f0" stroke="#334155" stroke-width="0.8"/>
        <text x="38" y="184" font-size="9.5" fill="#475569">Фаза / сигнал</text>
        <rect x="132" y="175" width="10" height="10" rx="2" fill="#dbeafe" stroke="#1d4ed8" stroke-width="0.8"/>
        <text x="146" y="184" font-size="9.5" fill="#475569">Синий — N / 0 В</text>
        <rect x="248" y="175" width="10" height="10" rx="2" fill="#dcfce7" stroke="#15803d" stroke-width="0.8"/>
        <rect x="249" y="178" width="8" height="4" fill="#facc15"/>
        <text x="262" y="184" font-size="9.5" fill="#475569">Ж/З — земля PE</text>
        <rect x="364" y="178" width="14" height="5" rx="1.5" fill="#ef4444"/>
        <text x="382" y="184" font-size="9.5" fill="#475569">Перемычка =24В / 0В</text>
        <rect x="24" y="193" width="10" height="10" rx="2" fill="#fef3c7" stroke="#b45309" stroke-width="0.8"/>
        <text x="38" y="202" font-size="9.5" fill="#475569">Янтарный — предохранитель 5×20 + LED</text>
        <rect x="248" y="193" width="10" height="10" rx="2" fill="#ccfbf1" stroke="#0f766e" stroke-width="0.8"/>
        <text x="262" y="202" font-size="9.5" fill="#475569">Бирюзовый — размыкатель</text>
        <rect x="412" y="193" width="8" height="10" rx="1.5" fill="#334155"/>
        <text x="424" y="202" font-size="9.5" fill="#475569">Стопор / крышка</text></svg>"##
    );
    svg
}

pub fn calc_terminals(cat: &Catalog, req: &TerminalsReq) -> TerminalsResp {
    let spare_k = 1.0 + (req.spare_pct.min(100) as f64) / 100.0;
    let apply_spare = |n: u32| -> u32 {
        if n == 0 { 0 } else { ((n as f64) * spare_k).ceil() as u32 }
    };

    let (p_cs, l_cnt, n_cnt, pe_cnt, dc_cnt, sig_cnt, fuse_cnt, disc_cnt, use_2lvl) =
        match req.mode.as_str() {
            "plc_xt" => {
                let p_l = 1u32;
                let p_n = 1u32;
                let p_pe = 2u32 + req.ai_rtd.div_ceil(4);
                let dc_p = ((req.di + req.do_ch + req.ai_2w) / 4).max(4);
                let sig_raw = if req.sig_2lvl {
                    (req.di + req.do_ch + req.ao).div_ceil(2) + (req.ai_rtd * 3).div_ceil(2)
                } else {
                    req.di + req.do_ch + req.ao + req.ai_rtd * 3
                };
                let fuse = req.ai_2w.max(2);
                let disc = req.ai_2w + req.ao;
                (
                    2.5,
                    apply_spare(p_l),
                    apply_spare(p_n),
                    apply_spare(p_pe),
                    apply_spare(dc_p),
                    apply_spare(sig_raw),
                    apply_spare(fuse),
                    apply_spare(disc),
                    req.sig_2lvl,
                )
            }
            "dist" => {
                let cs = if req.in_cur <= 40 { 6.0 } else if req.in_cur <= 63 { 10.0 } else if req.in_cur <= 80 { 16.0 } else { 35.0 };
                let l_in = req.poles.clamp(3, 5).saturating_sub(if req.poles >= 5 { 2 } else if req.poles == 4 { 1 } else { 0 });
                let n_in = if req.poles >= 4 { 1 } else { 0 };
                let pe_in = if req.poles >= 5 { 1 } else { 0 };
                let out_n = req.out_feeders.max(2);
                (
                    cs,
                    l_in,
                    n_in,
                    pe_in + out_n.div_ceil(2),
                    0,
                    apply_spare(out_n * 2),
                    0,
                    0,
                    false,
                )
            }
            _ => {
                let sig_raw = if req.sig_2lvl { req.sig_feed.div_ceil(2) } else { req.sig_feed };
                (
                    req.power_cs.clamp(2.5, 35.0),
                    apply_spare(req.power_l),
                    apply_spare(req.power_n),
                    apply_spare(req.power_pe),
                    apply_spare(req.dc_pairs),
                    apply_spare(sig_raw),
                    apply_spare(req.sig_fuse),
                    apply_spare(req.sig_disc),
                    req.sig_2lvl,
                )
            }
        };

    let p_w = width_for_cs(p_cs);
    let slices = vec![
        StripSlice { label: "L", count: l_cnt, w_mm: p_w, fill: "#e2e8f0", stroke: "#334155", stripe: None, jumper_color: None },
        StripSlice { label: "N", count: n_cnt, w_mm: p_w, fill: "#dbeafe", stroke: "#1d4ed8", stripe: None, jumper_color: None },
        StripSlice { label: "PE", count: pe_cnt, w_mm: p_w, fill: "#dcfce7", stroke: "#15803d", stripe: Some("#facc15"), jumper_color: None },
        StripSlice { label: "+24V", count: dc_cnt, w_mm: 5.2, fill: "#f1f5f9", stroke: "#b91c1c", stripe: None, jumper_color: Some("#ef4444") },
        StripSlice { label: "0V", count: dc_cnt, w_mm: 5.2, fill: "#dbeafe", stroke: "#1d4ed8", stripe: None, jumper_color: Some("#2563eb") },
        StripSlice { label: if use_2lvl { "XT 2ур." } else { "XT" }, count: sig_cnt, w_mm: 5.2, fill: "#e2e8f0", stroke: "#475569", stripe: None, jumper_color: None },
        StripSlice { label: "FUSE", count: fuse_cnt, w_mm: 7.5, fill: "#fef3c7", stroke: "#b45309", stripe: Some("#f59e0b"), jumper_color: None },
        StripSlice { label: "DISC", count: disc_cnt, w_mm: 7.5, fill: "#ccfbf1", stroke: "#0f766e", stripe: Some("#14b8a6"), jumper_color: None },
    ];

    let total_blocks: u32 = slices.iter().map(|s| s.count).sum();
    let sections_nonempty = slices.iter().filter(|s| s.count > 0).count() as u32;
    let body_w_mm: f64 = slices.iter().map(|s| (s.count as f64) * s.w_mm).sum();
    let end_plates = sections_nonempty.max(1);
    let rails_needed = ((body_w_mm + (end_plates as f64) * 2.2) / 450.0).ceil().max(1.0) as u32;
    let end_stops = rails_needed * 2;
    let total_width_mm = ((body_w_mm + (end_plates as f64) * 2.2 + (end_stops as f64) * 9.5) * 10.0).round() / 10.0;

    // Перемычки для шин +24В и 0В (по 2 линии перемычек)
    let j10_each = dc_cnt / 10;
    let rem = dc_cnt % 10;
    let j2_each = if rem > 1 { (rem + 1) / 2 } else { 0 };
    let jumpers_10 = j10_each * 2;
    let jumpers_2 = j2_each * 2;
    let fuses_5x20 = fuse_cnt;

    let svg = render_strip_svg(&slices, total_width_mm, rails_needed);

    let mut kits = Vec::new();
    for bm in BRAND_MAPS {
        if req.tech == "screw" && bm.is_pushin { continue; }
        if req.tech == "pushin" && !bm.is_pushin { continue; }

        let mut bom: Vec<BomRow> = Vec::new();
        let out_cs = if req.mode == "dist" { req.out_cs.clamp(2.5, 16.0) } else { 2.5 };
        let (pf, pb, ppe) = if p_cs <= 2.5 {
            (bm.feed_25, bm.feed_25_bu, bm.pe_25)
        } else if p_cs <= 4.0 {
            (bm.feed_4, bm.feed_4_bu, bm.pe_4)
        } else if p_cs <= 6.0 {
            (bm.feed_6, bm.feed_4_bu, bm.pe_6)
        } else if p_cs <= 10.0 {
            (bm.feed_10, bm.feed_4_bu, bm.pe_10)
        } else if p_cs <= 16.0 {
            (bm.feed_16, bm.feed_4_bu, bm.pe_10)
        } else {
            (bm.feed_35, bm.feed_4_bu, bm.pe_10)
        };

        if l_cnt > 0 { push_bs(cat, &mut bom, bm.brand, pf, l_cnt, format!("Клеммы L ({p_cs} мм²)")); }
        if n_cnt > 0 { push_bs(cat, &mut bom, bm.brand, pb, n_cnt, "Клеммы нейтраль N (синие)"); }
        if pe_cnt > 0 { push_bs(cat, &mut bom, bm.brand, ppe, pe_cnt, "Клеммы заземления PE (ж/з)"); }
        if dc_cnt > 0 {
            push_bs(cat, &mut bom, bm.brand, bm.feed_25, dc_cnt, "Распределение +24 В");
            push_bs(cat, &mut bom, bm.brand, bm.feed_25_bu, dc_cnt, "Распределение 0 В (синие)");
        }
        if sig_cnt > 0 {
            let s_sku = if use_2lvl {
                bm.lvl2
            } else if out_cs >= 16.0 {
                bm.feed_16
            } else if out_cs >= 10.0 {
                bm.feed_10
            } else if out_cs >= 6.0 {
                bm.feed_6
            } else if out_cs >= 4.0 {
                bm.feed_4
            } else {
                bm.feed_25
            };
            let role_s = if req.mode == "dist" {
                format!("Отходящие клеммы ({out_cs} мм²)")
            } else if use_2lvl {
                "Сигнальные 2-уровн.".into()
            } else {
                "Сигнальные проходные".into()
            };
            push_bs(cat, &mut bom, bm.brand, s_sku, sig_cnt, role_s);
        }
        if fuse_cnt > 0 {
            push_bs(cat, &mut bom, bm.brand, bm.fuse24, fuse_cnt, "С предохранителем 5×20 и LED");
            push_bs(cat, &mut bom, "kp", "ПБ-5Х20-2А", fuse_cnt, "Плавкие вставки 5×20 2А");
        }
        if disc_cnt > 0 {
            push_bs(cat, &mut bom, bm.brand, bm.disc, disc_cnt, "Измерительные с размыкателем");
        }
        // Аксессуары
        push_bs(cat, &mut bom, bm.brand, bm.ep_main, end_plates, "Торцевые крышки секций");
        if p_cs >= 6.0 && bm.ep_pwr != bm.ep_main {
            push_bs(cat, &mut bom, bm.brand, bm.ep_pwr, 1, "Торцевая крышка силовой секции");
        }
        push_bs(cat, &mut bom, bm.brand, bm.stop, end_stops, "Концевые стопоры TH35");
        if jumpers_10 > 0 { push_bs(cat, &mut bom, bm.brand, bm.jmp10, jumpers_10, "Перемычки 10-полюсные (+24В/0В)"); }
        if jumpers_2 > 0 { push_bs(cat, &mut bom, bm.brand, bm.jmp2, jumpers_2, "Перемычки 2-полюсные"); }
        push_bs(cat, &mut bom, bm.brand, bm.mark, total_blocks.div_ceil(100).max(1), "Полоса маркировки (100 шт.)");

        kits.push(finalize_kit(
            format!("term_{}_{}", bm.brand, if bm.is_pushin { "pi" } else { "sc" }),
            bm.brand,
            "terminals",
            bm.title,
            format!("{} · {total_blocks} клемм · {total_width_mm:.0} мм · с крышками/стопорами", bm.tech_label),
            bom,
            vec![format!("Включает {end_plates} торцевых крышек, {end_stops} стопоров TH35, маркировку и перемычки шин =24В/0В.")],
            None,
        ));
    }
    kits.sort_by(|a, b| a.sum.total_cmp(&b.sum));

    TerminalsResp {
        total_blocks,
        total_width_mm,
        rails_needed,
        end_plates,
        end_stops,
        jumpers_10,
        jumpers_2,
        fuses_5x20,
        svg,
        kits,
    }
}
