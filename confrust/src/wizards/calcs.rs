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
    // 2. Падение напряжения dU (ГОСТ Р 50571.5.52)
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
    #[serde(default = "d_uk_cos1")]
    pub uk_cos1: f64,
    #[serde(default = "d_cos2")]
    pub cos2: f64,
    // 4. Тепловой расчёт шкафа (ГОСТ МЭК 60890)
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
    // 5. Ток КЗ (ГОСТ 28249-93)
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
    // 6. Труба / лоток (ПУЭ-7)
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
    // 7. Петля 4–20 мА / Pt100 (IEC 60751)
    #[serde(default = "d_sig_ma")]
    pub sig_ma: f64,
    #[serde(default)]
    pub scale_lo: f64,
    #[serde(default = "d_scale_hi")]
    pub scale_hi: f64,
    #[serde(default = "d_psu_v")]
    pub psu_v: f64,
    #[serde(default = "d_u_drop_dev")]
    pub u_drop_dev: f64,
    #[serde(default = "d_r_shunt")]
    pub r_shunt: f64,
    // 8. Расчёт АКБ 12 / 24 В
    #[serde(default = "d_bat_v")]
    pub bat_v: u32,
    #[serde(default = "d_i_stby")]
    pub i_stby: f64,
    #[serde(default = "d_t_stby")]
    pub t_stby_h: f64,
    #[serde(default = "d_i_alm")]
    pub i_alm: f64,
    #[serde(default = "d_t_alm")]
    pub t_alm_h: f64,
    #[serde(default = "d_k_aging")]
    pub k_aging: f64,
    // 9. Бюджет БП =24 В DC (АСУ ТП / НКУ)
    #[serde(default = "d_psu_plc")]
    pub psu_plc_n: u32,
    #[serde(default = "d_psu_io")]
    pub psu_io_n: u32,
    #[serde(default = "d_psu_hmi")]
    pub psu_hmi_n: u32,
    #[serde(default = "d_psu_sw")]
    pub psu_sw_n: u32,
    #[serde(default = "d_psu_rel")]
    pub psu_rel_n: u32,
    #[serde(default = "d_psu_sens")]
    pub psu_sens_n: u32,
    #[serde(default = "d_psu_res")]
    pub psu_reserve_pct: f64,
    // 10. Сечение PE (ПУЭ-7 Табл. 1.7.5) и уставки L-S-I
    #[serde(default = "d_pe_s")]
    pub pe_phase_cs: f64,
    #[serde(default = "d_lsi_in")]
    pub lsi_in_a: f64,
    #[serde(default = "d_lsi_load")]
    pub lsi_load_a: f64,
    #[serde(default = "d_lsi_down")]
    pub lsi_down_a: f64,
    // 11. Антиконденсатный обогрев шкафа НКУ (IEC 60890)
    #[serde(default = "d_ht_tmin")]
    pub ht_t_min_c: f64,
    #[serde(default = "d_ht_tin")]
    pub ht_t_in_c: f64,
    #[serde(default = "d_ht_ploss")]
    pub ht_p_loss_w: f64,
    #[serde(default = "d_ht_out")]
    pub ht_outdoor: bool,
    // 12. Пусковой ток двигателя и выбор способа пуска
    #[serde(default = "d_st_kw")]
    pub st_kw: f64,
    #[serde(default = "d_st_mult")]
    pub st_k_start: f64,
    #[serde(default = "d_st_kva")]
    pub st_tx_kva: f64,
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
fn d_uk_cos1() -> f64 { 0.78 }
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
fn d_sig_ma() -> f64 { 12.0 }
fn d_scale_hi() -> f64 { 100.0 }
fn d_psu_v() -> f64 { 24.0 }
fn d_u_drop_dev() -> f64 { 10.0 }
fn d_r_shunt() -> f64 { 250.0 }
fn d_bat_v() -> u32 { 24 }
fn d_i_stby() -> f64 { 0.45 }
fn d_t_stby() -> f64 { 24.0 }
fn d_i_alm() -> f64 { 1.2 }
fn d_t_alm() -> f64 { 1.0 }
fn d_k_aging() -> f64 { 1.25 }
fn d_psu_plc() -> u32 { 1 }
fn d_psu_io() -> u32 { 4 }
fn d_psu_hmi() -> u32 { 1 }
fn d_psu_sw() -> u32 { 1 }
fn d_psu_rel() -> u32 { 8 }
fn d_psu_sens() -> u32 { 12 }
fn d_psu_res() -> f64 { 25.0 }
fn d_pe_s() -> f64 { 50.0 }
fn d_lsi_in() -> f64 { 250.0 }
fn d_lsi_load() -> f64 { 185.0 }
fn d_lsi_down() -> f64 { 63.0 }
fn d_ht_tmin() -> f64 { -25.0 }
fn d_ht_tin() -> f64 { 5.0 }
fn d_ht_ploss() -> f64 { 40.0 }
fn d_ht_out() -> bool { true }
fn d_st_kw() -> f64 { 22.0 }
fn d_st_mult() -> f64 { 6.5 }
fn d_st_kva() -> f64 { 250.0 }

#[derive(Debug, Serialize)]
pub struct CalcsResp {
    // 1
    pub current_3p_a: f64,
    pub current_1p_a: f64,
    pub p_from_i_kw: f64,
    pub p_elec_kw: f64,
    pub s_kva: f64,
    pub q_kvar: f64,
    pub rec_cb_a: u32,
    pub formula_1: String,
    // 2
    pub du_v: f64,
    pub du_pct: f64,
    pub line_loss_w: f64,
    pub rec_s_3pct: f64,
    pub rec_s_5pct: f64,
    pub formula_2: String,
    // 3
    pub ukrm_kvar: f64,
    pub ukrm_std_kvar: u32,
    pub ukrm_steps: String,
    pub uk_i_before: f64,
    pub uk_i_after: f64,
    pub uk_loss_drop_pct: f64,
    // 4
    pub cabinet_area_m2: f64,
    pub nat_diss_w: f64,
    pub airflow_m3h: f64,
    pub thermal_advice: String,
    // 5
    pub ik_ka: f64,
    pub ik1_ka: f64,
    pub ip_peak_ka: f64,
    pub kappa: f64,
    pub rec_icu_ka: u32,
    // 6
    pub pipe_fill_pct: f64,
    pub pipe_d_in_mm: f64,
    pub rec_pipe_mm: u32,
    pub tray_fill_pct: f64,
    pub rec_tray_w_mm: u32,
    // 7
    pub loop_pct: f64,
    pub loop_eng_val: f64,
    pub loop_u_shunt_v: f64,
    pub loop_r_max_ohm: f64,
    pub pt100_ohm: f64,
    // 8
    pub bat_req_ah: f64,
    pub bat_std_ah: u32,
    pub bat_12v_qty: u32,
    // 9. Бюджет БП =24 В DC
    pub psu_load_w: f64,
    pub psu_req_w: f64,
    pub psu_std_w: u32,
    pub psu_i_a: f64,
    pub psu_load_pct: f64,
    // 10. PE (ПУЭ-7 Табл. 1.7.5) и уставки L-S-I
    pub pe_min_cs: f64,
    pub pe_rule: String,
    pub lsi_ir_a: f64,
    pub lsi_ir_ratio: f64,
    pub lsi_isd_a: f64,
    pub lsi_ii_a: f64,
    // 11. Обогрев шкафа от конденсата
    pub ht_req_w: f64,
    pub ht_std_w: u32,
    pub ht_advice: String,
    // 12. Пусковой ток и способ пуска
    pub st_in_a: f64,
    pub st_istart_a: f64,
    pub st_du_start_pct: f64,
    pub st_method: String,
}

const STD_CB: &[u32] = &[6, 10, 16, 20, 25, 32, 40, 50, 63, 80, 100, 125, 160, 200, 250, 315, 400, 630, 800, 1000, 1250, 1600, 2000, 2500, 3200];
const STD_S: &[f64] = &[1.5, 2.5, 4.0, 6.0, 10.0, 16.0, 25.0, 35.0, 50.0, 70.0, 95.0, 120.0, 150.0, 185.0, 240.0];
const STD_UKRM: &[u32] = &[5, 10, 15, 20, 25, 30, 40, 50, 60, 75, 100, 125, 150, 200, 250, 300, 400, 500, 600];
const STD_PIPE: &[u32] = &[16, 20, 25, 32, 40, 50, 63, 75, 90, 110];
const STD_TRAY_W: &[u32] = &[50, 100, 150, 200, 300, 400, 500, 600];
const STD_BAT_AH: &[u32] = &[7, 9, 12, 17, 26, 40, 65, 100, 120, 200];
const STD_PSU_W: &[u32] = &[15, 30, 60, 100, 120, 240, 480, 960];

pub fn calc_engineering(r: &CalcsReq) -> CalcsResp {
    let rnd = |v: f64| (v * 100.0).round() / 100.0;
    let sqrt3 = 3.0_f64.sqrt();

    // 1. Power <-> Current (строгие тождества S² = Pэл² + Q² и S = √3·U·I)
    let u_3p = r.u.max(12.0);
    let u_1p = if r.u <= 260.0 { r.u.max(12.0) } else { 230.0 };
    let c1 = r.cos.clamp(0.3, 0.995);
    let sin_p = (1.0 - c1 * c1).max(0.0).sqrt();
    let eta = r.eta.clamp(0.3, 1.0);
    let i3 = (r.kw * 1000.0) / (sqrt3 * u_3p * c1 * eta);
    let i1 = (r.kw * 1000.0) / (u_1p * c1 * eta);
    let p_from_i = if r.p_phs == "1p" {
        u_1p * r.amp * c1 * eta / 1000.0
    } else {
        sqrt3 * u_3p * r.amp * c1 * eta / 1000.0
    };
    let active_mech_p = if r.p_mode == "i_to_kw" { p_from_i } else { r.kw };
    let p_elec_kw = active_mech_p / eta;
    let active_i = if r.p_mode == "i_to_kw" {
        r.amp
    } else if r.p_phs == "1p" {
        i1
    } else {
        i3
    };
    let s_kva = p_elec_kw / c1;
    let q_kvar = (s_kva * s_kva - p_elec_kw * p_elec_kw).max(0.0).sqrt();
    let rec_cb_a = STD_CB.iter().copied().find(|&c| (c as f64) >= active_i * 1.15).unwrap_or(3200);
    let formula_1 = if r.p_phs == "1p" {
        format!("I = P / (U·cosφ·η)  |  Pэл = {:.2} кВт  |  S = √(Pэл² + Q²)", p_elec_kw)
    } else {
        format!("I = P / (√3·U·cosφ·η)  |  Pэл = {:.2} кВт  |  S = √(Pэл² + Q²)", p_elec_kw)
    };

    // 2. Voltage drop dU (ГОСТ Р 50571.5.52 с учётом реактивного сопротивления X₀)
    let du_u = r.du_u.max(12.0);
    let rho_du = if r.du_mat == "al" { 0.0285 } else { 0.0175 };
    let len_m = r.len.max(0.5);
    let x0 = if r.du_phs == "dc" { 0.0 } else { 0.00008 };
    let calc_du_v = |sec: f64| -> f64 {
        let r0 = rho_du / sec.max(0.5);
        match r.du_phs.as_str() {
            "dc" => 2.0 * r.du_i * len_m * r0,
            "1p" => 2.0 * r.du_i * len_m * (r0 * c1 + x0 * sin_p),
            _ => sqrt3 * r.du_i * len_m * (r0 * c1 + x0 * sin_p),
        }
    };
    let du_v = calc_du_v(r.s);
    let du_pct = du_v / du_u * 100.0;
    let r_line = rho_du * len_m / r.s.max(0.5);
    let n_wires = if r.du_phs == "3p" { 3.0 } else { 2.0 };
    let line_loss_w = n_wires * r.du_i * r.du_i * r_line;
    let rec_s_3pct = STD_S.iter().copied().find(|&sec| (calc_du_v(sec) / du_u * 100.0) <= 3.0).unwrap_or(240.0);
    let rec_s_5pct = STD_S.iter().copied().find(|&sec| (calc_du_v(sec) / du_u * 100.0) <= 5.0).unwrap_or(240.0);
    let formula_2 = if r.du_phs == "dc" {
        "ΔU = 2·I·L·(ρ/S)  (DC)".into()
    } else if r.du_phs == "1p" {
        "ΔU = 2·I·L·(R₀·cosφ + X₀·sinφ)  (1Ф AC)".into()
    } else {
        "ΔU = √3·I·L·(R₀·cosφ + X₀·sinφ)  (3Ф AC)".into()
    };

    // 3. УКРМ (отдельный исходный cos φ₁)
    let uk_c1 = r.uk_cos1.clamp(0.3, 0.98);
    let c2 = r.cos2.clamp(uk_c1, 0.995);
    let ukrm = (r.uk_kw * (uk_c1.acos().tan() - c2.acos().tan())).max(0.0);
    let ukrm_std = STD_UKRM.iter().copied().find(|&q| (q as f64) >= ukrm).unwrap_or(600);
    let ukrm_steps = if ukrm_std <= 15 {
        format!("1×{ukrm_std} квар")
    } else if ukrm_std <= 50 {
        format!("2×5 + {} квар", ukrm_std.saturating_sub(10))
    } else if ukrm_std <= 150 {
        format!("12.5 + 12.5 + 25 + {} квар", ukrm_std.saturating_sub(50))
    } else {
        format!("Ступени 25/50 квар (всего {ukrm_std})")
    };
    let uk_i_before = r.uk_kw * 1000.0 / (sqrt3 * u_3p * uk_c1);
    let uk_i_after = r.uk_kw * 1000.0 / (sqrt3 * u_3p * c2);
    let uk_loss_drop_pct = (1.0 - (uk_c1 / c2).powi(2)).max(0.0) * 100.0;

    // 4. Thermal — ГОСТ МЭК 60890, Таблица 1
    let hm = r.h * 1e-3;
    let wm = r.w * 1e-3;
    let dm = r.d * 1e-3;
    let area = match r.cab_mount.as_str() {
        "wall" => 1.4 * wm * hm + 1.4 * wm * dm + 1.8 * dm * hm,
        "row" => 1.4 * wm * hm + 1.4 * wm * dm + 0.9 * dm * hm,
        _ => 1.8 * hm * (wm + dm) + 1.4 * wm * dm,
    };
    let dt_safe = r.dt.max(1.0);
    let nat_diss = 5.5 * area * dt_safe;
    let excess = (r.p_loss - nat_diss).max(0.0);
    let airflow = excess * 3.1 / dt_safe;
    let thermal_advice = if excess <= 0.1 {
        "Достаточно естественного охлаждения через стенки шкафа.".into()
    } else if airflow <= 60.0 {
        "Рекомендуется 1 вентилятор с фильтром (55–65 м³/ч) + выходная решётка.".into()
    } else if airflow <= 250.0 {
        "Рекомендуется вентилятор с фильтром (120–260 м³/ч) + термостат (+35 °C).".into()
    } else {
        "Высокие тепловыделения: установите кондиционер НКУ или теплообменник.".into()
    };

    // 5. Short circuit — ГОСТ 28249-93 (векторный импеданс Z = √(R² + X²))
    let uk = r.uk_pct.max(2.0) / 100.0;
    let zt = uk * (u_3p * u_3p) / (r.kva.max(25.0) * 1000.0);
    let rt = 0.22 * zt;
    let xt = (zt * zt - rt * rt).max(0.0).sqrt();
    let rho_sc = if r.sc_mat == "al" { 0.0285 } else { 0.0175 };
    let rc = rho_sc * r.sc_len.max(0.0) / r.sc_s.max(1.0);
    let xc = 0.00008 * r.sc_len.max(0.0);
    let r_sum = rt + rc;
    let x_sum = xt + xc;
    let z_sum = (r_sum * r_sum + x_sum * x_sum).sqrt().max(1e-6);
    let ik3 = (u_3p / sqrt3) / z_sum / 1000.0;
    let kappa = 1.02 + 0.98 * (-3.0 * r_sum / x_sum.max(1e-6)).exp();
    let ip_peak = 2.0_f64.sqrt() * kappa * ik3;
    let z_1ph = ((rt + 2.0 * 1.25 * rc).powi(2) + (xt + 2.0 * 0.00015 * r.sc_len.max(0.0)).powi(2))
        .sqrt()
        .max(1e-6);
    let ik1 = (u_3p / sqrt3) / z_1ph / 1000.0;
    let rec_icu_ka = [6, 10, 15, 25, 36, 50, 70, 100].into_iter().find(|&v| (v as f64) >= ik3).unwrap_or(100);

    // 6. Conduit & Tray fill (ПУЭ-7, 40%)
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

    // 7. Петля 4–20 мА и Pt100 (IEC 60751 Callendar–Van Dusen)
    let ma = r.sig_ma.clamp(0.0, 24.0);
    let loop_pct = (ma - 4.0) / 16.0 * 100.0;
    let loop_eng_val = r.scale_lo + ((ma - 4.0) / 16.0) * (r.scale_hi - r.scale_lo);
    let loop_u_shunt_v = (ma / 1000.0) * r.r_shunt.max(0.0);
    let loop_r_max_ohm = (((r.psu_v - r.u_drop_dev).max(0.0)) / 0.020 - r.r_shunt.max(0.0)).max(0.0);
    let pt100_ohm = if loop_eng_val >= 0.0 {
        100.0 * (1.0 + 3.9083e-3 * loop_eng_val - 5.775e-7 * loop_eng_val * loop_eng_val)
    } else {
        100.0 * (1.0 + 3.9083e-3 * loop_eng_val)
    };

    // 8. Расчёт АКБ 12 / 24 В
    let bat_v = if r.bat_v == 12 { 12 } else { 24 };
    let bat_req_ah = (r.i_stby.max(0.0) * r.t_stby_h.max(0.0) + r.i_alm.max(0.0) * r.t_alm_h.max(0.0))
        * r.k_aging.clamp(1.0, 2.0);
    let bat_std_ah = STD_BAT_AH.iter().copied().find(|&a| (a as f64) >= bat_req_ah).unwrap_or(200);
    let bat_12v_qty = if bat_v == 24 { 2 } else { 1 };

    // 9. Бюджет мощности БП =24 В DC (ПЛК 10Вт, I/O 4Вт, HMI 12Вт, Switch 8Вт, реле 1.2Вт, датчик 1Вт)
    let psu_load_w = (r.psu_plc_n as f64) * 10.0
        + (r.psu_io_n as f64) * 4.0
        + (r.psu_hmi_n as f64) * 12.0
        + (r.psu_sw_n as f64) * 8.0
        + (r.psu_rel_n as f64) * 1.2
        + (r.psu_sens_n as f64) * 1.0;
    let psu_req_w = psu_load_w * (1.0 + r.psu_reserve_pct.clamp(0.0, 100.0) / 100.0);
    let psu_std_w = STD_PSU_W.iter().copied().find(|&w| (w as f64) >= psu_req_w).unwrap_or(960);
    let psu_i_a = psu_req_w / 24.0;
    let psu_load_pct = if psu_std_w > 0 { psu_load_w / (psu_std_w as f64) * 100.0 } else { 0.0 };

    // 10. Сечение PE (ПУЭ-7 Табл. 1.7.5) и уставки L-S-I
    let ph_s = r.pe_phase_cs.max(1.5);
    let (pe_raw, pe_rule) = if ph_s <= 16.0 {
        (ph_s, "Sф ≤ 16 мм² → S_PE = Sф (ПУЭ 1.7.5)".to_string())
    } else if ph_s <= 35.0 {
        (16.0, "16 < Sф ≤ 35 мм² → S_PE = 16 мм² (ПУЭ 1.7.5)".to_string())
    } else {
        (ph_s / 2.0, "Sф > 35 мм² → S_PE ≥ Sф / 2 (ПУЭ 1.7.5)".to_string())
    };
    let pe_min_cs = STD_S.iter().copied().find(|&s| s >= pe_raw - 0.01).unwrap_or(pe_raw.ceil());
    let lsi_in = r.lsi_in_a.max(16.0);
    let lsi_ir_a = (r.lsi_load_a.max(1.0) * 1.1).clamp(lsi_in * 0.4, lsi_in);
    let lsi_ir_ratio = lsi_ir_a / lsi_in;
    // Селективность по отсечке S: ≥ 6·Ir и ≥ 1.35 · (10·I_down) для кривой C нижестоящего автомата
    let lsi_isd_a = (lsi_ir_a * 6.0).max(r.lsi_down_a.max(0.0) * 10.0 * 1.35).min(lsi_in * 10.0);
    let lsi_ii_a = (lsi_in * 10.0).max(lsi_isd_a * 1.25);

    // 11. Антиконденсатный обогрев шкафа (IEC 60890: Ph = (k*Ae*ΔT - Pвнутр) * k_ветр)
    let dt_ht = (r.ht_t_in_c - r.ht_t_min_c).max(0.0);
    let k_wind = if r.ht_outdoor { 1.8 } else { 1.0 };
    let ht_req_w = ((5.5 * area * dt_ht - r.ht_p_loss_w.max(0.0)).max(0.0)) * k_wind;
    let ht_std_w = [25u32, 50, 75, 100, 150, 250, 400, 500, 750, 1000]
        .into_iter()
        .find(|&w| (w as f64) >= ht_req_w)
        .unwrap_or(1000);
    let ht_advice = if ht_req_w < 1.0 {
        "Собственных потерь шкафа достаточно — обогреватель не требуется.".into()
    } else {
        format!("Реком. PTC-нагреватель {ht_std_w} Вт (STEGO CS 060 / Finder 7H) + термостат KTO 011 (+5 °C).")
    };

    // 12. Пусковой ток АД и оценка просадки напряжения ΔUпуск%
    let st_kw = r.st_kw.max(0.18);
    let st_in_a = st_kw * 1000.0 / (sqrt3 * 400.0 * 0.86 * 0.90);
    let st_istart_a = st_in_a * r.st_k_start.clamp(3.0, 9.0);
    let s_start_kva = sqrt3 * 0.4 * st_istart_a;
    // Приближённая оценка просадки на шинах ТП (uk ≈ 4.5%): ΔU% ≈ (Sпуск / Sтп) * uk% * 100? -> Sпуск / (Sтп / 0.045) * 100 = (Sпуск / Sтп) * 4.5%
    let st_du_start_pct = (s_start_kva / r.st_tx_kva.max(25.0)) * 4.5;
    let st_method = if st_kw <= 7.5 && st_du_start_pct <= 5.0 {
        "Прямой пуск (DOL) допустим — просадка в норме.".into()
    } else if st_du_start_pct <= 8.0 && st_kw <= 22.0 {
        "Звезда-Треугольник (Y/Δ) или УПП — снижение Iпуск в 2–3 раза.".into()
    } else {
        "Рекомендуется УПП или ПЧ (VEDA MC / INVT / Веспер) — пуск без просадки сети и гидроудара.".into()
    };

    CalcsResp {
        current_3p_a: rnd(i3),
        current_1p_a: rnd(i1),
        p_from_i_kw: rnd(p_from_i),
        p_elec_kw: rnd(p_elec_kw),
        s_kva: rnd(s_kva),
        q_kvar: rnd(q_kvar),
        rec_cb_a,
        formula_1,
        du_v: rnd(du_v),
        du_pct: rnd(du_pct),
        line_loss_w: rnd(line_loss_w),
        rec_s_3pct,
        rec_s_5pct,
        formula_2,
        ukrm_kvar: rnd(ukrm),
        ukrm_std_kvar: ukrm_std,
        ukrm_steps,
        uk_i_before: rnd(uk_i_before),
        uk_i_after: rnd(uk_i_after),
        uk_loss_drop_pct: rnd(uk_loss_drop_pct),
        cabinet_area_m2: rnd(area),
        nat_diss_w: rnd(nat_diss),
        airflow_m3h: rnd(airflow),
        thermal_advice,
        ik_ka: rnd(ik3),
        ik1_ka: rnd(ik1),
        ip_peak_ka: rnd(ip_peak),
        kappa: rnd(kappa),
        rec_icu_ka,
        pipe_fill_pct: rnd(pipe_fill),
        pipe_d_in_mm: rnd(d_in),
        rec_pipe_mm,
        tray_fill_pct: rnd(tray_fill),
        rec_tray_w_mm,
        loop_pct: rnd(loop_pct),
        loop_eng_val: rnd(loop_eng_val),
        loop_u_shunt_v: rnd(loop_u_shunt_v),
        loop_r_max_ohm: rnd(loop_r_max_ohm),
        pt100_ohm: rnd(pt100_ohm),
        bat_req_ah: rnd(bat_req_ah),
        bat_std_ah,
        bat_12v_qty,
        psu_load_w: rnd(psu_load_w),
        psu_req_w: rnd(psu_req_w),
        psu_std_w,
        psu_i_a: rnd(psu_i_a),
        psu_load_pct: rnd(psu_load_pct),
        pe_min_cs,
        pe_rule,
        lsi_ir_a: rnd(lsi_ir_a),
        lsi_ir_ratio: rnd(lsi_ir_ratio),
        lsi_isd_a: rnd(lsi_isd_a),
        lsi_ii_a: rnd(lsi_ii_a),
        ht_req_w: rnd(ht_req_w),
        ht_std_w,
        ht_advice,
        st_in_a: rnd(st_in_a),
        st_istart_a: rnd(st_istart_a),
        st_du_start_pct: rnd(st_du_start_pct),
        st_method,
    }
}
