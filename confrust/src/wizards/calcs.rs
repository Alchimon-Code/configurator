use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct CalcsReq {
    #[serde(default = "d_kw")]
    pub kw: f64,
    #[serde(default = "d_u")]
    pub u: f64,
    #[serde(default = "d_cos")]
    pub cos: f64,
    #[serde(default = "d_cos2")]
    pub cos2: f64,
    #[serde(default = "d_len")]
    pub len: f64,
    #[serde(default = "d_s")]
    pub s: f64,
    #[serde(default = "d_h")]
    pub h: f64,
    #[serde(default = "d_w")]
    pub w: f64,
    #[serde(default = "d_d")]
    pub d: f64,
    #[serde(default = "d_pw")]
    pub p_loss: f64,
    #[serde(default = "d_dt")]
    pub dt: f64,
    #[serde(default = "d_kva")]
    pub kva: f64,
    #[serde(default = "d_n")]
    pub cab_n: f64,
    #[serde(default = "d_dc")]
    pub d_cab: f64,
    #[serde(default = "d_dp")]
    pub d_pipe: f64,
}
fn d_kw() -> f64 { 15.0 }
fn d_u() -> f64 { 400.0 }
fn d_cos() -> f64 { 0.85 }
fn d_cos2() -> f64 { 0.95 }
fn d_len() -> f64 { 50.0 }
fn d_s() -> f64 { 4.0 }
fn d_h() -> f64 { 1800.0 }
fn d_w() -> f64 { 800.0 }
fn d_d() -> f64 { 500.0 }
fn d_pw() -> f64 { 250.0 }
fn d_dt() -> f64 { 10.0 }
fn d_kva() -> f64 { 630.0 }
fn d_n() -> f64 { 4.0 }
fn d_dc() -> f64 { 12.0 }
fn d_dp() -> f64 { 40.0 }

#[derive(Debug, Serialize)]
pub struct CalcsResp {
    pub current_3p_a: f64,
    pub current_1p_a: f64,
    pub du_pct: f64,
    pub du_v: f64,
    pub ukrm_kvar: f64,
    pub airflow_m3h: f64,
    pub cabinet_area_m2: f64,
    pub ik_ka: f64,
    pub pipe_fill_pct: f64,
}

pub fn calc_engineering(r: &CalcsReq) -> CalcsResp {
    let u = r.u.max(12.0);
    let c1 = r.cos.clamp(0.3, 0.99);
    let c2 = r.cos2.clamp(c1, 1.0);
    let i3 = r.kw * 1000.0 / (1.732 * u * c1);
    let i1 = r.kw * 1000.0 / (230.0 * c1);
    let du_v = 1.732 * 0.0175 * i3 * r.len / r.s.max(0.5);
    let du_pct = du_v / u * 100.0;
    let ukrm = r.kw * ((c1.acos()).tan() - (c2.acos()).tan());
    let area = 2.0 * (r.h * r.w + r.h * r.d + r.w * r.d) * 1e-6;
    let nat = 5.5 * area * r.dt.max(1.0);
    let flow = ((r.p_loss - nat).max(0.0) * 3.1 / r.dt.max(1.0)).max(0.0);
    // Ориентировочный трёхфазный ток КЗ (трансформатор Uk=4.5% + кабель Cu)
    let zt = 0.045 * (u * u) / (r.kva.max(25.0) * 1000.0);
    let zc = 0.0175 * r.len / r.s.max(1.0);
    let ik = (u / 1.732) / (zt + zc) / 1000.0;
    let fill = (r.cab_n * r.d_cab * r.d_cab) / (r.d_pipe * r.d_pipe).max(1.0) * 100.0;

    let rnd = |v: f64| (v * 100.0).round() / 100.0;
    CalcsResp {
        current_3p_a: rnd(i3),
        current_1p_a: rnd(i1),
        du_pct: rnd(du_pct),
        du_v: rnd(du_v),
        ukrm_kvar: rnd(ukrm.max(0.0)),
        airflow_m3h: rnd(flow),
        cabinet_area_m2: rnd(area),
        ik_ka: rnd(ik),
        pipe_fill_pct: rnd(fill),
    }
}
