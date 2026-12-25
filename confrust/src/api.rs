use crate::catalog::Catalog;
use crate::meta::{
    param_labels_json, ru_aggregators_json, ru_suppliers_json, trip_help_json, BRANDS, FAMILIES,
    RANGE_KEYS,
};
use crate::models::{BulkLookupRequest, ExportXlsxRequest, SearchParams};
use crate::wizards::{board, cable_bus, calcs, drive, led_eui, meter_cab, sec_net, signals};
use crate::xlsx::build_xlsx;
use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Instant;

const INDEX_HTML: &str = include_str!("../web/index.html");
const APP_CSS: &str = include_str!("../web/app.css");
const APP_JS: &str = include_str!("../web/app.js");

pub type AppState = Arc<Catalog>;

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
        .route("/api/lookup/bulk", post(bulk_lookup))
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
        .route("/api/wiz/calcs", post(wiz_calcs))
        .route("/api/export/xlsx", post(export_xlsx))
        .with_state(state)
}

async fn health(State(cat): State<AppState>) -> Json<Value> {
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

async fn meta(State(cat): State<AppState>) -> Json<Value> {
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
    State(cat): State<AppState>,
    Query(params): Query<SearchParams>,
) -> Json<crate::models::SearchResponse> {
    Json(cat.search(&params))
}

async fn item_detail(
    State(cat): State<AppState>,
    Path((brand, sku)): Path<(String, String)>,
) -> Response {
    match cat.item_detail(&brand, &sku) {
        Some(detail) => Json(detail).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(json!({"error": "Позиция не найдена"})),
        )
            .into_response(),
    }
}

async fn bulk_lookup(
    State(cat): State<AppState>,
    Json(req): Json<BulkLookupRequest>,
) -> Json<crate::models::BulkLookupResponse> {
    Json(cat.bulk_lookup(&req.text))
}

fn timed<T: serde::Serialize>(t0: Instant, payload: T) -> Json<Value> {
    let mut v = serde_json::to_value(payload).unwrap_or(Value::Null);
    if let Some(obj) = v.as_object_mut() {
        obj.insert("took_us".into(), json!(t0.elapsed().as_micros()));
    }
    Json(v)
}

async fn wiz_signals(State(cat): State<AppState>, Json(req): Json<signals::SignalsReq>) -> Json<Value> {
    let t0 = Instant::now();
    timed(t0, signals::calc_signals(&cat, &req))
}

async fn wiz_owen_plc(State(cat): State<AppState>, Json(req): Json<signals::OwenPlcReq>) -> Json<Value> {
    let t0 = Instant::now();
    Json(json!({"kits": signals::calc_owen_plc(&cat, &req), "took_us": t0.elapsed().as_micros()}))
}

async fn wiz_drive(State(cat): State<AppState>, Json(req): Json<drive::DriveReq>) -> Json<Value> {
    let t0 = Instant::now();
    timed(t0, drive::calc_drive(&cat, &req))
}

async fn wiz_board(State(cat): State<AppState>, Json(req): Json<board::BoardReq>) -> Json<Value> {
    let t0 = Instant::now();
    timed(t0, board::calc_board(&cat, &req))
}

async fn wiz_cable(State(cat): State<AppState>, Json(req): Json<cable_bus::CableReq>) -> Json<Value> {
    let t0 = Instant::now();
    timed(t0, cable_bus::calc_cable(&cat, &req))
}

async fn wiz_busbar(State(cat): State<AppState>, Json(req): Json<cable_bus::BusbarReq>) -> Json<Value> {
    let t0 = Instant::now();
    timed(t0, cable_bus::calc_busbar(&cat, &req))
}

async fn wiz_eui(State(cat): State<AppState>, Json(req): Json<led_eui::EuiReq>) -> Json<Value> {
    let t0 = Instant::now();
    timed(t0, led_eui::calc_eui(&cat, &req))
}

async fn wiz_sec(State(cat): State<AppState>, Json(req): Json<sec_net::SecReq>) -> Json<Value> {
    let t0 = Instant::now();
    timed(t0, sec_net::calc_sec(&cat, &req))
}

async fn wiz_net(State(cat): State<AppState>, Json(req): Json<sec_net::NetReq>) -> Json<Value> {
    let t0 = Instant::now();
    Json(json!({"kits": sec_net::calc_net(&cat, &req), "took_us": t0.elapsed().as_micros()}))
}

async fn wiz_meter(State(cat): State<AppState>, Json(req): Json<meter_cab::MeterReq>) -> Json<Value> {
    let t0 = Instant::now();
    Json(json!({"kits": meter_cab::calc_meter(&cat, &req), "took_us": t0.elapsed().as_micros()}))
}

async fn wiz_cabinet(State(cat): State<AppState>, Json(req): Json<meter_cab::CabinetReq>) -> Json<Value> {
    let t0 = Instant::now();
    timed(t0, meter_cab::calc_cabinet(&cat, &req))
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
