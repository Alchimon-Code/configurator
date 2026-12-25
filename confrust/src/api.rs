use crate::analogs::{self, MigrateBomReq};
use crate::audit::{self, SpecAuditReq};
use crate::catalog::Catalog;
use crate::docx::build_gost_docx;
use crate::meta::{
    param_labels_json, ru_aggregators_json, ru_suppliers_json, trip_help_json, BRANDS, FAMILIES,
    RANGE_KEYS,
};
use crate::models::{BulkLookupRequest, ExportXlsxRequest, SearchParams};
use crate::storage::{SharedProject, WorkspaceStore};
use crate::wizards::{board, cable_bus, calcs, drive, layout, led_eui, meter_cab, sec_net, signals};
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

#[derive(Clone)]
pub struct AppState {
    pub cat: Arc<Catalog>,
    pub ws: Arc<WorkspaceStore>,
}

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(|| async { Html(INDEX_HTML) }))
        .route("/app.css", get(|| async {
            ([(header::CONTENT_TYPE, "text/css; charset=utf-8")], APP_CSS)
        }))
        .route("/app.js", get(|| async {
            ([(header::CONTENT_TYPE, "application/javascript; charset=utf-8")], APP_JS)
        }))
        .route("/api/health", get(health))
        .route("/api/meta", get(meta))
        .route("/api/items", get(list_items))
        .route("/api/items/{brand}/{sku}", get(item_detail))
        .route("/api/items/{brand}/{sku}/analogs", get(item_analogs))
        .route("/api/analogs/guide", get(analogs_guide))
        .route("/api/bom/migrate", post(bom_migrate))
        .route("/api/bom/audit", post(bom_audit))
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
        .route("/api/wiz/layout", post(wiz_layout))
        .route("/api/wiz/calcs", post(wiz_calcs))
        .route("/api/export/xlsx", post(export_xlsx))
        .route("/api/export/docx", post(export_docx))
        .route("/api/workspace", get(ws_get))
        .route("/api/workspace/projects", post(ws_upsert_project))
        .route("/api/workspace/projects/{id}", delete(ws_delete_project))
        .route("/api/workspace/prices", post(ws_set_prices))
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
        },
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
