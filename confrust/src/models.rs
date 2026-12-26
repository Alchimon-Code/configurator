use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Deserialize)]
pub struct RawCore {
    pub cats: Vec<(String, String)>,
    pub items: Vec<RawItem>,
    #[serde(default)]
    pub acc: HashMap<String, RawAcc>,
    #[serde(default)]
    pub prof: HashMap<String, Value>,
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub urls: Vec<String>,
    #[serde(default)]
    pub fmsgs: Vec<String>,
    #[serde(default)]
    pub plc: OwenPlcDb,
    #[serde(default)]
    pub oni_plc: Value,
    #[serde(default)]
    pub wb_plc: Value,
    #[serde(default)]
    pub ver: Option<Value>,
}

#[derive(Debug, Deserialize)]
pub struct RawItem {
    pub b: String,
    pub c: String,
    pub s: String,
    pub n: String,
    #[serde(default)]
    pub a: BTreeMap<String, Value>,
    #[serde(default)]
    pub p: Option<f64>,
    #[serde(default)]
    pub st: Option<String>,
    #[serde(default)]
    pub u: Option<String>,
    #[serde(default)]
    pub pg: Option<Value>,
    #[serde(default)]
    pub f: Vec<(String, Value)>,
    #[serde(default)]
    pub k: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub alt: Option<Value>,
    #[serde(default)]
    pub inf: Option<Value>,
    #[serde(default)]
    pub rep: Vec<(String, String)>,
    #[serde(default)]
    pub cp: Vec<CpRef>,
    #[serde(default)]
    pub d: Option<String>,
    #[serde(default)]
    pub pr: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpRef {
    pub r: String,
    pub s: String,
    #[serde(default)]
    pub n: String,
}

#[derive(Debug, Deserialize)]
pub struct RawAcc {
    pub n: String,
    #[serde(default)]
    pub p: Option<f64>,
    #[serde(default)]
    pub st: Option<String>,
    #[serde(default)]
    pub u: Option<String>,
    #[serde(default)]
    pub pg: Option<Value>,
    #[serde(default)]
    pub f: Vec<(String, Value)>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Item {
    pub id: usize,
    pub b: String,
    pub c: String,
    pub s: String,
    pub n: String,
    pub a: BTreeMap<String, Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub st: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub u: Option<String>,
    /// URL traceability kind: "direct" (official product/PDF page) | "sku" (official SKU deep-link)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uk: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pg: Option<Value>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub f: Vec<(String, String)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub k: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(skip_serializing_if = "is_false")]
    pub alt: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub inf: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rep: Vec<(String, String)>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cp: Vec<CpRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub d: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pr: Option<String>,
}

fn is_false(b: &bool) -> bool {
    !*b
}

impl Item {
    pub fn attr_str(&self, k: &str) -> Option<String> {
        self.a.get(k).and_then(|v| match v {
            Value::String(s) => Some(s.clone()),
            Value::Number(n) => Some(n.to_string()),
            Value::Bool(b) => Some(b.to_string()),
            _ => None,
        })
    }

    pub fn attr_f64(&self, k: &str) -> Option<f64> {
        self.a.get(k).and_then(|v| match v {
            Value::Number(n) => n.as_f64(),
            Value::String(s) => {
                if !s.contains(',') {
                    s.parse::<f64>().ok()
                } else {
                    s.replace(',', ".").parse::<f64>().ok()
                }
            }
            _ => None,
        })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Accessory {
    pub key: String,
    pub b: String,
    pub s: String,
    pub n: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub st: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub u: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uk: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pg: Option<Value>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub f: Vec<(String, String)>,
}

/// Summary of catalog-wide official SKU URL traceability coverage (exposed in /api/meta).
#[derive(Debug, Clone, Default, Serialize)]
pub struct UrlCoverageStats {
    pub direct_urls: usize,
    pub sku_urls: usize,
    pub total_with_url: usize,
    pub coverage_pct: f64,
}

#[derive(Debug, Deserialize, Default)]
pub struct RawSpecs {
    #[serde(default)]
    pub k: Option<RawSpecTable>,
    #[serde(default)]
    pub e: Option<RawSpecTable>,
}

#[derive(Debug, Deserialize, Default)]
pub struct RawSpecTable {
    #[serde(default)]
    pub keys: Vec<String>,
    #[serde(default)]
    pub vals: Vec<String>,
    #[serde(default)]
    pub cards: HashMap<String, Vec<usize>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OwenPlcDb {
    #[serde(default)]
    pub controllers: Vec<Value>,
    #[serde(default)]
    pub io: Vec<Value>,
    #[serde(default)]
    pub psus: Vec<Value>,
    #[serde(default)]
    pub extras: Vec<Value>,
}

#[derive(Debug, Deserialize)]
pub struct SearchParams {
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub cat: String,
    #[serde(default)]
    pub brand: String,
    #[serde(default)]
    pub series: String,
    #[serde(default)]
    pub only_priced: bool,
    #[serde(default)]
    pub hide_gone: bool,
    #[serde(default)]
    pub issues_only: bool,
    #[serde(default = "default_sort")]
    pub sort: String,
    #[serde(default = "default_page")]
    pub page: usize,
    #[serde(default = "default_limit")]
    pub limit: usize,
    /// JSON-объект фильтров параметров {"poles":"3P","cur":"16"}
    #[serde(default)]
    pub filters: String,
    /// JSON-объект числовых диапазонов {"cur":{"lo":16,"hi":100}}
    #[serde(default)]
    pub ranges: String,
    /// Фильтр аппаратов, совместимых с аксессуаром "brand:sku"
    #[serde(default)]
    pub used_acc: String,
    #[serde(default)]
    pub pmin: Option<f64>,
    #[serde(default)]
    pub pmax: Option<f64>,
}

fn default_sort() -> String {
    "def".into()
}
fn default_page() -> usize {
    1
}
fn default_limit() -> usize {
    40
}

#[derive(Debug, Clone, Deserialize)]
pub struct RangeFilter {
    #[serde(default)]
    pub lo: Option<f64>,
    #[serde(default)]
    pub hi: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AccessoryWithUsage {
    #[serde(flatten)]
    pub acc: Accessory,
    pub used_count: usize,
}

#[derive(Debug, Serialize)]
pub struct FacetCount {
    pub value: String,
    pub count: usize,
}

#[derive(Debug, Serialize)]
pub struct ParamFacet {
    pub key: String,
    pub label: String,
    pub values: Vec<FacetCount>,
}

#[derive(Debug, Serialize)]
pub struct SearchFacets {
    pub brands: Vec<FacetCount>,
    pub series: Vec<FacetCount>,
    pub params: Vec<ParamFacet>,
}

#[derive(Debug, Serialize)]
pub struct SearchResponse {
    pub items: Vec<Item>,
    pub total: usize,
    pub page: usize,
    pub pages: usize,
    pub limit: usize,
    pub took_us: u128,
    pub facets: SearchFacets,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub acc_hits: Vec<AccessoryWithUsage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_corrected_q: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SpecPair {
    pub k: String,
    pub v: String,
}

#[derive(Debug, Serialize)]
pub struct ItemBrief {
    pub id: usize,
    pub b: String,
    pub c: String,
    pub s: String,
    pub n: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub st: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub u: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uk: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CpItemResolved {
    pub s: String,
    pub n: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item: Option<ItemBrief>,
}

#[derive(Debug, Serialize)]
pub struct CpGroupResolved {
    pub r: String,
    pub items: Vec<CpItemResolved>,
}

#[derive(Debug, Serialize)]
pub struct RepResolved {
    pub s: String,
    pub note: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item: Option<Item>,
}

#[derive(Debug, Serialize)]
pub struct ProfSection {
    pub title: String,
    pub items: Vec<Accessory>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CompanionItem {
    pub item: Item,
    pub rec_qty: u32,
    pub role: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CompanionGroup {
    pub title: String,
    pub reason: String,
    pub items: Vec<CompanionItem>,
}

#[derive(Debug, Serialize)]
pub struct ItemDetailResponse {
    pub item: Item,
    pub brand_name: String,
    pub cat_name: String,
    pub price_src: String,
    pub specs: Vec<SpecPair>,
    pub specs_src: String,
    pub prof_sections: Vec<ProfSection>,
    pub prof_notes: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prof_raw: Option<Value>,
    pub prof_acc: HashMap<String, Accessory>,
    pub cp_groups: Vec<CpGroupResolved>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub companions: Vec<CompanionGroup>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub used_as_acc_key: Option<String>,
    pub used_in_count: usize,
    pub replacements: Vec<RepResolved>,
    pub contact: Option<Value>,
    pub ru_supplier: Option<Value>,
    pub sku_dupes: usize,
}

#[derive(Debug, Deserialize)]
pub struct BulkLookupRequest {
    pub text: String,
}

#[derive(Debug, Serialize)]
pub struct BulkLookupRow {
    pub query: String,
    pub qty: u32,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item: Option<Item>,
    pub candidates: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub alternatives: Vec<Item>,
}

#[derive(Debug, Serialize)]
pub struct BulkLookupResponse {
    pub rows: Vec<BulkLookupRow>,
    pub matched: usize,
    pub missing: usize,
    pub took_us: u128,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct ProjectMeta {
    #[serde(default)]
    pub project: String,
    #[serde(default)]
    pub object: String,
    #[serde(default)]
    pub customer: String,
    #[serde(default)]
    pub author: String,
}

#[derive(Debug, Deserialize)]
pub struct ExportXlsxRequest {
    #[serde(default = "default_sheet")]
    pub title: String,
    #[serde(default = "default_mult")]
    pub mult: f64,
    #[serde(default)]
    pub rows: Vec<ExportRow>,
    #[serde(default)]
    pub meta: ProjectMeta,
}

fn default_sheet() -> String {
    "Спецификация".into()
}
fn default_mult() -> f64 {
    1.0
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExportRow {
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
}
