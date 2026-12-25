use crate::meta::{brand_info, brand_name, param_label, params_for_cat, ru_supplier_for};
use crate::models::{
    Accessory, AccessoryWithUsage, BulkLookupResponse, BulkLookupRow, CpGroupResolved,
    CpItemResolved, FacetCount, Item, ItemBrief, ItemDetailResponse, OwenPlcDb, ParamFacet,
    ProfSection, RangeFilter, RawCore, RawSpecTable, RawSpecs, RepResolved, SearchFacets,
    SearchParams, SearchResponse, SpecPair,
};
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use flate2::read::GzDecoder;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Instant;

const EMBED_DATA_GZ: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/data.json.gz"));
const EMBED_SPECS_GZ: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/specs.json.gz"));

pub struct Catalog {
    pub items: Vec<Item>,
    pub cats: Vec<(String, String)>,
    pub cat_names: HashMap<String, String>,
    pub cat_counts: HashMap<String, usize>,
    pub brand_counts: HashMap<String, usize>,
    pub priced_count: usize,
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
    pub by_bsku: HashMap<(String, String), usize>,
    pub by_sku_lower: HashMap<String, Vec<usize>>,
    pub by_sku_norm: HashMap<String, Vec<usize>>,
    pub sku_dupes: HashMap<(String, String), usize>,
    pub acc_usage: HashMap<String, HashSet<String>>,
    pub acc_used_counts: HashMap<String, usize>,
    pub issues_count: usize,
    acc_index: Vec<(String, String, String)>,
    haystack: Vec<String>,
    sku_lc: Vec<String>,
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
                    return Some(format!("{prefix}{tail}"));
                }
            }
        }
    }
    Some(s)
}

fn unpack_flags(raw: Vec<(String, Value)>, fmsgs: &[String]) -> Vec<(String, String)> {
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
    s.to_lowercase().replace('ё', "е")
}

/// Нормализация с приведением визуально похожих кириллических букв к латинице
/// (например: «С16 3Р» == «C16 3P», «АК-50» == «AK-50»).
pub fn norm_lookalike(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        for lc in c.to_lowercase() {
            let mapped = match lc {
                'а' => 'a',
                'в' => 'b',
                'е' | 'ё' => 'e',
                'к' => 'k',
                'м' => 'm',
                'н' => 'h',
                'о' => 'o',
                'р' => 'p',
                'с' => 'c',
                'т' => 't',
                'х' => 'x',
                'у' => 'y',
                '×' => 'x',
                other => other,
            };
            out.push(mapped);
        }
    }
    out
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
            acc.insert(
                key.clone(),
                Accessory {
                    key,
                    b,
                    s,
                    n: ra.n,
                    p: ra.p,
                    st: ra.st,
                    u: unpack_url(ra.u, &raw.urls),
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
        let mut by_cat: HashMap<String, Vec<usize>> = HashMap::new();
        let mut by_brand: HashMap<String, Vec<usize>> = HashMap::new();
        let mut by_bsku: HashMap<(String, String), usize> = HashMap::with_capacity(n_items);
        let mut by_sku_lower: HashMap<String, Vec<usize>> = HashMap::with_capacity(n_items);
        let mut by_sku_norm: HashMap<String, Vec<usize>> = HashMap::with_capacity(n_items);
        let mut sku_dupes: HashMap<(String, String), usize> = HashMap::new();
        let mut cat_counts: HashMap<String, usize> = HashMap::new();
        let mut brand_counts: HashMap<String, usize> = HashMap::new();
        let mut prof_item_counts: HashMap<String, usize> = HashMap::new();
        let mut haystack = Vec::with_capacity(n_items);
        let mut sku_lc = Vec::with_capacity(n_items);
        let mut priced_count = 0usize;
        let mut issues_count = 0usize;

        for (id, ri) in raw.items.into_iter().enumerate() {
            if ri.p.is_some() {
                priced_count += 1;
            }
            let u = unpack_url(ri.u, &raw.urls);
            let f = unpack_flags(ri.f, &raw.fmsgs);
            let b_str = brand_name(&ri.b);
            let c_str = cat_names.get(&ri.c).map(|s| s.as_str()).unwrap_or("");
            let is_inf = ri.inf.as_ref().map(|v| match v {
                Value::Bool(b) => *b,
                Value::Number(n) => n.as_f64().unwrap_or(0.0) != 0.0,
                Value::String(s) => !s.is_empty() && s != "0" && s != "false",
                _ => false,
            }).unwrap_or(false);
            if is_inf || f.iter().any(|(lvl, _)| lvl != "info") {
                issues_count += 1;
            }
            if let Some(pk) = &ri.k {
                *prof_item_counts.entry(pk.clone()).or_insert(0) += 1;
            }

            let mut attr_extra = String::new();
            let get_a = |k: &str| ri.a.get(k).and_then(|v| match v {
                Value::String(s) => Some(s.clone()),
                Value::Number(n) => Some(n.to_string()),
                _ => None,
            });
            for k in ["series", "group", "poles", "trip", "coil", "frame", "icu", "ip", "color", "material", "mount", "kind", "cnt", "mak", "type", "door", "env", "bus", "levels"] {
                if let Some(v) = get_a(k) {
                    attr_extra.push(' ');
                    attr_extra.push_str(&v);
                }
            }
            if let Some(cs) = get_a("cs") {
                attr_extra.push(' ');
                attr_extra.push_str(&cs);
                attr_extra.push_str("мм");
            }
            if let Some(cur) = get_a("cur") {
                attr_extra.push(' ');
                attr_extra.push_str(&cur);
                attr_extra.push('a');
                if let Some(crv) = get_a("curve") {
                    attr_extra.push(' ');
                    attr_extra.push_str(&crv);
                    attr_extra.push_str(&cur);
                }
            }
            if let Some(leak) = get_a("leak") {
                attr_extra.push(' ');
                attr_extra.push_str(&leak);
                attr_extra.push_str("ma");
            }
            if let (Some(w), Some(h)) = (get_a("w"), get_a("h")) {
                if let Some(d) = get_a("d") {
                    attr_extra.push_str(&format!(" {w}x{h}x{d} {h}x{w}x{d}"));
                } else {
                    attr_extra.push_str(&format!(" {h}x{w} {w}x{h}"));
                }
            }

            let hay = norm_lookalike(&format!(
                "{} {} {} {} {} {} {}",
                ri.s,
                ri.n,
                b_str,
                c_str,
                ri.d.as_deref().unwrap_or(""),
                ri.pr.as_deref().unwrap_or(""),
                attr_extra
            ));
            let slc = norm_lookalike(&ri.s);
            let slc_raw = norm_ru(&ri.s);

            by_cat.entry(ri.c.clone()).or_default().push(id);
            by_brand.entry(ri.b.clone()).or_default().push(id);
            *cat_counts.entry(ri.c.clone()).or_insert(0) += 1;
            *brand_counts.entry(ri.b.clone()).or_insert(0) += 1;
            *sku_dupes.entry((ri.b.clone(), ri.s.clone())).or_insert(0) += 1;
            by_bsku.entry((ri.b.clone(), ri.s.clone())).or_insert(id);
            by_sku_lower.entry(slc_raw).or_default().push(id);
            by_sku_norm.entry(slc.clone()).or_default().push(id);

            haystack.push(hay);
            sku_lc.push(slc);

            items.push(Item {
                id,
                b: ri.b,
                c: ri.c,
                s: ri.s,
                n: ri.n,
                a: ri.a,
                p: ri.p,
                st: ri.st,
                u,
                pg: ri.pg,
                f,
                k: ri.k,
                note: ri.note,
                alt: ri.alt.as_ref().map(|v| match v {
                    Value::Bool(b) => *b,
                    Value::Number(n) => n.as_f64().unwrap_or(0.0) != 0.0,
                    Value::String(s) => !s.is_empty() && s != "0" && s != "false",
                    _ => false,
                }).unwrap_or(false),
                inf: is_inf,
                rep: ri.rep,
                cp: ri.cp,
                d: ri.d,
                pr: ri.pr,
            });
        }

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

        let mut acc_index: Vec<(String, String, String)> = Vec::with_capacity(acc.len());
        for (key, a) in &acc {
            let hay = norm_lookalike(&format!("{} {} {}", a.s, a.n, brand_name(&a.b)));
            acc_index.push((key.clone(), norm_lookalike(&a.s), hay));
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
            haystack,
            sku_lc,
            load_ms: t0.elapsed().as_millis(),
            source_path,
        })
    }

    pub fn cat_slice(&self, cat: &str) -> &[usize] {
        self.by_cat.get(cat).map(|v| v.as_slice()).unwrap_or(&[])
    }

    pub fn find_bs(&self, b: &str, s: &str) -> Option<&Item> {
        self.by_bsku
            .get(&(b.to_string(), s.to_string()))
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

    fn search_with_query(&self, p: &SearchParams, raw_q: &str, auto_corrected_q: Option<String>) -> SearchResponse {
        let t0 = Instant::now();
        let q_norm = norm_lookalike(raw_q.trim());
        let tokens: Vec<&str> = q_norm.split_whitespace().filter(|t| !t.is_empty()).collect();
        let limit = p.limit.clamp(1, 200);
        let page = p.page.max(1);

        let filters: HashMap<String, String> = if p.filters.trim().is_empty() {
            HashMap::new()
        } else {
            serde_json::from_str(&p.filters).unwrap_or_default()
        };

        let ranges: HashMap<String, RangeFilter> = if p.ranges.trim().is_empty() {
            HashMap::new()
        } else {
            serde_json::from_str(&p.ranges).unwrap_or_default()
        };

        let used_pset = if !p.used_acc.trim().is_empty() {
            self.acc_usage.get(p.used_acc.trim())
        } else {
            None
        };

        // Pick smallest candidate slice
        let pool: Vec<usize> = if !p.used_acc.trim().is_empty() {
            if let Some(pset) = used_pset {
                self.items
                    .iter()
                    .enumerate()
                    .filter(|(_, it)| it.k.as_ref().map(|k| pset.contains(k)).unwrap_or(false))
                    .map(|(i, _)| i)
                    .collect()
            } else {
                Vec::new()
            }
        } else if !p.cat.is_empty() && p.cat != "all" {
            self.cat_slice(&p.cat).to_vec()
        } else if !p.brand.is_empty() {
            self.by_brand.get(&p.brand).cloned().unwrap_or_default()
        } else {
            (0..self.items.len()).collect()
        };

        let mut brand_facets: HashMap<&str, usize> = HashMap::new();
        let mut series_facets: HashMap<String, usize> = HashMap::new();
        let mut param_facets: HashMap<&'static str, HashMap<String, usize>> = HashMap::new();
        let facet_keys = params_for_cat(&p.cat);

        // Scored matches: (rank, idx)
        let mut hits: Vec<(u8, usize)> = Vec::new();
        for idx in pool {
            let it = &self.items[idx];
            if p.issues_only && !it.inf && it.f.is_empty() {
                continue;
            }
            if p.hide_gone {
                if let Some(st) = &it.st {
                    if st.to_lowercase().contains("снят") {
                        continue;
                    }
                }
            }
            if p.only_priced && it.p.is_none() {
                continue;
            }
            if p.pmin.is_some() || p.pmax.is_some() {
                let Some(pr) = it.p else { continue; };
                if let Some(lo) = p.pmin { if pr < lo { continue; } }
                if let Some(hi) = p.pmax { if pr > hi { continue; } }
            }

            // Text search
            let mut rank = 2u8;
            if !tokens.is_empty() {
                let hay = &self.haystack[idx];
                if !tokens.iter().all(|t| hay.contains(t)) {
                    continue;
                }
                let slc = &self.sku_lc[idx];
                if slc == &q_norm {
                    rank = 0;
                } else if slc.starts_with(&q_norm) || slc.contains(&q_norm) {
                    rank = 1;
                }
            }

            // Collect brand facets before brand filter
            *brand_facets.entry(it.b.as_str()).or_insert(0) += 1;
            if !p.brand.is_empty() && it.b != p.brand {
                continue;
            }

            // Collect series facets before series filter
            if let Some(ser) = it.attr_str("series") {
                *series_facets.entry(ser).or_insert(0) += 1;
            }
            if !p.series.is_empty() && it.attr_str("series").as_deref() != Some(p.series.as_str())
            {
                continue;
            }

            // Param exact filters
            let mut ok_params = true;
            for (fk, fv) in &filters {
                if fv.is_empty() {
                    continue;
                }
                if it.attr_str(fk).as_deref() != Some(fv.as_str()) {
                    ok_params = false;
                    break;
                }
            }
            if !ok_params {
                continue;
            }

            // Numeric range filters
            let mut ok_ranges = true;
            for (rk, rv) in &ranges {
                if rv.lo.is_none() && rv.hi.is_none() {
                    continue;
                }
                let Some(num) = it.attr_f64(rk) else {
                    ok_ranges = false;
                    break;
                };
                if let Some(lo) = rv.lo {
                    if num < lo {
                        ok_ranges = false;
                        break;
                    }
                }
                if let Some(hi) = rv.hi {
                    if num > hi {
                        ok_ranges = false;
                        break;
                    }
                }
            }
            if !ok_ranges {
                continue;
            }

            // Gather param facets from matching subset (cap work when viewing all 310k)
            if (!p.cat.is_empty() && p.cat != "all") || !p.brand.is_empty() || !tokens.is_empty() || hits.len() < 4000 {
                for &fk in facet_keys {
                    if let Some(v) = it.attr_str(fk) {
                        if !v.is_empty() {
                            *param_facets
                                .entry(fk)
                                .or_default()
                                .entry(v)
                                .or_insert(0) += 1;
                        }
                    }
                }
            }

            hits.push((rank, idx));
        }

        // Sorting
        match p.sort.as_str() {
            "price_asc" => hits.sort_by(|a, b| {
                let pa = self.items[a.1].p.unwrap_or(f64::MAX);
                let pb = self.items[b.1].p.unwrap_or(f64::MAX);
                pa.total_cmp(&pb)
            }),
            "price_desc" => hits.sort_by(|a, b| {
                let pa = self.items[a.1].p.unwrap_or(-1.0);
                let pb = self.items[b.1].p.unwrap_or(-1.0);
                pb.total_cmp(&pa)
            }),
            "cur_asc" => hits.sort_by(|a, b| {
                let ca = self.items[a.1].attr_f64("cur").unwrap_or(f64::MAX);
                let cb = self.items[b.1].attr_f64("cur").unwrap_or(f64::MAX);
                ca.total_cmp(&cb)
            }),
            "cur_desc" => hits.sort_by(|a, b| {
                let ca = self.items[a.1].attr_f64("cur").unwrap_or(-1.0);
                let cb = self.items[b.1].attr_f64("cur").unwrap_or(-1.0);
                cb.total_cmp(&ca)
            }),
            "sku" => hits.sort_by(|a, b| self.items[a.1].s.cmp(&self.items[b.1].s)),
            "name" => hits.sort_by(|a, b| self.items[a.1].n.cmp(&self.items[b.1].n)),
            _ => {
                if !tokens.is_empty() {
                    hits.sort_by_key(|(r, idx)| (*r, self.items[*idx].p.is_none(), *idx));
                }
            }
        }

        let total = hits.len();
        let pages = total.div_ceil(limit).max(1);
        let cur_page = page.min(pages);
        let start = (cur_page - 1) * limit;
        let end = (start + limit).min(total);
        let items: Vec<Item> = hits[start..end]
            .iter()
            .map(|(_, idx)| self.items[*idx].clone())
            .collect();

        let mut brands: Vec<FacetCount> = brand_facets
            .into_iter()
            .map(|(k, c)| FacetCount {
                value: k.to_string(),
                count: c,
            })
            .collect();
        brands.sort_by(|a, b| b.count.cmp(&a.count));

        let mut series: Vec<FacetCount> = series_facets
            .into_iter()
            .map(|(k, c)| FacetCount { value: k, count: c })
            .collect();
        series.sort_by(|a, b| b.count.cmp(&a.count));
        series.truncate(80);

        let mut params: Vec<ParamFacet> = Vec::new();
        for &fk in facet_keys {
            if let Some(map) = param_facets.remove(fk) {
                if map.len() < 2 && !filters.contains_key(fk) && !ranges.contains_key(fk) {
                    continue;
                }
                let mut vals: Vec<FacetCount> = map
                    .into_iter()
                    .map(|(k, c)| FacetCount { value: k, count: c })
                    .collect();
                vals.sort_by(|a, b| {
                    let na = a.value.replace(',', ".").parse::<f64>();
                    let nb = b.value.replace(',', ".").parse::<f64>();
                    match (na, nb) {
                        (Ok(x), Ok(y)) => x.total_cmp(&y),
                        _ => b.count.cmp(&a.count),
                    }
                });
                vals.truncate(120);
                params.push(ParamFacet {
                    key: fk.to_string(),
                    label: param_label(fk).to_string(),
                    values: vals,
                });
            }
        }

        // Accessory search hits when searching globally
        let mut acc_hits = Vec::new();
        if !tokens.is_empty() && (p.cat.is_empty() || p.cat == "all") && p.used_acc.trim().is_empty() {
            let mut ah: Vec<(u8, &str)> = Vec::new();
            for (ak, asku, ahay) in &self.acc_index {
                if !p.brand.is_empty() {
                    if let Some(acc) = self.acc.get(ak) {
                        if acc.b != p.brand {
                            continue;
                        }
                    }
                }
                if tokens.iter().all(|t| ahay.contains(t)) {
                    let r = if asku == &q_norm { 0 } else if asku.contains(&q_norm) { 1 } else { 2 };
                    ah.push((r, ak.as_str()));
                }
            }
            ah.sort_by_key(|(r, k)| (*r, *k));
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
        let &idx = self.by_bsku.get(&(brand.to_string(), sku.to_string()))?;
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
                                                prof_acc.entry(k.to_string()).or_insert_with(|| a.clone());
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
        let used_as_acc_key = if used_in_count > 0 { Some(self_key) } else { None };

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

        Some(ItemDetailResponse {
            brand_name: brand_name(&item.b).to_string(),
            cat_name: self
                .cat_names
                .get(&item.c)
                .cloned()
                .unwrap_or_else(|| item.c.clone()),
            price_src: bi.map(|b| b.price_src).unwrap_or("с НДС").to_string(),
            sku_dupes: *self
                .sku_dupes
                .get(&(item.b.clone(), item.s.clone()))
                .unwrap_or(&1),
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
                // Нечёткий поиск: сначала префикс/подстрока артикула, затем все токены в haystack
                let mut cands: Vec<usize> = Vec::new();
                if ql_norm.len() >= 3 {
                    for (idx, slc) in self.sku_lc.iter().enumerate() {
                        if slc.starts_with(&ql_norm) {
                            cands.push(idx);
                            if cands.len() >= 5 {
                                break;
                            }
                        }
                    }
                    if cands.len() < 5 {
                        let toks: Vec<&str> = ql_norm.split_whitespace().filter(|t| !t.is_empty()).collect();
                        if !toks.is_empty() {
                            for (idx, hay) in self.haystack.iter().enumerate() {
                                if !cands.contains(&idx) && toks.iter().all(|t| hay.contains(t)) {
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
                    let alternatives: Vec<Item> = cands.iter().map(|&i| self.items[i].clone()).collect();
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
