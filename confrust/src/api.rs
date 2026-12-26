use crate::analogs::{self, CompareVariantsReq, MigrateBomReq};
use crate::audit::{self, BomDiffReq, ProjectDashboardReq, SpecAuditReq};
use crate::catalog::Catalog;
use crate::companion;
use crate::docx::{build_gost_docx, build_passport_docx};
use crate::dxf::{build_avr_dxf, build_door_dxf, build_grounding_dxf, build_layout_dxf, build_sld_dxf, build_terminals_dxf};
use crate::meta::{
    brand_name, param_labels_json, resolve_official_url, ru_aggregators_json, ru_suppliers_json,
    trip_help_json, BRANDS, FAMILIES, RANGE_KEYS,
};
use crate::models::{BulkLookupRequest, ExportRow, ExportXlsxRequest, ProjectMeta, SearchParams};
use crate::storage::{SharedProject, WorkspaceStore};
use crate::tkp::{self, TkpRow};
use crate::wizards::{avr, board, cable_bus, cablesched, calcs, drive, grounding, heating, hvac, layout, led_eui, lighting, meter_cab, sec_net, selectivity, signals, sld, terminals, ups, wiring};
use crate::xlsx::{build_xlsx, parse_tabular_file};
use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

const INDEX_HTML: &str = include_str!("../web/index.html");
const APP_CSS: &str = include_str!("../web/app.css");
const APP_JS: &str = include_str!("../web/app.js");
const VIEWER3D_JS: &str = include_str!("../web/viewer3d.js");

#[derive(Clone)]
pub struct AppState {
    pub cat: Arc<Catalog>,
    pub ws: Arc<WorkspaceStore>,
}

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(|| async {
            ([(header::CACHE_CONTROL, "no-cache")], Html(INDEX_HTML))
        }))
        .route("/app.css", get(|| async {
            (
                [
                    (header::CONTENT_TYPE, "text/css; charset=utf-8"),
                    (header::CACHE_CONTROL, "no-cache"),
                ],
                APP_CSS,
            )
        }))
        .route("/app.js", get(|| async {
            (
                [
                    (header::CONTENT_TYPE, "application/javascript; charset=utf-8"),
                    (header::CACHE_CONTROL, "no-cache"),
                ],
                APP_JS,
            )
        }))
        .route("/viewer3d.js", get(|| async {
            (
                [
                    (header::CONTENT_TYPE, "application/javascript; charset=utf-8"),
                    (header::CACHE_CONTROL, "no-cache"),
                ],
                VIEWER3D_JS,
            )
        }))
        .route("/api/health", get(health))
        .route("/api/meta", get(meta))
        .route("/api/items", get(list_items))
        .route("/api/items/{brand}/{sku}", get(item_detail))
        .route("/api/items/{brand}/{sku}/analogs", get(item_analogs))
        .route("/api/analogs/guide", get(analogs_guide))
        .route("/api/bom/migrate", post(bom_migrate))
        .route("/api/bom/compare_variants", post(bom_compare_variants))
        .route("/api/bom/audit", post(bom_audit))
        .route("/api/bom/diff", post(bom_diff))
        .route("/api/bom/hints", post(bom_hints))
        .route("/api/project/dashboard", post(project_dashboard))
        .route("/api/lookup/bulk", post(bulk_lookup))
        .route("/api/lookup/file", post(bulk_lookup_file))
        .route("/api/wiz/signals", post(wiz_signals))
        .route("/api/wiz/owen_plc", post(wiz_owen_plc))
        .route("/api/wiz/drive", post(wiz_drive))
        .route("/api/wiz/board", post(wiz_board))
        .route("/api/wiz/cable", post(wiz_cable))
        .route("/api/wiz/busbar", post(wiz_busbar))
        .route("/api/wiz/eui", post(wiz_eui))
        .route("/api/wiz/sec", post(wiz_sec))
        .route("/api/wiz/net", post(wiz_net))
        .route("/api/wiz/meter", post(wiz_meter))
        .route("/api/wiz/cabinet", post(wiz_cabinet))
        .route("/api/wiz/terminals", post(wiz_terminals))
        .route("/api/wiz/layout", post(wiz_layout))
        .route("/api/wiz/sld", post(wiz_sld))
        .route("/api/wiz/cablesched", post(wiz_cablesched))
        .route("/api/wiz/avr", post(wiz_avr))
        .route("/api/wiz/selectivity", post(wiz_selectivity))
        .route("/api/wiz/wiring", post(wiz_wiring))
        .route("/api/wiz/lighting", post(wiz_lighting))
        .route("/api/wiz/grounding", post(wiz_grounding))
        .route("/api/wiz/heating", post(wiz_heating))
        .route("/api/wiz/ups", post(wiz_ups))
        .route("/api/wiz/hvac", post(wiz_hvac))
        .route("/api/wiz/calcs", post(wiz_calcs))
        .route("/api/export/xlsx", post(export_xlsx))
        .route("/api/export/docx", post(export_docx))
        .route("/api/export/dxf", post(export_dxf))
        .route("/api/export/cablesched_xlsx", post(export_cablesched_xlsx))
        .route("/api/export/wiring_xlsx", post(export_wiring_xlsx))
        .route("/api/export/passport_docx", post(export_passport_docx))
        .route("/api/export/bundle", post(export_bundle))
        .route("/api/workspace", get(ws_get))
        .route("/api/workspace/projects", post(ws_upsert_project))
        .route("/api/workspace/projects/{id}", delete(ws_delete_project))
        .route("/api/workspace/prices", post(ws_set_prices))
        .route("/api/tkp", get(tkp_list).post(tkp_create))
        .route("/api/tkp/{id}", get(tkp_get).delete(tkp_delete))
        .route("/api/tkp/{id}/meta", post(tkp_update_meta))
        .route("/api/tkp/{id}/items", post(tkp_mutate_items))
        .route("/api/tkp/{id}/comment", post(tkp_add_comment))
        .route("/api/tkp/{id}/export/xlsx", post(tkp_export_xlsx))
        .route("/api/tkp/{id}/export/docx", post(tkp_export_docx))
        .with_state(state)
}

async fn health(State(st): State<AppState>) -> Json<Value> {
    let cat = &st.cat;
    Json(json!({
        "status": "ok",
        "engine": "ConfRust",
        "version": env!("CARGO_PKG_VERSION"),
        "data_version": cat.version,
        "items": cat.items.len(),
        "priced": cat.priced_count,
        "brands": BRANDS.len(),
        "cats": cat.cats.len(),
        "load_ms": cat.load_ms,
    }))
}

async fn meta(State(st): State<AppState>) -> Json<Value> {
    let cat = &st.cat;
    let cats: Vec<Value> = cat
        .cats
        .iter()
        .map(|(id, name)| {
            json!({
                "id": id,
                "name": name,
                "count": cat.cat_counts.get(id).copied().unwrap_or(0),
            })
        })
        .collect();
    let brands: Vec<Value> = BRANDS
        .iter()
        .map(|b| {
            json!({
                "id": b.id,
                "name": b.name,
                "color": b.color,
                "price_src": b.price_src,
                "site": b.site,
                "phones": b.phones,
                "emails": b.emails,
                "count": cat.brand_counts.get(b.id).copied().unwrap_or(0),
            })
        })
        .collect();
    Json(json!({
        "engine": "ConfRust",
        "engine_version": env!("CARGO_PKG_VERSION"),
        "data_version": cat.version,
        "date": cat.date,
        "source": cat.source_path,
        "load_ms": cat.load_ms,
        "totals": {
            "items": cat.items.len(),
            "priced": cat.priced_count,
            "brands": BRANDS.len(),
            "cats": cat.cats.len(),
            "acc": cat.acc.len(),
            "prof": cat.prof.len(),
            "issues": cat.issues_count,
            "direct_urls": cat.direct_urls,
            "sku_urls": cat.sku_urls,
            "total_with_url": cat.total_with_url,
        },
        "url_coverage": &cat.url_stats,
        "brands": brands,
        "families": FAMILIES,
        "cats": cats,
        "param_labels": param_labels_json(),
        "range_keys": RANGE_KEYS,
        "trip_help": trip_help_json(),
        "ru_suppliers": ru_suppliers_json(),
        "ru_aggregators": ru_aggregators_json(),
    }))
}

async fn list_items(
    State(st): State<AppState>,
    Query(params): Query<SearchParams>,
) -> Json<crate::models::SearchResponse> {
    Json(st.cat.search(&params))
}

async fn item_detail(
    State(st): State<AppState>,
    Path((brand, sku)): Path<(String, String)>,
) -> Response {
    match st.cat.item_detail(&brand, &sku) {
        Some(detail) => Json(detail).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(json!({"error": "Позиция не найдена"})),
        )
            .into_response(),
    }
}

#[derive(Debug, Deserialize)]
struct AnalogQuery {
    #[serde(default)]
    target_brand: String,
    #[serde(default = "d_limit8")]
    limit: usize,
}
fn d_limit8() -> usize {
    8
}

async fn item_analogs(
    State(st): State<AppState>,
    Path((brand, sku)): Path<(String, String)>,
    Query(q): Query<AnalogQuery>,
) -> Json<Value> {
    let t0 = Instant::now();
    let tb = if q.target_brand.trim().is_empty() {
        None
    } else {
        Some(q.target_brand.trim())
    };
    let hits = analogs::find_item_analogs(&st.cat, &brand, &sku, tb, q.limit.clamp(1, 20));
    Json(json!({ "analogs": hits, "took_us": t0.elapsed().as_micros() }))
}

async fn analogs_guide() -> Json<Value> {
    Json(json!({ "guide": analogs::western_guide_json() }))
}

async fn bom_migrate(State(st): State<AppState>, Json(req): Json<MigrateBomReq>) -> Json<Value> {
    let t0 = Instant::now();
    timed(t0, analogs::migrate_bom(&st.cat, &req))
}

async fn bom_audit(State(st): State<AppState>, Json(req): Json<SpecAuditReq>) -> Json<Value> {
    let t0 = Instant::now();
    timed(t0, audit::audit_spec(&st.cat, &req))
}

#[derive(Debug, Deserialize)]
struct HintsReq {
    #[serde(default)]
    rows: Vec<ExportRow>,
}

async fn bom_hints(State(st): State<AppState>, Json(req): Json<HintsReq>) -> Json<Value> {
    let t0 = Instant::now();
    let hints = companion::analyze_spec_hints(&st.cat, &req.rows);
    Json(json!({ "hints": hints, "took_us": t0.elapsed().as_micros() }))
}

async fn bulk_lookup(
    State(st): State<AppState>,
    Json(req): Json<BulkLookupRequest>,
) -> Json<crate::models::BulkLookupResponse> {
    Json(st.cat.bulk_lookup(&req.text))
}

#[derive(Debug, Deserialize)]
struct LookupFileReq {
    #[serde(default)]
    filename: String,
    b64: String,
}

async fn bulk_lookup_file(State(st): State<AppState>, Json(req): Json<LookupFileReq>) -> Response {
    let bytes = match B64.decode(req.b64.trim().as_bytes()) {
        Ok(b) => b,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({"error": format!("Некорректный base64 файла: {e}")})),
            )
                .into_response()
        }
    };
    let text = match parse_tabular_file(&req.filename, &bytes) {
        Ok(t) => t,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({"error": e})),
            )
                .into_response()
        }
    };
    let lookup = st.cat.bulk_lookup(&text);
    Json(json!({ "text": text, "lookup": lookup })).into_response()
}

fn timed<T: serde::Serialize>(t0: Instant, payload: T) -> Json<Value> {
    let mut v = serde_json::to_value(payload).unwrap_or(Value::Null);
    if let Some(obj) = v.as_object_mut() {
        obj.insert("took_us".into(), json!(t0.elapsed().as_micros()));
    }
    Json(v)
}

async fn wiz_signals(State(st): State<AppState>, Json(req): Json<signals::SignalsReq>) -> Json<Value> {
    let t0 = Instant::now();
    timed(t0, signals::calc_signals(&st.cat, &req))
}
async fn wiz_owen_plc(State(st): State<AppState>, Json(req): Json<signals::OwenPlcReq>) -> Json<Value> {
    let t0 = Instant::now();
    Json(json!({"kits": signals::calc_owen_plc(&st.cat, &req), "took_us": t0.elapsed().as_micros()}))
}
async fn wiz_drive(State(st): State<AppState>, Json(req): Json<drive::DriveReq>) -> Json<Value> {
    let t0 = Instant::now();
    timed(t0, drive::calc_drive(&st.cat, &req))
}
async fn wiz_board(State(st): State<AppState>, Json(req): Json<board::BoardReq>) -> Json<Value> {
    let t0 = Instant::now();
    timed(t0, board::calc_board(&st.cat, &req))
}
async fn wiz_cable(State(st): State<AppState>, Json(req): Json<cable_bus::CableReq>) -> Json<Value> {
    let t0 = Instant::now();
    timed(t0, cable_bus::calc_cable(&st.cat, &req))
}
async fn wiz_busbar(State(st): State<AppState>, Json(req): Json<cable_bus::BusbarReq>) -> Json<Value> {
    let t0 = Instant::now();
    timed(t0, cable_bus::calc_busbar(&st.cat, &req))
}
async fn wiz_eui(State(st): State<AppState>, Json(req): Json<led_eui::EuiReq>) -> Json<Value> {
    let t0 = Instant::now();
    timed(t0, led_eui::calc_eui(&st.cat, &req))
}
async fn wiz_sec(State(st): State<AppState>, Json(req): Json<sec_net::SecReq>) -> Json<Value> {
    let t0 = Instant::now();
    timed(t0, sec_net::calc_sec(&st.cat, &req))
}
async fn wiz_net(State(st): State<AppState>, Json(req): Json<sec_net::NetReq>) -> Json<Value> {
    let t0 = Instant::now();
    Json(json!({"kits": sec_net::calc_net(&st.cat, &req), "took_us": t0.elapsed().as_micros()}))
}
async fn wiz_meter(State(st): State<AppState>, Json(req): Json<meter_cab::MeterReq>) -> Json<Value> {
    let t0 = Instant::now();
    Json(json!({"kits": meter_cab::calc_meter(&st.cat, &req), "took_us": t0.elapsed().as_micros()}))
}
async fn wiz_cabinet(State(st): State<AppState>, Json(req): Json<meter_cab::CabinetReq>) -> Json<Value> {
    let t0 = Instant::now();
    timed(t0, meter_cab::calc_cabinet(&st.cat, &req))
}
async fn wiz_terminals(State(st): State<AppState>, Json(req): Json<terminals::TerminalsReq>) -> Json<Value> {
    let t0 = Instant::now();
    timed(t0, terminals::calc_terminals(&st.cat, &req))
}
async fn wiz_layout(State(st): State<AppState>, Json(req): Json<layout::LayoutReq>) -> Json<Value> {
    let t0 = Instant::now();
    timed(t0, layout::calc_layout(&st.cat, &req))
}
async fn wiz_calcs(Json(req): Json<calcs::CalcsReq>) -> Json<Value> {
    let t0 = Instant::now();
    timed(t0, calcs::calc_engineering(&req))
}

async fn export_xlsx(Json(req): Json<ExportXlsxRequest>) -> Response {
    match build_xlsx(&req) {
        Ok(bytes) => (
            StatusCode::OK,
            [
                (
                    header::CONTENT_TYPE,
                    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
                ),
                (
                    header::CONTENT_DISPOSITION,
                    "attachment; filename=\"confrust_spec.xlsx\"",
                ),
            ],
            bytes,
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e})),
        )
            .into_response(),
    }
}

async fn export_docx(Json(req): Json<ExportXlsxRequest>) -> Response {
    match build_gost_docx(&req) {
        Ok(bytes) => (
            StatusCode::OK,
            [
                (
                    header::CONTENT_TYPE,
                    "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
                ),
                (
                    header::CONTENT_DISPOSITION,
                    "attachment; filename=\"confrust_gost_spec.docx\"",
                ),
            ],
            bytes,
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e})),
        )
            .into_response(),
    }
}

async fn ws_get(State(st): State<AppState>) -> Json<Value> {
    let snap = st.ws.snapshot();
    Json(json!({
        "shared_projects": snap.shared_projects,
        "shared_prices_count": snap.shared_prices.len(),
        "shared_prices": snap.shared_prices,
    }))
}

async fn ws_upsert_project(State(st): State<AppState>, Json(proj): Json<SharedProject>) -> Json<Value> {
    let saved = st.ws.upsert_project(proj);
    Json(json!({ "project": saved }))
}

async fn ws_delete_project(State(st): State<AppState>, Path(id): Path<String>) -> Json<Value> {
    let removed = st.ws.delete_project(&id);
    Json(json!({ "removed": removed }))
}

#[derive(Debug, Deserialize)]
struct WsPricesReq {
    prices: HashMap<String, f64>,
    #[serde(default)]
    replace: bool,
}

async fn ws_set_prices(State(st): State<AppState>, Json(req): Json<WsPricesReq>) -> Json<Value> {
    let count = st.ws.set_prices(req.prices, req.replace);
    Json(json!({ "count": count }))
}

/* ---------- Collaborative Process-Driven TKP ---------- */
async fn tkp_list(State(st): State<AppState>) -> Json<Value> {
    let (projects, revision) = st.ws.list_tkp();
    let summaries: Vec<Value> = projects
        .into_iter()
        .map(|p| {
            let total_rows: usize = p.sections.iter().map(|s| s.rows.len()).sum();
            let done_sec = p.sections.iter().filter(|s| s.status == "done").count();
            json!({
                "id": p.id,
                "name": p.name,
                "process_type": p.process_type,
                "stage": p.stage,
                "customer": p.customer,
                "object": p.object,
                "author": p.author,
                "revision": p.revision,
                "updated_at": p.updated_at,
                "sections_count": p.sections.len(),
                "done_sections": done_sec,
                "total_rows": total_rows,
            })
        })
        .collect();
    Json(json!({
        "templates": tkp::tkp_templates_json(),
        "projects": summaries,
        "revision": revision,
    }))
}

#[derive(Debug, Deserialize)]
struct TkpCreateReq {
    #[serde(default)]
    name: String,
    #[serde(default = "d_pump_tpl")]
    process_type: String,
    #[serde(default)]
    customer: String,
    #[serde(default)]
    object: String,
    #[serde(default)]
    author: String,
    #[serde(default = "d_works20")]
    works_pct: f64,
    #[serde(default = "d_one_f")]
    mult: f64,
    #[serde(default)]
    seed_rows: Vec<ExportRow>,
}
fn d_pump_tpl() -> String { "pump_avr".into() }
fn d_works20() -> f64 { 20.0 }
fn d_one_f() -> f64 { 1.0 }

async fn tkp_create(State(st): State<AppState>, Json(req): Json<TkpCreateReq>) -> Json<Value> {
    let p = tkp::create_project(
        req.name,
        req.process_type,
        req.customer,
        req.object,
        req.author.clone(),
        req.works_pct,
        req.mult,
        req.seed_rows,
    );
    let saved = st.ws.create_tkp(p);
    let online = st.ws.heartbeat(&saved.id, &req.author, "Автор");
    Json(serde_json::to_value(tkp::build_detail(&st.cat, saved, online)).unwrap_or(Value::Null))
}

#[derive(Debug, Deserialize)]
struct TkpGetQuery {
    #[serde(default)]
    user: String,
    #[serde(default)]
    role: String,
}

async fn tkp_get(
    State(st): State<AppState>,
    Path(id): Path<String>,
    Query(q): Query<TkpGetQuery>,
) -> Response {
    let Some(proj) = st.ws.get_tkp(&id) else {
        return (StatusCode::NOT_FOUND, Json(json!({"error": "ТКП не найдено"}))).into_response();
    };
    let online = st.ws.heartbeat(&id, &q.user, &q.role);
    Json(tkp::build_detail(&st.cat, proj, online)).into_response()
}

async fn tkp_delete(State(st): State<AppState>, Path(id): Path<String>) -> Json<Value> {
    Json(json!({ "removed": st.ws.delete_tkp(&id) }))
}

#[derive(Debug, Deserialize)]
struct TkpMetaReq {
    name: Option<String>,
    customer: Option<String>,
    object: Option<String>,
    stage: Option<String>,
    mult: Option<f64>,
    works_pct: Option<f64>,
    sec_id: Option<String>,
    sec_status: Option<String>,
    sec_assignee: Option<String>,
    add_sec_title: Option<String>,
    add_sec_role: Option<String>,
    add_sec_hint: Option<String>,
    #[serde(default)]
    user: String,
    #[serde(default)]
    role: String,
}

async fn tkp_update_meta(
    State(st): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<TkpMetaReq>,
) -> Response {
    let add_sec = req
        .add_sec_title
        .filter(|t| !t.trim().is_empty())
        .map(|t| (t, req.add_sec_role.unwrap_or_else(|| "Электрика НКУ".into()), req.add_sec_hint.unwrap_or_default()));
    let Some(proj) = st.ws.update_tkp_meta(
        &id, req.name, req.customer, req.object, req.stage, req.mult, req.works_pct,
        req.sec_id, req.sec_status, req.sec_assignee, add_sec,
    ) else {
        return (StatusCode::NOT_FOUND, Json(json!({"error": "ТКП не найдено"}))).into_response();
    };
    let online = st.ws.heartbeat(&id, &req.user, &req.role);
    Json(tkp::build_detail(&st.cat, proj, online)).into_response()
}

#[derive(Debug, Deserialize)]
struct TkpItemsReq {
    sec_id: String,
    #[serde(default = "d_add")]
    action: String,
    #[serde(default)]
    rows: Vec<ExportRow>,
    sku: Option<String>,
    qty: Option<f64>,
    #[serde(default)]
    user: String,
    #[serde(default)]
    role: String,
}
fn d_add() -> String { "add".into() }

async fn tkp_mutate_items(
    State(st): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<TkpItemsReq>,
) -> Response {
    let tkp_rows: Vec<TkpRow> = req
        .rows
        .into_iter()
        .map(|r| TkpRow::from_export(r, &req.user))
        .collect();
    let Some(proj) = st.ws.mutate_tkp_items(&id, &req.sec_id, &req.action, tkp_rows, req.sku.as_deref(), req.qty) else {
        return (StatusCode::NOT_FOUND, Json(json!({"error": "ТКП или узел не найден"}))).into_response();
    };
    let online = st.ws.heartbeat(&id, &req.user, &req.role);
    Json(tkp::build_detail(&st.cat, proj, online)).into_response()
}

#[derive(Debug, Deserialize)]
struct TkpCommentReq {
    #[serde(default)]
    user: String,
    #[serde(default)]
    section_title: String,
    text: String,
}

async fn tkp_add_comment(
    State(st): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<TkpCommentReq>,
) -> Response {
    let Some(proj) = st.ws.add_tkp_comment(&id, req.user.clone(), req.section_title, req.text) else {
        return (StatusCode::NOT_FOUND, Json(json!({"error": "ТКП не найдено"}))).into_response();
    };
    let online = st.ws.heartbeat(&id, &req.user, "");
    Json(tkp::build_detail(&st.cat, proj, online)).into_response()
}

async fn wiz_sld(State(st): State<AppState>, Json(req): Json<sld::SldReq>) -> Json<Value> {
    let t0 = Instant::now();
    let mut v = serde_json::to_value(sld::calc_sld(&st.cat, &req)).unwrap_or(Value::Null);
    if let Some(obj) = v.as_object_mut() {
        obj.insert("took_us".into(), json!(t0.elapsed().as_micros() as u64));
    }
    Json(v)
}

#[derive(Debug, Deserialize)]
struct ExportDxfReq {
    #[serde(default = "d_dxf_mode")]
    mode: String, // "layout" | "door" | "sld" | "terminals" | "avr" | "grounding"
    #[serde(default)]
    meta: ProjectMeta,
    layout: Option<layout::LayoutReq>,
    sld: Option<sld::SldReq>,
    terminals: Option<terminals::TerminalsReq>,
    avr: Option<avr::AvrReq>,
    grounding: Option<grounding::GroundingReq>,
}
fn d_dxf_mode() -> String { "layout".into() }

async fn export_dxf(State(st): State<AppState>, Json(req): Json<ExportDxfReq>) -> Response {
    let (fname, dxf_text) = match req.mode.as_str() {
        "sld" => {
            let sr = req.sld.unwrap_or_else(|| serde_json::from_value(json!({})).unwrap());
            ("confrust_sld_gost.dxf", build_sld_dxf(&st.cat, &sr, &req.meta))
        }
        "terminals" => {
            let tr = req.terminals.unwrap_or_else(|| serde_json::from_value(json!({})).unwrap());
            ("confrust_terminals_din.dxf", build_terminals_dxf(&st.cat, &tr, &req.meta))
        }
        "door" => {
            let lr = req.layout.unwrap_or_else(|| serde_json::from_value(json!({})).unwrap());
            ("confrust_door_facade.dxf", build_door_dxf(&st.cat, &lr, &req.meta))
        }
        "avr" => {
            let ar = req.avr.unwrap_or_else(|| serde_json::from_value(json!({})).unwrap());
            ("confrust_avr_gost.dxf", build_avr_dxf(&st.cat, &ar, &req.meta))
        }
        "grounding" => {
            let gr = req.grounding.unwrap_or_else(|| serde_json::from_value(json!({})).unwrap());
            ("confrust_grounding_gost.dxf", build_grounding_dxf(&st.cat, &gr, &req.meta))
        }
        _ => {
            let lr = req.layout.unwrap_or_else(|| serde_json::from_value(json!({})).unwrap());
            ("confrust_panel_layout.dxf", build_layout_dxf(&st.cat, &lr, &req.meta))
        }
    };
    (
        [
            (header::CONTENT_TYPE, "application/dxf; charset=utf-8".to_string()),
            (header::CONTENT_DISPOSITION, format!("attachment; filename=\"{fname}\"")),
        ],
        dxf_text,
    )
        .into_response()
}

fn tkp_to_export_req(cat: &Catalog, proj: &tkp::TkpProject, include_works: bool) -> ExportXlsxRequest {
    let det = tkp::build_detail(cat, proj.clone(), vec![]);
    let mut rows: Vec<ExportRow> = Vec::new();
    for sec in &det.project.sections {
        for r in &sec.rows {
            rows.push(ExportRow {
                b: r.b.clone(),
                s: r.s.clone(),
                n: r.n.clone(),
                role: if r.role.trim().is_empty() {
                    sec.title.clone()
                } else {
                    format!("{} · {}", sec.title, r.role)
                },
                q: r.q,
                p: r.p,
                u: r.u.clone(),
            });
        }
    }
    if include_works && det.financials.works_sum > 0.01 {
        let base_w = if det.project.mult > 0.0 {
            (det.financials.works_sum / det.project.mult * 100.0).round() / 100.0
        } else {
            det.financials.works_sum
        };
        rows.push(ExportRow {
            b: "p".into(),
            s: "ПНР-СМР".into(),
            n: format!("Сборка НКУ, монтаж и пусконаладка ({:.0}% от оборудования)", det.project.works_pct),
            role: "Работы и ПНР".into(),
            q: 1.0,
            p: Some(base_w),
            u: String::new(),
        });
    }
    ExportXlsxRequest {
        title: det.project.name.clone(),
        mult: det.project.mult,
        rows,
        meta: ProjectMeta {
            project: det.project.name,
            object: det.project.object,
            customer: det.project.customer,
            author: det.project.author,
        },
    }
}

async fn tkp_export_xlsx(State(st): State<AppState>, Path(id): Path<String>) -> Response {
    let Some(proj) = st.ws.get_tkp(&id) else {
        return (StatusCode::NOT_FOUND, Json(json!({"error": "ТКП не найдено"}))).into_response();
    };
    let req = tkp_to_export_req(&st.cat, &proj, true);
    match build_xlsx(&req) {
        Ok(bytes) => (
            [
                (header::CONTENT_TYPE, "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet".to_string()),
                (header::CONTENT_DISPOSITION, "attachment; filename=\"tkp_confrust.xlsx\"".to_string()),
            ],
            bytes,
        )
            .into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e}))).into_response(),
    }
}

async fn tkp_export_docx(State(st): State<AppState>, Path(id): Path<String>) -> Response {
    let Some(proj) = st.ws.get_tkp(&id) else {
        return (StatusCode::NOT_FOUND, Json(json!({"error": "ТКП не найдено"}))).into_response();
    };
    let req = tkp_to_export_req(&st.cat, &proj, false);
    match build_gost_docx(&req) {
        Ok(bytes) => (
            [
                (header::CONTENT_TYPE, "application/vnd.openxmlformats-officedocument.wordprocessingml.document".to_string()),
                (header::CONTENT_DISPOSITION, "attachment; filename=\"tkp_gost_21_1101.docx\"".to_string()),
            ],
            bytes,
        )
            .into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e}))).into_response(),
    }
}

async fn bom_compare_variants(State(st): State<AppState>, Json(req): Json<CompareVariantsReq>) -> Json<Value> {
    let t0 = Instant::now();
    let mut v = serde_json::to_value(analogs::compare_bom_variants(&st.cat, &req)).unwrap_or(Value::Null);
    if let Some(obj) = v.as_object_mut() {
        obj.insert("took_us".into(), json!(t0.elapsed().as_micros() as u64));
    }
    Json(v)
}

async fn wiz_cablesched(State(st): State<AppState>, Json(req): Json<cablesched::CableSchedReq>) -> Json<Value> {
    let t0 = Instant::now();
    let mut v = serde_json::to_value(cablesched::calc_cablesched(&st.cat, &req)).unwrap_or(Value::Null);
    if let Some(obj) = v.as_object_mut() {
        obj.insert("took_us".into(), json!(t0.elapsed().as_micros() as u64));
    }
    Json(v)
}

async fn wiz_avr(State(st): State<AppState>, Json(req): Json<avr::AvrReq>) -> Json<Value> {
    let t0 = Instant::now();
    let mut v = serde_json::to_value(avr::calc_avr(&st.cat, &req)).unwrap_or(Value::Null);
    if let Some(obj) = v.as_object_mut() {
        obj.insert("took_us".into(), json!(t0.elapsed().as_micros() as u64));
    }
    Json(v)
}

async fn wiz_selectivity(State(st): State<AppState>, Json(req): Json<selectivity::SelReq>) -> Json<Value> {
    let t0 = Instant::now();
    let mut v = serde_json::to_value(selectivity::calc_selectivity(&st.cat, &req)).unwrap_or(Value::Null);
    if let Some(obj) = v.as_object_mut() {
        obj.insert("took_us".into(), json!(t0.elapsed().as_micros() as u64));
    }
    Json(v)
}

async fn wiz_wiring(State(st): State<AppState>, Json(req): Json<wiring::WiringReq>) -> Json<Value> {
    let t0 = Instant::now();
    let mut v = serde_json::to_value(wiring::calc_wiring(&st.cat, &req)).unwrap_or(Value::Null);
    if let Some(obj) = v.as_object_mut() {
        obj.insert("took_us".into(), json!(t0.elapsed().as_micros() as u64));
    }
    Json(v)
}

async fn wiz_lighting(State(st): State<AppState>, Json(req): Json<lighting::LightReq>) -> Json<Value> {
    let t0 = Instant::now();
    let mut v = serde_json::to_value(lighting::calc_lighting(&st.cat, &req)).unwrap_or(Value::Null);
    if let Some(obj) = v.as_object_mut() {
        obj.insert("took_us".into(), json!(t0.elapsed().as_micros() as u64));
    }
    Json(v)
}

async fn wiz_grounding(State(st): State<AppState>, Json(req): Json<grounding::GroundingReq>) -> Json<Value> {
    let t0 = Instant::now();
    let mut v = serde_json::to_value(grounding::calc_grounding(&st.cat, &req)).unwrap_or(Value::Null);
    if let Some(obj) = v.as_object_mut() {
        obj.insert("took_us".into(), json!(t0.elapsed().as_micros() as u64));
    }
    Json(v)
}

async fn wiz_heating(State(st): State<AppState>, Json(req): Json<heating::HeatingReq>) -> Json<Value> {
    let t0 = Instant::now();
    let mut v = serde_json::to_value(heating::calc_heating(&st.cat, &req)).unwrap_or(Value::Null);
    if let Some(obj) = v.as_object_mut() {
        obj.insert("took_us".into(), json!(t0.elapsed().as_micros() as u64));
    }
    Json(v)
}

async fn wiz_ups(State(st): State<AppState>, Json(req): Json<ups::UpsReq>) -> Json<Value> {
    let t0 = Instant::now();
    timed(t0, ups::calc_ups(&st.cat, &req))
}

async fn wiz_hvac(State(st): State<AppState>, Json(req): Json<hvac::HvacReq>) -> Json<Value> {
    let t0 = Instant::now();
    timed(t0, hvac::calc_hvac(&st.cat, &req))
}

async fn bom_diff(State(st): State<AppState>, Json(req): Json<BomDiffReq>) -> Json<Value> {
    let t0 = Instant::now();
    let mut v = serde_json::to_value(audit::diff_bom(&st.cat, &req)).unwrap_or(Value::Null);
    if let Some(obj) = v.as_object_mut() {
        obj.insert("took_us".into(), json!(t0.elapsed().as_micros() as u64));
    }
    Json(v)
}

async fn project_dashboard(State(st): State<AppState>, Json(req): Json<ProjectDashboardReq>) -> Json<Value> {
    let t0 = Instant::now();
    let mut v = serde_json::to_value(audit::project_dashboard(&st.cat, &req)).unwrap_or(Value::Null);
    if let Some(obj) = v.as_object_mut() {
        if let Some(arr) = obj.get_mut("bundle_files").and_then(Value::as_array_mut) {
            let has_11 = arr
                .iter()
                .any(|e| e.get(0).and_then(Value::as_str) == Some("11_Svodka_Ssylok_Postavshchikam.csv"));
            if !has_11 {
                arr.push(json!([
                    "11_Svodka_Ssylok_Postavshchikam.csv",
                    "Сводка прямых ссылок поставщикам (Excel CSV UTF-8)"
                ]));
            }
        }
        obj.insert("took_us".into(), json!(t0.elapsed().as_micros() as u64));
    }
    Json(v)
}

#[derive(Debug, Deserialize)]
struct WiringExportReq {
    #[serde(flatten)]
    pub wiring: wiring::WiringReq,
    #[serde(default)]
    pub meta: ProjectMeta,
}

async fn export_wiring_xlsx(State(st): State<AppState>, Json(req): Json<WiringExportReq>) -> Response {
    let resp = wiring::calc_wiring(&st.cat, &req.wiring);
    match wiring::build_wiring_xlsx(&resp, &req.meta) {
        Ok(bytes) => (
            [
                (header::CONTENT_TYPE, "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet".to_string()),
                (header::CONTENT_DISPOSITION, "attachment; filename=\"confrust_wiring_e4.xlsx\"".to_string()),
            ],
            bytes,
        )
            .into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e}))).into_response(),
    }
}

async fn export_passport_docx(State(st): State<AppState>, Json(req): Json<WiringExportReq>) -> Response {
    let resp = wiring::calc_wiring(&st.cat, &req.wiring);
    match build_passport_docx(&resp, &req.meta, req.wiring.rows.len()) {
        Ok(bytes) => (
            [
                (header::CONTENT_TYPE, "application/vnd.openxmlformats-officedocument.wordprocessingml.document".to_string()),
                (header::CONTENT_DISPOSITION, "attachment; filename=\"confrust_passport_psi.docx\"".to_string()),
            ],
            bytes,
        )
            .into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e}))).into_response(),
    }
}

#[derive(Debug, Deserialize)]
struct CableSchedXlsxReq {
    #[serde(flatten)]
    pub sched: cablesched::CableSchedReq,
    #[serde(default)]
    pub meta: ProjectMeta,
}

async fn export_cablesched_xlsx(State(st): State<AppState>, Json(req): Json<CableSchedXlsxReq>) -> Response {
    let resp = cablesched::calc_cablesched(&st.cat, &req.sched);
    match cablesched::build_cablesched_xlsx(&resp, &req.meta) {
        Ok(bytes) => (
            [
                (header::CONTENT_TYPE, "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet".to_string()),
                (header::CONTENT_DISPOSITION, "attachment; filename=\"confrust_cable_schedule.xlsx\"".to_string()),
            ],
            bytes,
        )
            .into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e}))).into_response(),
    }
}

fn csv_escape_cell(s: &str) -> String {
    if s.contains(';') || s.contains('"') || s.contains('\n') || s.contains('\r') {
        let mut out = String::with_capacity(s.len() + 4);
        out.push('"');
        for ch in s.chars() {
            if ch == '"' {
                out.push('"');
            }
            out.push(ch);
        }
        out.push('"');
        out
    } else {
        s.to_string()
    }
}

fn fmt_ru_qty(q: f64) -> String {
    let clean = if q.is_finite() && q >= 0.0 { q } else { 0.0 };
    if (clean - clean.round()).abs() < 1e-6 {
        format!("{:.0}", clean.round())
    } else {
        format!("{:.2}", clean).replace('.', ",")
    }
}

fn fmt_ru_rub(v: f64) -> String {
    format!("{:.2}", v).replace('.', ",")
}

/// Формирует 11-й файл комплекта: сводку поставщикам `11_Svodka_Ssylok_Postavshchikam.csv`
/// (UTF-8 BOM, разделитель `;` для русского Excel) со 100% разрешёнными официальными `https://` SKU-ссылками.
pub fn build_supplier_links_csv(cat: &Catalog, req: &ExportXlsxRequest) -> Vec<u8> {
    let mult = if req.mult.is_finite() && req.mult > 0.0 { req.mult } else { 1.0 };
    let mut csv = String::with_capacity(req.rows.len() * 180 + 160);
    // UTF-8 BOM для корректного открытия кириллицы в русском Excel без мастера импорта
    csv.push('\u{FEFF}');
    csv.push_str("№;Раздел;Бренд;Артикул;Наименование;Кол-во;Цена ₽;Сумма ₽;Тип ссылки;Прямая ссылка на сайт\r\n");

    for (idx, r) in req.rows.iter().enumerate() {
        let db_it = cat.find_bs(&r.b, &r.s);
        let bname = brand_name(&r.b);
        let section = {
            let t = r.role.trim();
            if t.is_empty() { "Основное оборудование" } else { t }
        };
        let unit_p = r.p.or_else(|| db_it.and_then(|x| x.p)).map(|p| p * mult);
        let price_s = unit_p.map(fmt_ru_rub).unwrap_or_default();
        let sum_s = unit_p.map(|p| fmt_ru_rub(p * r.q)).unwrap_or_default();

        let raw_u = db_it
            .and_then(|x| x.u.as_deref())
            .map(str::trim)
            .filter(|u| !u.is_empty())
            .or_else(|| {
                let t = r.u.trim();
                if t.is_empty() { None } else { Some(t) }
            });
        let (url, uk) = resolve_official_url(&r.b, &r.s, raw_u);
        let uk_label = if uk == "direct" {
            "Прямая карточка"
        } else {
            "Поиск SKU на сайте"
        };

        csv.push_str(&format!(
            "{};{};{};{};{};{};{};{};{};{}\r\n",
            idx + 1,
            csv_escape_cell(section),
            csv_escape_cell(bname),
            csv_escape_cell(&r.s),
            csv_escape_cell(&r.n),
            fmt_ru_qty(r.q),
            price_s,
            sum_s,
            uk_label,
            csv_escape_cell(&url),
        ));
    }

    csv.into_bytes()
}

/// Пакетный экспорт полного комплекта проектной документации в 1 ZIP-архив (11 файлов).
pub fn build_project_bundle_zip(cat: &Catalog, req: &ExportXlsxRequest) -> Result<Vec<u8>, String> {
    use std::io::{Cursor, Write};
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    let xlsx_bytes = build_xlsx(req)?;
    let docx_bytes = build_gost_docx(req)?;

    let layout_req = layout::LayoutReq {
        rows: req.rows.clone(),
        cab_h: 800.0,
        cab_w: 600.0,
        cab_d: 250.0,
        auto_size: true,
        ip: "IP54".into(),
        spare_pct: 25,
        add_ducts: true,
        add_terminals: true,
    };
    let dxf_panel = build_layout_dxf(cat, &layout_req, &req.meta);
    let dxf_door = build_door_dxf(cat, &layout_req, &req.meta);

    let title = if req.meta.project.trim().is_empty() { req.title.clone() } else { req.meta.project.clone() };
    let sld_req = sld::SldReq {
        rows: req.rows.clone(),
        title: title.clone(),
        supply: "3P400".into(),
        earthing: "TN-S".into(),
        ks: 0.75,
        cos_phi: 0.90,
    };
    let dxf_sld = build_sld_dxf(cat, &sld_req, &req.meta);

    let cs_resp = cablesched::calc_cablesched(
        cat,
        &cablesched::CableSchedReq {
            rows: req.rows.clone(),
            title: title.clone(),
            supply: "3P400".into(),
            fire: "ls".into(),
            mat: "cu".into(),
            default_len_m: 25.0,
            reserve_pct: 10,
            lengths: HashMap::new(),
        },
    );
    let cs_xlsx = cablesched::build_cablesched_xlsx(&cs_resp, &req.meta)?;

    let w_resp = wiring::calc_wiring(
        cat,
        &wiring::WiringReq {
            rows: req.rows.clone(),
            title: title.clone(),
            supply: "3P400".into(),
            ip: "IP54".into(),
            ctrl_v: "24DC".into(),
        },
    );
    let w_xlsx = wiring::build_wiring_xlsx(&w_resp, &req.meta)?;
    let psi_docx = build_passport_docx(&w_resp, &req.meta, req.rows.len())?;
    let gnd_req: grounding::GroundingReq = serde_json::from_value(json!({})).unwrap();
    let dxf_gnd = build_grounding_dxf(cat, &gnd_req, &req.meta);

    let aud = audit::audit_spec(cat, &SpecAuditReq { rows: req.rows.clone(), mult: req.mult });
    let hints = companion::analyze_spec_hints(cat, &req.rows);
    let mut note = String::new();
    note.push_str(&format!("КОМПЛЕКТ ПРОЕКТНОЙ ДОКУМЕНТАЦИИ — ConfRust v{}\n", env!("CARGO_PKG_VERSION")));
    note.push_str(&format!("Проект: {}\nОбъект: {}\nЗаказчик: {}\nРазработал: {}\n\n", req.meta.project, req.meta.object, req.meta.customer, req.meta.author));
    note.push_str(&format!("1. ЭКОНОМИКА И НАПОЛНЕНИЕ\n- Позиций с ценой: {} / без цены: {}\n- Итого с НДС (коэф. {}): {:.2} руб.\n- Расчётных модулей DIN: {} мод.\n- Оценка тепловыделения: {:.1} Вт\n\n", aud.priced_rows, aud.unpriced_rows, req.mult, aud.total_sum, aud.est_din_mods, aud.est_heat_w));
    note.push_str("2. СТРУКТУРА ПО БРЕНДАМ\n");
    for bs in &aud.brand_shares {
        note.push_str(&format!("- {}: {} поз., {:.2} руб. ({:.1}%)\n", bs.brand_name, bs.items, bs.sum, bs.pct));
    }
    note.push_str("\n3. УМНЫЙ КОНТРОЛЬ И ЗАМЕЧАНИЯ АУДИТА\n");
    if aud.findings.is_empty() && hints.is_empty() {
        note.push_str("- Критических замечаний нет.\n");
    } else {
        for f in &aud.findings {
            note.push_str(&format!("- [{}] {}: {}\n", f.severity.to_uppercase(), f.title, f.detail));
        }
        for h in &hints {
            note.push_str(&format!("- [CO-PILOT {}] {}: {}\n", h.severity.to_uppercase(), h.title, h.why));
        }
    }

    let links_csv = build_supplier_links_csv(cat, req);

    let mut buf = Cursor::new(Vec::new());
    {
        let mut zw = ZipWriter::new(&mut buf);
        let opt = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        let files: &[(&str, &[u8])] = &[
            ("01_Specifikaciya_KP_GOST.xlsx", &xlsx_bytes),
            ("02_Specifikaciya_GOST_21_1101.docx", &docx_bytes),
            ("03_Komponovka_Shkafa_2D.dxf", dxf_panel.as_bytes()),
            ("04_Fasad_Dveri_Shkafa.dxf", dxf_door.as_bytes()),
            ("05_Odnolineynaya_Shema_GOST.dxf", dxf_sld.as_bytes()),
            ("06_Kabelnyy_Zhurnal.xlsx", &cs_xlsx),
            ("07_Audit_i_Poyasnitelnaya.txt", note.as_bytes()),
            ("08_Tablica_Soedineniy_E4.xlsx", &w_xlsx),
            ("09_Pasport_NKU_i_Protokol_PSI.docx", &psi_docx),
            ("10_Kontur_Zazemleniya_GOST.dxf", dxf_gnd.as_bytes()),
            ("11_Svodka_Ssylok_Postavshchikam.csv", &links_csv),
        ];
        for &(name, data) in files {
            zw.start_file(name, opt).map_err(|e| e.to_string())?;
            zw.write_all(data).map_err(|e| e.to_string())?;
        }
        zw.finish().map_err(|e| e.to_string())?;
    }
    Ok(buf.into_inner())
}

async fn export_bundle(State(st): State<AppState>, Json(req): Json<ExportXlsxRequest>) -> Response {
    match build_project_bundle_zip(&st.cat, &req) {
        Ok(bytes) => (
            [
                (header::CONTENT_TYPE, "application/zip".to_string()),
                (header::CONTENT_DISPOSITION, "attachment; filename=\"confrust_project_package.zip\"".to_string()),
            ],
            bytes,
        )
            .into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e}))).into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn bundle_zip_has_11_files_with_utf8_bom_supplier_links_csv() {
        let cat = Catalog::load_embedded().expect("catalog load");
        let req = ExportXlsxRequest {
            title: "ШУ-14".into(),
            mult: 1.0,
            rows: vec![
                ExportRow {
                    b: "o".into(),
                    s: "ПЛК210-03-CS".into(),
                    n: "Контроллер ОВЕН ПЛК210-03-CS".into(),
                    role: "ПЛК; шкаф".into(),
                    q: 1.0,
                    p: Some(49800.0),
                    u: String::new(),
                },
                ExportRow {
                    b: "mw".into(),
                    s: "HDR-60-24".into(),
                    n: "Блок питания Mean Well HDR-60-24".into(),
                    role: "Питание 24В".into(),
                    q: 2.0,
                    p: Some(3200.0),
                    u: String::new(),
                },
                ExportRow {
                    b: "i".into(),
                    s: "ВА47-29 3P C25".into(),
                    n: "Автоматический выключатель IEK ВА47-29 3P C25".into(),
                    role: String::new(),
                    q: 3.0,
                    p: None,
                    u: String::new(),
                },
            ],
            meta: ProjectMeta {
                project: "ШУ-14".into(),
                object: "ИТП".into(),
                customer: "ООО Тест".into(),
                author: "Инженер".into(),
            },
        };

        let zip_bytes = build_project_bundle_zip(&cat, &req).expect("11-file bundle zip");
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(zip_bytes)).expect("open zip");
        assert_eq!(archive.len(), 11, "expected exactly 11 files in bundle ZIP");

        let mut csv_file = archive
            .by_name("11_Svodka_Ssylok_Postavshchikam.csv")
            .expect("11th CSV file must exist in bundle");
        let mut raw = Vec::new();
        csv_file.read_to_end(&mut raw).expect("read csv");
        assert!(raw.starts_with(&[0xEF, 0xBB, 0xBF]), "CSV must start with UTF-8 BOM");
        let text = String::from_utf8(raw[3..].to_vec()).expect("utf8 csv");
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 4, "1 header + 3 BOM rows");
        assert_eq!(
            lines[0],
            "№;Раздел;Бренд;Артикул;Наименование;Кол-во;Цена ₽;Сумма ₽;Тип ссылки;Прямая ссылка на сайт"
        );
        // Check semicolon escaping on role "ПЛК; шкаф"
        assert!(lines[1].contains("\"ПЛК; шкаф\""));
        for line in &lines[1..] {
            let last_col = line.rsplit(';').next().unwrap_or("");
            assert!(
                last_col.starts_with("https://"),
                "expected resolved https:// URL in 10th column, got: {line}"
            );
        }
    }
}
