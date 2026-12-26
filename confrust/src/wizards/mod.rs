pub mod avr;
pub mod board;
pub mod cable_bus;
pub mod cablesched;
pub mod calcs;
pub mod dev_cad;
pub mod drive;
pub mod grounding;
pub mod heating;
pub mod hvac;
pub mod layout;
pub mod led_eui;
pub mod lighting;
pub mod meter_cab;
pub mod sec_net;
pub mod selectivity;
pub mod signals;
pub mod sld;
pub mod terminals;
pub mod ups;
pub mod wiring;

use crate::catalog::Catalog;
use crate::models::Item;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct BomRow {
    pub b: String,
    pub s: String,
    pub n: String,
    pub q: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub u: Option<String>,
    pub role: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Channels {
    pub di: u32,
    #[serde(rename = "do")]
    pub d_o: u32,
    pub ai: u32,
    pub ait: u32,
    pub ao: u32,
    pub fdi: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct Kit {
    pub id: String,
    pub brand: String,
    pub grp: String,
    pub title: String,
    pub sub: String,
    pub bom: Vec<BomRow>,
    pub notes: Vec<String>,
    pub sum: f64,
    pub modules: u32,
    pub unpriced: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prov: Option<Channels>,
}

pub fn push_item(bom: &mut Vec<BomRow>, it: &Item, q: u32, role: impl Into<String>) {
    if q == 0 {
        return;
    }
    let role_s = role.into();
    if let Some(ex) = bom.iter_mut().find(|r| r.b == it.b && r.s == it.s) {
        ex.q += q;
        return;
    }
    bom.push(BomRow {
        b: it.b.clone(),
        s: it.s.clone(),
        n: it.n.clone(),
        q,
        p: it.p,
        u: it.u.clone(),
        role: role_s,
    });
}

pub fn push_bs(cat: &Catalog, bom: &mut Vec<BomRow>, b: &str, s: &str, q: u32, role: impl Into<String>) -> bool {
    if let Some(it) = cat.find_bs(b, s) {
        push_item(bom, it, q, role);
        true
    } else {
        false
    }
}

pub fn finalize_kit(
    id: impl Into<String>,
    brand: impl Into<String>,
    grp: impl Into<String>,
    title: impl Into<String>,
    sub: impl Into<String>,
    bom: Vec<BomRow>,
    notes: Vec<String>,
    prov: Option<Channels>,
) -> Kit {
    let mut sum = 0.0;
    let mut modules = 0u32;
    let mut unpriced = 0u32;
    for r in &bom {
        modules += r.q;
        if let Some(p) = r.p {
            sum += p * (r.q as f64);
        } else {
            unpriced += 1;
        }
    }
    Kit {
        id: id.into(),
        brand: brand.into(),
        grp: grp.into(),
        title: title.into(),
        sub: sub.into(),
        bom,
        notes,
        sum: (sum * 100.0).round() / 100.0,
        modules,
        unpriced,
        prov,
    }
}

/// Извлекает число перед указанной единицей без ломающегося ASCII `\b` для кириллицы.
pub fn parse_num_before_units(text: &str, units: &[&str]) -> Option<f64> {
    let lower = text.to_lowercase();
    let bytes = lower.as_bytes();
    for u in units {
        let ul = u.to_lowercase();
        let mut offset = 0usize;
        while let Some(pos) = lower[offset..].find(&ul) {
            let abs = offset + pos;
            let after = abs + ul.len();
            let after_ok = after >= lower.len()
                || !lower[after..]
                    .chars()
                    .next()
                    .map(|c| c.is_alphanumeric())
                    .unwrap_or(false);
            if after_ok {
                // Walk backwards skipping spaces
                let mut i = abs;
                while i > 0 && bytes[i - 1].is_ascii_whitespace() {
                    i -= 1;
                }
                let end_num = i;
                while i > 0 {
                    let ch = bytes[i - 1];
                    if ch.is_ascii_digit() || ch == b'.' || ch == b',' {
                        i -= 1;
                    } else {
                        break;
                    }
                }
                if i < end_num {
                    let num_s = lower[i..end_num].replace(',', ".");
                    if let Ok(v) = num_s.parse::<f64>() {
                        if v.is_finite() && v > 0.0 {
                            return Some(v);
                        }
                    }
                }
            }
            offset = abs + ul.len();
        }
    }
    None
}

pub fn has_voltage_token(text: &str, voltage: u32) -> bool {
    let target = voltage.to_string();
    let lower = text.to_lowercase();
    let mut off = 0;
    while let Some(pos) = lower[off..].find(&target) {
        let abs = off + pos;
        let before_ok = abs == 0
            || !lower[..abs]
                .chars()
                .next_back()
                .map(|c| c.is_ascii_digit())
                .unwrap_or(false);
        if before_ok {
            let rest = lower[abs + target.len()..].trim_start();
            if let Some(ch) = rest.chars().next() {
                if ch == 'v' || ch == 'в' {
                    let next = rest[ch.len_utf8()..].chars().next();
                    if !next.map(|c| c.is_alphanumeric()).unwrap_or(false) {
                        return true;
                    }
                }
            }
        }
        off = abs + target.len();
    }
    false
}
