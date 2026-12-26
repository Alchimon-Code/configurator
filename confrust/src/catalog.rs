use crate::meta::{
    brand_info, brand_name, param_label, params_for_cat, resolve_official_url, ru_supplier_for,
};
use crate::models::{
    Accessory, AccessoryWithUsage, BulkLookupResponse, BulkLookupRow, CpGroupResolved,
    CpItemResolved, FacetCount, Item, ItemBrief, ItemDetailResponse, OwenPlcDb, ParamFacet,
    ProfSection, RangeFilter, RawCore, RawSpecTable, RawSpecs, RepResolved, SearchFacets,
    SearchParams, SearchResponse, SpecPair, UrlCoverageStats,
};
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use flate2::read::GzDecoder;
use serde_json::{json, Value};
use std::borrow::Cow;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::fmt::Write as FmtWrite;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Instant;

const EMBED_DATA_GZ: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/data.json.gz"));
const EMBED_SPECS_GZ: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/specs.json.gz"));

/// Small stack buffer for zero-allocation numeric formatting during facet/filter hot loops.
struct NumBuf {
    buf: [u8; 32],
    len: usize,
}

impl NumBuf {
    #[inline]
    fn new() -> Self {
        Self {
            buf: [0u8; 32],
            len: 0,
        }
    }

    #[inline]
    fn as_str(&self) -> &str {
        std::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }
}

impl FmtWrite for NumBuf {
    #[inline]
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        let bytes = s.as_bytes();
        let n = bytes.len().min(self.buf.len() - self.len);
        self.buf[self.len..self.len + n].copy_from_slice(&bytes[..n]);
        self.len += n;
        Ok(())
    }
}

/// Zero-allocation candidate index pool for `search_with_query`.
enum CandidatePool<'a> {
    All(usize),
    Slice(&'a [usize]),
    Owned(Vec<usize>),
}

impl<'a> CandidatePool<'a> {
    #[inline]
    fn len(&self) -> usize {
        match self {
            CandidatePool::All(n) => *n,
            CandidatePool::Slice(s) => s.len(),
            CandidatePool::Owned(v) => v.len(),
        }
    }
}

pub struct Catalog {
    pub items: Vec<Item>,
    pub cats: Vec<(String, String)>,
    pub cat_names: HashMap<String, String>,
    pub cat_counts: HashMap<String, usize>,
    pub brand_counts: HashMap<String, usize>,
    pub priced_count: usize,
    pub direct_urls: usize,
    pub sku_urls: usize,
    pub total_with_url: usize,
    pub url_stats: UrlCoverageStats,
    pub acc: HashMap<String, Accessory>,
    pub prof: HashMap<String, Value>,
    pub specs_k: Option<RawSpecTable>,
    pub specs_e: Option<RawSpecTable>,
    pub date: String,
    pub version: String,
    pub plc: OwenPlcDb,
    pub oni_plc: Value,
    pub wb_plc: Value,
    pub by_cat: HashMap<String, Vec<usize>>,
    pub by_brand: HashMap<String, Vec<usize>>,
    /// Nested brand -> (sku -> idx) for zero-allocation `find_bs` / `item_detail`.
    by_bsku: HashMap<String, HashMap<String, usize>>,
    pub by_sku_lower: HashMap<String, Vec<usize>>,
    pub by_sku_norm: HashMap<String, Vec<usize>>,
    /// Only stores SKUs that have duplicates (count > 1).
    sku_dupes: HashMap<String, HashMap<String, usize>>,
    pub acc_usage: HashMap<String, HashSet<String>>,
    pub acc_used_counts: HashMap<String, usize>,
    pub issues_count: usize,
    /// (acc_key, sku_norm, hay_norm, [char_mask, bigram_mask])
    acc_index: Vec<(String, String, String, [u64; 2])>,
    /// Contiguous UTF-8 arena of lookalike-normalized item haystacks (eliminates ~311k heap allocs).
    hay_arena: String,
    hay_ends: Vec<u32>,
    /// Contiguous UTF-8 arena of lookalike-normalized item SKUs.
    sku_arena: String,
    sku_ends: Vec<u32>,
    /// Split 64-bit char mask (2.49 MB, L3-resident) + 64-bit bigram mask (only touched on char-mask hit).
    hay_mask0: Vec<u64>,
    hay_mask1: Vec<u64>,
    /// Compact brand index per item (1 byte) + brand table for O(1) array-based brand facet counting.
    brand_ids: Vec<String>,
    item_brand_idx: Vec<u16>,
    /// Interned series table + series index per item (0 = none) for O(1) series facet & filter.
    series_table: Vec<String>,
    series_lookup: HashMap<String, u32>,
    item_series_idx: Vec<u32>,
    /// Precomputed `st.to_lowercase().contains("снят")` flag per item.
    is_gone: Vec<bool>,
    /// Precomputed `cur` numeric attribute (`f64::NAN` if absent) for O(1) sorting & range filter.
    cur_vals: Vec<f64>,
    pub load_ms: u128,
    pub source_path: String,
}

fn find_script_payload(html: &str, id: &str) -> Result<String, String> {
    let needle = format!("id=\"{id}\"");
    let pos = html
        .find(&needle)
        .ok_or_else(|| format!("Не найден блок <script {needle}> в HTML"))?;
    let gt = html[pos..]
        .find('>')
        .ok_or_else(|| format!("Некорректный тег <script {needle}>"))?
        + pos
        + 1;
    let end = html[gt..]
        .find("</script>")
        .ok_or_else(|| format!("Не найден закрывающий </script> для {needle}"))?
        + gt;
    Ok(html[gt..end].trim().to_string())
}

fn unpack_url(u: Option<String>, urls: &[String]) -> Option<String> {
    let s = u?;
    if s.is_empty() {
        return None;
    }
    if let Some(rest) = s.strip_prefix('\t') {
        if let Some((idx_s, tail)) = rest.split_once('\t') {
            if let Ok(idx) = idx_s.parse::<usize>() {
                if let Some(prefix) = urls.get(idx) {
                    let mut out = String::with_capacity(prefix.len() + tail.len());
                    out.push_str(prefix);
                    out.push_str(tail);
                    return Some(out);
                }
            }
        }
    }
    Some(s)
}

fn unpack_flags(raw: Vec<(String, Value)>, fmsgs: &[String]) -> Vec<(String, String)> {
    if raw.is_empty() {
        return Vec::new();
    }
    raw.into_iter()
        .map(|(lvl, v)| {
            let msg = match v {
                Value::Number(n) => n
                    .as_u64()
                    .and_then(|i| fmsgs.get(i as usize))
                    .cloned()
                    .unwrap_or_default(),
                Value::String(s) => s,
                other => other.to_string(),
            };
            (lvl, msg)
        })
        .collect()
}

pub fn norm_ru(s: &str) -> String {
    if s.is_ascii() {
        return s.to_ascii_lowercase();
    }
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if c.is_ascii() {
            out.push(c.to_ascii_lowercase());
        } else if c == 'Ё' || c == 'ё' {
            out.push('е');
        } else {
            for lc in c.to_lowercase() {
                out.push(lc);
            }
        }
    }
    out
}

/// Appends lookalike-normalized form of `s` directly into `out` (zero intermediate allocs,
/// ASCII + Cyrillic fast paths).
#[inline]
fn push_norm_lookalike(out: &mut String, s: &str) {
    if s.is_empty() {
        return;
    }
    if s.is_ascii() {
        out.reserve(s.len());
        for &b in s.as_bytes() {
            out.push(b.to_ascii_lowercase() as char);
        }
        return;
    }
    out.reserve(s.len());
    for c in s.chars() {
        if c.is_ascii() {
            out.push(c.to_ascii_lowercase());
        } else {
            match c {
                'А' | 'а' => out.push('a'),
                'В' | 'в' => out.push('b'),
                'Е' | 'е' | 'Ё' | 'ё' => out.push('e'),
                'К' | 'к' => out.push('k'),
                'М' | 'м' => out.push('m'),
                'Н' | 'н' => out.push('h'),
                'О' | 'о' => out.push('o'),
                'Р' | 'р' => out.push('p'),
                'С' | 'с' => out.push('c'),
                'Т' | 'т' => out.push('t'),
                'Х' | 'х' => out.push('x'),
                'У' | 'у' => out.push('y'),
                '×' => out.push('x'),
                'Б' => out.push('б'),
                'Г' => out.push('г'),
                'Д' => out.push('д'),
                'Ж' => out.push('ж'),
                'З' => out.push('з'),
                'И' => out.push('и'),
                'Й' => out.push('й'),
                'Л' => out.push('л'),
                'П' => out.push('п'),
                'Ф' => out.push('ф'),
                'Ц' => out.push('ц'),
                'Ч' => out.push('ч'),
                'Ш' => out.push('ш'),
                'Щ' => out.push('щ'),
                'Ъ' => out.push('ъ'),
                'Ы' => out.push('ы'),
                'Ь' => out.push('ь'),
                'Э' => out.push('э'),
                'Ю' => out.push('ю'),
                'Я' => out.push('я'),
                'б' | 'г' | 'д' | 'ж' | 'з' | 'и' | 'й' | 'л' | 'п' | 'ф' | 'ц' | 'ч' | 'ш'
                | 'щ' | 'ъ' | 'ы' | 'ь' | 'э' | 'ю' | 'я' => out.push(c),
                other => {
                    for lc in other.to_lowercase() {
                        out.push(lc);
                    }
                }
            }
        }
    }
}

/// Нормализация с приведением визуально похожих кириллических букв к латинице
/// (например: «С16 3Р» == «C16 3P», «АК-50» == «AK-50»).
pub fn norm_lookalike(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    push_norm_lookalike(&mut out, s);
    out
}

#[inline]
fn char_mask_bit(c: char) -> u64 {
    match c {
        'a'..='z' => 1u64 << ((c as u32) - ('a' as u32)),
        '0'..='9' => 1u64 << (26 + (c as u32) - ('0' as u32)),
        '-' => 1u64 << 36,
        '.' => 1u64 << 37,
        '/' => 1u64 << 38,
        '_' => 1u64 << 39,
        'б' => 1u64 << 40,
        'г' => 1u64 << 41,
        'д' => 1u64 << 42,
        'ж' => 1u64 << 43,
        'з' => 1u64 << 44,
        'и' => 1u64 << 45,
        'й' => 1u64 << 46,
        'л' => 1u64 << 47,
        'п' => 1u64 << 48,
        'ф' => 1u64 << 49,
        'ц' => 1u64 << 50,
        'ч' => 1u64 << 51,
        'ш' => 1u64 << 52,
        'щ' => 1u64 << 53,
        'ъ' => 1u64 << 54,
        'ы' => 1u64 << 55,
        'ь' => 1u64 << 56,
        'э' => 1u64 << 57,
        'ю' => 1u64 << 58,
        'я' => 1u64 << 59,
        '+' => 1u64 << 60,
        ',' => 1u64 << 61,
        '(' => 1u64 << 62,
        '*' | ':' => 1u64 << 63,
        _ => 0,
    }
}

#[inline]
fn bigram_bit(b0: u8, b1: u8) -> u64 {
    let h = ((b0 as u32).wrapping_mul(31) ^ (b1 as u32).wrapping_mul(131)) & 63;
    1u64 << h
}

/// Computes exact `[char_mask, bigram_mask]` for a lookalike-normalized string.
/// Guaranteed 0% false negatives: if `needle` (without spaces) is a substring of `hay`,
/// `(hay_m[0] & n_m[0]) == n_m[0] && (hay_m[1] & n_m[1]) == n_m[1]` ALWAYS holds.
#[inline]
fn compute_text_masks(s: &str) -> [u64; 2] {
    let mut m0 = 0u64;
    let mut m1 = 0u64;
    for c in s.chars() {
        m0 |= char_mask_bit(c);
    }
    let bytes = s.as_bytes();
    if bytes.len() >= 2 {
        let mut prev = bytes[0];
        for &cur in &bytes[1..] {
            if prev != b' ' && cur != b' ' {
                m1 |= bigram_bit(prev, cur);
            }
            prev = cur;
        }
    }
    [m0, m1]
}

#[inline]
fn compute_tokens_masks(tokens: &[&str]) -> [u64; 2] {
    let mut m0 = 0u64;
    let mut m1 = 0u64;
    for &t in tokens {
        let tm = compute_text_masks(t);
        m0 |= tm[0];
        m1 |= tm[1];
    }
    [m0, m1]
}

/// Fast byte-slice substring check (UTF-8 exact because UTF-8 is self-synchronizing).
#[inline]
fn bytes_contains(hay: &[u8], needle: &[u8]) -> bool {
    let nlen = needle.len();
    if nlen == 0 {
        return true;
    }
    if nlen > hay.len() {
        return false;
    }
    let first = needle[0];
    if nlen == 1 {
        return hay.contains(&first);
    }
    let last_idx = nlen - 1;
    let last = needle[last_idx];
    let mid = &needle[1..last_idx];
    let max_start = hay.len() - nlen;
    let mut i = 0usize;
    while i <= max_start {
        match hay[i..=max_start].iter().position(|&b| b == first) {
            Some(rel) => {
                let pos = i + rel;
                if hay[pos + last_idx] == last && &hay[pos + 1..pos + last_idx] == mid {
                    return true;
                }
                i = pos + 1;
            }
            None => return false,
        }
    }
    false
}

/// Исправление раскладки клавиатуры RU ↔ EN (ЙЦУКЕН ↔ QWERTY), например:
/// «рвк-60-24» -> «hdr-60-24», «ы201» -> «s201», «jdty» -> «овен».
pub fn flip_kbd_layout(s: &str) -> String {
    let mut cyr = 0usize;
    let mut lat = 0usize;
    for ch in s.chars() {
        for lc in ch.to_lowercase() {
            if ('а'..='я').contains(&lc) || lc == 'ё' {
                cyr += 1;
            } else if lc.is_ascii_alphabetic() {
                lat += 1;
            }
        }
    }
    let ru_to_en = cyr >= lat;
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        for lc in ch.to_lowercase() {
            let mapped = if ru_to_en {
                match lc {
                    'й' => 'q', 'ц' => 'w', 'у' => 'e', 'к' => 'r', 'е' => 't',
                    'н' => 'y', 'г' => 'u', 'ш' => 'i', 'щ' => 'o', 'з' => 'p',
                    'ф' => 'a', 'ы' => 's', 'в' => 'd', 'а' => 'f', 'п' => 'g',
                    'р' => 'h', 'о' => 'j', 'л' => 'k', 'д' => 'l', 'я' => 'z',
                    'ч' => 'x', 'с' => 'c', 'м' => 'v', 'и' => 'b', 'т' => 'n',
                    'ь' => 'm', 'б' => ',', 'ю' => '.',
                    other => other,
                }
            } else {
                match lc {
                    'q' => 'й', 'w' => 'ц', 'e' => 'у', 'r' => 'к', 't' => 'е',
                    'y' => 'н', 'u' => 'г', 'i' => 'ш', 'o' => 'щ', 'p' => 'з',
                    '[' => 'х', ']' => 'ъ', 'a' => 'ф', 's' => 'ы', 'd' => 'в',
                    'f' => 'а', 'g' => 'п', 'h' => 'р', 'j' => 'о', 'k' => 'л',
                    'l' => 'д', ';' => 'ж', '\'' => 'э', 'z' => 'я', 'x' => 'ч',
                    'c' => 'с', 'v' => 'м', 'b' => 'и', 'n' => 'т', 'm' => 'ь',
                    ',' => 'б', '.' => 'ю',
                    other => other,
                }
            };
            out.push(mapped);
        }
    }
    out
}

#[allow(dead_code)]
pub fn resolve_data_path(explicit: Option<&str>) -> Result<PathBuf, String> {
    if let Some(p) = explicit {
        let pb = PathBuf::from(p);
        if pb.exists() {
            return Ok(pb);
        }
        return Err(format!("Указанный файл базы не найден: {p}"));
    }
    let candidates = [
        "configurator/konfigurator.html",
        "../configurator/konfigurator.html",
        "konfigurator.html",
    ];
    for c in candidates {
        let pb = PathBuf::from(c);
        if pb.exists() {
            return Ok(pb);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut dir = exe.parent();
        for _ in 0..5 {
            if let Some(d) = dir {
                for rel in ["configurator/konfigurator.html", "konfigurator.html"] {
                    let pb = d.join(rel);
                    if pb.exists() {
                        return Ok(pb);
                    }
                }
                dir = d.parent();
            }
        }
    }
    Err("Не найден configurator/konfigurator.html (передайте путь через --data <файл>)".into())
}

#[inline]
fn push_attr_val_norm(out: &mut String, val: Option<&Value>, nb: &mut NumBuf) -> bool {
    match val {
        Some(Value::String(s)) if !s.is_empty() => {
            out.push(' ');
            push_norm_lookalike(out, s);
            true
        }
        Some(Value::Number(n)) => {
            nb.len = 0;
            let _ = write!(nb, "{n}");
            if nb.len > 0 {
                out.push(' ');
                out.push_str(nb.as_str());
                true
            } else {
                false
            }
        }
        _ => false,
    }
}

#[inline]
fn attr_raw_to_buf<'a>(val: Option<&'a Value>, nb: &'a mut NumBuf) -> Option<&'a str> {
    match val {
        Some(Value::String(s)) if !s.is_empty() => Some(s.as_str()),
        Some(Value::Number(n)) => {
            nb.len = 0;
            let _ = write!(nb, "{n}");
            if nb.len > 0 {
                Some(nb.as_str())
            } else {
                None
            }
        }
        _ => None,
    }
}

#[inline]
fn bump_facet_value<'a>(map: &mut HashMap<Cow<'a, str>, usize>, val: &'a Value, nb: &mut NumBuf) {
    match val {
        Value::String(s) if !s.is_empty() => {
            if let Some(cnt) = map.get_mut(s.as_str()) {
                *cnt += 1;
            } else {
                map.insert(Cow::Borrowed(s.as_str()), 1);
            }
        }
        Value::Number(n) => {
            nb.len = 0;
            let _ = write!(nb, "{n}");
            let s = nb.as_str();
            if !s.is_empty() {
                if let Some(cnt) = map.get_mut(s) {
                    *cnt += 1;
                } else {
                    map.insert(Cow::Owned(s.to_string()), 1);
                }
            }
        }
        Value::Bool(b) => {
            let s = if *b { "true" } else { "false" };
            if let Some(cnt) = map.get_mut(s) {
                *cnt += 1;
            } else {
                map.insert(Cow::Borrowed(s), 1);
            }
        }
        _ => {}
    }
}

#[inline]
fn attr_matches_str(val: Option<&Value>, expected: &str, nb: &mut NumBuf) -> bool {
    match val {
        Some(Value::String(s)) => s == expected,
        Some(Value::Number(n)) => {
            nb.len = 0;
            let _ = write!(nb, "{n}");
            nb.as_str() == expected
        }
        Some(Value::Bool(b)) => (if *b { "true" } else { "false" }) == expected,
        _ => false,
    }
}

impl Catalog {
    pub fn load_embedded() -> Result<Self, String> {
        Self::from_gz_bytes(
            EMBED_DATA_GZ,
            Some(EMBED_SPECS_GZ),
            "встроенная база (ConfRust.exe)".to_string(),
        )
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let html = fs::read_to_string(path)
            .map_err(|e| format!("Не удалось прочитать {}: {e}", path.display()))?;

        let data_b64 = find_script_payload(&html, "data-gz")?;
        let data_gz = B64
            .decode(data_b64.as_bytes())
            .map_err(|e| format!("Ошибка base64 data-gz: {e}"))?;

        let specs_gz = find_script_payload(&html, "specs-gz")
            .ok()
            .and_then(|sb64| B64.decode(sb64.as_bytes()).ok());

        Self::from_gz_bytes(&data_gz, specs_gz.as_deref(), path.display().to_string())
    }

    pub fn from_gz_bytes(
        data_gz: &[u8],
        specs_gz: Option<&[u8]>,
        source_path: String,
    ) -> Result<Self, String> {
        let t0 = Instant::now();
        let mut dec = GzDecoder::new(data_gz);
        let mut data_bytes = Vec::new();
        dec.read_to_end(&mut data_bytes)
            .map_err(|e| format!("Ошибка gzip data-gz: {e}"))?;
        let mut raw: RawCore = serde_json::from_slice(&data_bytes)
            .map_err(|e| format!("Ошибка разбора JSON каталога: {e}"))?;
        crate::supplement::inject_supplement(&mut raw);

        let (specs_k, specs_e) = match specs_gz {
            Some(sgz) => {
                let mut sdec = GzDecoder::new(sgz);
                let mut sb = Vec::new();
                if sdec.read_to_end(&mut sb).is_ok() {
                    match serde_json::from_slice::<RawSpecs>(&sb) {
                        Ok(rs) => (rs.k, rs.e),
                        Err(_) => (None, None),
                    }
                } else {
                    (None, None)
                }
            }
            None => (None, None),
        };

        let mut acc = HashMap::with_capacity(raw.acc.len());
        for (key, ra) in raw.acc {
            let (b, s) = key
                .split_once(':')
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .unwrap_or_else(|| ("".into(), key.clone()));
            let raw_u = unpack_url(ra.u, &raw.urls);
            let (u_resolved, uk) = resolve_official_url(&b, &s, raw_u.as_deref());
            acc.insert(
                key.clone(),
                Accessory {
                    key,
                    b,
                    s,
                    n: ra.n,
                    p: ra.p,
                    st: ra.st,
                    u: Some(u_resolved),
                    uk: Some(uk.to_string()),
                    pg: ra.pg,
                    f: unpack_flags(ra.f, &raw.fmsgs),
                },
            );
        }

        let mut cat_names = HashMap::with_capacity(raw.cats.len());
        for (id, name) in &raw.cats {
            cat_names.insert(id.clone(), name.clone());
        }

        let n_items = raw.items.len();
        let mut items = Vec::with_capacity(n_items);
        let mut by_cat: HashMap<String, Vec<usize>> = HashMap::with_capacity(raw.cats.len());
        let mut by_brand: HashMap<String, Vec<usize>> = HashMap::with_capacity(96);
        let mut by_bsku: HashMap<String, HashMap<String, usize>> = HashMap::with_capacity(96);
        let mut by_sku_lower: HashMap<String, Vec<usize>> = HashMap::with_capacity(n_items);
        let mut by_sku_norm: HashMap<String, Vec<usize>> = HashMap::with_capacity(n_items);
        let mut sku_dupes: HashMap<String, HashMap<String, usize>> = HashMap::new();
        let mut prof_item_counts: HashMap<String, usize> = HashMap::new();

        // Contiguous arenas + precomputed bitmasks/vectors (eliminates ~623k heap allocations)
        let mut hay_arena = String::with_capacity(n_items.saturating_mul(112));
        let mut hay_ends = Vec::with_capacity(n_items);
        let mut sku_arena = String::with_capacity(n_items.saturating_mul(16));
        let mut sku_ends = Vec::with_capacity(n_items);
        let mut hay_mask0 = Vec::with_capacity(n_items);
        let mut hay_mask1 = Vec::with_capacity(n_items);
        let mut brand_ids: Vec<String> = Vec::with_capacity(96);
        let mut brand_to_idx: HashMap<String, u16> = HashMap::with_capacity(96);
        let mut item_brand_idx = Vec::with_capacity(n_items);
        let mut series_table: Vec<String> = vec![String::new()]; // index 0 = no series
        let mut series_lookup: HashMap<String, u32> = HashMap::with_capacity(2048);
        let mut item_series_idx = Vec::with_capacity(n_items);
        let mut is_gone = Vec::with_capacity(n_items);
        let mut cur_vals = Vec::with_capacity(n_items);

        let mut priced_count = 0usize;
        let mut issues_count = 0usize;
        let mut direct_urls = 0usize;
        let mut sku_urls = 0usize;

        let mut nb1 = NumBuf::new();
        let mut nb2 = NumBuf::new();
        let mut nb3 = NumBuf::new();

        const ATTR_HAY_KEYS: &[&str] = &[
            "series", "group", "poles", "trip", "coil", "frame", "icu", "ip", "color", "material",
            "mount", "kind", "cnt", "mak", "type", "door", "env", "bus", "levels",
        ];

        for (id, ri) in raw.items.into_iter().enumerate() {
            if ri.p.is_some() {
                priced_count += 1;
            }
            let raw_u = unpack_url(ri.u, &raw.urls);
            let (u_resolved, uk) = resolve_official_url(&ri.b, &ri.s, raw_u.as_deref());
            if uk == "direct" {
                direct_urls += 1;
            } else {
                sku_urls += 1;
            }

            let f = unpack_flags(ri.f, &raw.fmsgs);
            let b_str = brand_name(&ri.b);
            let c_str = cat_names.get(&ri.c).map(|s| s.as_str()).unwrap_or("");
            let is_inf = ri
                .inf
                .as_ref()
                .map(|v| match v {
                    Value::Bool(b) => *b,
                    Value::Number(n) => n.as_f64().unwrap_or(0.0) != 0.0,
                    Value::String(s) => !s.is_empty() && s != "0" && s != "false",
                    _ => false,
                })
                .unwrap_or(false);
            if is_inf || f.iter().any(|(lvl, _)| lvl != "info") {
                issues_count += 1;
            }
            if let Some(pk) = &ri.k {
                if let Some(cnt) = prof_item_counts.get_mut(pk.as_str()) {
                    *cnt += 1;
                } else {
                    prof_item_counts.insert(pk.clone(), 1);
                }
            }

            // Precompute `is_gone` flag
            let gone = ri
                .st
                .as_deref()
                .map(|s| s != "Регулярная" && s.to_lowercase().contains("снят"))
                .unwrap_or(false);
            is_gone.push(gone);

            // Precompute numeric `cur` for O(1) sorting & range filtering
            let cur_num = ri
                .a
                .get("cur")
                .and_then(|v| match v {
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
                .unwrap_or(f64::NAN);
            cur_vals.push(cur_num);

            // Build normalized SKU directly into `sku_arena`
            let sku_start = sku_arena.len();
            push_norm_lookalike(&mut sku_arena, &ri.s);
            let sku_end = sku_arena.len();
            sku_ends.push(sku_end as u32);

            // Build normalized haystack directly into `hay_arena` (single pass, zero intermediate String allocs)
            let hay_start = hay_arena.len();
            hay_arena.push_str(&sku_arena[sku_start..sku_end]);
            hay_arena.push(' ');
            push_norm_lookalike(&mut hay_arena, &ri.n);
            hay_arena.push(' ');
            push_norm_lookalike(&mut hay_arena, b_str);
            if !c_str.is_empty() {
                hay_arena.push(' ');
                push_norm_lookalike(&mut hay_arena, c_str);
            }
            if let Some(d_str) = ri.d.as_deref() {
                if !d_str.is_empty() {
                    hay_arena.push(' ');
                    push_norm_lookalike(&mut hay_arena, d_str);
                }
            }
            if let Some(pr_str) = ri.pr.as_deref() {
                if !pr_str.is_empty() {
                    hay_arena.push(' ');
                    push_norm_lookalike(&mut hay_arena, pr_str);
                }
            }

            if !ri.a.is_empty() {
                for &ak in ATTR_HAY_KEYS {
                    push_attr_val_norm(&mut hay_arena, ri.a.get(ak), &mut nb1);
                }
                if let Some(cs) = attr_raw_to_buf(ri.a.get("cs"), &mut nb1) {
                    hay_arena.push(' ');
                    push_norm_lookalike(&mut hay_arena, cs);
                    hay_arena.push_str("mm");
                }
                if let Some(cur) = attr_raw_to_buf(ri.a.get("cur"), &mut nb1) {
                    hay_arena.push(' ');
                    push_norm_lookalike(&mut hay_arena, cur);
                    hay_arena.push('a');
                    if let Some(crv) = attr_raw_to_buf(ri.a.get("curve"), &mut nb2) {
                        hay_arena.push(' ');
                        push_norm_lookalike(&mut hay_arena, crv);
                        push_norm_lookalike(&mut hay_arena, cur);
                    }
                }
                if let Some(leak) = attr_raw_to_buf(ri.a.get("leak"), &mut nb1) {
                    hay_arena.push(' ');
                    push_norm_lookalike(&mut hay_arena, leak);
                    hay_arena.push_str("ma");
                }
                if let (Some(w), Some(h)) = (
                    attr_raw_to_buf(ri.a.get("w"), &mut nb1),
                    attr_raw_to_buf(ri.a.get("h"), &mut nb2),
                ) {
                    if let Some(d) = attr_raw_to_buf(ri.a.get("d"), &mut nb3) {
                        hay_arena.push(' ');
                        push_norm_lookalike(&mut hay_arena, w);
                        hay_arena.push('x');
                        push_norm_lookalike(&mut hay_arena, h);
                        hay_arena.push('x');
                        push_norm_lookalike(&mut hay_arena, d);
                        hay_arena.push(' ');
                        push_norm_lookalike(&mut hay_arena, h);
                        hay_arena.push('x');
                        push_norm_lookalike(&mut hay_arena, w);
                        hay_arena.push('x');
                        push_norm_lookalike(&mut hay_arena, d);
                    } else {
                        hay_arena.push(' ');
                        push_norm_lookalike(&mut hay_arena, h);
                        hay_arena.push('x');
                        push_norm_lookalike(&mut hay_arena, w);
                        hay_arena.push(' ');
                        push_norm_lookalike(&mut hay_arena, w);
                        hay_arena.push('x');
                        push_norm_lookalike(&mut hay_arena, h);
                    }
                }
            }
            let hay_end = hay_arena.len();
            hay_ends.push(hay_end as u32);
            let [hm0, hm1] = compute_text_masks(&hay_arena[hay_start..hay_end]);
            hay_mask0.push(hm0);
            hay_mask1.push(hm1);

            // Intern brand index for O(1) array brand facet counting
            let b_idx = if let Some(&bi) = brand_to_idx.get(ri.b.as_str()) {
                bi
            } else {
                let bi = brand_ids.len() as u16;
                brand_ids.push(ri.b.clone());
                brand_to_idx.insert(ri.b.clone(), bi);
                bi
            };
            item_brand_idx.push(b_idx);

            // Intern `series` attribute for O(1) series facet & filter (zero BTreeMap lookup in search!)
            let s_idx = if let Some(sv) = attr_raw_to_buf(ri.a.get("series"), &mut nb1) {
                if let Some(&si) = series_lookup.get(sv) {
                    si
                } else {
                    let si = series_table.len() as u32;
                    let owned = sv.to_string();
                    series_table.push(owned.clone());
                    series_lookup.insert(owned, si);
                    si
                }
            } else {
                0
            };
            item_series_idx.push(s_idx);

            // Index without redundant String::clone() on existing keys
            if let Some(v) = by_cat.get_mut(ri.c.as_str()) {
                v.push(id);
            } else {
                by_cat.insert(ri.c.clone(), vec![id]);
            }
            if let Some(v) = by_brand.get_mut(ri.b.as_str()) {
                v.push(id);
            } else {
                by_brand.insert(ri.b.clone(), vec![id]);
            }

            let brand_map = if let Some(m) = by_bsku.get_mut(ri.b.as_str()) {
                m
            } else {
                by_bsku.entry(ri.b.clone()).or_default()
            };
            if brand_map.contains_key(ri.s.as_str()) {
                let dmap = sku_dupes.entry(ri.b.clone()).or_default();
                if let Some(cnt) = dmap.get_mut(ri.s.as_str()) {
                    *cnt += 1;
                } else {
                    dmap.insert(ri.s.clone(), 2);
                }
            } else {
                brand_map.insert(ri.s.clone(), id);
            }

            let slc_str = &sku_arena[sku_start..sku_end];
            if let Some(v) = by_sku_norm.get_mut(slc_str) {
                v.push(id);
            } else {
                by_sku_norm.insert(slc_str.to_string(), vec![id]);
            }

            let slc_raw = norm_ru(&ri.s);
            if let Some(v) = by_sku_lower.get_mut(slc_raw.as_str()) {
                v.push(id);
            } else {
                by_sku_lower.insert(slc_raw, vec![id]);
            }

            items.push(Item {
                id,
                b: ri.b,
                c: ri.c,
                s: ri.s,
                n: ri.n,
                a: ri.a,
                p: ri.p,
                st: ri.st,
                u: Some(u_resolved),
                uk: Some(uk.to_string()),
                pg: ri.pg,
                f,
                k: ri.k,
                note: ri.note,
                alt: ri
                    .alt
                    .as_ref()
                    .map(|v| match v {
                        Value::Bool(b) => *b,
                        Value::Number(n) => n.as_f64().unwrap_or(0.0) != 0.0,
                        Value::String(s) => !s.is_empty() && s != "0" && s != "false",
                        _ => false,
                    })
                    .unwrap_or(false),
                inf: is_inf,
                rep: ri.rep,
                cp: ri.cp,
                d: ri.d,
                pr: ri.pr,
            });
        }

        let cat_counts: HashMap<String, usize> =
            by_cat.iter().map(|(k, v)| (k.clone(), v.len())).collect();
        let brand_counts: HashMap<String, usize> =
            by_brand.iter().map(|(k, v)| (k.clone(), v.len())).collect();

        let total_with_url = direct_urls + sku_urls;
        let coverage_pct = if items.is_empty() {
            100.0
        } else {
            ((total_with_url as f64 / items.len() as f64) * 10000.0).round() / 100.0
        };
        let url_stats = UrlCoverageStats {
            direct_urls,
            sku_urls,
            total_with_url,
            coverage_pct,
        };

        // Индекс использования аксессуаров (prof -> acc keys)
        let mut acc_usage: HashMap<String, HashSet<String>> = HashMap::new();
        for (pk, pv) in &raw.prof {
            if let Some(secs) = pv.get("s").and_then(|v| v.as_array()) {
                for sec in secs {
                    if let Some(pair) = sec.as_array() {
                        if pair.len() == 2 {
                            if let Some(arr) = pair[1].as_array() {
                                for k_val in arr {
                                    if let Some(ak) = k_val.as_str() {
                                        acc_usage
                                            .entry(ak.to_string())
                                            .or_default()
                                            .insert(pk.clone());
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        let mut acc_used_counts: HashMap<String, usize> = HashMap::with_capacity(acc_usage.len());
        for (ak, pset) in &acc_usage {
            let cnt: usize = pset
                .iter()
                .map(|pk| prof_item_counts.get(pk).copied().unwrap_or(0))
                .sum();
            acc_used_counts.insert(ak.clone(), cnt);
        }

        let mut acc_index: Vec<(String, String, String, [u64; 2])> = Vec::with_capacity(acc.len());
        for (key, a) in &acc {
            let mut hay = String::with_capacity(a.s.len() + a.n.len() + 24);
            let asku = norm_lookalike(&a.s);
            hay.push_str(&asku);
            hay.push(' ');
            push_norm_lookalike(&mut hay, &a.n);
            hay.push(' ');
            push_norm_lookalike(&mut hay, brand_name(&a.b));
            let mask = compute_text_masks(&hay);
            acc_index.push((key.clone(), asku, hay, mask));
        }

        let version = raw
            .ver
            .as_ref()
            .and_then(|v| v.get("version"))
            .and_then(|v| v.as_str())
            .unwrap_or("3.6.0")
            .to_string();

        Ok(Self {
            items,
            cats: raw.cats,
            cat_names,
            cat_counts,
            brand_counts,
            priced_count,
            direct_urls,
            sku_urls,
            total_with_url,
            url_stats,
            acc,
            prof: raw.prof,
            specs_k,
            specs_e,
            date: raw.date,
            version,
            plc: raw.plc,
            oni_plc: raw.oni_plc,
            wb_plc: raw.wb_plc,
            by_cat,
            by_brand,
            by_bsku,
            by_sku_lower,
            by_sku_norm,
            sku_dupes,
            acc_usage,
            acc_used_counts,
            issues_count,
            acc_index,
            hay_arena,
            hay_ends,
            sku_arena,
            sku_ends,
            hay_mask0,
            hay_mask1,
            brand_ids,
            item_brand_idx,
            series_table,
            series_lookup,
            item_series_idx,
            is_gone,
            cur_vals,
            load_ms: t0.elapsed().as_millis(),
            source_path,
        })
    }

    #[inline]
    fn hay_slice(&self, idx: usize) -> &str {
        let start = if idx == 0 {
            0
        } else {
            self.hay_ends[idx - 1] as usize
        };
        let end = self.hay_ends[idx] as usize;
        &self.hay_arena[start..end]
    }

    #[inline]
    fn sku_slice(&self, idx: usize) -> &str {
        let start = if idx == 0 {
            0
        } else {
            self.sku_ends[idx - 1] as usize
        };
        let end = self.sku_ends[idx] as usize;
        &self.sku_arena[start..end]
    }

    pub fn cat_slice(&self, cat: &str) -> &[usize] {
        self.by_cat.get(cat).map(|v| v.as_slice()).unwrap_or(&[])
    }

    pub fn find_bs(&self, b: &str, s: &str) -> Option<&Item> {
        self.by_bsku
            .get(b)
            .and_then(|m| m.get(s))
            .and_then(|&i| self.items.get(i))
    }

    pub fn search(&self, p: &SearchParams) -> SearchResponse {
        let resp = self.search_with_query(p, &p.q, None);
        if resp.total == 0 && resp.acc_hits.is_empty() && !p.q.trim().is_empty() {
            let flipped = flip_kbd_layout(p.q.trim());
            if flipped != p.q.trim().to_lowercase() {
                let alt = self.search_with_query(p, &flipped, Some(flipped.clone()));
                if alt.total > 0 || !alt.acc_hits.is_empty() {
                    return alt;
                }
            }
        }
        resp
    }

    fn search_with_query(
        &self,
        p: &SearchParams,
        raw_q: &str,
        auto_corrected_q: Option<String>,
    ) -> SearchResponse {
        let t0 = Instant::now();
        let q_norm = norm_lookalike(raw_q.trim());
        let mut tokens: Vec<&str> = q_norm
            .split_whitespace()
            .filter(|t| !t.is_empty())
            .collect();
        // Sort longest (rarest) token first to reject non-matches faster
        if tokens.len() > 1 {
            tokens.sort_unstable_by(|a, b| b.len().cmp(&a.len()));
        }
        let token_bytes: Vec<&[u8]> = tokens.iter().map(|t| t.as_bytes()).collect();
        let has_query = !tokens.is_empty();
        let q_masks = if has_query {
            compute_tokens_masks(&tokens)
        } else {
            [0u64, 0u64]
        };
        let q_norm_bytes = q_norm.as_bytes();
        // O(1) hash check: does an exact normalized SKU match exist anywhere in the catalog?
        let has_exact_sku_match = has_query && self.by_sku_norm.contains_key(q_norm.as_str());

        let limit = p.limit.clamp(1, 200);
        let page = p.page.max(1);

        let filters_map: HashMap<String, String> = if p.filters.trim().is_empty() {
            HashMap::new()
        } else {
            serde_json::from_str(&p.filters).unwrap_or_default()
        };
        let active_filters: Vec<(&str, &str)> = filters_map
            .iter()
            .filter(|(_, v)| !v.is_empty())
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();

        let ranges_map: HashMap<String, RangeFilter> = if p.ranges.trim().is_empty() {
            HashMap::new()
        } else {
            serde_json::from_str(&p.ranges).unwrap_or_default()
        };
        let active_ranges: Vec<(&str, Option<f64>, Option<f64>, bool)> = ranges_map
            .iter()
            .filter(|(_, rv)| rv.lo.is_some() || rv.hi.is_some())
            .map(|(k, rv)| (k.as_str(), rv.lo, rv.hi, k == "cur"))
            .collect();

        let used_acc_trim = p.used_acc.trim();
        let pool = if !used_acc_trim.is_empty() {
            if let Some(pset) = self.acc_usage.get(used_acc_trim) {
                let v: Vec<usize> = self
                    .items
                    .iter()
                    .enumerate()
                    .filter(|(_, it)| it.k.as_ref().map(|k| pset.contains(k)).unwrap_or(false))
                    .map(|(i, _)| i)
                    .collect();
                CandidatePool::Owned(v)
            } else {
                CandidatePool::Slice(&[])
            }
        } else if !p.cat.is_empty() && p.cat != "all" {
            CandidatePool::Slice(self.cat_slice(&p.cat))
        } else if !p.brand.is_empty() {
            CandidatePool::Slice(self.by_brand.get(&p.brand).map(|v| v.as_slice()).unwrap_or(&[]))
        } else {
            CandidatePool::All(self.items.len())
        };

        let facet_keys = params_for_cat(&p.cat);
        let collect_all_param_facets =
            (!p.cat.is_empty() && p.cat != "all") || !p.brand.is_empty() || has_query;
        let has_brand_filter = !p.brand.is_empty();
        let has_series_filter = !p.series.is_empty();
        let has_price_range = p.pmin.is_some() || p.pmax.is_some();

        let mut brand_counts_arr = vec![0usize; self.brand_ids.len()];
        let mut series_counts_map: HashMap<u32, usize> = HashMap::new();
        let target_series_id: Option<u32> = if has_series_filter {
            Some(self.series_lookup.get(p.series.as_str()).copied().unwrap_or(u32::MAX))
        } else {
            None
        };
        let mut param_maps: Vec<HashMap<Cow<'_, str>, usize>> =
            (0..facet_keys.len()).map(|_| HashMap::new()).collect();
        let mut hits: Vec<(u8, usize)> = Vec::with_capacity(if has_query {
            64
        } else {
            pool.len().min(4096)
        });
        let mut nb = NumBuf::new();

        let hay_mask0 = self.hay_mask0.as_slice();
        let hay_mask1 = self.hay_mask1.as_slice();
        let item_brand_idx = self.item_brand_idx.as_slice();
        let item_series_idx = self.item_series_idx.as_slice();
        let is_gone = self.is_gone.as_slice();
        let cur_vals = self.cur_vals.as_slice();
        let items_slice = self.items.as_slice();
        let q_m0 = q_masks[0];
        let q_m1 = q_masks[1];

        let mut process_idx = |idx: usize| {
            // 1. Ultra-fast split L3-resident 64-bit char mask -> 64-bit bigram mask prefilter
            if has_query {
                if (hay_mask0[idx] & q_m0) != q_m0 {
                    return;
                }
                if (hay_mask1[idx] & q_m1) != q_m1 {
                    return;
                }
            }
            if p.hide_gone && is_gone[idx] {
                return;
            }

            let it = &items_slice[idx];
            if p.issues_only && !it.inf && it.f.is_empty() {
                return;
            }
            if p.only_priced && it.p.is_none() {
                return;
            }
            if has_price_range {
                let Some(pr) = it.p else {
                    return;
                };
                if let Some(lo) = p.pmin {
                    if pr < lo {
                        return;
                    }
                }
                if let Some(hi) = p.pmax {
                    if pr > hi {
                        return;
                    }
                }
            }

            // 2. Exact multi-token substring match on contiguous hay_arena
            let mut rank = 2u8;
            if has_query {
                let hay_b = self.hay_slice(idx).as_bytes();
                for &tb in &token_bytes {
                    if !bytes_contains(hay_b, tb) {
                        return;
                    }
                }
                let slc_b = self.sku_slice(idx).as_bytes();
                if has_exact_sku_match && slc_b == q_norm_bytes {
                    rank = 0;
                } else if bytes_contains(slc_b, q_norm_bytes) {
                    rank = 1;
                }
            }

            // 3. Collect brand facets BEFORE brand filter (O(1) stack/slice array increment, zero SipHash)
            brand_counts_arr[item_brand_idx[idx] as usize] += 1;
            if has_brand_filter && it.b != p.brand {
                return;
            }

            // 4. Collect series facets BEFORE series filter (O(1) interned u32, zero BTreeMap lookup)
            let sid = item_series_idx[idx];
            if sid != 0 {
                *series_counts_map.entry(sid).or_insert(0) += 1;
            }
            if let Some(tsid) = target_series_id {
                if sid != tsid {
                    return;
                }
            }

            // 5. Exact param filters (zero-allocation for String/Number/Bool)
            if !active_filters.is_empty() {
                if it.a.is_empty() {
                    return;
                }
                for &(fk, fv) in &active_filters {
                    if !attr_matches_str(it.a.get(fk), fv, &mut nb) {
                        return;
                    }
                }
            }

            // 6. Numeric range filters (O(1) precomputed `cur_vals` for "cur")
            if !active_ranges.is_empty() {
                for &(rk, lo, hi, is_cur) in &active_ranges {
                    let num = if is_cur {
                        let v = cur_vals[idx];
                        if v.is_nan() {
                            return;
                        }
                        v
                    } else {
                        match it.attr_f64(rk) {
                            Some(v) => v,
                            None => return,
                        }
                    };
                    if let Some(l) = lo {
                        if num < l {
                            return;
                        }
                    }
                    if let Some(h) = hi {
                        if num > h {
                            return;
                        }
                    }
                }
            }

            // 7. Gather param facets into flat `param_maps` (zero String clone on String/Bool & cached numbers)
            if (collect_all_param_facets || hits.len() < 4000) && !it.a.is_empty() {
                for (fi, &fk) in facet_keys.iter().enumerate() {
                    if let Some(val) = it.a.get(fk) {
                        bump_facet_value(&mut param_maps[fi], val, &mut nb);
                    }
                }
            }

            hits.push((rank, idx));
        };

        match &pool {
            CandidatePool::All(n) => {
                for idx in 0..*n {
                    process_idx(idx);
                }
            }
            CandidatePool::Slice(sl) => {
                for &idx in *sl {
                    process_idx(idx);
                }
            }
            CandidatePool::Owned(v) => {
                for &idx in v {
                    process_idx(idx);
                }
            }
        }

        let total = hits.len();
        let pages = total.div_ceil(limit).max(1);
        let cur_page = page.min(pages);
        let start = (cur_page - 1) * limit;
        let end = (start + limit).min(total);

        // Partial O(N) introselect + sort of top `end` when paging near the front of large result sets.
        // Every comparator ends with `.then_with(|| a.1.cmp(&b.1))` for 100% deterministic total order
        // identical to full stable sort.
        fn sort_for_page<F>(hits: &mut [(u8, usize)], end: usize, cmp: F)
        where
            F: Fn(&(u8, usize), &(u8, usize)) -> Ordering,
        {
            if hits.len() <= 1 || end == 0 {
                return;
            }
            if end < hits.len() && hits.len() > 256 && end <= 512 {
                hits.select_nth_unstable_by(end, &cmp);
                hits[..end].sort_unstable_by(&cmp);
            } else {
                hits.sort_unstable_by(&cmp);
            }
        }

        match p.sort.as_str() {
            "price_asc" => sort_for_page(&mut hits, end, |a, b| {
                let pa = items_slice[a.1].p.unwrap_or(f64::MAX);
                let pb = items_slice[b.1].p.unwrap_or(f64::MAX);
                pa.total_cmp(&pb).then_with(|| a.1.cmp(&b.1))
            }),
            "price_desc" => sort_for_page(&mut hits, end, |a, b| {
                let pa = items_slice[a.1].p.unwrap_or(-1.0);
                let pb = items_slice[b.1].p.unwrap_or(-1.0);
                pb.total_cmp(&pa).then_with(|| a.1.cmp(&b.1))
            }),
            "cur_asc" => sort_for_page(&mut hits, end, |a, b| {
                let ca = cur_vals[a.1];
                let cb = cur_vals[b.1];
                let va = if ca.is_nan() { f64::MAX } else { ca };
                let vb = if cb.is_nan() { f64::MAX } else { cb };
                va.total_cmp(&vb).then_with(|| a.1.cmp(&b.1))
            }),
            "cur_desc" => sort_for_page(&mut hits, end, |a, b| {
                let ca = cur_vals[a.1];
                let cb = cur_vals[b.1];
                let va = if ca.is_nan() { -1.0 } else { ca };
                let vb = if cb.is_nan() { -1.0 } else { cb };
                vb.total_cmp(&va).then_with(|| a.1.cmp(&b.1))
            }),
            "sku" => sort_for_page(&mut hits, end, |a, b| {
                items_slice[a.1]
                    .s
                    .cmp(&items_slice[b.1].s)
                    .then_with(|| a.1.cmp(&b.1))
            }),
            "name" => sort_for_page(&mut hits, end, |a, b| {
                items_slice[a.1]
                    .n
                    .cmp(&items_slice[b.1].n)
                    .then_with(|| a.1.cmp(&b.1))
            }),
            _ => {
                if has_query {
                    sort_for_page(&mut hits, end, |a, b| {
                        a.0.cmp(&b.0)
                            .then_with(|| {
                                items_slice[a.1]
                                    .p
                                    .is_none()
                                    .cmp(&items_slice[b.1].p.is_none())
                            })
                            .then_with(|| a.1.cmp(&b.1))
                    });
                }
            }
        }

        let items: Vec<Item> = hits[start..end]
            .iter()
            .map(|(_, idx)| items_slice[*idx].clone())
            .collect();

        let mut brands: Vec<FacetCount> = brand_counts_arr
            .into_iter()
            .enumerate()
            .filter(|&(_, c)| c > 0)
            .map(|(bi, c)| FacetCount {
                value: self.brand_ids[bi].clone(),
                count: c,
            })
            .collect();
        brands.sort_unstable_by(|a, b| b.count.cmp(&a.count).then_with(|| a.value.cmp(&b.value)));

        let mut series: Vec<FacetCount> = series_counts_map
            .into_iter()
            .map(|(sid, c)| FacetCount {
                value: self.series_table[sid as usize].clone(),
                count: c,
            })
            .collect();
        series.sort_unstable_by(|a, b| b.count.cmp(&a.count).then_with(|| a.value.cmp(&b.value)));
        series.truncate(80);

        let mut params: Vec<ParamFacet> = Vec::with_capacity(facet_keys.len());
        for (fi, map) in param_maps.into_iter().enumerate() {
            let fk = facet_keys[fi];
            if map.is_empty()
                || (map.len() < 2 && !filters_map.contains_key(fk) && !ranges_map.contains_key(fk))
            {
                continue;
            }
            let mut vals: Vec<(FacetCount, Option<f64>)> = map
                .into_iter()
                .map(|(k, c)| {
                    let s = k.into_owned();
                    let num = if !s.contains(',') {
                        s.parse::<f64>().ok()
                    } else {
                        s.replace(',', ".").parse::<f64>().ok()
                    };
                    (FacetCount { value: s, count: c }, num)
                })
                .collect();
            vals.sort_unstable_by(|a, b| match (a.1, b.1) {
                (Some(x), Some(y)) => x.total_cmp(&y),
                _ => b
                    .0
                    .count
                    .cmp(&a.0.count)
                    .then_with(|| a.0.value.cmp(&b.0.value)),
            });
            vals.truncate(120);
            params.push(ParamFacet {
                key: fk.to_string(),
                label: param_label(fk).to_string(),
                values: vals.into_iter().map(|(fc, _)| fc).collect(),
            });
        }

        // Accessory search hits when searching globally (also accelerated by 128-bit masks)
        let mut acc_hits = Vec::new();
        if has_query && (p.cat.is_empty() || p.cat == "all") && used_acc_trim.is_empty() {
            let mut ah: Vec<(u8, &str)> = Vec::new();
            for (ak, asku, ahay, amask) in &self.acc_index {
                if (amask[0] & q_m0) != q_m0 || (amask[1] & q_m1) != q_m1 {
                    continue;
                }
                if has_brand_filter {
                    if let Some(acc) = self.acc.get(ak) {
                        if acc.b != p.brand {
                            continue;
                        }
                    }
                }
                let ahay_b = ahay.as_bytes();
                if token_bytes.iter().all(|tb| bytes_contains(ahay_b, tb)) {
                    let r = if asku == &q_norm {
                        0
                    } else if bytes_contains(asku.as_bytes(), q_norm_bytes) {
                        1
                    } else {
                        2
                    };
                    ah.push((r, ak.as_str()));
                }
            }
            ah.sort_unstable_by_key(|(r, k)| (*r, *k));
            for (_, ak) in ah.into_iter().take(30) {
                if let Some(acc) = self.acc.get(ak) {
                    let used_count = self.acc_used_counts.get(ak).copied().unwrap_or(0);
                    acc_hits.push(AccessoryWithUsage {
                        acc: acc.clone(),
                        used_count,
                    });
                }
            }
        }

        SearchResponse {
            items,
            total,
            page: cur_page,
            pages,
            limit,
            took_us: t0.elapsed().as_micros(),
            facets: SearchFacets {
                brands,
                series,
                params,
            },
            acc_hits,
            auto_corrected_q,
        }
    }

    pub fn item_detail(&self, brand: &str, sku: &str) -> Option<ItemDetailResponse> {
        let &idx = self.by_bsku.get(brand).and_then(|m| m.get(sku))?;
        let item = self.items[idx].clone();
        let bi = brand_info(brand);

        // Full specs (KEAZ / EKF)
        let (specs, specs_src) = match brand {
            "k" => (self.read_specs(self.specs_k.as_ref(), sku), "КЭАЗ"),
            "e" => (self.read_specs(self.specs_e.as_ref(), sku), "EKF"),
            _ => (Vec::new(), ""),
        };

        // Accessories profile (both resolved sections & full interactive raw rules)
        let mut prof_sections = Vec::new();
        let mut prof_notes = Vec::new();
        let mut prof_raw = None;
        let mut prof_acc: HashMap<String, Accessory> = HashMap::new();
        if let Some(pk) = &item.k {
            if let Some(pv) = self.prof.get(pk) {
                prof_raw = Some(pv.clone());
                if let Some(secs) = pv.get("s").and_then(|v| v.as_array()) {
                    for sec in secs {
                        if let Some(pair) = sec.as_array() {
                            if pair.len() == 2 {
                                let title = pair[0].as_str().unwrap_or("Аксессуары").to_string();
                                let list = pair[1]
                                    .as_array()
                                    .map(|arr| {
                                        arr.iter()
                                            .filter_map(|x| x.as_str())
                                            .filter_map(|k| {
                                                let a = self.acc.get(k)?.clone();
                                                prof_acc
                                                    .entry(k.to_string())
                                                    .or_insert_with(|| a.clone());
                                                Some(a)
                                            })
                                            .collect::<Vec<_>>()
                                    })
                                    .unwrap_or_default();
                                if !list.is_empty() {
                                    prof_sections.push(ProfSection { title, items: list });
                                }
                            }
                        }
                    }
                }
                if let Some(notes) = pv.get("n").and_then(|v| v.as_array()) {
                    for nv in notes {
                        if let Some(s) = nv.as_str() {
                            prof_notes.push(s.to_string());
                        }
                    }
                }
            }
        }

        // Provento cross-compatibility groups (cp)
        let mut cp_order: Vec<String> = Vec::new();
        let mut cp_map: HashMap<String, Vec<CpItemResolved>> = HashMap::new();
        for cref in &item.cp {
            if !cp_map.contains_key(&cref.r) {
                cp_order.push(cref.r.clone());
            }
            let brief = self.find_bs(brand, &cref.s).map(|x| ItemBrief {
                id: x.id,
                b: x.b.clone(),
                c: x.c.clone(),
                s: x.s.clone(),
                n: x.n.clone(),
                p: x.p,
                st: x.st.clone(),
                u: x.u.clone(),
                uk: x.uk.clone(),
            });
            cp_map.entry(cref.r.clone()).or_default().push(CpItemResolved {
                s: cref.s.clone(),
                n: cref.n.clone(),
                item: brief,
            });
        }
        let cp_groups: Vec<CpGroupResolved> = cp_order
            .into_iter()
            .map(|r| CpGroupResolved {
                items: cp_map.remove(&r).unwrap_or_default(),
                r,
            })
            .collect();

        let self_key = format!("{}:{}", item.b, item.s);
        let used_in_count = self.acc_used_counts.get(&self_key).copied().unwrap_or(0);
        let used_as_acc_key = if used_in_count > 0 {
            Some(self_key)
        } else {
            None
        };

        let replacements = item
            .rep
            .iter()
            .map(|(s2, note)| RepResolved {
                s: s2.clone(),
                note: note.clone(),
                item: self.find_bs(brand, s2).cloned(),
            })
            .collect();

        let contact = bi.map(|b| {
            json!({
                "site": b.site,
                "phones": b.phones,
                "emails": b.emails,
            })
        });

        let companions = crate::companion::recommend_companions(self, &item);
        let sku_dupes = self
            .sku_dupes
            .get(item.b.as_str())
            .and_then(|m| m.get(item.s.as_str()))
            .copied()
            .unwrap_or(1);

        Some(ItemDetailResponse {
            brand_name: brand_name(&item.b).to_string(),
            cat_name: self
                .cat_names
                .get(&item.c)
                .cloned()
                .unwrap_or_else(|| item.c.clone()),
            price_src: bi.map(|b| b.price_src).unwrap_or("с НДС").to_string(),
            sku_dupes,
            item,
            specs,
            specs_src: specs_src.to_string(),
            prof_sections,
            prof_notes,
            prof_raw,
            prof_acc,
            cp_groups,
            companions,
            used_as_acc_key,
            used_in_count,
            replacements,
            contact,
            ru_supplier: ru_supplier_for(brand),
        })
    }

    fn read_specs(&self, table: Option<&RawSpecTable>, sku: &str) -> Vec<SpecPair> {
        let Some(t) = table else {
            return Vec::new();
        };
        let Some(flat) = t.cards.get(sku) else {
            return Vec::new();
        };
        flat.chunks_exact(2)
            .filter_map(|c| {
                Some(SpecPair {
                    k: t.keys.get(c[0])?.clone(),
                    v: t.vals.get(c[1])?.clone(),
                })
            })
            .collect()
    }

    pub fn bulk_lookup(&self, text: &str) -> BulkLookupResponse {
        let t0 = Instant::now();
        let mut rows = Vec::new();
        let mut matched = 0usize;
        let mut missing = 0usize;

        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let parts: Vec<&str> = trimmed
                .split(|c: char| c == '\t' || c == ';' || c == ',')
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .collect();
            let (query, qty) = if parts.len() >= 2 {
                let q = parts[1].parse::<u32>().unwrap_or(1).max(1);
                (parts[0].to_string(), q)
            } else {
                let toks: Vec<&str> = trimmed.split_whitespace().collect();
                if toks.len() >= 2 {
                    if let Ok(q) = toks[toks.len() - 1].parse::<u32>() {
                        (toks[..toks.len() - 1].join(" "), q.max(1))
                    } else {
                        (trimmed.to_string(), 1)
                    }
                } else {
                    (trimmed.to_string(), 1)
                }
            };

            let ql_raw = norm_ru(&query);
            let ql_norm = norm_lookalike(&query);
            let exact_ids = self
                .by_sku_lower
                .get(&ql_raw)
                .or_else(|| self.by_sku_norm.get(&ql_norm));
            if let Some(ids) = exact_ids {
                matched += 1;
                let alts: Vec<Item> = ids
                    .iter()
                    .skip(1)
                    .take(5)
                    .map(|&i| self.items[i].clone())
                    .collect();
                rows.push(BulkLookupRow {
                    query,
                    qty,
                    status: if ids.len() == 1 { "ok" } else { "multi" }.into(),
                    item: Some(self.items[ids[0]].clone()),
                    candidates: ids.len(),
                    alternatives: alts,
                });
            } else {
                // Нечёткий поиск: ускорен 128-битной маской + смежным буфером sku_arena/hay_arena
                let mut cands: Vec<usize> = Vec::new();
                if ql_norm.len() >= 3 {
                    let qm = compute_text_masks(&ql_norm);
                    let ql_b = ql_norm.as_bytes();
                    for idx in 0..self.items.len() {
                        if (self.hay_mask0[idx] & qm[0]) != qm[0]
                            || (self.hay_mask1[idx] & qm[1]) != qm[1]
                        {
                            continue;
                        }
                        if self.sku_slice(idx).as_bytes().starts_with(ql_b) {
                            cands.push(idx);
                            if cands.len() >= 5 {
                                break;
                            }
                        }
                    }
                    if cands.len() < 5 {
                        let toks: Vec<&str> = ql_norm
                            .split_whitespace()
                            .filter(|t| !t.is_empty())
                            .collect();
                        if !toks.is_empty() {
                            let tm = compute_tokens_masks(&toks);
                            let tbytes: Vec<&[u8]> = toks.iter().map(|t| t.as_bytes()).collect();
                            for idx in 0..self.items.len() {
                                if (self.hay_mask0[idx] & tm[0]) != tm[0]
                                    || (self.hay_mask1[idx] & tm[1]) != tm[1]
                                {
                                    continue;
                                }
                                if cands.contains(&idx) {
                                    continue;
                                }
                                let hay_b = self.hay_slice(idx).as_bytes();
                                if tbytes.iter().all(|tb| bytes_contains(hay_b, tb)) {
                                    cands.push(idx);
                                    if cands.len() >= 5 {
                                        break;
                                    }
                                }
                            }
                        }
                    }
                }
                missing += 1;
                if !cands.is_empty() {
                    let alternatives: Vec<Item> =
                        cands.iter().map(|&i| self.items[i].clone()).collect();
                    let n_alt = alternatives.len();
                    rows.push(BulkLookupRow {
                        query,
                        qty,
                        status: "fuzzy".into(),
                        item: None,
                        candidates: n_alt,
                        alternatives,
                    });
                } else {
                    rows.push(BulkLookupRow {
                        query,
                        qty,
                        status: "missing".into(),
                        item: None,
                        candidates: 0,
                        alternatives: Vec::new(),
                    });
                }
            }
        }

        BulkLookupResponse {
            rows,
            matched,
            missing,
            took_us: t0.elapsed().as_micros(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meta::{build_brand_sku_url, is_generic_url, resolve_official_url, BRANDS};

    fn test_catalog() -> &'static Catalog {
        static CAT: std::sync::OnceLock<Catalog> = std::sync::OnceLock::new();
        CAT.get_or_init(|| Catalog::load_embedded().expect("embedded catalog"))
    }

    #[test]
    fn url_resolver_covers_all_88_brands_and_edge_cases() {
        assert_eq!(BRANDS.len(), 88);
        let mut unique_ids = HashSet::new();
        for b in BRANDS {
            assert!(
                unique_ids.insert(b.id),
                "duplicate brand id in BRANDS: {}",
                b.id
            );
            let (u, uk) = build_brand_sku_url(b.id, "TEST-SKU-123");
            assert!(
                u.starts_with("https://"),
                "brand {} generated non-https URL: {u}",
                b.id
            );
            assert!(
                !is_generic_url(&u),
                "brand {} generated generic URL: {u}",
                b.id
            );
            assert!(
                uk == "direct" || uk == "sku",
                "brand {} invalid uk: {uk}",
                b.id
            );
            assert!(
                u.to_ascii_lowercase().contains("test-sku-123"),
                "brand {} URL missing SKU: {u}",
                b.id
            );
        }

        // Preserve authentic direct product page
        let (u1, k1) = resolve_official_url("k", "144412", Some("https://keaz.ru/catalog/product/144412"));
        assert_eq!(u1, "https://keaz.ru/catalog/product/144412");
        assert_eq!(k1, "direct");

        // Upgrade homepage-only ak-el.ru -> exact SKU deep-link
        let (u2, k2) = resolve_official_url("a", "218273", Some("https://ak-el.ru/"));
        assert_eq!(u2, "https://ak-el.ru/search/?q=218273");
        assert_eq!(k2, "sku");

        // Preserve ak-el.ru authentic PDF page links as direct
        let (u3, k3) = resolve_official_url("a", "207791", Some("https://ak-el.ru/upload/pdf/test.pdf#page=20"));
        assert_eq!(u3, "https://ak-el.ru/upload/pdf/test.pdf#page=20");
        assert_eq!(k3, "direct");

        // Upgrade GOST cable factory roots preserving authentic factory domain
        let (u4, k4) = resolve_official_url("y", "ППГнг(А)-HF 2×1,5", Some("https://elcable.ru/"));
        assert!(u4.starts_with("https://elcable.ru/search/?q="), "u4={u4}");
        assert_eq!(k4, "sku");
        let (u5, k5) = resolve_official_url("y", "ВВГнг(А)-LS 1×10", Some("https://podolskkabel.ru/catalog/"));
        assert!(u5.starts_with("https://podolskkabel.ru/search/?q="), "u5={u5}");
        assert_eq!(k5, "sku");
        let (u6, k6) = resolve_official_url("y", "КГтп-ХЛ 1×1,5", Some("https://alur.ru/katalog"));
        assert!(u6.starts_with("https://alur.ru/search/?q="), "u6={u6}");
        assert_eq!(k6, "sku");
        let (u7, k7) = resolve_official_url("y", "КИПЭВнг(А)-LS 2×0,6", Some("https://spetskabel.ru/products/"));
        assert!(u7.starts_with("https://spetskabel.ru/search/?q="), "u7={u7}");
        assert_eq!(k7, "sku");

        // Fix relative URL, protocol-relative, and http://
        let (u8, k8) = resolve_official_url("k", "144412", Some("/catalog/product/144412"));
        assert_eq!(u8, "https://keaz.ru/catalog/product/144412");
        assert_eq!(k8, "direct");
        let (u9, _) = resolve_official_url("k", "144412", Some("http://keaz.ru/catalog/product/144412"));
        assert_eq!(u9, "https://keaz.ru/catalog/product/144412");
        let (u10, k10) = resolve_official_url("px", "3209510", None);
        assert_eq!(u10, "https://www.phoenixcontact.com/pc/products/3209510");
        assert_eq!(k10, "direct");
    }

    #[test]
    fn full_catalog_100pct_url_coverage_and_search_integrity() {
        let cat = test_catalog();
        assert!(cat.items.len() >= 311_000, "items={}", cat.items.len());
        assert_eq!(cat.total_with_url, cat.items.len());
        assert_eq!(cat.direct_urls + cat.sku_urls, cat.items.len());
        assert_eq!(cat.url_stats.coverage_pct, 100.0);

        for it in &cat.items {
            let u = it.u.as_deref().expect("every item must have u");
            assert!(
                u.starts_with("https://"),
                "non-https URL on {}:{}: {u}",
                it.b,
                it.s
            );
            assert!(
                !u.contains(' '),
                "raw space in URL on {}:{}: {u}",
                it.b,
                it.s
            );
            assert!(
                !is_generic_url(u),
                "generic/homepage URL on {}:{}: {u}",
                it.b,
                it.s
            );
            let uk = it.uk.as_deref().expect("every item must have uk");
            assert!(
                uk == "direct" || uk == "sku",
                "invalid uk on {}:{}: {uk}",
                it.b,
                it.s
            );
        }

        for acc in cat.acc.values() {
            let u = acc.u.as_deref().expect("every acc must have u");
            assert!(u.starts_with("https://"), "non-https acc URL: {u}");
            assert!(!is_generic_url(u), "generic acc URL: {u}");
            assert!(matches!(acc.uk.as_deref(), Some("direct" | "sku")));
        }

        // Verify Phoenix Contact upgraded to direct product URLs
        let px = cat.find_bs("px", "3209510").expect("px 3209510");
        assert_eq!(px.u.as_deref(), Some("https://www.phoenixcontact.com/pc/products/3209510"));
        assert_eq!(px.uk.as_deref(), Some("direct"));

        // Verify keyboard layout auto-correction: "рвк-60-24" -> "hdr-60-24"
        let r_flip = cat.search(&SearchParams {
            q: "рвк-60-24".into(),
            cat: String::new(),
            brand: String::new(),
            series: String::new(),
            only_priced: false,
            hide_gone: false,
            issues_only: false,
            sort: "def".into(),
            page: 1,
            limit: 10,
            filters: String::new(),
            ranges: String::new(),
            used_acc: String::new(),
            pmin: None,
            pmax: None,
        });
        assert!(r_flip.total >= 1 && r_flip.items[0].s == "HDR-60-24");
        assert_eq!(r_flip.auto_corrected_q.as_deref(), Some("hdr-60-24"));

        // Verify exact SKU search + price sorting + pmin/pmax
        let r_sku = cat.search(&SearchParams {
            q: "AR-M06N-1-B001".into(),
            cat: String::new(),
            brand: String::new(),
            series: String::new(),
            only_priced: false,
            hide_gone: false,
            issues_only: false,
            sort: "def".into(),
            page: 1,
            limit: 10,
            filters: String::new(),
            ranges: String::new(),
            used_acc: String::new(),
            pmin: None,
            pmax: None,
        });
        assert!(r_sku.total >= 2, "expected exact + substring matches, got {}", r_sku.total);
        assert_eq!(r_sku.items[0].s, "AR-M06N-1-B001");

        // Verify price_asc / hide_gone / pmin / pmax on IEK
        let r_iek = cat.search(&SearchParams {
            q: String::new(),
            cat: String::new(),
            brand: "i".into(),
            series: String::new(),
            only_priced: true,
            hide_gone: true,
            issues_only: false,
            sort: "price_asc".into(),
            page: 1,
            limit: 40,
            filters: String::new(),
            ranges: String::new(),
            used_acc: String::new(),
            pmin: Some(100.0),
            pmax: Some(5000.0),
        });
        assert!(r_iek.total > 100);
        assert!(r_iek.items.windows(2).all(|w| w[0].p.unwrap() <= w[1].p.unwrap()));
        assert!(r_iek.items.iter().all(|it| {
            let p = it.p.unwrap();
            p >= 100.0 && p <= 5000.0 && !it.st.as_deref().unwrap_or("").to_lowercase().contains("снят")
        }));

        // Verify fast empty-query global browse + exact SKU benchmark
        let r_all = cat.search(&SearchParams {
            q: String::new(),
            cat: String::new(),
            brand: String::new(),
            series: String::new(),
            only_priced: false,
            hide_gone: false,
            issues_only: false,
            sort: "def".into(),
            page: 1,
            limit: 40,
            filters: String::new(),
            ranges: String::new(),
            used_acc: String::new(),
            pmin: None,
            pmax: None,
        });
        assert_eq!(r_all.total, cat.items.len());
        assert_eq!(r_all.facets.brands.len(), 88);

        // Verify all 8 new v1.4.0 brands have >= 10 priced items and 100% valid official URLs
        for new_b in ["pm", "iv", "sl", "vt", "vz", "rm", "gt", "mz"] {
            let idxs = cat.by_brand.get(new_b).expect("new brand present");
            assert!(idxs.len() >= 10, "brand {new_b} has only {} items", idxs.len());
            for &idx in idxs {
                let it = &cat.items[idx];
                assert!(it.p.is_some(), "new brand item {}:{} missing price", it.b, it.s);
                let u = it.u.as_deref().expect("url");
                assert!(u.starts_with("https://") && !is_generic_url(u), "bad url {u}");
            }
        }
        // Verify enriched existing brands (ONI, ELEMER, KVT) have curated priced SKUs
        assert!(cat.find_bs("m", "PLC-M-CPU-1410R-DC").and_then(|x| x.p).is_some());
        assert!(cat.find_bs("m", "M680-33E040TM").and_then(|x| x.p).is_some());
        assert!(cat.find_bs("el", "АИР-10H-ДИ-1.6").and_then(|x| x.p).is_some());
        assert!(cat.find_bs("el", "ЭЛЕМЕР-БРИЗ-ДИ").and_then(|x| x.p).is_some());
        assert!(cat.find_bs("t", "НШВИ-2.5-8").and_then(|x| x.p).is_some());
        assert!(cat.find_bs("t", "MG20-IP68-КВТ").and_then(|x| x.p).is_some());

        // Verify v1.4.0 cross-brand analogs
        let iv_an = crate::analogs::find_item_analogs(cat, "iv", "IBD402M43B", Some("rf_domestic"), 10);
        assert!(iv_an.iter().any(|h| matches!(h.item.b.as_str(), "v" | "o" | "in" | "m" | "vs")), "INNOVERT analogs: {:?}", iv_an.iter().map(|h| &h.item.b).collect::<Vec<_>>());
        let sl_an = crate::analogs::find_item_analogs(cat, "sl", "ST1101L", Some("rf_domestic"), 10);
        assert!(sl_an.iter().any(|h| matches!(h.item.b.as_str(), "ba" | "im")), "Shtyl UPS analogs: {:?}", sl_an.iter().map(|h| &h.item.b).collect::<Vec<_>>());
        let vt_an = crate::analogs::find_item_analogs(cat, "vt", "V1-I0-70072-01000-6503650", Some("rf_domestic"), 10);
        assert!(vt_an.iter().any(|h| h.item.b == "sv"), "VARTON analogs: {:?}", vt_an.iter().map(|h| &h.item.b).collect::<Vec<_>>());
        let wi_an = crate::analogs::find_item_analogs(cat, "wi", "A-10-16BAR", Some("rf_domestic"), 15);
        assert!(wi_an.iter().any(|h| matches!(h.item.b.as_str(), "el" | "pm" | "me" | "em" | "rd")), "WIKA analogs: {:?}", wi_an.iter().map(|h| &h.item.b).collect::<Vec<_>>());
        let vz_an = crate::analogs::find_item_analogs(cat, "vz", "ЭМ-ПРОФИ-221-DN50", Some("rf_domestic"), 10);
        assert!(vz_an.iter().any(|h| h.item.b == "em"), "Vzljot flow analogs: {:?}", vz_an.iter().map(|h| &h.item.b).collect::<Vec<_>>());
        let t_an = crate::analogs::find_item_analogs(cat, "t", "MG20-IP68-КВТ", Some("rf_domestic"), 10);
        assert!(t_an.iter().any(|h| matches!(h.item.b.as_str(), "mt" | "gt")), "KVT gland analogs: {:?}", t_an.iter().map(|h| &h.item.b).collect::<Vec<_>>());
        let m_an = crate::analogs::find_item_analogs(cat, "m", "PLC-M-CPU-1410R-DC", None, 15);
        assert!(m_an.iter().any(|h| matches!(h.item.b.as_str(), "o" | "si" | "mz")), "ONI PLC analogs: {:?}", m_an.iter().map(|h| &h.item.b).collect::<Vec<_>>());

        // Verify v1.4.0 Smart Co-Pilot Rules 16, 17, 18
        let mk_row = |b: &str, s: &str| {
            let it = cat.find_bs(b, s).unwrap_or_else(|| panic!("missing {b}:{s}"));
            crate::models::ExportRow {
                b: it.b.clone(), s: it.s.clone(), n: it.n.clone(),
                role: String::new(), q: 1.0, p: it.p,
                u: it.u.clone().unwrap_or_default(),
            }
        };
        let h16 = crate::companion::analyze_spec_hints(cat, &[mk_row("m", "PLC-M-CPU-1410R-DC")]);
        assert!(h16.iter().any(|h| h.id == "UPS_STAB_SUGGEST"), "Rule 16 UPS_STAB_SUGGEST missing");
        let h17 = crate::companion::analyze_spec_hints(cat, &[mk_row("k", "144412")]);
        assert!(h17.iter().any(|h| h.id == "KVT_LUGS_GLANDS"), "Rule 17 KVT_LUGS_GLANDS missing");
        let h18 = crate::companion::analyze_spec_hints(cat, &[mk_row("mz", "MC8.32")]);
        assert!(h18.iter().any(|h| h.id == "ITP_HVAC_METERING"), "Rule 18 ITP_HVAC_METERING missing");

        let r_exact = cat.search(&SearchParams {
            q: "6ES7214-1AG40-0XB0".into(),
            cat: String::new(),
            brand: String::new(),
            series: String::new(),
            only_priced: false,
            hide_gone: false,
            issues_only: false,
            sort: "def".into(),
            page: 1,
            limit: 10,
            filters: String::new(),
            ranges: String::new(),
            used_acc: String::new(),
            pmin: None,
            pmax: None,
        });
        assert_eq!(r_exact.total, 1);
        assert_eq!(r_exact.items[0].s, "6ES7214-1AG40-0XB0");

        eprintln!(
            "[URL AUDIT] items={} direct={} sku={} total_with_url={} ({:.2}%) load_ms={}ms | search(exact_sku)={}us search(sku)={}us search(flip)={}us search(iek_price_asc)={}us search(all_311k)={}us",
            cat.items.len(),
            cat.direct_urls,
            cat.sku_urls,
            cat.total_with_url,
            cat.url_stats.coverage_pct,
            cat.load_ms,
            r_exact.took_us,
            r_sku.took_us,
            r_flip.took_us,
            r_iek.took_us,
            r_all.took_us,
        );
    }
}
