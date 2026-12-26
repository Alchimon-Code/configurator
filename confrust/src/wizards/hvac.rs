use crate::catalog::Catalog;
use crate::models::Item;
use crate::wizards::{finalize_kit, push_bs, push_item, BomRow, Channels, Kit};
use serde::{Deserialize, Serialize};

fn d_sys() -> String { "vent_water".into() }
fn d_sup_kw() -> f64 { 4.0 }
fn d_exh_kw() -> f64 { 2.2 }
fn d_htr_kw() -> f64 { 15.0 }
fn d_true() -> bool { true }

#[derive(Debug, Clone, Deserialize)]
pub struct HvacReq {
    #[serde(default = "d_sys")]
    pub system_type: String, // "vent_water" | "vent_elec" | "itp_heat"
    #[serde(default = "d_sup_kw")]
    pub supply_kw: f64,
    #[serde(default = "d_true")]
    pub supply_vfd: bool,
    #[serde(default = "d_exh_kw")]
    pub exhaust_kw: f64,
    #[serde(default)]
    pub exhaust_vfd: bool,
    #[serde(default = "d_htr_kw")]
    pub heater_kw: f64,
    #[serde(default = "d_true")]
    pub has_recup: bool,
    #[serde(default)]
    pub has_cooler: bool,
    #[serde(default = "d_true")]
    pub pump_reserve: bool,
    #[serde(default = "d_true")]
    pub has_heat_meter: bool,
    #[serde(default = "d_true")]
    pub fire_stop: bool,
    #[serde(default = "d_true")]
    pub modbus: bool,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct HvacIo {
    pub di: u32,
    #[serde(rename = "do")]
    pub d_o: u32,
    pub ai_temp: u32,
    pub ai_420: u32,
    pub ao_010: u32,
    pub total: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct HvacRole {
    pub tag: String,
    pub name: String,
    pub spec: String,
    pub io_kind: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct HvacResp {
    pub system_type: String,
    pub system_label: String,
    pub phases: String,
    pub total_elec_kw: f64,
    pub total_i_a: f64,
    pub rec_incomer_a: u32,
    pub heater_stages: u32,
    pub rec_cabinet: String,
    pub io: HvacIo,
    pub roles: Vec<HvacRole>,
    pub note: String,
    pub svg: String,
    pub kits: Vec<Kit>,
}

const STD_CB: &[u32] = &[6, 10, 16, 20, 25, 32, 40, 50, 63, 80, 100, 125, 160, 200, 250];

fn rnd1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}
fn rnd2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

#[allow(clippy::too_many_arguments)]
fn render_hvac_svg(
    sys: &str,
    supply_kw: f64,
    supply_vfd: bool,
    exhaust_kw: f64,
    exhaust_vfd: bool,
    heater_kw: f64,
    heater_stages: u32,
    has_recup: bool,
    has_cooler: bool,
    pump_reserve: bool,
    has_heat_meter: bool,
    fire_stop: bool,
    modbus: bool,
    io: &HvacIo,
) -> String {
    let w = 900.0;
    let h = 400.0;
    let mut svg = String::with_capacity(10240);

    let title = match sys {
        "vent_elec" => "Мнемосхема ПВУ с электрокалорифером (P&ID)",
        "itp_heat" => "Мнемосхема ИТП отопления и ГВС (P&ID)",
        _ => "Мнемосхема ПВУ с водяным калорифером (P&ID)",
    };

    svg.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w:.0} {h:.0}" width="100%" style="max-height:410px;background:#ffffff;border-radius:8px;font-family:Segoe UI,Arial,sans-serif">
        <defs>
          <marker id="arrB" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse"><path d="M 0 1 L 10 5 L 0 9 z" fill="#0284c7"/></marker>
          <marker id="arrR" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse"><path d="M 0 1 L 10 5 L 0 9 z" fill="#dc2626"/></marker>
          <marker id="arrG" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse"><path d="M 0 1 L 10 5 L 0 9 z" fill="#475569"/></marker>
        </defs>
        <rect x="0" y="0" width="{w:.0}" height="{h:.0}" fill="#ffffff"/>
        <text x="20" y="26" font-size="14" font-weight="700" fill="#0f172a">{title}</text>
        <text x="{:.0}" y="26" text-anchor="end" font-size="11" fill="#475569">I/O: {} DI · {} DO · {} ТС · {} AI · {} AO (всего {})</text>
        <rect x="16" y="40" width="868" height="260" rx="6" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.2"/>"##,
        w - 20.0, io.di, io.d_o, io.ai_temp, io.ai_420, io.ao_010, io.total
    ));

    if sys == "itp_heat" {
        // --- ITP HEAT EXCHANGER + PUMPS + HEAT METER P&ID ---
        // Outdoor sensor Tнар
        svg.push_str(
            r##"<rect x="28" y="52" width="118" height="32" rx="4" fill="#e0f2fe" stroke="#0284c7" stroke-width="1.4"/>
            <text x="87" y="66" text-anchor="middle" font-size="9.5" font-weight="700" fill="#0369a1">TE1 · Tнар (°C)</text>
            <text x="87" y="79" text-anchor="middle" font-size="8.5" fill="#0284c7">Погодный график</text>"##
        );

        // Thermal network pipes (T1 supply red, T2 return blue)
        svg.push_str(
            r##"<text x="28" y="114" font-size="10.5" font-weight="700" fill="#dc2626">Т1 Подача ТС</text>
            <line x1="28" y1="122" x2="412" y2="122" stroke="#dc2626" stroke-width="3.2" marker-end="url(#arrR)"/>
            <text x="28" y="218" font-size="10.5" font-weight="700" fill="#0284c7">Т2 Обратка ТС</text>
            <line x1="412" y1="226" x2="28" y2="226" stroke="#0284c7" stroke-width="3.2" marker-end="url(#arrB)"/>"##
        );

        // Heat Meter УУТЭ (Взлёт ТСРВ)
        if has_heat_meter {
            svg.push_str(
                r##"<rect x="138" y="96" width="122" height="54" rx="5" fill="#fef3c7" stroke="#d97706" stroke-width="1.6"/>
                <text x="199" y="115" text-anchor="middle" font-size="10" font-weight="700" fill="#92400e">УУТЭ · Взлёт ТСРВ</text>
                <text x="199" y="129" text-anchor="middle" font-size="8.5" fill="#b45309">Расход ЭМ + T1/T2</text>
                <text x="199" y="142" text-anchor="middle" font-size="8.5" fill="#b45309">P1 / P2 (4–20 мА)</text>"##
            );
        } else {
            svg.push_str(
                r##"<circle cx="176" cy="122" r="12" fill="#ffffff" stroke="#dc2626" stroke-width="1.5"/>
                <text x="176" y="126" text-anchor="middle" font-size="9" font-weight="700" fill="#dc2626">P1</text>
                <circle cx="176" cy="226" r="12" fill="#ffffff" stroke="#0284c7" stroke-width="1.5"/>
                <text x="176" y="230" text-anchor="middle" font-size="9" font-weight="700" fill="#0284c7">P2</text>"##
            );
        }

        // Control valve Y1 (КЗР 0-10V) on T1
        svg.push_str(
            r##"<polygon points="312,110 334,122 312,134" fill="#fee2e2" stroke="#dc2626" stroke-width="1.6"/>
            <polygon points="356,110 334,122 356,134" fill="#fee2e2" stroke="#dc2626" stroke-width="1.6"/>
            <rect x="319" y="82" width="30" height="20" rx="3" fill="#ffffff" stroke="#dc2626" stroke-width="1.4"/>
            <text x="334" y="96" text-anchor="middle" font-size="9" font-weight="700" fill="#991b1b">M</text>
            <line x1="334" y1="102" x2="334" y2="122" stroke="#dc2626" stroke-width="1.5"/>
            <text x="334" y="75" text-anchor="middle" font-size="9" font-weight="700" fill="#991b1b">Y1 КЗР (0–10В)</text>"##
        );

        // Plate Heat Exchanger ТО-1
        svg.push_str(&format!(
            r##"<rect x="412" y="98" width="76" height="148" rx="5" fill="#fff7ed" stroke="#ea580c" stroke-width="2"/>
            <line x1="412" y1="98" x2="488" y2="246" stroke="#ea580c" stroke-width="1.3"/>
            <line x1="488" y1="98" x2="412" y2="246" stroke="#ea580c" stroke-width="1.3"/>
            <rect x="422" y="156" width="56" height="30" rx="3" fill="#ffffff" stroke="#ea580c" stroke-width="1.2"/>
            <text x="450" y="170" text-anchor="middle" font-size="10" font-weight="700" fill="#9a3412">ТО-1</text>
            <text x="450" y="182" text-anchor="middle" font-size="8.5" fill="#c2410c">{heater_kw:.0} кВт</text>"##
        ));

        // Secondary Heating Circuit
        svg.push_str(
            r##"<line x1="488" y1="122" x2="862" y2="122" stroke="#ea580c" stroke-width="3" marker-end="url(#arrR)"/>
            <text x="864" y="106" text-anchor="end" font-size="10" font-weight="700" fill="#9a3412">В систему отопления</text>
            <line x1="862" y1="226" x2="488" y2="226" stroke="#0369a1" stroke-width="3" marker-end="url(#arrB)"/>
            <text x="864" y="244" text-anchor="end" font-size="10" font-weight="700" fill="#0369a1">Обратка отопления</text>"##
        );

        // Circulation pump(s) H1 / H2
        let pump_lbl = if pump_reserve { "H1 / H2 (1+1)" } else { "H1 (Осн.)" };
        svg.push_str(&format!(
            r##"<circle cx="576" cy="122" r="20" fill="#eff6ff" stroke="#1d4ed8" stroke-width="2"/>
            <polygon points="569,112 589,122 569,132" fill="#1d4ed8"/>
            <text x="576" y="94" text-anchor="middle" font-size="9.5" font-weight="700" fill="#1e3a8a">{pump_lbl} · {supply_kw:.1} кВт</text>"##
        ));
        if supply_vfd {
            svg.push_str(
                r##"<rect x="550" y="148" width="52" height="18" rx="3" fill="#dbeafe" stroke="#2563eb" stroke-width="1.2"/>
                <text x="576" y="160" text-anchor="middle" font-size="9" font-weight="700" fill="#1e3a8a">ПЧ UZ1</text>"##
            );
        }

        // Sensors Tпод, Pконт, РД (dry run)
        svg.push_str(
            r##"<circle cx="668" cy="122" r="13" fill="#ffffff" stroke="#0f766e" stroke-width="1.5"/>
            <text x="668" y="126" text-anchor="middle" font-size="8.5" font-weight="700" fill="#0f766e">Tпод</text>
            <circle cx="722" cy="122" r="13" fill="#ffffff" stroke="#0369a1" stroke-width="1.5"/>
            <text x="722" y="126" text-anchor="middle" font-size="8.5" font-weight="700" fill="#0369a1">Pк</text>
            <rect x="642" y="210" width="84" height="30" rx="4" fill="#fef2f2" stroke="#dc2626" stroke-width="1.3"/>
            <text x="684" y="229" text-anchor="middle" font-size="9" font-weight="700" fill="#991b1b">РД сух. ход</text>"##
        );

        // Optional DHW (has_recup) & Makeup (has_cooler) badge boxes
        if has_recup {
            svg.push_str(&format!(
                r##"<rect x="524" y="256" width="166" height="34" rx="4" fill="#ecfdf5" stroke="#059669" stroke-width="1.4"/>
                <text x="607" y="271" text-anchor="middle" font-size="9.5" font-weight="700" fill="#065f46">+ Контур ГВС (ТО-2, Y2)</text>
                <text x="607" y="284" text-anchor="middle" font-size="8.5" fill="#047857">Насосы {exhaust_kw:.1} кВт{}</text>"##,
                if exhaust_vfd { " + ПЧ" } else { "" }
            ));
        }
        if has_cooler {
            svg.push_str(
                r##"<rect x="704" y="256" width="164" height="34" rx="4" fill="#eff6ff" stroke="#2563eb" stroke-width="1.4"/>
                <text x="786" y="271" text-anchor="middle" font-size="9.5" font-weight="700" fill="#1e3a8a">+ Узел подпитки</text>
                <text x="786" y="284" text-anchor="middle" font-size="8.5" fill="#1d4ed8">Клапан + дренаж</text>"##
            );
        }
    } else {
        // --- VENTILATION AHU P&ID (Supply top y=118, Exhaust bottom y=236) ---
        let y_sup = 118.0;
        let y_exh = 236.0;
        let has_exh = exhaust_kw > 0.05 || has_recup;

        // Supply duct line
        svg.push_str(&format!(
            r##"<text x="26" y="64" font-size="10.5" font-weight="700" fill="#0369a1">Приток (улица →)</text>
            <line x1="26" y1="{y_sup:.0}" x2="866" y2="{y_sup:.0}" stroke="#0284c7" stroke-width="3.2" marker-end="url(#arrB)"/>
            <text x="866" y="64" text-anchor="end" font-size="10.5" font-weight="700" fill="#0369a1">→ В помещение</text>"##
        ));

        // Intake damper M1
        svg.push_str(&format!(
            r##"<rect x="92" y="{:.0}" width="32" height="36" rx="3" fill="#ffffff" stroke="#475569" stroke-width="1.6"/>
            <line x1="98" y1="{:.0}" x2="118" y2="{:.0}" stroke="#334155" stroke-width="2"/>
            <line x1="98" y1="{:.0}" x2="118" y2="{:.0}" stroke="#334155" stroke-width="2"/>
            <text x="108" y="{:.0}" text-anchor="middle" font-size="9" font-weight="700" fill="#334155">Засл. M</text>"##,
            y_sup - 18.0, y_sup - 8.0, y_sup + 2.0, y_sup + 2.0, y_sup + 12.0, y_sup - 24.0
        ));

        // Outdoor temp sensor Tнар
        svg.push_str(&format!(
            r##"<circle cx="62" cy="{y_sup:.0}" r="11" fill="#e0f2fe" stroke="#0284c7" stroke-width="1.4"/>
            <text x="62" y="{:.0}" text-anchor="middle" font-size="8" font-weight="700" fill="#0369a1">Tнар</text>"##,
            y_sup + 3.0
        ));

        // Filter F1 + ΔP switch PDS1
        svg.push_str(&format!(
            r##"<rect x="150" y="{:.0}" width="36" height="44" rx="3" fill="#ffffff" stroke="#0284c7" stroke-width="1.6"/>
            <polyline points="154,{:.0} 182,{:.0} 154,{:.0} 182,{:.0}" fill="none" stroke="#0284c7" stroke-width="1.5"/>
            <text x="168" y="{:.0}" text-anchor="middle" font-size="9" font-weight="700" fill="#0369a1">F1 · ΔP</text>"##,
            y_sup - 22.0, y_sup - 15.0, y_sup - 5.0, y_sup + 5.0, y_sup + 15.0, y_sup - 28.0
        ));

        // Optional Recuperator linking Supply (y_sup) and Exhaust (y_exh)
        if has_recup {
            svg.push_str(&format!(
                r##"<rect x="216" y="{:.0}" width="84" height="{:.0}" rx="5" fill="#ecfdf5" fill-opacity="0.92" stroke="#059669" stroke-width="2"/>
                <line x1="216" y1="{:.0}" x2="300" y2="{:.0}" stroke="#059669" stroke-width="1.4" stroke-dasharray="4 3"/>
                <line x1="300" y1="{:.0}" x2="216" y2="{:.0}" stroke="#059669" stroke-width="1.4" stroke-dasharray="4 3"/>
                <rect x="226" y="162" width="64" height="30" rx="3" fill="#ffffff" stroke="#059669" stroke-width="1.2"/>
                <text x="258" y="176" text-anchor="middle" font-size="9.5" font-weight="700" fill="#065f46">РЕКУП.</text>
                <text x="258" y="187" text-anchor="middle" font-size="8" fill="#047857">0–10 В / ΔP</text>"##,
                y_sup - 26.0, (y_exh - y_sup) + 52.0,
                y_sup - 26.0, y_exh + 26.0,
                y_sup - 26.0, y_exh + 26.0
            ));
        }

        // Heater (Water coil + 3-way valve + frost thermostat OR Electric heater + SSR stages)
        let hx = if has_recup { 334.0 } else { 246.0 };
        if sys == "vent_water" {
            svg.push_str(&format!(
                r##"<rect x="{hx:.0}" y="{:.0}" width="112" height="50" rx="5" fill="#fff7ed" stroke="#dc2626" stroke-width="2"/>
                <polyline points="{:.0},{:.0} {:.0},{:.0} {:.0},{:.0} {:.0},{:.0}" fill="none" stroke="#dc2626" stroke-width="1.8"/>
                <text x="{:.0}" y="{:.0}" text-anchor="middle" font-size="9.5" font-weight="700" fill="#991b1b">Калорифер {heater_kw:.0} кВт</text>
                <text x="{:.0}" y="{:.0}" text-anchor="middle" font-size="8.5" fill="#b91c1c">Y1 3-ход. · TS1 · Tобр</text>
                <rect x="{:.0}" y="{:.0}" width="112" height="22" rx="3" fill="#fee2e2" stroke="#dc2626" stroke-width="1.2"/>
                <text x="{:.0}" y="{:.0}" text-anchor="middle" font-size="8.5" font-weight="700" fill="#991b1b">Насос{}</text>"##,
                y_sup - 25.0,
                hx + 16.0, y_sup + 14.0, hx + 40.0, y_sup - 14.0, hx + 68.0, y_sup + 14.0, hx + 94.0, y_sup - 14.0,
                hx + 56.0, y_sup - 31.0,
                hx + 56.0, y_sup + 38.0,
                hx, y_sup + 45.0,
                hx + 56.0, y_sup + 59.0,
                if pump_reserve { " 1+1 (резерв)" } else { " циркул." }
            ));
        } else {
            svg.push_str(&format!(
                r##"<rect x="{hx:.0}" y="{:.0}" width="118" height="50" rx="5" fill="#fef2f2" stroke="#dc2626" stroke-width="2"/>
                <path d="M {:.0} {:.0} l 12 -18 l 12 18 l 12 -18 l 12 18 l 12 -18 l 12 18" fill="none" stroke="#dc2626" stroke-width="2"/>
                <text x="{:.0}" y="{:.0}" text-anchor="middle" font-size="9.5" font-weight="700" fill="#991b1b">ТЭН {heater_kw:.0} кВт ({heater_stages} ст.)</text>
                <text x="{:.0}" y="{:.0}" text-anchor="middle" font-size="8.5" fill="#b91c1c">ТТР ШИМ + 2×Термозащ.</text>"##,
                y_sup - 25.0,
                hx + 22.0, y_sup + 8.0,
                hx + 59.0, y_sup - 31.0,
                hx + 59.0, y_sup + 39.0
            ));
        }

        // Optional Cooler
        let cool_x = hx + 142.0;
        if has_cooler {
            svg.push_str(&format!(
                r##"<rect x="{cool_x:.0}" y="{:.0}" width="66" height="44" rx="5" fill="#e0f2fe" stroke="#0284c7" stroke-width="1.8"/>
                <text x="{:.0}" y="{:.0}" text-anchor="middle" font-size="10" font-weight="700" fill="#0369a1">Охлад.</text>
                <text x="{:.0}" y="{:.0}" text-anchor="middle" font-size="8" fill="#0284c7">ККБ / 0–10В</text>"##,
                y_sup - 22.0, cool_x + 33.0, y_sup - 2.0, cool_x + 33.0, y_sup + 12.0
            ));
        }

        // Supply Fan M1 + VFD badge
        let fx: f64 = if has_cooler { cool_x + 114.0 } else { hx + 190.0 };
        svg.push_str(&format!(
            r##"<circle cx="{fx:.0}" cy="{y_sup:.0}" r="24" fill="#eff6ff" stroke="#1d4ed8" stroke-width="2.2"/>
            <polygon points="{:.0},{:.0} {:.0},{:.0} {:.0},{:.0}" fill="#1d4ed8"/>
            <text x="{fx:.0}" y="{:.0}" text-anchor="middle" font-size="9.5" font-weight="700" fill="#1e3a8a">Приток {supply_kw:.1} кВт</text>"##,
            fx - 10.0, y_sup - 12.0, fx + 15.0, y_sup, fx - 10.0, y_sup + 12.0, y_sup - 30.0
        ));
        if supply_vfd {
            svg.push_str(&format!(
                r##"<rect x="{:.0}" y="{:.0}" width="54" height="18" rx="3" fill="#dbeafe" stroke="#2563eb" stroke-width="1.2"/>
                <text x="{fx:.0}" y="{:.0}" text-anchor="middle" font-size="9" font-weight="700" fill="#1e3a8a">ПЧ UZ1</text>"##,
                fx - 27.0, y_sup + 30.0, y_sup + 42.0
            ));
        }

        // Supply duct temp sensor Tкан
        let tx = (fx + 74.0).min(804.0);
        svg.push_str(&format!(
            r##"<circle cx="{tx:.0}" cy="{y_sup:.0}" r="13" fill="#ffffff" stroke="#0f766e" stroke-width="1.6"/>
            <text x="{tx:.0}" y="{:.0}" text-anchor="middle" font-size="8.5" font-weight="700" fill="#0f766e">Tкан</text>"##,
            y_sup + 3.0
        ));

        // Exhaust duct (if exhaust_kw > 0 or recup)
        if has_exh {
            svg.push_str(&format!(
                r##"<text x="866" y="214" text-anchor="end" font-size="10" font-weight="700" fill="#475569">Вытяжка (из помещ.)</text>
                <line x1="866" y1="{y_exh:.0}" x2="26" y2="{y_exh:.0}" stroke="#64748b" stroke-width="3" marker-end="url(#arrG)"/>
                <text x="26" y="214" font-size="10" font-weight="700" fill="#475569">На улицу</text>
                <circle cx="776" cy="{y_exh:.0}" r="13" fill="#ffffff" stroke="#475569" stroke-width="1.5"/>
                <text x="776" y="{:.0}" text-anchor="middle" font-size="8.5" font-weight="700" fill="#334155">Tвыт</text>
                <circle cx="{fx:.0}" cy="{y_exh:.0}" r="22" fill="#f1f5f9" stroke="#334155" stroke-width="2"/>
                <polygon points="{:.0},{:.0} {:.0},{:.0} {:.0},{:.0}" fill="#334155"/>
                <text x="{fx:.0}" y="{:.0}" text-anchor="middle" font-size="9.5" font-weight="700" fill="#334155">Вытяжка {exhaust_kw:.1} кВт</text>"##,
                y_exh + 3.0,
                fx + 9.0, y_exh - 11.0, fx - 14.0, y_exh, fx + 9.0, y_exh + 11.0,
                y_exh + 36.0
            ));
            if exhaust_vfd {
                svg.push_str(&format!(
                    r##"<rect x="{:.0}" y="{:.0}" width="54" height="18" rx="3" fill="#e2e8f0" stroke="#475569" stroke-width="1.2"/>
                    <text x="{fx:.0}" y="{:.0}" text-anchor="middle" font-size="9" font-weight="700" fill="#1e293b">ПЧ UZ2</text>"##,
                    fx - 27.0, y_exh - 44.0, y_exh - 32.0
                ));
            }
        }
    }

    // --- BOTTOM CONTROL CABINET STRIP ---
    svg.push_str(&format!(
        r##"<rect x="16" y="314" width="520" height="54" rx="6" fill="#ecfdf5" stroke="#059669" stroke-width="1.8"/>
        <text x="32" y="336" font-size="11.5" font-weight="700" fill="#065f46">A1 · Шкаф автоматики ШУВ / ШУИТП (ПЛК210 / ПР200 / ONI PLR)</text>
        <text x="32" y="354" font-size="10" fill="#047857">Каналы: {} DI · {} DO · {} AI(ТС) · {} AI(4–20мА) · {} AO(0–10В) · Питание =24 В DC</text>"##,
        io.di, io.d_o, io.ai_temp, io.ai_420, io.ao_010
    ));

    if fire_stop {
        svg.push_str(
            r##"<rect x="550" y="314" width="156" height="54" rx="6" fill="#fef2f2" stroke="#dc2626" stroke-width="1.6"/>
            <text x="628" y="336" text-anchor="middle" font-size="10.5" font-weight="700" fill="#991b1b">АПС «ПОЖАР» (NC)</text>
            <text x="628" y="353" text-anchor="middle" font-size="9" fill="#b91c1c">Стоп + закрытие клапанов</text>"##
        );
    }
    if modbus {
        let mx = if fire_stop { 720.0 } else { 550.0 };
        let mw = if fire_stop { 164.0 } else { 334.0 };
        svg.push_str(&format!(
            r##"<rect x="{mx:.0}" y="314" width="{mw:.0}" height="54" rx="6" fill="#eff6ff" stroke="#2563eb" stroke-width="1.6"/>
            <text x="{:.0}" y="336" text-anchor="middle" font-size="10.5" font-weight="700" fill="#1e3a8a">Modbus RTU / TCP</text>
            <text x="{:.0}" y="353" text-anchor="middle" font-size="9" fill="#1d4ed8">RS-485 / Ethernet → BMS</text>"##,
            mx + mw / 2.0, mx + mw / 2.0
        ));
    }

    svg.push_str(
        r##"<text x="16" y="388" font-size="10" fill="#64748b">СП 60.13330 (ОВиК) · СП 41-101-95 (ИТП) · Защита калорифера от заморозки по Tобр и капиллярному термостату TS1</text></svg>"##
    );
    svg
}

fn find_vfd_for_brand<'a>(cat: &'a Catalog, brand: &str, kw_req: f64) -> Option<&'a Item> {
    let drive_cats = ["v_vfd", "o_drive", "m_drive", "iv_drv", "eh_drv", "in_drv", "vs_drv", "rd_drv", "si_drv", "dl_drv"];
    let mut cands: Vec<&Item> = drive_cats
        .iter()
        .flat_map(|c| cat.cat_slice(c).iter().map(|&i| &cat.items[i]))
        .chain(cat.by_brand.get(brand).into_iter().flat_map(|v| v.iter().map(|&i| &cat.items[i])))
        .filter(|x| x.b == brand)
        .filter(|x| {
            let nl = x.n.to_lowercase();
            (nl.contains("преобразователь частоты") || nl.contains("пчв") || nl.contains(" пч ") || nl.contains("частот"))
                && !nl.contains("пульт")
                && !nl.contains("дроссел")
                && !nl.contains("резистор")
                && !nl.contains("опци")
                && !nl.contains("кабел")
                && !nl.contains("плата")
        })
        .filter(|x| {
            x.attr_f64("kw")
                .map(|k| k >= kw_req * 0.95 && k <= kw_req * 1.8)
                .unwrap_or(false)
        })
        .collect();
    cands.sort_by(|a, b| {
        a.attr_f64("kw")
            .unwrap_or(999.0)
            .total_cmp(&b.attr_f64("kw").unwrap_or(999.0))
            .then_with(|| a.p.is_none().cmp(&b.p.is_none()))
            .then_with(|| a.p.unwrap_or(1e12).total_cmp(&b.p.unwrap_or(1e12)))
    });
    cands.into_iter().next()
}

fn find_incomer_cb<'a>(cat: &'a Catalog, pref_brand: &str, poles: &str, cur_a: u32) -> Option<&'a Item> {
    let cats = if cur_a <= 63 {
        &["mcb", "i_modul", "k_din", "sd_break"][..]
    } else {
        &["mccb", "k_power", "hy_pwr", "kn_pwr"][..]
    };
    cats.iter()
        .flat_map(|c| cat.cat_slice(c).iter().map(|&i| &cat.items[i]))
        .filter(|x| {
            let nl = x.n.to_lowercase();
            x.p.is_some()
                && !nl.contains("контакт")
                && !nl.contains("привод")
                && !nl.contains("расцепит")
                && x.attr_str("poles").as_deref() == Some(poles)
                && x.attr_f64("cur")
                    .map(|c| c >= cur_a as f64 * 0.98 && c <= cur_a as f64 * 1.35)
                    .unwrap_or(false)
        })
        .min_by(|a, b| {
            let a_b = a.b == pref_brand;
            let b_b = b.b == pref_brand;
            b_b.cmp(&a_b)
                .then_with(|| a.attr_f64("cur").unwrap_or(999.0).total_cmp(&b.attr_f64("cur").unwrap_or(999.0)))
                .then_with(|| a.p.unwrap_or(1e12).total_cmp(&b.p.unwrap_or(1e12)))
        })
}

fn find_km_for_kw<'a>(cat: &'a Catalog, pref_brand: &str, kw: f64) -> Option<&'a Item> {
    let min_i = (kw * 1000.0 / (3.0_f64.sqrt() * 400.0 * 0.85 * 0.88)).max(9.0);
    cat.cat_slice("km")
        .iter()
        .map(|&i| &cat.items[i])
        .filter(|x| {
            x.p.is_some()
                && x.attr_f64("cur")
                    .map(|c| c >= min_i && c <= min_i * 2.5)
                    .unwrap_or(false)
        })
        .min_by(|a, b| {
            let a_b = a.b == pref_brand;
            let b_b = b.b == pref_brand;
            b_b.cmp(&a_b)
                .then_with(|| a.attr_f64("cur").unwrap_or(999.0).total_cmp(&b.attr_f64("cur").unwrap_or(999.0)))
                .then_with(|| a.p.unwrap_or(1e12).total_cmp(&b.p.unwrap_or(1e12)))
        })
}

pub fn calc_hvac(cat: &Catalog, req: &HvacReq) -> HvacResp {
    let sqrt3 = 3.0_f64.sqrt();
    let sys = match req.system_type.as_str() {
        "vent_elec" => "vent_elec",
        "itp_heat" => "itp_heat",
        _ => "vent_water",
    };
    let supply_kw = req.supply_kw.clamp(0.37, 75.0);
    let exhaust_kw = req.exhaust_kw.clamp(0.0, 55.0);
    let heater_kw = req.heater_kw.clamp(1.0, 500.0);
    let has_exh = exhaust_kw > 0.05;

    let heater_stages = if sys == "vent_elec" {
        if heater_kw <= 6.0 {
            1
        } else if heater_kw <= 18.0 {
            2
        } else {
            3
        }
    } else {
        0
    };

    // 1. Automatic I/O channel synthesis + equipment role breakdown
    let mut io = HvacIo::default();
    let mut roles: Vec<HvacRole> = Vec::new();

    match sys {
        "vent_water" => {
            io.di += 5; // Фильтр ΔP, термостат заморозки TS1, контроль прит. вент., Ручн/Авто, концевик заслонки
            io.d_o += 4; // Заслонка притока, пуск притока, лампа Работа, лампа Авария
            io.ai_temp += 3; // Tнар, Tкан, Tобр воды
            io.ao_010 += 1; // 3-ходовой клапан калорифера 0-10В

            roles.push(HvacRole { tag: "M1".into(), name: "Приточный вентилятор".into(), spec: format!("{supply_kw:.1} кВт{}", if req.supply_vfd { " · ПЧ" } else { " · контактор" }), io_kind: if req.supply_vfd { "1 DI + 1 DO + 1 AO" } else { "1 DI + 1 DO" }.into() });
            roles.push(HvacRole { tag: "Y1".into(), name: "Клапан водяного калорифера".into(), spec: format!("3-ходовой 0–10 В ({heater_kw:.0} кВт тепл.)"), io_kind: "1 AO (0–10В)".into() });
            roles.push(HvacRole { tag: "TS1".into(), name: "Защита калорифера от заморозки".into(), spec: "Капиллярный термостат + датчик Tобр".into(), io_kind: "1 DI + 1 AI(ТС)".into() });
            roles.push(HvacRole { tag: "PDS1".into(), name: "Контроль засорения фильтра".into(), spec: "Реле перепада давления ΔP".into(), io_kind: "1 DI".into() });
            roles.push(HvacRole { tag: "TE1..3".into(), name: "Датчики температуры (Tнар, Tкан, Tобр)".into(), spec: "Pt100 / Pt1000 / ДТС".into(), io_kind: "3 AI(ТС)".into() });

            let pump_n = if req.pump_reserve { 2 } else { 1 };
            io.di += pump_n;
            io.d_o += pump_n;
            roles.push(HvacRole { tag: "H1".into(), name: if req.pump_reserve { "Насосы калорифера (осн. + рез.)" } else { "Циркуляционный насос калорифера" }.into(), spec: format!("{pump_n}×0.37 кВт (АВР/ротация)"), io_kind: format!("{pump_n} DI + {pump_n} DO") });

            if req.supply_vfd {
                io.ai_420 += 1;
                io.ao_010 += 1;
            }
            if has_exh {
                io.di += 2;
                io.d_o += 2;
                io.ai_temp += 1;
                if req.exhaust_vfd {
                    io.ai_420 += 1;
                    io.ao_010 += 1;
                }
                roles.push(HvacRole { tag: "M2".into(), name: "Вытяжной вентилятор".into(), spec: format!("{exhaust_kw:.1} кВт{}", if req.exhaust_vfd { " · ПЧ" } else { " · контактор" }), io_kind: if req.exhaust_vfd { "2 DI + 2 DO + 1 AI + 1 AO" } else { "2 DI + 2 DO" }.into() });
            }
            if req.has_recup {
                io.di += 1;
                io.d_o += 1;
                io.ao_010 += 1;
                if !has_exh {
                    io.ai_temp += 1;
                }
                roles.push(HvacRole { tag: "REC".into(), name: "Рекуператор (ротор / байпас)".into(), spec: "Привод 0–10 В + защита обмерзания ΔP".into(), io_kind: "1 DI + 1 DO + 1 AO".into() });
            }
            if req.has_cooler {
                io.di += 1;
                io.d_o += 1;
                io.ao_010 += 1;
                roles.push(HvacRole { tag: "COOL".into(), name: "Секция охлаждения / ККБ".into(), spec: "Пуск ККБ + клапан 0–10 В + авария".into(), io_kind: "1 DI + 1 DO + 1 AO".into() });
            }
        }
        "vent_elec" => {
            io.di += 6; // Фильтр ΔP, перегрев ТЭН ст.1 и ст.2, прит. вент., Ручн/Авто, заслонка
            io.d_o += 4 + heater_stages; // Заслонка, приток, ступени ТЭН, лампы Работа/Авария
            io.ai_temp += 2; // Tнар, Tкан
            io.ao_010 += 1; // Плавная модуляция ТТР 1-й ступени (0-10В / ШИМ)

            roles.push(HvacRole { tag: "M1".into(), name: "Приточный вентилятор".into(), spec: format!("{supply_kw:.1} кВт{}", if req.supply_vfd { " · ПЧ" } else { " · контактор" }), io_kind: if req.supply_vfd { "1 DI + 1 DO + 1 AO" } else { "1 DI + 1 DO" }.into() });
            roles.push(HvacRole { tag: "EK1".into(), name: "Электрокалорифер ТЭН".into(), spec: format!("{heater_kw:.1} кВт · {heater_stages} ступ. (ТТР ШИМ + KM)"), io_kind: format!("2 DI + {heater_stages} DO + 1 AO") });
            roles.push(HvacRole { tag: "PDS1".into(), name: "Фильтр и контроль потока воздуха".into(), spec: "2× реле перепада давления ΔP".into(), io_kind: "2 DI".into() });
            roles.push(HvacRole { tag: "TE1..2".into(), name: "Датчики температуры (Tнар, Tкан)".into(), spec: "Pt100 / ДТС канальный".into(), io_kind: "2 AI(ТС)".into() });

            if req.supply_vfd {
                io.ai_420 += 1;
                io.ao_010 += 1;
            }
            if has_exh {
                io.di += 2;
                io.d_o += 2;
                io.ai_temp += 1;
                if req.exhaust_vfd {
                    io.ai_420 += 1;
                    io.ao_010 += 1;
                }
                roles.push(HvacRole { tag: "M2".into(), name: "Вытяжной вентилятор".into(), spec: format!("{exhaust_kw:.1} кВт{}", if req.exhaust_vfd { " · ПЧ" } else { " · контактор" }), io_kind: "2 DI + 2 DO".into() });
            }
            if req.has_recup {
                io.di += 1;
                io.d_o += 1;
                io.ao_010 += 1;
                if !has_exh {
                    io.ai_temp += 1;
                }
                roles.push(HvacRole { tag: "REC".into(), name: "Рекуператор".into(), spec: "Управление 0–10 В + ΔP".into(), io_kind: "1 DI + 1 DO + 1 AO".into() });
            }
            if req.has_cooler {
                io.di += 1;
                io.d_o += 1;
                io.ao_010 += 1;
                roles.push(HvacRole { tag: "COOL".into(), name: "Охладитель / ККБ".into(), spec: "Пуск + клапан 0–10 В".into(), io_kind: "1 DI + 1 DO + 1 AO".into() });
            }
        }
        _ => {
            // itp_heat
            let p_heat_n = if req.pump_reserve { 2 } else { 1 };
            io.di += 3 + p_heat_n; // Сухой ход, макс. давл., Ручн/Авто + насосы отопления
            io.d_o += 2 + p_heat_n; // Насосы отопления + Работа/Авария
            io.ai_temp += 5; // Tнар, T1, T2, Tпод_от, Tобр_от
            io.ai_420 += 3; // P1, P2, Pконт
            io.ao_010 += 1; // КЗР отопления 0-10В

            roles.push(HvacRole { tag: "H1/H2".into(), name: "Циркуляционные насосы отопления".into(), spec: format!("{p_heat_n}×{supply_kw:.1} кВт{}", if req.supply_vfd { " · ПЧ" } else { "" }), io_kind: format!("{p_heat_n} DI + {p_heat_n} DO") });
            roles.push(HvacRole { tag: "Y1".into(), name: "Клапан КЗР контура отопления".into(), spec: format!("Регулирующий 0–10 В (ТО {heater_kw:.0} кВт)"), io_kind: "1 AO (0–10В)".into() });
            roles.push(HvacRole { tag: "TE1..5".into(), name: "Термопреобразователи ИТП".into(), spec: "Tнар, T1/T2 теплосети, Tпод/Tобр".into(), io_kind: "5 AI(ТС)".into() });
            roles.push(HvacRole { tag: "PE1..3".into(), name: "Датчики и реле давления (сух. ход)".into(), spec: "4–20 мА (ЭЛЕМЕР АИР) + реле ПРОМА".into(), io_kind: "2 DI + 3 AI(4–20мА)".into() });

            if req.supply_vfd {
                io.ao_010 += 1;
            }
            if req.has_recup {
                // Контур ГВС
                let p_gvs_n = if req.pump_reserve { 2 } else { 1 };
                io.di += p_gvs_n;
                io.d_o += p_gvs_n;
                io.ai_temp += 1;
                io.ai_420 += 1;
                io.ao_010 += 1 + if req.exhaust_vfd { 1 } else { 0 };
                roles.push(HvacRole { tag: "H3/H4".into(), name: "Контур ГВС (насосы + КЗР Y2)".into(), spec: format!("{p_gvs_n}×{exhaust_kw:.1} кВт + Tгвс + Pгвс"), io_kind: format!("{p_gvs_n} DI + {p_gvs_n} DO + 1 ТС + 1 AI + 1 AO") });
            }
            if req.has_cooler {
                // Узел подпитки и дренажа
                io.di += 2;
                io.d_o += 1;
                roles.push(HvacRole { tag: "M5".into(), name: "Узел подпитки и дренажа".into(), spec: "Соленоид / насос 0.75 кВт + датчик затопления".into(), io_kind: "2 DI + 1 DO".into() });
            }
            if req.has_heat_meter {
                roles.push(HvacRole { tag: "QM1".into(), name: "Узел учёта тепловой энергии (УУТЭ)".into(), spec: "Тепловычислитель Взлёт ТСРВ + расходомер ЭМ".into(), io_kind: "RS-485 Modbus".into() });
            }
        }
    }

    if req.fire_stop {
        io.di += 1;
        roles.push(HvacRole { tag: "FIRE".into(), name: "Вход от АПС «ПОЖАР» (NC)".into(), spec: "Аппаратный разрыв + DI контроллера".into(), io_kind: "1 DI".into() });
    }
    if req.modbus {
        roles.push(HvacRole { tag: "BMS".into(), name: "Диспетчеризация Modbus RTU / TCP".into(), spec: "RS-485 / Ethernet порт контроллера".into(), io_kind: "RS-485 / Eth".into() });
    }
    io.total = io.di + io.d_o + io.ai_temp + io.ai_420 + io.ao_010;

    // 2. Total electrical power, current, incomer breaker & cabinet size
    let total_elec_kw = match sys {
        "vent_elec" => supply_kw + exhaust_kw + heater_kw + 0.15,
        "itp_heat" => {
            supply_kw
                + if req.has_recup { exhaust_kw } else { 0.0 }
                + if req.has_cooler { 0.75 } else { 0.0 }
                + 0.15
        }
        _ => supply_kw + exhaust_kw + 0.37 + 0.15,
    };
    let is_3p = total_elec_kw >= 3.0 || supply_kw >= 2.2 || (sys == "vent_elec" && heater_kw >= 6.0);
    let phases = if is_3p { "3Ф 400 В" } else { "1Ф 230 В" };
    let total_i_a = if is_3p {
        (total_elec_kw * 1000.0) / (sqrt3 * 400.0 * 0.87)
    } else {
        (total_elec_kw * 1000.0) / (230.0 * 0.88)
    };
    let rec_incomer_a = STD_CB
        .iter()
        .copied()
        .find(|&c| (c as f64) >= total_i_a * 1.25)
        .unwrap_or(250);

    let vfd_cnt = (if req.supply_vfd { 1 } else { 0 }) + (if req.exhaust_vfd && (has_exh || req.has_recup) { 1 } else { 0 });
    let (rec_cabinet, cab_detail) = if vfd_cnt >= 2 || total_elec_kw >= 20.0 || io.total >= 26 {
        (
            "1000×800×300 IP54".to_string(),
            "1000×800×300 мм IP54 (напольный/навесной + вентилятор)",
        )
    } else if vfd_cnt == 1 || io.total >= 16 || sys == "vent_elec" {
        (
            "800×600×300 IP54".to_string(),
            "800×600×300 мм IP54 (навесной с отводом тепла ПЧ/ТТР)",
        )
    } else {
        (
            "600×500×250 IP54".to_string(),
            "600×500×250 мм IP54 (компактный шкаф автоматики)",
        )
    };

    let system_label = match sys {
        "vent_elec" => "Приточно-вытяжная вентиляция (электрокалорифер)",
        "itp_heat" => "Индивидуальный тепловой пункт (ИТП отопление/ГВС)",
        _ => "Приточно-вытяжная вентиляция (водяной калорифер)",
    }
    .to_string();

    let note = format!(
        "{system_label}: расчётная нагрузка {total_elec_kw:.1} кВт ({phases}, I = {total_i_a:.1} А → вводной АВ {rec_incomer_a} А). Синтезировано {} каналов ({} DI / {} DO / {} ТС / {} AI / {} AO). Реком. корпус: {cab_detail}.",
        io.total, io.di, io.d_o, io.ai_temp, io.ai_420, io.ao_010
    );

    let svg = render_hvac_svg(
        sys,
        supply_kw,
        req.supply_vfd,
        exhaust_kw,
        req.exhaust_vfd,
        heater_kw,
        heater_stages,
        req.has_recup,
        req.has_cooler,
        req.pump_reserve,
        req.has_heat_meter,
        req.fire_stop,
        req.modbus,
        &io,
    );

    let prov_io = Channels {
        di: io.di,
        d_o: io.d_o,
        ai: io.ai_420,
        ait: io.ai_temp,
        ao: io.ao_010,
        fdi: 0,
    };
    let cb_poles = if is_3p { "3P" } else { "2P" };
    let incomer_iek = find_incomer_cb(cat, "i", cb_poles, rec_incomer_a);
    let incomer_keaz = find_incomer_cb(cat, "k", cb_poles, rec_incomer_a);

    let mut kits: Vec<Kit> = Vec::new();

    // =========================================================================
    // KIT 1: ОВЕН ПЛК210 / ПР200 + ПЧВ + ДТС + БП60Б (+ ТТР KIPPRIBOR)
    // =========================================================================
    {
        let mut bom: Vec<BomRow> = Vec::new();
        let compact = io.di <= 8 && io.d_o <= 8 && (io.ai_temp + io.ai_420) <= 4 && io.ao_010 <= 2;
        if compact {
            if !push_bs(cat, &mut bom, "o", "ПР200-24.2.2.0", 1, "Программируемое реле ОВЕН ПР200 (экран, 2×RS-485)") {
                if let Some(pr) = cat.cat_slice("o_pr").iter().map(|&i| &cat.items[i]).find(|x| x.n.contains("ПР200") && x.p.is_some()) {
                    push_item(&mut bom, pr, 1, "Программируемое реле ОВЕН ПР200");
                }
            }
        } else {
            // ПЛК210 + расширение Мх210 при нехватке каналов
            let plc = cat
                .cat_slice("o_plc")
                .iter()
                .map(|&i| &cat.items[i])
                .find(|x| x.n.contains("ПЛК210-0") && x.p.is_some())
                .or_else(|| cat.cat_slice("o_plc").iter().map(|&i| &cat.items[i]).find(|x| x.n.contains("ПЛК210") && x.p.is_some()));
            if let Some(p) = plc {
                push_item(&mut bom, p, 1, "Контроллер ОВЕН ПЛК210 (CODESYS V3.5, Ethernet/RS-485)");
            }
            if io.ai_temp + io.ai_420 > 2 {
                if let Some(ai_m) = cat.cat_slice("o_io").iter().map(|&i| &cat.items[i]).find(|x| x.n.contains("МВ210-101") && x.p.is_some()) {
                    push_item(&mut bom, ai_m, (io.ai_temp + io.ai_420).div_ceil(8).max(1), "Модуль аналогового ввода ОВЕН МВ210-101 (8 AI/ТС)");
                }
            }
            if io.ao_010 > 2 {
                if let Some(ao_m) = cat.cat_slice("o_io").iter().map(|&i| &cat.items[i]).find(|x| x.n.contains("МУ210-501") && x.p.is_some()) {
                    push_item(&mut bom, ao_m, io.ao_010.div_ceil(4).max(1), "Модуль аналогового вывода ОВЕН МУ210-501 (4 AO)");
                }
            }
        }
        // Блок питания ОВЕН =24 В (из каталога cat.plc.psus с резервом QTECH/Omron — 100% с ценой)
        let owen_psu_sku = cat
            .plc
            .psus
            .iter()
            .find(|v| v.get("w").and_then(|x| x.as_str()) == Some("БП60Б-Д4-24"))
            .or_else(|| cat.plc.psus.first())
            .and_then(|v| v.get("s").and_then(|x| x.as_str()));
        if let Some(ps) = owen_psu_sku.and_then(|s| cat.find_bs("o", s)) {
            push_item(&mut bom, ps, 1, "Блок питания =24 В DIN ОВЕН БП60Б-Д4-24");
        } else if let Some(ps) = cat.find_bs("qt", "QDR-60-24").or_else(|| cat.find_bs("om", "S8VK-C06024")) {
            push_item(&mut bom, ps, 1, "Блок питания =24 В DIN");
        }
        // ПЧВ ОВЕН (приток / насос и вытяжка)
        if req.supply_vfd {
            if let Some(vfd) = find_vfd_for_brand(cat, "o", supply_kw).or_else(|| find_vfd_for_brand(cat, "v", supply_kw)) {
                push_item(&mut bom, vfd, 1, format!("ПЧ притока/насосов {supply_kw:.1} кВт"));
            }
        } else if let Some(km) = find_km_for_kw(cat, "k", supply_kw) {
            push_item(&mut bom, km, if sys == "itp_heat" && req.pump_reserve { 2 } else { 1 }, "Контактор притока / насосов");
        }
        if req.exhaust_vfd && (has_exh || (sys == "itp_heat" && req.has_recup)) {
            if let Some(vfd) = find_vfd_for_brand(cat, "o", exhaust_kw.max(0.75)).or_else(|| find_vfd_for_brand(cat, "v", exhaust_kw.max(0.75))) {
                push_item(&mut bom, vfd, 1, format!("ПЧ вытяжки/ГВС {exhaust_kw:.1} кВт"));
            }
        }
        // Датчики температуры ОВЕН ДТС + давления ПД100
        if io.ai_temp > 0 {
            if let Some(dts) = cat.cat_slice("o_sens").iter().map(|&i| &cat.items[i]).find(|x| x.b == "o" && x.n.to_lowercase().contains("дтс") && x.p.is_some()) {
                push_item(&mut bom, dts, io.ai_temp, "Датчики температуры ОВЕН ДТС (Pt100/Pt1000)");
            }
        }
        if io.ai_420 > 0 {
            if let Some(pd) = cat.cat_slice("o_sens").iter().map(|&i| &cat.items[i]).find(|x| x.b == "o" && x.n.to_lowercase().contains("пд100") && x.p.is_some()) {
                push_item(&mut bom, pd, io.ai_420, "Датчики давления ОВЕН ПД100 (4–20 мА)");
            }
        }
        // ТТР для электрокалорифера
        if sys == "vent_elec" {
            let ssr_sku = if heater_kw <= 12.0 { "HT-2544.ZD3" } else if heater_kw <= 24.0 { "HT-4044.ZD3" } else { "HT-6044.ZD3" };
            push_bs(cat, &mut bom, "kp", ssr_sku, 1, "Твердотельное реле 3Ф (ШИМ-ступень ТЭН)");
            push_bs(cat, &mut bom, "kp", "РТР061", 1, "Радиатор охлаждения ТТР KIPPRIBOR");
        }
        if let Some(cb) = incomer_keaz.or(incomer_iek) {
            push_item(&mut bom, cb, 1, format!("Вводной автомат {cb_poles} {rec_incomer_a} А"));
        }
        if !bom.is_empty() {
            kits.push(finalize_kit(
                "hvac_owen",
                "o",
                "hvac",
                format!("ОВЕН (РФ) · {} + ПЧВ + ДТС", if compact { "ПР200" } else { "ПЛК210 + Мх210" }),
                format!("{total_elec_kw:.1} кВт · {} кан. I/O · Modbus", io.total),
                bom,
                vec![note.clone()],
                Some(prov_io.clone()),
            ));
        }
    }

    // =========================================================================
    // KIT 2: ONI (IEK Group, РФ) · PLC-M / PLR-S + HMI ETG-070 + ПЧ M680/A650 + IEK
    // =========================================================================
    {
        let mut bom: Vec<BomRow> = Vec::new();
        let oni_plc_sku = if io.total <= 14 {
            "PLR-M-CPU-1208R-DC"
        } else if io.total <= 22 {
            "PLC-M-CPU-1410R-DC"
        } else {
            "PLC-M-CPU-2016R-AC"
        };
        let oni_plc = cat
            .find_bs("m", oni_plc_sku)
            .or_else(|| cat.find_bs("m", "PLC-430-CPU-12U06R-1DC-00"))
            .or_else(|| cat.find_bs("m", "PLR-S-CPU-1410R-AC-BE"))
            .or_else(|| cat.cat_slice("m_plc").iter().map(|&i| &cat.items[i]).find(|x| x.b == "m" && x.p.is_some()));
        if let Some(p) = oni_plc {
            push_item(&mut bom, p, 1, "Контроллер ONI PLC-M / PLR (IEK Group, Modbus RTU/TCP)");
        }
        let hmi_sku = if io.total >= 22 { "ETG-150-EPS-101-0000" } else { "ETG-150-EPS-070-0000" };
        if let Some(hmi) = cat
            .find_bs("m", hmi_sku)
            .or_else(|| cat.cat_slice("m_hmi").iter().map(|&i| &cat.items[i]).find(|x| x.b == "m" && x.p.is_some()))
        {
            push_item(&mut bom, hmi, 1, "Панель оператора ONI HMI ETG на дверь шкафа");
        }
        let pick_oni_vfd = |kw: f64| -> Option<&Item> {
            let sku = if kw <= 1.5 {
                "M680-33E015TM"
            } else if kw <= 2.2 {
                "M680-33E022TM"
            } else if kw <= 4.0 {
                "M680-33E040TM"
            } else if kw <= 7.5 {
                "M680-33E075TM"
            } else {
                "M680-33E110TM"
            };
            cat.find_bs("m", sku).or_else(|| find_vfd_for_brand(cat, "m", kw))
        };
        if req.supply_vfd {
            if let Some(vfd) = pick_oni_vfd(supply_kw) {
                push_item(&mut bom, vfd, 1, format!("ПЧ ONI M680/A650 притока/насосов ({supply_kw:.1} кВт)"));
            }
        } else if let Some(km) = find_km_for_kw(cat, "i", supply_kw) {
            push_item(&mut bom, km, if sys == "itp_heat" && req.pump_reserve { 2 } else { 1 }, "Контактор притока / насосов IEK");
        }
        if req.exhaust_vfd && (has_exh || (sys == "itp_heat" && req.has_recup)) {
            if let Some(vfd) = pick_oni_vfd(exhaust_kw.max(0.75)) {
                push_item(&mut bom, vfd, 1, format!("ПЧ ONI M680/A650 вытяжки/ГВС ({exhaust_kw:.1} кВт)"));
            }
        }
        if sys == "vent_elec" {
            let ssr_sku = if heater_kw <= 12.0 { "HT-2544.ZD3" } else if heater_kw <= 24.0 { "HT-4044.ZD3" } else { "HT-6044.ZD3" };
            push_bs(cat, &mut bom, "kp", ssr_sku, 1, "ТТР 3Ф KIPPRIBOR (ШИМ-управление ТЭН)");
        }
        if let Some(psu) = cat
            .find_bs("qt", "QDR-60-24")
            .or_else(|| cat.find_bs("om", "S8VK-C12024"))
            .or_else(|| cat.find_bs("mw", "NDR-120-24"))
        {
            push_item(&mut bom, psu, 1, "Блок питания =24 В DIN (для ПЛК и HMI)");
        }
        if let Some(cb) = incomer_iek {
            push_item(&mut bom, cb, 1, format!("Вводной автомат IEK {cb_poles} {rec_incomer_a} А"));
        }
        if !bom.is_empty() {
            kits.push(finalize_kit(
                "hvac_oni",
                "m",
                "hvac",
                "ONI / IEK Group (РФ) · PLC-M + HMI ETG + ПЧ M680/A650",
                format!("{total_elec_kw:.1} кВт · {} кан. I/O · единая экосистема IEK", io.total),
                bom,
                vec!["Оптимальный комплект ШУВ / ШУИТП на базе ONI PLC-M с сенсорной панелью ETG и частотником M680/A650.".into()],
                Some(prov_io.clone()),
            ));
        }
    }

    // =========================================================================
    // KIT 3: INNOVERT + ЭЛЕМЕР + ПРОМА + Взлёт + МЗТА «Контар» (промышленный РФ)
    // =========================================================================
    {
        let mut bom: Vec<BomRow> = Vec::new();
        let pick_innovert = |kw: f64, three_ph: bool| -> Option<&Item> {
            let sku = if !three_ph && kw <= 2.2 {
                if kw <= 0.37 {
                    "ISD371M21B"
                } else if kw <= 0.75 {
                    "ISD751M21B"
                } else if kw <= 1.5 {
                    "ISD152M21B"
                } else {
                    "ISD222M21B"
                }
            } else if kw <= 0.75 {
                "ISD751M43B"
            } else if kw <= 1.5 {
                "ISD152M43B"
            } else if kw <= 2.2 {
                "ISD222M43B"
            } else if kw <= 4.0 {
                "IBD402M43B"
            } else if kw <= 5.5 {
                "IBD552M43B"
            } else if kw <= 7.5 {
                "IBD752M43B"
            } else if kw <= 11.0 {
                "ITD113U43B"
            } else if kw <= 22.0 {
                "ITD223U43B"
            } else {
                "ITD553U43B"
            };
            cat.find_bs("iv", sku)
                .or_else(|| find_vfd_for_brand(cat, "iv", kw))
                .or_else(|| find_vfd_for_brand(cat, "vs", kw))
        };

        // Контроллер МЗТА «Контар» (специализированный для HVAC/ИТП) с fallback на ОВЕН ПР200
        let ctrl_sku = if io.total >= 18 { "MC12.33" } else { "MC8.32" };
        if let Some(mz_c) = cat.find_bs("mz", ctrl_sku).or_else(|| cat.find_bs("mz", "KOMEGA-Pro-24")) {
            push_item(&mut bom, mz_c, 1, "Контроллер ОВиК/ИТП МЗТА «Контар» (RS-485 / Ethernet)");
        } else if let Some(pr) = cat.find_bs("o", "ПР200-24.2.2.0") {
            push_item(&mut bom, pr, 1, "Контроллер автоматики ОВЕН ПР200");
        }
        // ПЧ INNOVERT (или контактор при прямом пуске)
        if req.supply_vfd {
            if let Some(v) = pick_innovert(supply_kw, is_3p) {
                push_item(&mut bom, v, 1, format!("ПЧ INNOVERT притока/насосов ({supply_kw:.1} кВт)"));
            }
        } else if let Some(km) = find_km_for_kw(cat, "k", supply_kw) {
            push_item(&mut bom, km, if sys == "itp_heat" && req.pump_reserve { 2 } else { 1 }, "Контактор притока / насосов КЭАЗ");
        }
        if req.exhaust_vfd && (has_exh || (sys == "itp_heat" && req.has_recup)) {
            if let Some(v) = pick_innovert(exhaust_kw.max(0.75), is_3p) {
                push_item(&mut bom, v, 1, format!("ПЧ INNOVERT вытяжки/ГВС ({exhaust_kw:.1} кВт)"));
            }
        }
        // Датчики давления ЭЛЕМЕР АИР (точные priced SKU v1.4)
        if io.ai_420 > 0 {
            let p_sku = if sys == "itp_heat" { "АИР-20М2-ДИ-1.6" } else { "АИР-20М2-ДД-0.1" };
            if let Some(el_p) = cat.find_bs("el", p_sku).or_else(|| cat.find_bs("el", "АИР-10H-ДИ-1.6")) {
                push_item(&mut bom, el_p, io.ai_420, "Датчики давления НПП «ЭЛЕМЕР» АИР (4–20 мА)");
            }
        }
        // Датчики температуры ЭЛЕМЕР ТСП
        if io.ai_temp > 0 {
            if let Some(el_t) = cat.find_bs("el", "ТСП-0193-Pt100-120").or_else(|| cat.find_bs("el", "ТСП-0193-Pt100-200")) {
                push_item(&mut bom, el_t, io.ai_temp, "Термопреобразователи НПП «ЭЛЕМЕР» ТСП-0193 (Pt100)");
            }
        }
        // Датчики-реле давления / перепада НПП «ПРОМА» (pm_kip)
        let pm_sku = if sys == "itp_heat" { "РД-2-1.6" } else { "ДДМ-03-160-ДД" };
        if let Some(pr) = cat.find_bs("pm", pm_sku).or_else(|| cat.find_bs("pm", "РД-016-160ДД")) {
            let q = if sys == "itp_heat" { 2 } else { if has_exh { 2 } else { 1 } };
            push_item(
                &mut bom,
                pr,
                q,
                if sys == "itp_heat" {
                    "Реле давления НПП «ПРОМА» (защита сухого хода / макс. давл.)"
                } else {
                    "Датчик-реле перепада ΔP НПП «ПРОМА» (контроль фильтров/потока)"
                },
            );
        }
        // Тепловычислитель и расходомер АО «Взлёт» (vz_kip) для ИТП или водяного калорифера
        if req.has_heat_meter && (sys == "itp_heat" || sys == "vent_water") {
            let calc_sku = if sys == "itp_heat" && req.has_recup { "ТСРВ-043" } else { "ТСРВ-024М" };
            push_bs(cat, &mut bom, "vz", calc_sku, 1, "Тепловычислитель АО «Взлёт» ТСРВ (УУТЭ, Modbus)");
            let flow_sku = if heater_kw <= 60.0 {
                "ЭМ-ПРОФИ-221-DN32"
            } else if heater_kw <= 200.0 {
                "ЭМ-ПРОФИ-221-DN50"
            } else {
                "ЭМ-ПРОФИ-221-DN80"
            };
            push_bs(cat, &mut bom, "vz", flow_sku, 2, "Электромагнитный расходомер АО «Взлёт» ЭМ Профи");
            push_bs(cat, &mut bom, "vz", "ВЗЛЕТ-ТПС-Pt100-K2", 1, "Комплект термопреобразователей Взлёт ТПС Pt100 (пара)");
        }
        if sys == "itp_heat" {
            push_bs(cat, &mut bom, "rm", "ТМ-510Р.00-1.6", 2, "Манометры технические РОСМА ТМ-510 (подача/обратка)");
        }
        if sys == "vent_elec" {
            let ssr_sku = if heater_kw <= 12.0 { "HT-2544.ZD3" } else if heater_kw <= 24.0 { "HT-4044.ZD3" } else { "HT-6044.ZD3" };
            push_bs(cat, &mut bom, "kp", ssr_sku, 1, "ТТР 3Ф KIPPRIBOR (плавное управление ТЭН)");
            push_bs(cat, &mut bom, "kp", "РТР061", 1, "Радиатор охлаждения ТТР");
        }
        if let Some(cb) = incomer_keaz.or(incomer_iek) {
            push_item(&mut bom, cb, 1, format!("Вводной автомат {cb_poles} {rec_incomer_a} А"));
        }
        if !bom.is_empty() {
            kits.push(finalize_kit(
                "hvac_rf_kip",
                "iv",
                "hvac",
                "Пром. РФ · INNOVERT + ЭЛЕМЕР + ПРОМА + Взлёт",
                format!("{total_elec_kw:.1} кВт · ПЧ + КИПиА + УУТЭ (100% РФ)"),
                bom,
                vec!["Промышленный комплект РФ: ПЧ INNOVERT, контроллер МЗТА Контар, датчики НПП «ЭЛЕМЕР», реле НПП «ПРОМА» и узел учёта АО «Взлёт».".into()],
                Some(prov_io),
            ));
        }
    }

    HvacResp {
        system_type: sys.into(),
        system_label,
        phases: phases.into(),
        total_elec_kw: rnd2(total_elec_kw),
        total_i_a: rnd1(total_i_a),
        rec_incomer_a,
        heater_stages,
        rec_cabinet,
        io,
        roles,
        note,
        svg,
        kits,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hvac_vent_water_elec_and_itp() {
        let cat = Catalog::load_embedded().expect("embedded catalog");
        for sys in ["vent_water", "vent_elec", "itp_heat"] {
            let req: HvacReq = serde_json::from_str(&format!(r#"{{"system_type":"{sys}"}}"#)).unwrap();
            let res = calc_hvac(&cat, &req);
            assert_eq!(res.system_type, sys);
            assert_eq!(
                res.io.total,
                res.io.di + res.io.d_o + res.io.ai_temp + res.io.ai_420 + res.io.ao_010
            );
            assert!(res.io.total >= 12);
            assert!(res.total_elec_kw > 0.5);
            assert!(res.rec_incomer_a >= 10);
            assert!(!res.roles.is_empty());
            assert!(res.svg.starts_with("<svg") && res.svg.ends_with("</svg>"));
            assert_eq!(res.kits.len(), 3, "expected 3 HVAC kits for {sys}");
            assert!(res.kits.iter().all(|k| !k.bom.is_empty() && k.sum > 0.0));
        }
        let elec: HvacReq = serde_json::from_str(r#"{"system_type":"vent_elec","heater_kw":24.0}"#).unwrap();
        let res_e = calc_hvac(&cat, &elec);
        assert_eq!(res_e.heater_stages, 3);
        assert!(res_e.total_elec_kw >= 28.0);
    }
}
