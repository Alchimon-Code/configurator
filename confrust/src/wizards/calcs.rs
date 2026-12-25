use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct CalcsReq {
    // 1. Мощность <-> Ток
    #[serde(default = "d_kw_to_i")]
    pub p_mode: String,
    #[serde(default = "d_3p")]
    pub p_phs: String,
    #[serde(default = "d_kw")]
    pub kw: f64,
    #[serde(default = "d_amp")]
    pub amp: f64,
    #[serde(default = "d_u")]
    pub u: f64,
    #[serde(default = "d_cos")]
    pub cos: f64,
    #[serde(default = "d_eta")]
    pub eta: f64,
    // 2. Падение напряжения dU
    #[serde(default = "d_3p")]
    pub du_phs: String,
    #[serde(default = "d_cu")]
    pub du_mat: String,
    #[serde(default = "d_amp")]
    pub du_i: f64,
    #[serde(default = "d_u")]
    pub du_u: f64,
    #[serde(default = "d_len")]
    pub len: f64,
    #[serde(default = "d_s")]
    pub s: f64,
    // 3. УКРМ
    #[serde(default = "d_uk_kw")]
    pub uk_kw: f64,
    #[serde(default = "d_cos2")]
    pub cos2: f64,
    // 4. Тепловой расчёт шкафа
    #[serde(default = "d_h")]
    pub h: f64,
    #[serde(default = "d_w")]
    pub w: f64,
    #[serde(default = "d_d")]
    pub d: f64,
    #[serde(default = "d_free")]
    pub cab_mount: String,
    #[serde(default = "d_pw")]
    pub p_loss: f64,
    #[serde(default = "d_dt")]
    pub dt: f64,
    // 5. Ток КЗ
    #[serde(default = "d_kva")]
    pub kva: f64,
    #[serde(default = "d_uk_pct")]
    pub uk_pct: f64,
    #[serde(default = "d_len")]
    pub sc_len: f64,
    #[serde(default = "d_sc_s")]
    pub sc_s: f64,
    #[serde(default = "d_cu")]
    pub sc_mat: String,
    // 6. Труба / лоток
    #[serde(default = "d_n")]
    pub cab_n: f64,
    #[serde(default = "d_dc")]
    pub d_cab: f64,
    #[serde(default = "d_dp")]
    pub d_pipe: f64,
    #[serde(default = "d_tray_w")]
    pub tray_w: f64,
    #[serde(default = "d_tray_h")]
    pub tray_h: f64,
}
fn d_kw_to_i() -> String { "kw_to_i".into() }
fn d_3p() -> String { "3p".into() }
fn d_cu() -> String { "cu".into() }
fn d_free() -> String { "free".into() }
fn d_kw() -> f64 { 15.0 }
fn d_uk_kw() -> f64 { 100.0 }
fn d_amp() -> f64 { 32.0 }
fn d_u() -> f64 { 400.0 }
fn d_cos() -> f64 { 0.85 }
fn d_eta() -> f64 { 0.92 }
fn d_cos2() -> f64 { 0.95 }
fn d_len() -> f64 { 50.0 }
fn d_s() -> f64 { 6.0 }
fn d_h() -> f64 { 1800.0 }
fn d_w() -> f64 { 800.0 }
fn d_d() -> f64 { 500.0 }
fn d_pw() -> f64 { 350.0 }
fn d_dt() -> f64 { 10.0 }
fn d_kva() -> f64 { 630.0 }
fn d_uk_pct() -> f64 { 4.5 }
fn d_sc_s() -> f64 { 50.0 }
fn d_n() -> f64 { 4.0 }
fn d_dc() -> f64 { 12.0 }
fn d_dp() -> f64 { 40.0 }
fn d_tray_w() -> f64 { 200.0 }
fn d_tray_h() -> f64 { 50.0 }

#[derive(Debug, Serialize)]
pub struct CalcsResp {
    // 1
    pub current_3p_a: f64,
    pub current_1p_a: f64,
    pub p_from_i_kw: f64,
    pub s_kva: f64,
    pub q_kvar: f64,
    pub rec_cb_a: u32,
    // 2
    pub du_v: f64,
    pub du_pct: f64,
    pub line_loss_w: f64,
    pub rec_s_3pct: f64,
    pub rec_s_5pct: f64,
    // 3
    pub ukrm_kvar: f64,
    pub ukrm_std_kvar: u32,
    pub ukrm_steps: String,
    pub uk_i_before: f64,
    pub uk_i_after: f64,
    // 4
    pub cabinet_area_m2: f64,
    pub nat_diss_w: f64,
    pub airflow_m3h: f64,
    pub thermal_advice: String,
    // 5
    pub ik_ka: f64,
    pub ik1_ka: f64,
    pub ip_peak_ka: f64,
    pub rec_icu_ka: u32,
    // 6
    pub pipe_fill_pct: f64,
    pub rec_pipe_mm: u32,
    pub tray_fill_pct: f64,
    pub rec_tray_w_mm: u32,
}

const STD_CB: &[u32] = &[6, 10, 16, 20, 25, 32, 40, 50, 63, 80, 100, 125, 160, 200, 250, 315, 400, 630, 800, 1000, 1250, 1600, 2000, 2500, 3200];
const STD_S: &[f64] = &[1.5, 2.5, 4.0, 6.0, 10.0, 16.0, 25.0, 35.0, 50.0, 70.0, 95.0, 120.0, 150.0, 185.0, 240.0];
const STD_UKRM: &[u32] = &[5, 10, 15, 20, 25, 30, 40, 50, 60, 75, 100, 125, 150, 200, 250, 300, 400, 500, 600];
const STD_PIPE: &[u32] = &[16, 20, 25, 32, 40, 50, 63, 75, 90, 110];
const STD_TRAY_W: &[u32] = &[50, 100, 150, 200, 300, 400, 500, 600];

pub fn calc_engineering(r: &CalcsReq) -> CalcsResp {
    let rnd = |v: f64| (v * 100.0).round() / 100.0;
    // 1. Power <-> Current
    let u = r.u.max(12.0);
    let c1 = r.cos.clamp(0.3, 0.99);
    let eta = r.eta.clamp(0.3, 1.0);
    let k_ph = if r.p_phs == "1p" { 1.0 } else { 1.732 };
    let i3 = r.kw * 1000.0 / (1.732 * u * c1 * eta);
    let i1 = r.kw * 1000.0 / (230.0 * c1 * eta);
    let p_from_i = (k_ph * u * r.amp * c1 * eta) / 1000.0;
    let active_p = if r.p_mode == "i_to_kw" { p_from_i } else { r.kw };
    let active_i = if r.p_mode == "i_to_kw" { r.amp } else if r.p_phs == "1p" { i1 } else { i3 };
    let s_kva = active_p / c1;
    let q_kvar = (s_kva * s_kva - active_p * active_p).max(0.0).sqrt();
    let rec_cb_a = STD_CB.iter().copied().find(|&c| (c as f64) >= active_i * 1.15).unwrap_or(3200);

    // 2. Voltage drop dU
    let du_u = r.du_u.max(12.0);
    let rho_du = if r.du_mat == "al" { 0.029 } else { 0.0175 };
    let k_du = match r.du_phs.as_str() { "3p" => 1.732, _ => 2.0 };
    let r_line = rho_du * r.len.max(0.5) / r.s.max(0.5);
    let du_v = k_du * r.du_i * r_line;
    let du_pct = du_v / du_u * 100.0;
    let n_wires = if r.du_phs == "3p" { 3.0 } else { 2.0 };
    let line_loss_w = n_wires * r.du_i * r.du_i * r_line;
    let s_3_raw = k_du * rho_du * r.du_i * r.len.max(0.5) / (du_u * 0.03);
    let s_5_raw = k_du * rho_du * r.du_i * r.len.max(0.5) / (du_u * 0.05);
    let rec_s_3pct = STD_S.iter().copied().find(|&x| x >= s_3_raw).unwrap_or(240.0);
    let rec_s_5pct = STD_S.iter().copied().find(|&x| x >= s_5_raw).unwrap_or(240.0);

    // 3. УКРМ
    let c2 = r.cos2.clamp(c1, 1.0);
    let ukrm = (r.uk_kw * (c1.acos().tan() - c2.acos().tan())).max(0.0);
    let ukrm_std = STD_UKRM.iter().copied().find(|&q| (q as f64) >= ukrm).unwrap_or(600);
    let ukrm_steps = if ukrm_std <= 15 {
        format!("1×{ukrm_std} квар")
    } else if ukrm_std <= 50 {
        format!("2×{} + {} квар", 5, ukrm_std.saturating_sub(10))
    } else if ukrm_std <= 150 {
        format!("12.5 + 12.5 + 25 + {} квар", ukrm_std.saturating_sub(50))
    } else {
        format!("Ступени по 25/50 квар (всего {ukrm_std} квар)")
    };
    let uk_i_before = r.uk_kw * 1000.0 / (1.732 * u * c1);
    let uk_i_after = r.uk_kw * 1000.0 / (1.732 * u * c2);

    // 4. Thermal
    let hm = r.h * 1e-3;
    let wm = r.w * 1e-3;
    let dm = r.d * 1e-3;
    let area = match r.cab_mount.as_str() {
        "wall" => 1.4 * hm * (wm + dm) + 1.8 * wm * dm,
        "row" => 1.4 * wm * (hm + dm) + 1.8 * hm * dm,
        _ => 1.8 * hm * (wm + dm) + 1.4 * wm * dm,
    };
    let nat_diss = 5.5 * area * r.dt.max(1.0);
    let excess = (r.p_loss - nat_diss).max(0.0);
    let airflow = excess * 3.1 / r.dt.max(1.0);
    let thermal_advice = if excess <= 0.1 {
        "Достаточно естественного охлаждения через стенки шкафа.".into()
    } else if airflow <= 60.0 {
        "Рекомендуется 1 компактный вентилятор с фильтром (55–65 м³/ч) + выходная решётка.".into()
    } else if airflow <= 250.0 {
        "Рекомендуется вентилятор с фильтром (120–260 м³/ч) и термостат (например +35 °C).".into()
    } else {
        "Высокие тепловыделения: установите кондиционер НКУ или теплообменник.".into()
    };

    // 5. Short circuit Ik3 / Ik1 / Ip / Icu
    let uk = (r.uk_pct.max(2.0)) / 100.0;
    let zt = uk * (u * u) / (r.kva.max(25.0) * 1000.0);
    let rho_sc = if r.sc_mat == "al" { 0.029 } else { 0.0175 };
    let zc = rho_sc * r.sc_len.max(0.0) / r.sc_s.max(1.0);
    let ik3 = (u / 1.732) / (zt + zc) / 1000.0;
    let ik1 = ik3 * 0.72;
    let ip_peak = ik3 * 1.414 * 1.65;
    let rec_icu_ka = [6, 10, 15, 25, 36, 50, 70, 100].into_iter().find(|&v| (v as f64) >= ik3).unwrap_or(100);

    // 6. Conduit & Tray fill
    let sum_d2 = r.cab_n.max(1.0) * r.d_cab * r.d_cab;
    let d_in = (r.d_pipe * 0.85).max(1.0);
    let pipe_fill = sum_d2 / (d_in * d_in) * 100.0;
    let need_d_in = (sum_d2 / 0.40).sqrt();
    let rec_pipe_mm = STD_PIPE.iter().copied().find(|&d| (d as f64) * 0.85 >= need_d_in).unwrap_or(110);

    let cab_area = r.cab_n.max(1.0) * std::f64::consts::FRAC_PI_4 * r.d_cab * r.d_cab;
    let tray_area = (r.tray_w * r.tray_h).max(1.0);
    let tray_fill = cab_area / tray_area * 100.0;
    let need_tray_w = cab_area / (0.40 * r.tray_h.max(20.0));
    let rec_tray_w_mm = STD_TRAY_W.iter().copied().find(|&w| (w as f64) >= need_tray_w).unwrap_or(600);

    CalcsResp {
        current_3p_a: rnd(i3),
        current_1p_a: rnd(i1),
        p_from_i_kw: rnd(p_from_i),
        s_kva: rnd(s_kva),
        q_kvar: rnd(q_kvar),
        rec_cb_a,
        du_v: rnd(du_v),
        du_pct: rnd(du_pct),
        line_loss_w: rnd(line_loss_w),
        rec_s_3pct,
        rec_s_5pct,
        ukrm_kvar: rnd(ukrm),
        ukrm_std_kvar: ukrm_std,
        ukrm_steps,
        uk_i_before: rnd(uk_i_before),
        uk_i_after: rnd(uk_i_after),
        cabinet_area_m2: rnd(area),
        nat_diss_w: rnd(nat_diss),
        airflow_m3h: rnd(airflow),
        thermal_advice,
        ik_ka: rnd(ik3),
        ik1_ka: rnd(ik1),
        ip_peak_ka: rnd(ip_peak),
        rec_icu_ka,
        pipe_fill_pct: rnd(pipe_fill),
        rec_pipe_mm,
        tray_fill_pct: rnd(tray_fill),
        rec_tray_w_mm,
    }
}
