use crate::catalog::Catalog;
use crate::wizards::{finalize_kit, push_item, BomRow, Kit};
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

fn d_rho() -> f64 { 100.0 }
fn d_zone() -> u32 { 2 }
fn d_target_r() -> f64 { 4.0 }
fn d_layout() -> String { "triangle".into() }
fn d_rod_len() -> f64 { 4.5 }
fn d_rod_dia() -> f64 { 14.0 }
fn d_rod_cnt() -> u32 { 3 }
fn d_spacing() -> f64 { 5.0 }
fn d_depth() -> f64 { 0.7 }
fn d_lps_mast() -> f64 { 12.0 }
fn d_lps_obj() -> f64 { 6.0 }

#[derive(Debug, Clone, Deserialize)]
pub struct GroundingReq {
    #[serde(default = "d_rho")]
    pub rho: f64,
    #[serde(default = "d_zone")]
    pub climate_zone: u32,
    #[serde(default = "d_target_r")]
    pub target_r: f64,
    #[serde(default = "d_layout")]
    pub layout: String, // "line" | "triangle" | "deep"
    #[serde(default = "d_rod_len")]
    pub rod_len_m: f64,
    #[serde(default = "d_rod_dia")]
    pub rod_dia_mm: f64,
    #[serde(default = "d_rod_cnt")]
    pub rod_count: u32,
    #[serde(default = "d_spacing")]
    pub spacing_m: f64,
    #[serde(default = "d_depth")]
    pub depth_m: f64,
    #[serde(default)]
    pub add_lps: bool,
    #[serde(default = "d_lps_mast")]
    pub lps_mast_h_m: f64,
    #[serde(default = "d_lps_obj")]
    pub lps_obj_h_m: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct GroundingResp {
    pub r_single_v: f64,
    pub r_vert_total: f64,
    pub r_horiz_total: f64,
    pub r_total: f64,
    pub target_r: f64,
    pub pass: bool,
    pub eta_v: f64,
    pub eta_h: f64,
    pub kc_v: f64,
    pub kc_h: f64,
    pub total_rod_m: f64,
    pub strip_len_m: f64,
    pub rod_sections_15m: u32,
    pub rec_rod_count: u32,
    pub verdict: String,
    pub lps_h0_m: f64,
    pub lps_rx_m: f64,
    pub svg: String,
    pub kits: Vec<Kit>,
}

/// Сезонные коэффициенты ПУЭ / Карякина (k_c,в для вертикальных штырей, k_c,г для полосы на глубине 0.7 м).
pub fn climate_factors(zone: u32) -> (f64, f64) {
    match zone {
        1 => (1.8, 3.5), // Север / Сибирь (глубокое промерзание)
        2 => (1.6, 3.0), // Средняя полоса РФ (Москва, Поволжье, Урал)
        3 => (1.4, 2.5), // Юг средней полосы (Черноземье)
        _ => (1.2, 2.0), // Южные регионы РФ
    }
}

/// Коэффициенты использования вертикальных (eta_v) и горизонтального (eta_h) электродов
/// по классическим таблицам ПУЭ / Бургсдорфа при заданном n и отношении шага a/L.
pub fn util_factors(n: u32, a_over_l: f64, closed_loop: bool) -> (f64, f64) {
    if n <= 1 {
        return (1.0, 1.0);
    }
    let ratio = a_over_l.clamp(0.8, 3.5);
    // Табличные точки для a/L = 1, 2, 3 (линейная интерполяция по a/L и по n)
    let interp_n = |pts: &[(f64, f64)], nf: f64| -> f64 {
        if nf <= pts[0].0 { return pts[0].1; }
        for w in pts.windows(2) {
            if nf <= w[1].0 {
                let t = (nf - w[0].0) / (w[1].0 - w[0].0);
                return w[0].1 + t * (w[1].1 - w[0].1);
            }
        }
        pts[pts.len() - 1].1
    };
    let nf = n as f64;
    let (v1, v2, v3, h1, h2, h3) = if closed_loop {
        (
            interp_n(&[(2.0, 0.85), (3.0, 0.74), (4.0, 0.69), (6.0, 0.62), (10.0, 0.55), (20.0, 0.47)], nf),
            interp_n(&[(2.0, 0.90), (3.0, 0.82), (4.0, 0.78), (6.0, 0.73), (10.0, 0.67), (20.0, 0.59)], nf),
            interp_n(&[(2.0, 0.93), (3.0, 0.87), (4.0, 0.84), (6.0, 0.80), (10.0, 0.75), (20.0, 0.68)], nf),
            interp_n(&[(2.0, 0.77), (3.0, 0.62), (4.0, 0.55), (6.0, 0.45), (10.0, 0.36), (20.0, 0.27)], nf),
            interp_n(&[(2.0, 0.84), (3.0, 0.73), (4.0, 0.66), (6.0, 0.57), (10.0, 0.47), (20.0, 0.38)], nf),
            interp_n(&[(2.0, 0.89), (3.0, 0.80), (4.0, 0.74), (6.0, 0.66), (10.0, 0.56), (20.0, 0.47)], nf),
        )
    } else {
        (
            interp_n(&[(2.0, 0.85), (3.0, 0.78), (4.0, 0.74), (6.0, 0.69), (10.0, 0.62), (20.0, 0.54)], nf),
            interp_n(&[(2.0, 0.90), (3.0, 0.85), (4.0, 0.82), (6.0, 0.78), (10.0, 0.72), (20.0, 0.65)], nf),
            interp_n(&[(2.0, 0.94), (3.0, 0.90), (4.0, 0.87), (6.0, 0.84), (10.0, 0.79), (20.0, 0.73)], nf),
            interp_n(&[(2.0, 0.82), (3.0, 0.74), (4.0, 0.68), (6.0, 0.59), (10.0, 0.49), (20.0, 0.39)], nf),
            interp_n(&[(2.0, 0.88), (3.0, 0.81), (4.0, 0.76), (6.0, 0.69), (10.0, 0.60), (20.0, 0.50)], nf),
            interp_n(&[(2.0, 0.92), (3.0, 0.87), (4.0, 0.82), (6.0, 0.76), (10.0, 0.68), (20.0, 0.59)], nf),
        )
    };
    let lerp = |a: f64, b: f64, t: f64| a + (b - a) * t.clamp(0.0, 1.0);
    if ratio <= 2.0 {
        let t = (ratio - 1.0).clamp(0.0, 1.0);
        (lerp(v1, v2, t), lerp(h1, h2, t))
    } else {
        let t = (ratio - 2.0).clamp(0.0, 1.0);
        (lerp(v2, v3, t), lerp(h2, h3, t))
    }
}

fn eval_r_total(rho: f64, kc_v: f64, kc_h: f64, lv: f64, d_m: f64, t0: f64, n: u32, a: f64, layout: &str) -> (f64, f64, f64, f64, f64, f64, f64) {
    let t = t0 + lv * 0.5;
    let r1 = (rho * kc_v / (2.0 * PI * lv))
        * (((2.0 * lv) / d_m).ln() + 0.5 * ((4.0 * t + lv) / (4.0 * t - lv).max(0.1)).ln());
    let closed = layout == "triangle" && n >= 3;
    let strip_len = match layout {
        "deep" => 0.0,
        "triangle" if n >= 3 => (n as f64) * a,
        _ => ((n.saturating_sub(1)) as f64) * a,
    };
    let (eta_v, eta_h) = if n <= 1 || layout == "deep" {
        (1.0, 1.0)
    } else {
        util_factors(n, a / lv.max(0.5), closed)
    };
    let rv = r1 / ((n.max(1) as f64) * eta_v);
    let b_strip = 0.04; // полоса 40×4 мм
    let rh = if strip_len >= 0.8 {
        let rh0 = (rho * kc_h / (2.0 * PI * strip_len)) * ((2.0 * strip_len * strip_len) / (b_strip * t0.max(0.3))).ln().max(0.5);
        rh0 / eta_h
    } else {
        0.0
    };
    let r_tot = if rh > 0.01 { (rv * rh) / (rv + rh) } else { rv };
    (r1, rv, rh, r_tot, eta_v, eta_h, strip_len)
}

fn render_grounding_svg(
    layout: &str,
    n: u32,
    lv: f64,
    a: f64,
    t0: f64,
    r_tot: f64,
    target_r: f64,
    pass: bool,
    add_lps: bool,
    mast_h: f64,
    obj_h: f64,
    lps_rx: f64,
) -> String {
    let w = 880.0;
    let h = 390.0;
    let badge_col = if pass { "#15803d" } else { "#b91c1c" };
    let badge_bg = if pass { "#dcfce7" } else { "#fee2e2" };
    let badge_txt = if pass {
        format!("НОРМА OK: {r_tot:.2} ≤ {target_r:.1} Ом")
    } else {
        format!("ПРЕВЫШЕНИЕ: {r_tot:.2} > {target_r:.1} Ом")
    };

    let mut svg = String::with_capacity(8192);
    svg.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w:.0} {h:.0}" width="100%" style="max-height:400px;background:#ffffff;border-radius:8px;font-family:Segoe UI,Arial,sans-serif">
        <rect x="0" y="0" width="{w:.0}" height="{h:.0}" fill="#ffffff"/>
        <text x="20" y="26" font-size="14" font-weight="700" fill="#0f172a">Контур заземления (ПУЭ-7 / СО 153-34.21.122)</text>
        <rect x="612" y="10" width="248" height="24" rx="12" fill="{badge_bg}"/>
        <text x="736" y="26" text-anchor="middle" font-size="11.5" font-weight="700" fill="{badge_col}">{badge_txt}</text>
        <rect x="20" y="44" width="410" height="310" rx="6" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.2"/>
        <rect x="446" y="44" width="414" height="310" rx="6" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.2"/>
        <text x="34" y="64" font-size="12" font-weight="700" fill="#334155">1. План расположения электродов (вид сверху)</text>
        <text x="460" y="64" font-size="12" font-weight="700" fill="#334155">2. Разрез в грунте{}</text>"##,
        if add_lps { " + зона молниезащиты" } else { " (профиль заглубления)" }
    ));

    // --- Left panel: Plan view ---
    // Building wall + ГЗШ box at top
    svg.push_str(
        r##"<rect x="135" y="78" width="180" height="36" rx="3" fill="#e2e8f0" stroke="#475569" stroke-width="1.5"/>
        <text x="225" y="100" text-anchor="middle" font-size="11" font-weight="700" fill="#1e293b">Ввод в здание · ГЗШ / ВРУ</text>
        <line x1="225" y1="114" x2="225" y2="165" stroke="#b45309" stroke-width="3" stroke-dasharray="6 3"/>
        <text x="234" y="144" font-size="9.5" fill="#92400e">Полоса 40×4</text>"##,
    );

    let pts: Vec<(f64, f64)> = if layout == "deep" || n <= 1 {
        vec![(225.0, 210.0)]
    } else if layout == "triangle" && n == 3 {
        vec![(225.0, 165.0), (130.0, 285.0), (320.0, 285.0)]
    } else if layout == "triangle" && n >= 4 {
        let cx = 225.0;
        let cy = 235.0;
        let rx = 128.0;
        let ry = 76.0;
        (0..n)
            .map(|i| {
                let ang = -PI / 2.0 + 2.0 * PI * (i as f64) / (n as f64);
                (cx + rx * ang.cos(), cy + ry * ang.sin())
            })
            .collect()
    } else {
        let count = n.min(10);
        let x0 = 62.0;
        let x1 = 388.0;
        (0..count)
            .map(|i| {
                let t = if count <= 1 { 0.5 } else { (i as f64) / ((count - 1) as f64) };
                (x0 + t * (x1 - x0), 220.0)
            })
            .collect()
    };

    // Draw horizontal connecting strip
    if pts.len() >= 2 {
        for i in 0..(pts.len() - 1) {
            svg.push_str(&format!(
                r##"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#d97706" stroke-width="3.2"/>"##,
                pts[i].0, pts[i].1, pts[i + 1].0, pts[i + 1].1
            ));
        }
        if layout == "triangle" && pts.len() >= 3 {
            let last = pts[pts.len() - 1];
            svg.push_str(&format!(
                r##"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#d97706" stroke-width="3.2"/>"##,
                last.0, last.1, pts[0].0, pts[0].1
            ));
        }
        // Connect ГЗШ to first point if needed
        svg.push_str(&format!(
            r##"<line x1="225" y1="165" x2="{:.1}" y2="{:.1}" stroke="#b45309" stroke-width="2.5"/>"##,
            pts[0].0, pts[0].1
        ));
    }
    for (idx, (px, py)) in pts.iter().enumerate() {
        svg.push_str(&format!(
            r##"<circle cx="{px:.1}" cy="{py:.1}" r="10" fill="#fef3c7" stroke="#b45309" stroke-width="2.2"/>
            <circle cx="{px:.1}" cy="{py:.1}" r="3.5" fill="#92400e"/>
            <text x="{px:.1}" y="{:.1}" text-anchor="middle" font-size="9.5" font-weight="700" fill="#0f172a">E{}</text>"##,
            py + 22.0, idx + 1
        ));
    }
    svg.push_str(&format!(
        r##"<text x="225" y="340" text-anchor="middle" font-size="10.5" fill="#475569">Штырей: {n} шт. × {lv:.1} м · Шаг a = {a:.1} м · Глубина t₀ = {t0:.1} м</text>"##
    ));

    // --- Right panel: Soil cross-section + optional LPS ---
    let ground_y: f64 = if add_lps { 188.0 } else { 116.0 };
    svg.push_str(&format!(
        r##"<rect x="462" y="{ground_y:.1}" width="382" height="{:.1}" fill="#fef3c7" fill-opacity="0.45"/>
        <line x1="462" y1="{ground_y:.1}" x2="844" y2="{ground_y:.1}" stroke="#15803d" stroke-width="2.2"/>
        <text x="468" y="{:.1}" font-size="9.5" font-weight="700" fill="#15803d">Ур. земли 0.000</text>"##,
        336.0 - ground_y, ground_y - 5.0
    ));

    let strip_y = ground_y + 22.0;
    let rod_bot_y = (ground_y + 130.0).min(324.0);
    let vis_n = n.min(4).max(1);
    let rx0 = 542.0;
    let rx1 = 762.0;
    if vis_n >= 2 {
        svg.push_str(&format!(
            r##"<line x1="{rx0:.1}" y1="{strip_y:.1}" x2="{rx1:.1}" y2="{strip_y:.1}" stroke="#d97706" stroke-width="3.2"/>"##
        ));
    }
    for i in 0..vis_n {
        let x = if vis_n == 1 { 652.0 } else { rx0 + (i as f64) * (rx1 - rx0) / ((vis_n - 1) as f64) };
        svg.push_str(&format!(
            r##"<line x1="{x:.1}" y1="{strip_y:.1}" x2="{x:.1}" y2="{rod_bot_y:.1}" stroke="#b45309" stroke-width="4.2"/>
            <rect x="{:.1}" y="{:.1}" width="10" height="8" rx="1" fill="#475569"/>"##,
            x - 5.0, strip_y - 4.0
        ));
    }
    // Depth dimension markers (cleanly outside rods)
    svg.push_str(&format!(
        r##"<line x1="792" y1="{ground_y:.1}" x2="792" y2="{rod_bot_y:.1}" stroke="#334155" stroke-width="1"/>
        <line x1="787" y1="{ground_y:.1}" x2="797" y2="{ground_y:.1}" stroke="#334155" stroke-width="1"/>
        <line x1="787" y1="{rod_bot_y:.1}" x2="797" y2="{rod_bot_y:.1}" stroke="#334155" stroke-width="1"/>
        <text x="800" y="{:.1}" text-anchor="start" font-size="9.5" font-weight="700" fill="#0f172a">-{:.1} м</text>
        <text x="466" y="{:.1}" font-size="9.5" fill="#92400e">t₀ = -{t0:.1} м</text>
        <text x="466" y="{:.1}" font-size="8.5" fill="#92400e">полоса 40×4</text>"##,
        (ground_y + rod_bot_y) * 0.5 + 3.0, t0 + lv, strip_y + 4.0, strip_y + 15.0
    ));

    if add_lps {
        let mx = 652.0;
        let top_y = 92.0;
        let cone_w = (lps_rx / mast_h.max(1.0) * 110.0).clamp(48.0, 140.0);
        svg.push_str(&format!(
            r##"<polygon points="{mx:.1},{top_y:.1} {:.1},{ground_y:.1} {:.1},{ground_y:.1}" fill="#3b82f6" fill-opacity="0.14" stroke="#2563eb" stroke-width="1.4" stroke-dasharray="4 3"/>
            <line x1="{mx:.1}" y1="{top_y:.1}" x2="{mx:.1}" y2="{ground_y:.1}" stroke="#1d4ed8" stroke-width="3"/>
            <text x="{mx:.1}" y="{:.1}" text-anchor="middle" font-size="10" font-weight="700" fill="#1d4ed8">Молниеприёмник h={mast_h:.1} м · rx={lps_rx:.1} м (на hx={obj_h:.1} м)</text>"##,
            mx - cone_w, mx + cone_w, top_y - 8.0
        ));
    }

    svg.push_str(
        r##"<text x="653" y="340" text-anchor="middle" font-size="10.5" fill="#475569">Омеднённая сталь (Cu ≥ 250 мкм) · Зажимы из нерж. стали</text>
        <text x="20" y="376" font-size="10.5" fill="#64748b">Расчёт по ПУЭ-7 (п. 1.7.101) и РД 34.21.122 (зона Б, надёжность 95%). Доступен экспорт чертежа в AutoCAD .DXF.</text></svg>"##,
    );
    svg
}

pub fn calc_grounding(cat: &Catalog, req: &GroundingReq) -> GroundingResp {
    let rho = req.rho.clamp(10.0, 2000.0);
    let (kc_v, kc_h) = climate_factors(req.climate_zone);
    let target_r = req.target_r.clamp(0.5, 30.0);
    let lv = req.rod_len_m.clamp(1.5, 30.0);
    let d_m = req.rod_dia_mm.clamp(10.0, 25.0) / 1000.0;
    let t0 = req.depth_m.clamp(0.5, 1.5);
    let layout = match req.layout.as_str() {
        "line" | "deep" => req.layout.as_str(),
        _ => "triangle",
    };
    let n = if layout == "deep" { 1 } else { req.rod_count.clamp(1, 20) };
    let a = req.spacing_m.clamp(2.0, 15.0);

    let (r1, rv, rh, r_tot, eta_v, eta_h, strip_len) =
        eval_r_total(rho, kc_v, kc_h, lv, d_m, t0, n, a, layout);
    let pass = r_tot <= target_r;

    // Автоматический расчёт рекомендуемого числа штырей для выполнения нормы
    let mut rec_n = n;
    if !pass {
        let search_layout = if layout == "deep" { "line" } else { layout };
        for cand_n in (n + 1)..=24 {
            let (_, _, _, rt, _, _, _) =
                eval_r_total(rho, kc_v, kc_h, lv, d_m, t0, cand_n, a, search_layout);
            rec_n = cand_n;
            if rt <= target_r {
                break;
            }
        }
    }

    let total_rod_m = (n as f64) * lv;
    let rod_sections_15m = ((total_rod_m / 1.5).ceil() as u32).max(1);

    // Зона защиты одиночного стержневого молниеприёмника (РД 34.21.122, зона Б, h <= 60 м)
    let mast_h = req.lps_mast_h_m.clamp(3.0, 60.0);
    let obj_h = req.lps_obj_h_m.clamp(0.0, mast_h);
    let lps_h0 = 0.92 * mast_h;
    let lps_rx = if req.add_lps && obj_h < lps_h0 {
        (1.5 * mast_h * (1.0 - obj_h / lps_h0)).max(0.0)
    } else {
        0.0
    };

    let verdict = if pass {
        format!(
            "Контур удовлетворяет нормативу ПУЭ-7 ({r_tot:.2} Ом ≤ {target_r:.1} Ом) с запасом {:.0}%.",
            ((target_r - r_tot) / target_r * 100.0).max(0.0)
        )
    } else {
        format!(
            "Превышение нормы ({r_tot:.2} Ом > {target_r:.1} Ом). Увеличьте число штырей до {rec_n} шт. или глубину электрода до {:.1} м.",
            (lv + 3.0).min(15.0)
        )
    };

    let svg = render_grounding_svg(
        layout, n, lv, a, t0, r_tot, target_r, pass, req.add_lps, mast_h, obj_h, lps_rx,
    );

    // 2 готовых комплекта: ZANDZ модульный комплект + Сборный ZANDZ поштучно
    let mut kits = Vec::new();
    let mut bom_kit: Vec<BomRow> = Vec::new();
    if total_rod_m <= 6.5 {
        if let Some(it) = cat.find_bs("zz", "ZZ-6") {
            push_item(&mut bom_kit, it, 1, "Готовый комплект заземления 6 м (4×1.5 м)");
        }
    } else if total_rod_m <= 16.0 {
        if let Some(it) = cat.find_bs("zz", "ZZ-000-015") {
            push_item(&mut bom_kit, it, 1, "Промышленный комплект заземления 15 м (10×1.5 м)");
        }
    } else {
        let kits30 = ((total_rod_m / 30.0).ceil() as u32).max(1);
        if let Some(it) = cat.find_bs("zz", "ZZ-000-030") {
            push_item(&mut bom_kit, it, kits30, "Промышленный комплект заземления 30 м");
        }
    }
    if n > 1 {
        if let Some(it) = cat.find_bs("zz", "ZZ-005-064") {
            push_item(&mut bom_kit, it, n, "Зажимы подключения полосы 40×4 к штырям");
        }
    }
    if req.add_lps {
        if let Some(it) = cat.find_bs("zz", "ZZ-201-003") {
            push_item(&mut bom_kit, it, 1, "Стержневой молниеприёмник ZANDZ 3 м (AISI 304)");
        }
    }
    if !bom_kit.is_empty() {
        kits.push(finalize_kit(
            "gnd_zandz_kit",
            "zz",
            "grounding",
            "ZANDZ · Готовый комплект модульного заземления (РФ)",
            format!("RΣ = {r_tot:.2} Ом · {n} точ. × {lv:.1} м = {total_rod_m:.1} м"),
            bom_kit,
            vec![verdict.clone()],
            None,
        ));
    }

    let mut bom_parts: Vec<BomRow> = Vec::new();
    if let Some(it) = cat.find_bs("zz", "ZZ-001-065") {
        push_item(&mut bom_parts, it, rod_sections_15m, &format!("Омеднённые штыри D14×1.5 м (всего {total_rod_m:.1} м)"));
    }
    if let Some(it) = cat.find_bs("zz", "ZZ-002-061") {
        push_item(&mut bom_parts, it, rod_sections_15m.saturating_sub(n).max(1), "Латунные соединительные муфты");
    }
    if let Some(it) = cat.find_bs("zz", "ZZ-005-064") {
        push_item(&mut bom_parts, it, n.max(1), "Нержавеющие зажимы штырь-полоса");
    }
    if let Some(it) = cat.find_bs("zz", "ZZ-500-060") {
        push_item(&mut bom_parts, it, 1, "Токопроводящая антикоррозионная смазка");
    }
    if strip_len > 0.5 {
        if let Some(it) = cat.cat_slice("dk_ground").iter().map(|&i| &cat.items[i]).find(|x| x.n.to_lowercase().contains("полос") && x.p.is_some()) {
            push_item(&mut bom_parts, it, strip_len.ceil() as u32, &format!("Горизонтальный заземлитель ~{strip_len:.0} м"));
        }
    }
    if req.add_lps {
        if let Some(it) = cat.find_bs("zz", "ZZ-201-003") {
            push_item(&mut bom_parts, it, 1, "Молниеприёмник стержневой ZANDZ 3 м");
        }
    }
    if !bom_parts.is_empty() {
        kits.push(finalize_kit(
            "gnd_zandz_parts",
            "zz",
            "grounding",
            "ZANDZ + DKC · Покомпонентная сборка контура",
            format!("{rod_sections_15m} штырей × 1.5 м · полоса {strip_len:.0} м"),
            bom_parts,
            vec!["Точный подбор количества штырей, муфт и зажимов без переплаты за лишние секции.".into()],
            None,
        ));
    }

    GroundingResp {
        r_single_v: (r1 * 100.0).round() / 100.0,
        r_vert_total: (rv * 100.0).round() / 100.0,
        r_horiz_total: (rh * 100.0).round() / 100.0,
        r_total: (r_tot * 100.0).round() / 100.0,
        target_r,
        pass,
        eta_v: (eta_v * 100.0).round() / 100.0,
        eta_h: (eta_h * 100.0).round() / 100.0,
        kc_v,
        kc_h,
        total_rod_m: (total_rod_m * 10.0).round() / 10.0,
        strip_len_m: (strip_len * 10.0).round() / 10.0,
        rod_sections_15m,
        rec_rod_count: rec_n,
        verdict,
        lps_h0_m: (lps_h0 * 10.0).round() / 10.0,
        lps_rx_m: (lps_rx * 10.0).round() / 10.0,
        svg,
        kits,
    }
}
