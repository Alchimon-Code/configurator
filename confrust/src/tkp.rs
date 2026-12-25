use crate::companion::{analyze_spec_hints, SmartHint};
use crate::models::ExportRow;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TkpRow {
    pub b: String,
    pub s: String,
    pub n: String,
    #[serde(default)]
    pub role: String,
    pub q: f64,
    #[serde(default)]
    pub p: Option<f64>,
    #[serde(default)]
    pub u: String,
    #[serde(default)]
    pub added_by: String,
}

impl TkpRow {
    pub fn from_export(r: ExportRow, added_by: &str) -> Self {
        Self {
            b: r.b,
            s: r.s,
            n: r.n,
            role: r.role,
            q: r.q.max(1.0),
            p: r.p,
            u: r.u,
            added_by: added_by.to_string(),
        }
    }

    pub fn to_export(&self, sec_title: &str) -> ExportRow {
        ExportRow {
            b: self.b.clone(),
            s: self.s.clone(),
            n: self.n.clone(),
            role: if self.role.trim().is_empty() {
                sec_title.to_string()
            } else {
                format!("{sec_title} · {}", self.role)
            },
            q: self.q,
            p: self.p,
            u: self.u.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TkpSection {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub assignee: String,
    #[serde(default = "d_todo")]
    pub status: String, // "todo" | "wip" | "done"
    #[serde(default)]
    pub hint: String,
    #[serde(default)]
    pub rows: Vec<TkpRow>,
}
fn d_todo() -> String { "todo".into() }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TkpComment {
    pub user: String,
    #[serde(default)]
    pub section_title: String,
    pub text: String,
    #[serde(default)]
    pub ts: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TkpProject {
    pub id: String,
    pub name: String,
    #[serde(default = "d_custom")]
    pub process_type: String,
    #[serde(default = "d_filling")]
    pub stage: String, // "draft" | "filling" | "review" | "pricing" | "ready"
    #[serde(default)]
    pub customer: String,
    #[serde(default)]
    pub object: String,
    #[serde(default)]
    pub author: String,
    #[serde(default = "d_one")]
    pub mult: f64,
    #[serde(default = "d_works")]
    pub works_pct: f64,
    #[serde(default)]
    pub updated_at: u64,
    #[serde(default)]
    pub revision: u64,
    #[serde(default)]
    pub sections: Vec<TkpSection>,
    #[serde(default)]
    pub comments: Vec<TkpComment>,
}
fn d_custom() -> String { "custom".into() }
fn d_filling() -> String { "filling".into() }
fn d_one() -> f64 { 1.0 }
fn d_works() -> f64 { 20.0 }

#[derive(Debug, Clone, Serialize)]
pub struct PresenceEntry {
    pub user: String,
    pub role: String,
    pub last_seen_ms: u128,
}

#[derive(Debug, Serialize)]
pub struct TkpFinancials {
    pub equip_sum: f64,
    pub works_sum: f64,
    pub grand_total: f64,
    pub vat_20: f64,
    pub total_items: usize,
    pub unpriced_items: usize,
    pub done_sections: usize,
    pub total_sections: usize,
}

#[derive(Debug, Serialize)]
pub struct TkpDetailResp {
    pub project: TkpProject,
    pub online: Vec<PresenceEntry>,
    pub financials: TkpFinancials,
    pub hints: Vec<SmartHint>,
}

pub fn tkp_templates_json() -> Value {
    json!([
        {
            "id": "pump_avr",
            "title": "Насосная станция / ШУН с АВР",
            "desc": "6 узлов: Ввод/АВР, ПЧ/УПП, БУЭП/ПЛК + РНЛ-1, датчики давления, клеммник XT, шкаф IP54.",
            "works_pct": 22
        },
        {
            "id": "itp_boiler",
            "title": "ИТП / Котельная / ЦТП",
            "desc": "6 узлов: Силовой ввод, насосы и клапаны, ПЛК/ТРМ, КИПиА (темп./давл.), клеммы и БП, шкаф.",
            "works_pct": 25
        },
        {
            "id": "hvac",
            "title": "Приточно-вытяжная вентиляция (ОВиК)",
            "desc": "5 узлов: Ввод и защита, ПЧ вентиляторов, ТТР калорифера, автоматика/датчики, щит и клеммы.",
            "works_pct": 20
        },
        {
            "id": "vru_power",
            "title": "Силовой щит ВРУ / ГРЩ / ЩР",
            "desc": "5 узлов: Ввод и АВР, учёт электроэнергии, отходящие линии, шины/клеммы, корпус и монтаж.",
            "works_pct": 18
        },
        {
            "id": "fire_sec",
            "title": "Пожарная автоматика, клапаны ДУ и СКУД",
            "desc": "5 узлов: Приборы ППКП/С2000, БУЭП/клапаны ДУ, ИБП РИП/АКБ, кабель FRLS, шкафы и клеммы.",
            "works_pct": 24
        },
        {
            "id": "custom",
            "title": "Свободный техпроцесс (свои узлы)",
            "desc": "3 стартовых узла с возможностью добавить любые разделы ТКП.",
            "works_pct": 20
        }
    ])
}

fn mk_sec(id: &str, title: &str, role: &str, hint: &str) -> TkpSection {
    TkpSection {
        id: id.into(),
        title: title.into(),
        role: role.into(),
        assignee: String::new(),
        status: "todo".into(),
        hint: hint.into(),
        rows: Vec::new(),
    }
}

pub fn build_sections_for_template(tpl: &str) -> Vec<TkpSection> {
    match tpl {
        "pump_avr" => vec![
            mk_sec("in_avr", "1. Ввод питания и АВР", "Электрика НКУ", "Вводные автоматы 3P, АВР (ТДС-Прибор / Меандр), реле контроля фаз."),
            mk_sec("drives", "2. Силовая часть насосов (ПЧ / УПП)", "Электрика НКУ", "ПЧ/УПП по мощности насосов, контакторы байпаса, тепловые реле."),
            mk_sec("ctrl", "3. Автоматика: БУЭП / ПЛК и РНЛ-1", "АСУ ТП", "ПЛК210 или ТДС-Прибор БУЭП-1, реле контроля линии РНЛ-1, реле RL."),
            mk_sec("kip", "4. Датчики давления и сухого хода", "КИПиА", "Преобразователи 4–20 мА, реле давления, кабель КПСЭнг(А)-FRLS."),
            mk_sec("xt_psu", "5. Клеммник XT и питание =24 В", "Электрика НКУ", "БП HDR-60-24 / ОВЕН, клеммы Connectwell/СТЭЗ с крышками и стопорами."),
            mk_sec("cab", "6. Шкаф НКУ IP54 и кабельные вводы", "Шкаф и монтаж", "Корпус Провенто/DKC/IPEX, перфокороба, сальники IP68 MG20, индикация AMB."),
        ],
        "itp_boiler" => vec![
            mk_sec("pwr", "1. Ввод и распределение 380 В", "Электрика НКУ", "Рубильник, вводной автомат, УЗМ/РКН, дифзащита."),
            mk_sec("pumps", "2. Насосные группы и клапаны", "Электрика НКУ", "Пускатели, автоматы защиты двигателя, ПЧ для циркуляции."),
            mk_sec("plc", "3. Контроллеры ПЛК / ТРМ и связь", "АСУ ТП", "ОВЕН ПЛК210 / ТРМ232, модули Мх210, коммутатор QTECH/Kyland."),
            mk_sec("sens", "4. Датчики температуры и давления", "КИПиА", "ТСМ/ТСП Pt100, датчики перепада, экранированный кабель."),
            mk_sec("xt", "5. БП =24 В и кроссовый клеммник XT", "Электрика НКУ", "Клеммы под 4–20 мА с предохранителем и размыкателем, БП DIN."),
            mk_sec("cab", "6. Шкаф, климат и арматура двери", "Шкаф и монтаж", "Шкаф IP54, кнопки MTB2, лампы, сальники, перфокороб."),
        ],
        "hvac" => vec![
            mk_sec("in", "1. Ввод, защита и контакторы", "Электрика НКУ", "Вводной выключатель, защита вентиляторов и ТЭНов."),
            mk_sec("vfd", "2. Частотное регулирование и ТТР", "Электрика НКУ", "ПЧ вентиляторов + твердотельные реле KIPPRIBOR с радиатором РТР."),
            mk_sec("plc", "3. Контроллер ОВиК и панель HMI", "АСУ ТП", "Segnetics / ОВЕН ТРМ1033 / ПЛК, модули расширения."),
            mk_sec("kip", "4. Канальные датчики и приводы заслонок", "КИПиА", "Датчики температуры, влажности, дифдавления фильтра, термостат."),
            mk_sec("xt_cab", "5. Клеммник XT, БП и шкаф", "Шкаф и монтаж", "БП =24 В, клеммы Push-in СТЭЗ/DEGSON/Connectwell, шкаф IP54."),
        ],
        "vru_power" => vec![
            mk_sec("in", "1. Вводной аппарат и АВР", "Электрика НКУ", "MCCB / ACB, выключатели-разъединители, секционный/АВР."),
            mk_sec("meter", "2. Коммерческий учёт и ТТ", "Электрика НКУ", "Счётчик Энергомера/Меркурий, трансформаторы тока, испытательная коробка."),
            mk_sec("out", "3. Отходящие линии", "Электрика НКУ", "Модульные автоматы MCB, АВДТ, УЗО, УЗИП."),
            mk_sec("bus", "4. Шины Cu/Al и силовые клеммы", "Электрика НКУ", "Сборные шины, изоляторы SM, клеммы 16–35 мм², наконечники ТМЛ."),
            mk_sec("cab", "5. Корпус ВРУ / ЩР и маркировка", "Шкаф и монтаж", "Напольный или навесной шкаф, пластроны, сальники, бирки."),
        ],
        "fire_sec" => vec![
            mk_sec("ppkp", "1. Приборы АПС / СОУЭ и СКУД", "АСУ ТП", "Болид С2000 / Рубеж R3 / PERCo, контроллеры доступа."),
            mk_sec("buep", "2. Управление клапанами ДУ / ОЗК", "Электрика НКУ", "ТДС-Прибор БУЭП-1, БУЭП-БКК, индикаторы AMB-LD, реле RL."),
            mk_sec("pwr", "3. Резервированное питание РИП / АКБ", "Электрика НКУ", "ИБП 12/24 В (РИП / ИВЭПР) и АКБ с запасом по СП 484."),
            mk_sec("cab", "4. Огнестойкий кабель FRLS и ОКЛ", "КИПиА", "КПСЭнг(А)-FRLS, коробки ОКЛ, гофротруба и крепёж."),
            mk_sec("xt", "5. Клеммник и шкаф ШПС", "Шкаф и монтаж", "Клеммы с предохранителем и LED, шкаф IP54, стопоры TH35."),
        ],
        _ => vec![
            mk_sec("s1", "1. Основное оборудование", "Электрика НКУ", "Силовая и коммутационная аппаратура."),
            mk_sec("s2", "2. Автоматика и КИПиА", "АСУ ТП", "ПЛК, модули ввода-вывода, датчики, связь."),
            mk_sec("s3", "3. Шкаф, клеммы и монтаж", "Шкаф и монтаж", "Корпус НКУ, БП, клеммный ряд XT, кабельные вводы."),
        ],
    }
}

pub fn create_project(
    name: String,
    process_type: String,
    customer: String,
    object: String,
    author: String,
    works_pct: f64,
    mult: f64,
    seed_rows: Vec<ExportRow>,
) -> TkpProject {
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let now_s = (now_ms / 1000) as u64;
    let mut sections = build_sections_for_template(&process_type);
    if !seed_rows.is_empty() {
        if let Some(first) = sections.first_mut() {
            first.rows = seed_rows
                .into_iter()
                .map(|r| TkpRow::from_export(r, &author))
                .collect();
            first.status = "wip".into();
        }
    }
    TkpProject {
        id: format!("tkp_{now_ms}"),
        name: if name.trim().is_empty() {
            "Новое ТКП".into()
        } else {
            name.trim().to_string()
        },
        process_type,
        stage: "filling".into(),
        customer,
        object,
        author,
        mult: if mult.is_finite() && mult > 0.0 { mult } else { 1.0 },
        works_pct: works_pct.clamp(0.0, 200.0),
        updated_at: now_s,
        revision: 1,
        sections,
        comments: Vec::new(),
    }
}

pub fn flatten_tkp_rows(proj: &TkpProject) -> Vec<ExportRow> {
    let mut out = Vec::new();
    for s in &proj.sections {
        for r in &s.rows {
            out.push(r.to_export(&s.title));
        }
    }
    out
}

pub fn build_detail(
    cat: &crate::catalog::Catalog,
    proj: TkpProject,
    online: Vec<PresenceEntry>,
) -> TkpDetailResp {
    let flat = flatten_tkp_rows(&proj);
    let mult = if proj.mult.is_finite() && proj.mult > 0.0 { proj.mult } else { 1.0 };
    let mut equip_sum = 0.0;
    let mut unpriced = 0usize;
    for r in &flat {
        if let Some(p) = r.p {
            equip_sum += p * mult * r.q;
        } else {
            unpriced += 1;
        }
    }
    let works_sum = (equip_sum * (proj.works_pct / 100.0)).round();
    let grand_total = (equip_sum + works_sum).round();
    let vat_20 = ((grand_total * 20.0 / 120.0) * 100.0).round() / 100.0;
    let done_sections = proj.sections.iter().filter(|s| s.status == "done").count();
    let total_sections = proj.sections.len();
    let hints = analyze_spec_hints(cat, &flat);

    TkpDetailResp {
        project: proj,
        online,
        financials: TkpFinancials {
            equip_sum: equip_sum.round(),
            works_sum,
            grand_total,
            vat_20,
            total_items: flat.len(),
            unpriced_items: unpriced,
            done_sections,
            total_sections,
        },
        hints,
    }
}
