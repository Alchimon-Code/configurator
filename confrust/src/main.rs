#![recursion_limit = "512"]

mod analogs;
mod api;
mod audit;
mod catalog;
mod companion;
mod docx;
mod dxf;
mod meta;
mod models;
mod storage;
mod supplement;
mod tkp;
mod wizards;
mod xlsx;

use catalog::{resolve_data_path, Catalog};
use storage::WorkspaceStore;
use std::env;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpListener;

struct CliArgs {
    host: String,
    port: u16,
    data: Option<String>,
    workspace: Option<String>,
    no_browser: bool,
}

fn parse_args() -> CliArgs {
    let mut host = "127.0.0.1".to_string();
    let mut port = 8080u16;
    let mut data = None;
    let mut workspace = None;
    let mut no_browser = false;

    let args: Vec<String> = env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--host" | "-H" => {
                if let Some(v) = args.get(i + 1) {
                    host = v.clone();
                    i += 1;
                }
            }
            "--port" | "-p" => {
                if let Some(v) = args.get(i + 1) {
                    if let Ok(p) = v.parse::<u16>() {
                        port = p;
                    }
                    i += 1;
                }
            }
            "--data" | "-d" => {
                if let Some(v) = args.get(i + 1) {
                    data = Some(v.clone());
                    i += 1;
                }
            }
            "--workspace" | "-w" => {
                if let Some(v) = args.get(i + 1) {
                    workspace = Some(v.clone());
                    i += 1;
                }
            }
            "--no-browser" => no_browser = true,
            "--help" | "-h" => {
                println!(
                    "ConfRust {} — конфигуратор электрооборудования и ПЛК на Rust\n\n\
                     Использование: confrust [опции]\n\
                       --host, -H <addr>   Адрес привязки (по умолчанию 127.0.0.1; 0.0.0.0 для сети)\n\
                       --port, -p <port>   Порт HTTP (по умолчанию 8080)\n\
                       --data, -d <file>   Путь к configurator/konfigurator.html\n\
                       --no-browser        Не открывать браузер автоматически\n\
                       --help, -h          Показать справку",
                    env!("CARGO_PKG_VERSION")
                );
                std::process::exit(0);
            }
            _ => {}
        }
        i += 1;
    }
    CliArgs {
        host,
        port,
        data,
        workspace,
        no_browser,
    }
}

fn open_browser(url: &str) {
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("cmd").args(["/C", "start", "", url]).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(url).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = Command::new("xdg-open").arg(url).spawn();
    }
}

fn is_confrust_running(host: &str, port: u16) -> bool {
    let addr: SocketAddr = match format!("{host}:{port}").parse() {
        Ok(a) => a,
        Err(_) => return false,
    };
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(150)) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(300)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(200)));
    if stream
        .write_all(b"GET /api/health HTTP/1.0\r\nHost: 127.0.0.1\r\n\r\n")
        .is_err()
    {
        return false;
    }
    let mut buf = [0u8; 512];
    if let Ok(n) = stream.read(&mut buf) {
        let body = String::from_utf8_lossy(&buf[..n]);
        return body.contains("\"ConfRust\"");
    }
    false
}

#[tokio::main]
async fn main() {
    let cli = parse_args();

    // Если ConfRust уже запущен на этом порту — просто открываем вкладку без дубля процесса
    if !cli.no_browser && cli.host == "127.0.0.1" && is_confrust_running("127.0.0.1", cli.port) {
        let url = format!("http://127.0.0.1:{}", cli.port);
        println!("[ConfRust] Сервер уже запущен — открываю {url}");
        open_browser(&url);
        return;
    }

    let cat = match cli.data.as_deref() {
        Some(explicit) => {
            let data_path = match resolve_data_path(Some(explicit)) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("[ConfRust] ОШИБКА: {e}");
                    std::process::exit(1);
                }
            };
            println!("[ConfRust] Загрузка внешней базы: {}", data_path.display());
            match Catalog::load(&data_path) {
                Ok(c) => Arc::new(c),
                Err(e) => {
                    eprintln!("[ConfRust] ОШИБКА загрузки: {e}");
                    std::process::exit(1);
                }
            }
        }
        None => {
            println!("[ConfRust] Загрузка встроенной базы…");
            match Catalog::load_embedded() {
                Ok(c) => Arc::new(c),
                Err(e) => {
                    eprintln!("[ConfRust] ОШИБКА загрузки встроенной базы: {e}");
                    std::process::exit(1);
                }
            }
        }
    };

    let mut bound = None;
    for offset in 0..10u16 {
        let try_port = cli.port.saturating_add(offset);
        let addr = format!("{}:{}", cli.host, try_port);
        if let Ok(listener) = TcpListener::bind(&addr).await {
            bound = Some((listener, try_port));
            break;
        }
    }
    let Some((listener, actual_port)) = bound else {
        eprintln!(
            "[ConfRust] ОШИБКА: не удалось занять порт {}-{} на {}",
            cli.port,
            cli.port.saturating_add(9),
            cli.host
        );
        std::process::exit(1);
    };

    let open_host = if cli.host == "0.0.0.0" {
        "127.0.0.1"
    } else {
        cli.host.as_str()
    };
    let url = format!("http://{open_host}:{actual_port}");

    println!("============================================================");
    println!(
        "  ConfRust v{}  |  Каталог v{} ({} поз., {} цен, {} брендов)",
        env!("CARGO_PKG_VERSION"),
        cat.version,
        cat.items.len(),
        cat.priced_count,
        meta::BRANDS.len()
    );
    println!(
        "  Индексация в RAM: {} мс  |  Разделов: {}  |  Профилей: {}",
        cat.load_ms,
        cat.cats.len(),
        cat.prof.len()
    );
    println!("  Адрес в браузере: {url}");
    if cli.host == "127.0.0.1" {
        println!("  Командный режим LAN: confrust --host 0.0.0.0 --port {actual_port}");
    }
    println!("  Остановка: Ctrl+C");
    println!("============================================================");

    if !cli.no_browser {
        open_browser(&url);
    }

    let ws_path = WorkspaceStore::resolve_path(cli.workspace.as_deref());
    let ws = Arc::new(WorkspaceStore::load(ws_path));
    let app = api::build_router(api::AppState { cat, ws });
    if let Err(e) = axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
            println!("\n[ConfRust] Остановка сервера…");
        })
        .await
    {
        eprintln!("[ConfRust] ОШИБКА сервера: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load_test_catalog() -> &'static Catalog {
        static CAT: std::sync::OnceLock<Catalog> = std::sync::OnceLock::new();
        CAT.get_or_init(|| Catalog::load_embedded().expect("Встроенный каталог должен загружаться без ошибок"))
    }

    #[test]
    fn external_html_loader_still_works() {
        if let Ok(path) = resolve_data_path(None) {
            let cat = Catalog::load(&path).expect("Внешний konfigurator.html должен грузиться");
            assert!(cat.items.len() >= 310_000);
        }
    }

    #[test]
    fn loads_full_catalog_and_searches_fast() {
        let cat = load_test_catalog();
        assert!(cat.items.len() >= 310_000, "items={}", cat.items.len());
        assert_eq!(meta::BRANDS.len(), 88);

        let res = cat.search(&models::SearchParams {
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
        assert!(res.total >= 1);
        assert_eq!(res.items[0].s, "6ES7214-1AG40-0XB0");
        assert!(res.items[0].p.is_some());

        // Lookalike Cyrillic search: "С16 3Р" -> matches "C16 3P"
        let res_la = cat.search(&models::SearchParams {
            q: "С16 3Р".into(),
            cat: "mcb".into(),
            brand: String::new(),
            series: String::new(),
            only_priced: false,
            hide_gone: false,
            issues_only: false,
            sort: "cur_asc".into(),
            page: 1,
            limit: 10,
            filters: String::new(),
            ranges: r#"{"cur":{"lo":16,"hi":16}}"#.into(),
            used_acc: String::new(),
            pmin: None,
            pmax: None,
        });
        assert!(res_la.total > 5, "lookalike mcb C16 3P should match >5 items, got {}", res_la.total);
        assert!(!res_la.facets.params.is_empty());

        // Interactive accessory profile & rules check
        let with_prof = cat.items.iter().find(|x| x.k.as_ref().map(|pk| cat.prof.contains_key(pk)).unwrap_or(false)).expect("item with profile");
        let det = cat.item_detail(&with_prof.b, &with_prof.s).expect("detail ok");
        assert!(det.prof_raw.is_some());
        assert!(!det.prof_acc.is_empty());

        // Provento cp_groups check
        let with_cp = cat.items.iter().find(|x| !x.cp.is_empty());
        if let Some(cp_it) = with_cp {
            let det_cp = cat.item_detail(&cp_it.b, &cp_it.s).expect("cp detail ok");
            assert!(!det_cp.cp_groups.is_empty());
        }
    }

    #[test]
    fn wizards_siemens_meanwell_delta_work() {
        let cat = load_test_catalog();
        let sig = wizards::signals::calc_signals(
            &cat,
            &wizards::signals::SignalsReq {
                di: 60, d_o: 16, ai: 8, ait: 4, ao: 2, fdi: 2, res: 20,
                out: "trans".into(), max16: false, onboard: true,
                owen_arch: "eth".into(), regul_mode: "r500".into(),
                si_mode: "s1200".into(), red: false, paz: false,
            },
        );
        assert_eq!(sig.kits.len(), 8);
        let si = sig.kits.iter().find(|k| k.id == "siemens").expect("siemens kit");
        assert!(si.bom.iter().any(|r| r.s.starts_with("6ES7214")));
        assert!(si.bom.iter().any(|r| r.s.starts_with("6ES7221")));
        let owen = sig.kits.iter().find(|k| k.id == "owen").expect("owen kit");
        assert!(owen.sum > 0.0 && owen.prov.is_some());

        let oplc = wizards::signals::calc_owen_plc(
            &cat,
            &wizards::signals::OwenPlcReq {
                kind: "all".into(), env: "all".into(), pwr: "all".into(),
                scr: "all".into(), out: "all".into(),
                di: 20, d_o: 8, ai: 2, ao: 0, fdi: 0,
                eth: true, rs485: true, rs2: false, web: false,
                expand: true, add_psu: true, add_pm: true,
            },
        );
        assert!(!oplc.is_empty(), "owen_plc should return matches with auto-expansion");

        let drv = wizards::drive::calc_drive(
            &cat,
            &wizards::drive::DriveReq {
                kw: 4.0, phs: "3Ф 380В".into(), duty: "norm".into(),
                mode: "vfd".into(), coil: "230".into(), rpm: 1500,
                add_cb: true, add_motor: false,
            },
        );
        assert!(drv.kits.iter().any(|k| k.brand == "si"));
        assert!(drv.kits.iter().any(|k| k.brand == "dl"));

        let cab = wizards::meter_cab::calc_cabinet(
            &cat,
            &wizards::meter_cab::CabinetReq {
                src: "fill".into(), h: 600.0, w: 400.0, d: 200.0,
                mod18: 36, plc_mods: 8, drives: 1, mccb: 1, spare: 25,
                tol: "any".into(), mat: "all".into(), ip: "all".into(), brand: String::new(),
            },
        );
        assert!(cab.rec_h >= 600.0 && cab.est_mods > 50);

        let bus = wizards::cable_bus::calc_busbar(
            &cat,
            &wizards::cable_bus::BusbarReq {
                cur: 630.0, mat: "both".into(), strips: 1, len: 3.0,
                kind: "ac".into(), orient: "edge".into(), paint: "painted".into(),
                temp: 35.0, phases: 4, ik_ka: 25.0,
            },
        );
        assert_eq!(bus.options.len(), 2);
        assert!(bus.s_therm_cu_mm2 > 100.0);

        let cab_ctrl = wizards::cable_bus::calc_cable(
            &cat,
            &wizards::cable_bus::CableReq {
                purpose: "rs485".into(), mode: "kw".into(), phs: "3p".into(), kw: 1.0,
                amp: 1.0, u: 24.0, cosphi: 0.9, len: 120.0, du_max: 3.0, mat: "cu".into(),
                lay: "air".into(), temp: 25.0, grp: 1, fire: "ls".into(), armor: false,
                flex: false, ctrl_cores: 4, ctrl_s: 0.75, screen: true,
            },
        );
        assert!(cab_ctrl.mark.contains("КИПэВ"));

        let eui = wizards::led_eui::calc_eui(
            &cat,
            &wizards::led_eui::EuiReq {
                tab: "led".into(), mount: "in".into(),
                sock: 12, sock_usb: 0, sw1: 4, sw2: 2, sw_pass: 0, dim: 0, therm: 0,
                f1: 6, f2: 4, f3: 0, f4: 0,
                color: "white".into(), led_len: 15.0, led_wpm: 14.4,
                led_v: 24, led_res: 25.0, psu_type: "din".into(), led_dim: "none".into(),
            },
        );
        let mw = eui.kits.iter().find(|k| k.brand == "mw").expect("mw kit");
        assert!(mw.bom.iter().any(|r| r.s == "NDR-480-24"));

        let sec = wizards::sec_net::calc_sec(
            &cat,
            &wizards::sec_net::SecReq {
                smoke: 40, mcp: 4, os_zones: 8, doors: 4, turnstiles: 1,
                sounders: 6, pwr_v: 24, add_cable: true,
            },
        );
        assert_eq!(sec.pwr_v, 24);
        assert!(sec.kits.len() >= 2);

        let net = wizards::sec_net::calc_net(
            &cat,
            &wizards::sec_net::NetReq {
                tab: "eth".into(), rj45: 8, sfp: 2, speed: "100".into(),
                mgmt: "managed".into(), poe: false, ser_mode: "mgate".into(),
                ser_ports: 2, add_psu: true, psu_brand: "mw".into(),
                feeders: 6, proto: "104".into(), tm_di: 32, tm_do: 16,
                add_enmi: true, tm_switch: "mx".into(),
            },
        );
        assert!(net[0].bom.iter().any(|r| r.s == "HDR-60-24"));

        let c_out = wizards::calcs::calc_engineering(&wizards::calcs::CalcsReq {
            p_mode: "kw_to_i".into(), p_phs: "3p".into(), kw: 15.0, amp: 32.0,
            u: 400.0, cos: 0.85, eta: 0.92, du_phs: "3p".into(), du_mat: "cu".into(),
            du_i: 32.0, du_u: 400.0, len: 50.0, s: 6.0, uk_kw: 100.0, uk_cos1: 0.78, cos2: 0.95,
            h: 1800.0, w: 800.0, d: 500.0, cab_mount: "free".into(), p_loss: 350.0,
            dt: 10.0, kva: 630.0, uk_pct: 4.5, sc_len: 50.0, sc_s: 50.0, sc_mat: "cu".into(),
            cab_n: 4.0, d_cab: 12.0, d_pipe: 40.0, tray_w: 200.0, tray_h: 50.0,
            sig_ma: 20.0, scale_lo: 0.0, scale_hi: 100.0, psu_v: 24.0, u_drop_dev: 10.0, r_shunt: 250.0,
            bat_v: 24, i_stby: 0.45, t_stby_h: 24.0, i_alm: 1.2, t_alm_h: 1.0, k_aging: 1.25,
            psu_plc_n: 1, psu_io_n: 4, psu_hmi_n: 1, psu_sw_n: 1, psu_rel_n: 8, psu_sens_n: 12, psu_reserve_pct: 25.0,
            pe_phase_cs: 50.0, lsi_in_a: 250.0, lsi_load_a: 185.0, lsi_down_a: 63.0,
            ht_t_min_c: -25.0, ht_t_in_c: 5.0, ht_p_loss_w: 40.0, ht_outdoor: true,
            st_kw: 22.0, st_k_start: 6.5, st_tx_kva: 250.0,
            ..Default::default()
        });
        assert!(c_out.rec_cb_a >= 25 && c_out.ukrm_std_kvar >= 25 && c_out.rec_icu_ka >= 6);

        let xbytes = xlsx::build_xlsx(&models::ExportXlsxRequest {
            title: "Test".into(),
            mult: 1.0,
            rows: vec![models::ExportRow {
                b: "si".into(), s: "6ES7214-1AG40-0XB0".into(),
                n: "CPU 1214C".into(), role: "ЦПУ".into(), q: 1.0,
                p: Some(51219.0), u: "https://www.siemens-pro.ru".into(),
            }],
            meta: models::ProjectMeta::default(),
        }).expect("xlsx ok");
        assert_eq!(&xbytes[0..2], b"PK");
    }

    #[test]
    fn v030_analogs_audit_layout_docx_and_xlsx_roundtrip() {
        let cat = load_test_catalog();

        // 1. Cross-brand analog finder for Mean Well HDR-60-24 or Schneider MCB
        let mw_an = analogs::find_item_analogs(&cat, "mw", "HDR-60-24", None, 5);
        assert!(!mw_an.is_empty(), "expected analogs for HDR-60-24");

        let sch_mcb = cat.cat_slice("mcb").iter().map(|&i| &cat.items[i]).find(|x| x.b == "s" && x.attr_f64("cur") == Some(16.0) && x.attr_str("poles").as_deref() == Some("1P"));
        if let Some(m) = sch_mcb {
            let m_an = analogs::find_item_analogs(&cat, &m.b, &m.s, Some("best_priced"), 5);
            assert!(!m_an.is_empty(), "expected analogs for 1P 16A MCB");
        }

        // 2. BOM migration
        let mig = analogs::migrate_bom(
            &cat,
            &analogs::MigrateBomReq {
                rows: vec![models::ExportRow {
                    b: "mw".into(), s: "HDR-60-24".into(), n: "HDR-60-24 БП 24В 60Вт".into(),
                    role: String::new(), q: 2.0, p: Some(3000.0), u: String::new(),
                }],
                target_brand: "rf_domestic".into(),
                only_priced: true,
            },
        );
        assert_eq!(mig.rows.len(), 1);

        // 3. Engineering audit (missing 24V PSU & cabinet)
        let aud = audit::audit_spec(
            &cat,
            &audit::SpecAuditReq {
                rows: vec![models::ExportRow {
                    b: "si".into(), s: "6ES7214-1AG40-0XB0".into(), n: "CPU 1214C DC/DC/DC".into(),
                    role: "ЦПУ".into(), q: 1.0, p: Some(51219.0), u: String::new(),
                }],
                mult: 1.0,
            },
        );
        assert!(aud.findings.iter().any(|f| f.code == "MISSING_PSU_24V"));

        // 4. 2D SVG panel layout
        let lay = wizards::layout::calc_layout(
            &cat,
            &wizards::layout::LayoutReq {
                rows: vec![models::ExportRow {
                    b: "si".into(), s: "6ES7214-1AG40-0XB0".into(), n: "CPU 1214C".into(),
                    role: String::new(), q: 1.0, p: Some(51219.0), u: String::new(),
                }],
                cab_h: 800.0, cab_w: 600.0, cab_d: 250.0, auto_size: true,
                ip: "IP54".into(), spare_pct: 25, add_ducts: true, add_terminals: true,
            },
        );
        assert!(lay.svg.contains("<svg") && lay.svg.contains("</svg>"));
        assert!(!lay.is_demo && lay.rails_count >= 1);

        // 5. ГОСТ .docx & 2-sheet .xlsx + round-trip parse
        let req = models::ExportXlsxRequest {
            title: "КП".into(),
            mult: 1.0,
            rows: vec![
                models::ExportRow { b: "si".into(), s: "6ES7214-1AG40-0XB0".into(), n: "CPU 1214C".into(), role: "ЦПУ".into(), q: 2.0, p: Some(51219.0), u: "https://example.com".into() },
                models::ExportRow { b: "mw".into(), s: "HDR-60-24".into(), n: "HDR-60-24 БП 24В".into(), role: "БП".into(), q: 1.0, p: Some(3200.0), u: String::new() },
            ],
            meta: models::ProjectMeta {
                project: "АСУ-01".into(), object: "ЦТП".into(), customer: "ООО Тест".into(), author: "Инженер".into(),
            },
        };
        let dbytes = docx::build_gost_docx(&req).expect("docx ok");
        assert_eq!(&dbytes[0..2], b"PK");
        let xbytes = xlsx::build_xlsx(&req).expect("xlsx ok");
        let parsed = xlsx::parse_tabular_file("spec.xlsx", &xbytes).expect("parse xlsx ok");
        assert!(parsed.contains("6ES7214-1AG40-0XB0\t2"), "parsed={parsed}");
        assert!(parsed.contains("HDR-60-24\t1"), "parsed={parsed}");
    }

    #[test]
    fn v040_brands_terminals_companions_tkp_and_exact_math() {
        let cat = load_test_catalog();
        assert!(meta::BRANDS.len() >= 50, "expected >=50 brands");

        // 1. Every item in the 8 new brands has an official http URL
        for b in ["cw", "st", "td", "kl", "dg", "mt", "kp", "qt"] {
            let idxs = cat.by_brand.get(b).expect("brand items present");
            assert!(!idxs.is_empty(), "brand {b} should have items");
            for &i in idxs {
                let u = cat.items[i].u.as_deref().unwrap_or("");
                assert!(u.starts_with("http"), "missing SKU URL for {b}:{}", cat.items[i].s);
            }
        }

        // 2. Cross-brand terminal analogs for Connectwell CTS2.5UN
        let cw_an = analogs::find_item_analogs(&cat, "cw", "CTS2.5UN", None, 10);
        assert!(cw_an.iter().any(|h| h.item.b == "st" || h.item.b == "kl" || h.item.b == "mt" || h.item.b == "dg"), "expected terminal analogs across brands: {cw_an:?}");

        // 3. Universal item_detail companions & interactive prof
        let hdr_d = cat.item_detail("mw", "HDR-60-24").expect("HDR-60-24 detail");
        assert!(!hdr_d.companions.is_empty(), "expected universal companions for HDR-60-24");
        let cw_d = cat.item_detail("cw", "CTS2.5UN").expect("CTS2.5UN detail");
        assert!(!cw_d.prof_sections.is_empty(), "expected interactive prof for CTS2.5UN");

        // 4. Smart dependency hints
        let hints = companion::analyze_spec_hints(
            &cat,
            &[
                models::ExportRow { b: "cw".into(), s: "CTS2.5UN".into(), n: "Клемма CTS2.5UN".into(), role: String::new(), q: 10.0, p: Some(48.0), u: String::new() },
                models::ExportRow { b: "kp".into(), s: "HD-4044.ZD3".into(), n: "Твердотельное реле 1Ф HD-4044.ZD3".into(), role: String::new(), q: 1.0, p: Some(2290.0), u: String::new() },
            ],
        );
        assert!(hints.iter().any(|h| h.id == "TERM_END_KIT"), "expected TERM_END_KIT hint");
        assert!(hints.iter().any(|h| h.id == "SSR_HEATSINK"), "expected SSR_HEATSINK hint");

        // 5. Terminal wizard (strip, plc_xt, dist)
        let t_out = wizards::terminals::calc_terminals(&cat, &wizards::terminals::TerminalsReq {
            mode: "plc_xt".into(), tech: "all".into(), power_cs: 4.0,
            power_l: 3, power_n: 2, power_pe: 2, dc_pairs: 6, sig_feed: 12,
            sig_2lvl: false, sig_fuse: 2, sig_disc: 2, spare_pct: 20,
            di: 16, do_ch: 8, ai_2w: 4, ai_rtd: 2, ao: 2,
            in_cur: 100, poles: 4, out_feeders: 8, out_cs: 4.0,
        });
        assert!(t_out.kits.len() >= 5 && t_out.svg.contains("<svg") && t_out.end_stops >= 2);

        // 6. Exact math identities in calcs.rs
        let c = wizards::calcs::calc_engineering(&wizards::calcs::CalcsReq {
            p_mode: "kw_to_i".into(), p_phs: "3p".into(), kw: 15.0, amp: 32.0,
            u: 400.0, cos: 0.85, eta: 0.92, du_phs: "3p".into(), du_mat: "cu".into(),
            du_i: 32.0, du_u: 400.0, len: 50.0, s: 6.0, uk_kw: 100.0, uk_cos1: 0.78, cos2: 0.95,
            h: 1800.0, w: 800.0, d: 500.0, cab_mount: "wall".into(), p_loss: 350.0,
            dt: 10.0, kva: 630.0, uk_pct: 4.5, sc_len: 50.0, sc_s: 50.0, sc_mat: "cu".into(),
            cab_n: 4.0, d_cab: 12.0, d_pipe: 40.0, tray_w: 200.0, tray_h: 50.0,
            sig_ma: 20.0, scale_lo: 0.0, scale_hi: 100.0, psu_v: 24.0, u_drop_dev: 10.0, r_shunt: 250.0,
            bat_v: 24, i_stby: 0.45, t_stby_h: 24.0, i_alm: 1.2, t_alm_h: 1.0, k_aging: 1.25,
            psu_plc_n: 1, psu_io_n: 4, psu_hmi_n: 1, psu_sw_n: 1, psu_rel_n: 8, psu_sens_n: 12, psu_reserve_pct: 25.0,
            pe_phase_cs: 50.0, lsi_in_a: 250.0, lsi_load_a: 185.0, lsi_down_a: 63.0,
            ht_t_min_c: -25.0, ht_t_in_c: 5.0, ht_p_loss_w: 40.0, ht_outdoor: true,
            st_kw: 22.0, st_k_start: 6.5, st_tx_kva: 250.0,
            ..Default::default()
        });
        let s_check = (c.p_elec_kw * c.p_elec_kw + c.q_kvar * c.q_kvar).sqrt();
        assert!((c.s_kva - s_check).abs() < 0.15, "S^2 != P^2 + Q^2: {} vs {}", c.s_kva, s_check);
        assert!((c.pt100_ohm - 138.51).abs() < 0.05, "Pt100 at 100C wrong: {}", c.pt100_ohm);
        assert!(c.bat_std_ah >= 17 && c.bat_12v_qty == 2);

        // 7. TKP collaborative CRUD
        let tmp = std::env::temp_dir().join("confrust_tkp_test.json");
        let _ = std::fs::remove_file(&tmp);
        let ws = storage::WorkspaceStore::load(tmp.clone());
        let p = ws.create_tkp(tkp::create_project(
            "ШУН-Тест".into(), "pump_avr".into(), "ООО Тест".into(), "ЦТП".into(), "Инженер".into(), 22.0, 1.0, vec![],
        ));
        let sid = p.sections[0].id.clone();
        let p2 = ws.mutate_tkp_items(&p.id, &sid, "add", vec![tkp::TkpRow {
            b: "td".into(), s: "БУЭП-1".into(), n: "БУЭП-1".into(), role: "Блок".into(), q: 1.0, p: Some(18900.0), u: String::new(), added_by: "Инженер".into(),
        }], None, None).expect("mutate tkp");
        let det = tkp::build_detail(&cat, p2, vec![]);
        assert!(det.financials.grand_total > det.financials.equip_sum);
        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn v050_six_brands_sld_dxf_climate_and_calcs10() {
        let cat = load_test_catalog();
        // 1. 6 new brands (total 56) with direct SKU URLs
        for b in ["px", "wg", "wm", "fn", "tk", "eh"] {
            let cnt = cat.brand_counts.get(b).copied().unwrap_or(0);
            assert!(cnt >= 10, "expected >=10 items for brand {b}, got {cnt}");
        }
        for c_id in ["px_term", "wg_term", "wm_term", "fn_rel", "fn_clim", "tk_sens", "eh_drv", "eh_kip"] {
            assert!(!cat.cat_slice(c_id).is_empty(), "empty category {c_id}");
            for &i in cat.cat_slice(c_id) {
                let u = cat.items[i].u.as_deref().unwrap_or("");
                assert!(u.starts_with("http"), "missing URL for {c_id}:{}", cat.items[i].s);
            }
        }

        // 2. Phoenix Contact PT 2,5 (3209510) -> RF Push-in analog (СТЭЗ/Connectwell/Klemsan/DEGSON)
        let px_an = analogs::find_item_analogs(&cat, "px", "3209510", Some("rf_domestic"), 10);
        assert!(px_an.iter().any(|h| matches!(h.item.b.as_str(), "st" | "cw" | "kl" | "dg")), "expected RF analog for Phoenix PT 2,5: {px_an:?}");
        // Finder 40.52.9.024.0000 -> Shenler / СТЭЗ analog
        let fn_an = analogs::find_item_analogs(&cat, "fn", "40.52.9.024.0000", Some("rf_domestic"), 10);
        assert!(!fn_an.is_empty(), "expected RF analog for Finder 40.52");

        // 3. Single-Line Diagram ГОСТ 2.702 + phase balancing
        let sld = wizards::sld::calc_sld(&cat, &wizards::sld::SldReq {
            rows: vec![
                models::ExportRow { b: "eh".into(), s: "EMD-MINI-040 T".into(), n: "Преобразователь частоты ELHART EMD-MINI-040 T".into(), role: "Насос 1".into(), q: 1.0, p: Some(23400.0), u: String::new() },
                models::ExportRow { b: "mw".into(), s: "HDR-60-24".into(), n: "Блок питания Mean Well HDR-60-24".into(), role: "Питание 24В".into(), q: 1.0, p: Some(3200.0), u: String::new() },
            ],
            title: "ШУН-1".into(),
            supply: "3P400".into(),
            earthing: "TN-S".into(),
            ks: 0.8,
            cos_phi: 0.9,
        });
        assert!(!sld.is_demo && sld.feeders.len() == 2 && sld.svg.contains("<svg") && sld.rec_incomer_a >= 10);

        // 4. AutoCAD R2010 DXF generation (layout, sld, terminals)
        let meta = models::ProjectMeta { project: "ШУН-01".into(), object: "ЦТП".into(), customer: "ООО Тест".into(), author: "Иванов".into() };
        let dxf_sld = dxf::build_sld_dxf(&cat, &wizards::sld::SldReq { rows: vec![], title: "ЩР-1".into(), supply: "3P400".into(), earthing: "TN-S".into(), ks: 0.75, cos_phi: 0.9 }, &meta);
        assert!(dxf_sld.contains("AC1024") && dxf_sld.contains("GOST_TEXT") && dxf_sld.contains("WIRES_POWER") && dxf_sld.trim_end().ends_with("EOF"));
        let dxf_lay = dxf::build_layout_dxf(&cat, &wizards::layout::LayoutReq { rows: vec![], cab_h: 800.0, cab_w: 600.0, cab_d: 250.0, auto_size: true, ip: "IP54".into(), spare_pct: 25, add_ducts: true, add_terminals: true }, &meta);
        assert!(dxf_lay.contains("AC1024") && dxf_lay.contains("DIN_RAILS") && dxf_lay.contains("DEVICES"));

        // 5. Smart Co-Pilot v0.5.0: PSU_24V_BUDGET & CAB_THERMAL_CLIMATE & RELAY_FN_SOCKET
        let hints = companion::analyze_spec_hints(
            &cat,
            &[
                models::ExportRow { b: "mw".into(), s: "HDR-30-24".into(), n: "Блок питания HDR-30-24 30Вт 24В".into(), role: String::new(), q: 1.0, p: Some(2100.0), u: String::new() },
                models::ExportRow { b: "si".into(), s: "6ES7214-1AG40-0XB0".into(), n: "CPU 1214C DC/DC/DC".into(), role: String::new(), q: 3.0, p: Some(51219.0), u: String::new() },
                models::ExportRow { b: "eh".into(), s: "EMD-MINI-055 T".into(), n: "Преобразователь частоты ELHART EMD-MINI-055 T".into(), role: String::new(), q: 1.0, p: Some(29800.0), u: String::new() },
                models::ExportRow { b: "fn".into(), s: "40.52.9.024.0000".into(), n: "Промежуточное реле Finder 40.52.9.024.0000".into(), role: String::new(), q: 2.0, p: Some(890.0), u: String::new() },
            ],
        );
        assert!(hints.iter().any(|h| h.id == "PSU_24V_BUDGET"), "expected PSU_24V_BUDGET: {hints:?}");
        assert!(hints.iter().any(|h| h.id == "CAB_THERMAL_CLIMATE"), "expected CAB_THERMAL_CLIMATE: {hints:?}");
        assert!(hints.iter().any(|h| h.id == "RELAY_FN_SOCKET"), "expected RELAY_FN_SOCKET: {hints:?}");

        // 6. Calcs Cards 9 & 10 (PSU 24V budget + PE PUE 1.7.5 + L-S-I)
        let c10 = wizards::calcs::calc_engineering(&wizards::calcs::CalcsReq {
            p_mode: "kw_to_i".into(), p_phs: "3p".into(), kw: 15.0, amp: 32.0,
            u: 400.0, cos: 0.85, eta: 0.92, du_phs: "3p".into(), du_mat: "cu".into(),
            du_i: 32.0, du_u: 400.0, len: 50.0, s: 6.0, uk_kw: 100.0, uk_cos1: 0.78, cos2: 0.95,
            h: 1800.0, w: 800.0, d: 500.0, cab_mount: "free".into(), p_loss: 350.0,
            dt: 10.0, kva: 630.0, uk_pct: 4.5, sc_len: 50.0, sc_s: 50.0, sc_mat: "cu".into(),
            cab_n: 4.0, d_cab: 12.0, d_pipe: 40.0, tray_w: 200.0, tray_h: 50.0,
            sig_ma: 12.0, scale_lo: 0.0, scale_hi: 100.0, psu_v: 24.0, u_drop_dev: 10.0, r_shunt: 250.0,
            bat_v: 24, i_stby: 0.45, t_stby_h: 24.0, i_alm: 1.2, t_alm_h: 1.0, k_aging: 1.25,
            psu_plc_n: 1, psu_io_n: 4, psu_hmi_n: 1, psu_sw_n: 1, psu_rel_n: 8, psu_sens_n: 12, psu_reserve_pct: 25.0,
            pe_phase_cs: 50.0, lsi_in_a: 250.0, lsi_load_a: 185.0, lsi_down_a: 63.0,
            ht_t_min_c: -25.0, ht_t_in_c: 5.0, ht_p_loss_w: 40.0, ht_outdoor: true,
            st_kw: 22.0, st_k_start: 6.5, st_tx_kva: 250.0,
            ..Default::default()
        });
        assert!((c10.psu_load_w - 67.6).abs() < 0.2 && c10.psu_std_w == 100, "Card 9 wrong: {:?}", (c10.psu_load_w, c10.psu_std_w));
        assert!((c10.pe_min_cs - 25.0).abs() < 0.1 && c10.lsi_ir_a > 200.0 && c10.lsi_isd_a >= 850.0, "Card 10 wrong: {:?}", (c10.pe_min_cs, c10.lsi_ir_a, c10.lsi_isd_a));
    }

    #[test]
    fn v060_62_brands_cablesched_door_bundle_and_variants() {
        let cat = load_test_catalog();
        // 1. 6 new brands (62 total) with official SKU URLs
        for b in ["ab", "rt", "kn", "tdm", "in", "wt"] {
            let cnt = cat.brand_counts.get(b).copied().unwrap_or(0);
            assert!(cnt >= 9, "expected >=9 items for brand {b}, got {cnt}");
        }
        for c_id in ["ab_mod", "rt_cab", "kn_pwr", "tdm_mod", "in_drv", "wt_hmi"] {
            assert!(!cat.cat_slice(c_id).is_empty(), "empty cat {c_id}");
            for &i in cat.cat_slice(c_id) {
                assert!(cat.items[i].u.as_deref().unwrap_or("").starts_with("http"), "missing URL for {c_id}:{}", cat.items[i].s);
            }
        }

        // 2. ABB S201 C16 (2CDS251001R0164) -> RF analog; Rittal AX 1060.000 -> RF enclosure
        let ab_an = analogs::find_item_analogs(&cat, "ab", "2CDS251001R0164", Some("rf_domestic"), 8);
        assert!(!ab_an.is_empty(), "expected RF analog for ABB S201 C16");
        let rt_an = analogs::find_item_analogs(&cat, "rt", "AX 1060.000", Some("rf_domestic"), 8);
        assert!(!rt_an.is_empty(), "expected RF analog for Rittal AX 1060.000");

        // 3. Door Facade SVG + AutoCAD R2010 DXF with Weintek 10" HMI cutout
        let lreq = wizards::layout::LayoutReq {
            rows: vec![
                models::ExportRow { b: "wt".into(), s: "cMT2108X2".into(), n: "Панель оператора HMI Weintek cMT2108X2 (10.1\")".into(), role: "HMI".into(), q: 1.0, p: Some(52900.0), u: String::new() },
                models::ExportRow { b: "in".into(), s: "GD20-004G-4".into(), n: "Преобразователь частоты INVT GD20-004G-4".into(), role: "Насос".into(), q: 1.0, p: Some(22900.0), u: String::new() },
            ],
            cab_h: 800.0, cab_w: 600.0, cab_d: 250.0, auto_size: true, ip: "IP54".into(), spare_pct: 25, add_ducts: true, add_terminals: true,
        };
        let lay = wizards::layout::calc_layout(&cat, &lreq);
        assert!(lay.door_svg.contains("PV1 (HMI)") && lay.door_cutouts.iter().any(|c| c.tag.contains("HMI")));
        let meta = models::ProjectMeta { project: "ШУ-06".into(), object: "ЦТП".into(), customer: "ООО Тест".into(), author: "Инженер".into() };
        let door_dxf = dxf::build_door_dxf(&cat, &lreq, &meta);
        assert!(door_dxf.contains("AC1024") && door_dxf.contains("PV1 (HMI)"));

        // 4. Cable Schedule + 2-sheet XLSX
        let cs = wizards::cablesched::calc_cablesched(&cat, &wizards::cablesched::CableSchedReq {
            rows: lreq.rows.clone(), title: "ШУ-06".into(), supply: "3P400".into(), fire: "ls".into(), mat: "cu".into(), default_len_m: 25.0, reserve_pct: 10, lengths: std::collections::HashMap::new(),
        });
        assert!(cs.lines.len() >= 3 && !cs.summary.is_empty() && cs.total_with_reserve_m > cs.total_m);
        let cs_xlsx = wizards::cablesched::build_cablesched_xlsx(&cs, &meta).expect("cablesched xlsx");
        assert!(cs_xlsx.len() > 1500 && &cs_xlsx[0..2] == b"PK");

        // 5. Multi-variant КП comparison
        let cv = analogs::compare_bom_variants(&cat, &analogs::CompareVariantsReq {
            rows: vec![
                models::ExportRow { b: "ab".into(), s: "2CDS251001R0164".into(), n: "ABB S201 C16".into(), role: String::new(), q: 6.0, p: Some(1390.0), u: String::new() },
                models::ExportRow { b: "px".into(), s: "3209510".into(), n: "Phoenix PT 2,5".into(), role: String::new(), q: 20.0, p: Some(235.0), u: String::new() },
            ],
            mult: 1.0,
        });
        assert!(cv.variants.len() == 6 && cv.variants[1].total < cv.base_total, "expected savings in best_priced variant: {:?}", cv.variants);

        // 6. Full 7-file Project Package ZIP bundle
        let bundle = api::build_project_bundle_zip(&cat, &models::ExportXlsxRequest {
            title: "ШУ-06".into(), mult: 1.0, rows: lreq.rows, meta,
        }).expect("bundle zip");
        assert!(bundle.len() > 8000 && &bundle[0..2] == b"PK");
    }

    #[test]
    fn v070_68_brands_avr_selectivity_and_dxf() {
        let cat = load_test_catalog();
        // 1. 6 new brands (68 total) with official SKU URLs
        for b in ["lg", "hy", "sg", "ba", "me", "om"] {
            let cnt = cat.brand_counts.get(b).copied().unwrap_or(0);
            assert!(cnt >= 6, "expected >=6 items for brand {b}, got {cnt}");
        }
        for c_id in ["lg_mod", "hy_pwr", "sg_clim", "ba_ups", "me_kip", "om_auto"] {
            assert!(!cat.cat_slice(c_id).is_empty(), "empty cat {c_id}");
            for &i in cat.cat_slice(c_id) {
                assert!(cat.items[i].u.as_deref().unwrap_or("").starts_with("http"), "missing URL for {c_id}:{}", cat.items[i].s);
            }
        }
        // Cross-brand analogs: Legrand TX3 403434 (C16 1P) -> RF analog; Omron MY2N-GS-R DC24 -> RF relay
        assert!(!analogs::find_item_analogs(&cat, "lg", "403434", Some("rf_domestic"), 6).is_empty());
        assert!(!analogs::find_item_analogs(&cat, "om", "MY2N-GS-R DC24", Some("rf_domestic"), 6).is_empty());

        // 2. AVR Configurator (2to2 & grid_gen) + AutoCAD R2010 DXF
        let avr_r = wizards::avr::calc_avr(&cat, &wizards::avr::AvrReq {
            scheme: "grid_gen".into(), current_a: 100.0, poles: "3P".into(),
            arch: "auto".into(), ctrl: "plc".into(), ups_ctrl: true, add_cab: true,
        });
        assert!(avr_r.neutral_warn, "expected 4P neutral warning for grid_gen with 3P");
        assert!(avr_r.svg.contains("<svg") && avr_r.svg.contains("ДГУ") && !avr_r.kits.is_empty());
        let meta = models::ProjectMeta { project: "АВР-01".into(), object: "Котельная".into(), customer: "ООО Тепло".into(), author: "Инженер".into() };
        let avr_dxf = dxf::build_avr_dxf(&cat, &wizards::avr::AvrReq {
            scheme: "2to2".into(), current_a: 160.0, poles: "3P".into(),
            arch: "ats".into(), ctrl: "plc".into(), ups_ctrl: true, add_cab: true,
        }, &meta);
        assert!(avr_dxf.contains("AC1024") && avr_dxf.contains("СЕКЦИЯ 1") && avr_dxf.trim_end().ends_with("EOF"));

        // 3. Selectivity & TCC Curves: MCCB LSI 250A vs MCB C16 should be FULL selectivity up to 3.5 kA; C32 vs C16 should NOT be full!
        let sel_ok = wizards::selectivity::calc_selectivity(&cat, &wizards::selectivity::SelReq {
            up_kind: "mccb_lsi".into(), up_in_a: 250.0, up_isd_mult: 6.0, up_tsd_s: 0.2,
            dn_kind: "mcb_c".into(), dn_in_a: 16.0, ik3_ka: 3.5, ik1_ka: 0.85, cable_cs: 2.5, cable_mat: "cu_pvc".into(),
        });
        assert_eq!(sel_ok.verdict, "full", "MCCB LSI 250A vs C16 should be full selectivity, got: {:?}", sel_ok);
        assert!(sel_ok.cable_thermal_ok && sel_ok.ik1_trip_ok && sel_ok.svg.contains("<polygon"));

        let sel_bad = wizards::selectivity::calc_selectivity(&cat, &wizards::selectivity::SelReq {
            up_kind: "mcb_c".into(), up_in_a: 32.0, up_isd_mult: 6.0, up_tsd_s: 0.2,
            dn_kind: "mcb_c".into(), dn_in_a: 16.0, ik3_ka: 4.5, ik1_ka: 0.12, cable_cs: 2.5, cable_mat: "cu_pvc".into(),
        });
        assert_ne!(sel_bad.verdict, "full");
        assert!(!sel_bad.ik1_trip_ok, "expected PUE 1.7.79 violation for Ik1=120A with C16 (mag_hi=160A)");
    }

    #[test]
    fn v080_74_brands_wiring_lighting_calcs12_and_9file_bundle() {
        let cat = load_test_catalog();
        // 1. 6 new brands (74 total) with verified official URLs
        for b in ["vs", "sp", "ra", "sv", "rd", "ea"] {
            let cnt = cat.brand_counts.get(b).copied().unwrap_or(0);
            assert!(cnt >= 5, "expected >=5 items for brand {b}, got {cnt}");
        }
        for c_id in ["vs_drv", "sp_cab", "ra_rel", "sv_led", "rd_drv", "rd_kip", "ea_mod"] {
            assert!(!cat.cat_slice(c_id).is_empty(), "empty cat {c_id}");
            for &i in cat.cat_slice(c_id) {
                assert!(cat.items[i].u.as_deref().unwrap_or("").starts_with("http"), "missing URL for {c_id}:{}", cat.items[i].s);
            }
        }
        // Eaton FAZ-C16/1 (278558) -> RF analog
        assert!(!analogs::find_item_analogs(&cat, "ea", "278558", Some("rf_domestic"), 6).is_empty());

        // 2. Wiring E4 + Labels SVG + Passport DOCX + 9-file ZIP bundle
        let meta = models::ProjectMeta { project: "ШУ-08".into(), object: "Цех №1".into(), customer: "ООО Завод".into(), author: "Инженер".into() };
        let w = wizards::wiring::calc_wiring(&cat, &wizards::wiring::WiringReq {
            rows: vec![], title: "ШУ-08".into(), supply: "3P400".into(), ip: "IP54".into(), ctrl_v: "24DC".into(),
        });
        assert!(w.wires.len() >= 12 && w.total_wire_m > 10.0 && w.labels_svg.contains("ШУ-08") && w.psi_checks.len() == 6);
        let wx = wizards::wiring::build_wiring_xlsx(&w, &meta).expect("wiring xlsx");
        assert!(wx.len() > 1500 && &wx[0..2] == b"PK");
        let pd = docx::build_passport_docx(&w, &meta, 7).expect("passport docx");
        assert!(pd.len() > 1500 && &pd[0..2] == b"PK");
        let zip9 = api::build_project_bundle_zip(&cat, &models::ExportXlsxRequest {
            title: "ШУ-08".into(), mult: 1.0, rows: vec![], meta: meta.clone(),
        }).expect("9-file bundle");
        assert!(zip9.len() > 10_000 && &zip9[0..2] == b"PK");

        // 3. SP 52.13330 Lighting wizard + 2D SVG layout
        let lt = wizards::lighting::calc_lighting(&cat, &wizards::lighting::LightReq {
            room_type: "workshop".into(), length_m: 18.0, width_m: 12.0, mount_h_m: 4.2, work_h_m: 0.8,
            target_lux: 300.0, refl: "50_30_10".into(), kz: 1.3, fixture_kind: "arctic50".into(),
        });
        assert!(lt.total_fixtures >= 12 && lt.actual_lux >= 290.0 && lt.svg.contains("<svg") && !lt.kits.is_empty());

        // 4. Calcs Cards 11 & 12 (Anti-condensation heater + Motor start current)
        let c12 = wizards::calcs::calc_engineering(&serde_json::from_value(serde_json::json!({
            "h": 1200.0, "w": 800.0, "d": 400.0, "ht_t_min_c": -25.0, "ht_t_in_c": 5.0, "ht_p_loss_w": 40.0, "ht_outdoor": true,
            "st_kw": 22.0, "st_k_start": 6.5, "st_tx_kva": 250.0
        })).unwrap());
        assert!(c12.ht_req_w > 100.0 && c12.ht_std_w >= 150);
        assert!(c12.st_istart_a > 240.0 && c12.st_du_start_pct > 2.0);
    }

    #[test]
    fn v090_80_brands_grounding_dxf_heating_copilot_and_10file_bundle() {
        let cat = load_test_catalog();
        // 1. 6 new brands (80+ total) with verified official URLs
        assert_eq!(meta::BRANDS.len(), 88);
        for b in ["zz", "tl", "em", "ka", "im", "wi"] {
            let cnt = cat.brand_counts.get(b).copied().unwrap_or(0);
            assert!(cnt >= 5, "expected >=5 items for brand {b}, got {cnt}");
        }
        for c_id in ["zz_gnd", "tl_heat", "em_kip", "ka_exi", "im_ups", "wi_kip"] {
            assert!(!cat.cat_slice(c_id).is_empty(), "empty cat {c_id}");
            for &i in cat.cat_slice(c_id) {
                assert!(cat.items[i].u.as_deref().unwrap_or("").starts_with("http"), "missing URL for {c_id}:{}", cat.items[i].s);
            }
        }
        // WIKA A-10 -> RF analog (Метран / Ридан / ЭМИС / ЭЛЕМЕР / ОВЕН)
        assert!(!analogs::find_item_analogs(&cat, "wi", "A-10-10BAR", Some("rf_domestic"), 6).is_empty());

        // 2. Grounding PUE-7 + LPS + AutoCAD R2010 DXF
        let g_req = wizards::grounding::GroundingReq {
            rho: 100.0, climate_zone: 2, target_r: 4.0, layout: "triangle".into(),
            rod_len_m: 6.0, rod_dia_mm: 14.0, rod_count: 6, spacing_m: 6.0, depth_m: 0.7,
            add_lps: true, lps_mast_h_m: 15.0, lps_obj_h_m: 6.0,
        };
        let g = wizards::grounding::calc_grounding(&cat, &g_req);
        assert!(g.r_total > 0.5 && g.r_total < 8.0 && g.lps_rx_m > 10.0 && g.svg.contains("<svg") && g.kits.len() >= 2);
        let meta = models::ProjectMeta { project: "ЭГ-09".into(), object: "ТП-1".into(), customer: "ООО Энерго".into(), author: "Инженер".into() };
        let g_dxf = dxf::build_grounding_dxf(&cat, &g_req, &meta);
        assert!(g_dxf.contains("AC1024") && g_dxf.contains("ZANDZ") && g_dxf.trim_end().ends_with("EOF"));

        // 3. Pipe Heat-Tracing wizard (SST / Teploluxe)
        let h = wizards::heating::calc_heating(&cat, &wizards::heating::HeatingReq {
            dn_mm: 89.0, length_m: 35.0, insul_mm: 40.0, insul_type: "mineral".into(),
            t_maint_c: 5.0, t_amb_c: -30.0, kz: 1.25, valves: 3, flanges: 4, supports: 8, zone: "ind".into(),
        });
        assert!(h.q_loss_w_m > 12.0 && h.q_loss_w_m < 35.0 && h.cable_len_m >= 40 && h.kits.len() >= 2 && h.svg.contains("<svg"));

        // 4. Smart Co-Pilot v0.9 rules: HEAT_TRACE_RCD + EXI_BARRIER_SUGGEST
        let hints = companion::analyze_spec_hints(&cat, &[
            models::ExportRow { b: "tl".into(), s: "25НТМ2-БТ".into(), n: "Кабель греющий промышленный саморегулирующийся ССТ 25НТМ2-БТ".into(), role: "".into(), q: 35.0, p: Some(820.0), u: "".into() },
            models::ExportRow { b: "em".into(), s: "ЭМИС-МАСС 260-DN25".into(), n: "Расходомер массовый кориолисовый ЭМИС-МАСС 260 (Exd)".into(), role: "".into(), q: 1.0, p: Some(285000.0), u: "".into() },
        ]);
        assert!(hints.iter().any(|x| x.id == "HEAT_TRACE_RCD"), "expected HEAT_TRACE_RCD hint");
        assert!(hints.iter().any(|x| x.id == "EXI_BARRIER_SUGGEST"), "expected EXI_BARRIER_SUGGEST hint");
    }

    #[test]
    fn v100_milestone_search_layout_fix_price_filter_bom_diff_and_dashboard() {
        let cat = load_test_catalog();

        // 1. Smart Search v2: RU -> EN keyboard layout recovery ("рвк-60-24" -> "hdr-60-24")
        assert_eq!(catalog::flip_kbd_layout("рвк-60-24"), "hdr-60-24");
        let res_fix = cat.search(&models::SearchParams {
            q: "рвк-60-24".into(),
            cat: String::new(), brand: String::new(), series: String::new(),
            only_priced: false, hide_gone: false, issues_only: false,
            sort: "def".into(), page: 1, limit: 10,
            filters: String::new(), ranges: String::new(), used_acc: String::new(),
            pmin: None, pmax: None,
        });
        assert_eq!(res_fix.auto_corrected_q.as_deref(), Some("hdr-60-24"));
        assert!(res_fix.total >= 1 && res_fix.items.iter().any(|x| x.s == "HDR-60-24"));

        // 2. Price range filter (pmin / pmax)
        let res_pr = cat.search(&models::SearchParams {
            q: String::new(),
            cat: "mcb".into(), brand: String::new(), series: String::new(),
            only_priced: true, hide_gone: false, issues_only: false,
            sort: "price_asc".into(), page: 1, limit: 20,
            filters: String::new(), ranges: String::new(), used_acc: String::new(),
            pmin: Some(1000.0), pmax: Some(3000.0),
        });
        assert!(res_pr.total >= 5);
        for it in &res_pr.items {
            let p = it.p.expect("priced item");
            assert!((1000.0..=3000.0).contains(&p), "price {p} out of [1000, 3000]");
        }

        // 3. BOM Revision Diff
        let base_rows = vec![
            models::ExportRow { b: "mw".into(), s: "HDR-60-24".into(), n: "БП Mean Well HDR-60-24".into(), role: "".into(), q: 1.0, p: Some(3200.0), u: "".into() },
            models::ExportRow { b: "cw".into(), s: "CTS2.5UN".into(), n: "Клемма CTS2.5UN".into(), role: "".into(), q: 10.0, p: Some(50.0), u: "".into() },
            models::ExportRow { b: "zz".into(), s: "ZZ-6".into(), n: "Заземление ZZ-6".into(), role: "".into(), q: 1.0, p: Some(14900.0), u: "".into() },
        ];
        let curr_rows = vec![
            models::ExportRow { b: "mw".into(), s: "HDR-60-24".into(), n: "БП Mean Well HDR-60-24".into(), role: "".into(), q: 2.0, p: Some(3200.0), u: "".into() },
            models::ExportRow { b: "cw".into(), s: "CTS2.5UN".into(), n: "Клемма CTS2.5UN".into(), role: "".into(), q: 10.0, p: Some(50.0), u: "".into() },
            models::ExportRow { b: "ka".into(), s: "КА5131Ex".into(), n: "Барьер КА5131Ex".into(), role: "".into(), q: 2.0, p: Some(9850.0), u: "".into() },
        ];
        let diff = audit::diff_bom(&cat, &audit::BomDiffReq {
            base_name: "Рев. 1".into(), curr_name: "Рев. 2".into(),
            base_rows, curr_rows: curr_rows.clone(), base_mult: 1.0, curr_mult: 1.0,
        });
        assert_eq!(diff.added.len(), 1);
        assert_eq!(diff.removed.len(), 1);
        assert_eq!(diff.changed.len(), 1);
        assert_eq!(diff.unchanged_count, 1);
        assert!((diff.delta_total - (3200.0 + 19700.0 - 14900.0)).abs() < 0.1);
        assert!(diff.summary_text.contains("КА5131Ex") && diff.summary_text.contains("ZZ-6"));

        // 4. Project Readiness Dashboard (0-100% score + 10 bundle deliverables)
        let dash = audit::project_dashboard(&cat, &audit::ProjectDashboardReq {
            rows: curr_rows,
            mult: 1.0,
            meta: models::ProjectMeta { project: "АСУ-100".into(), object: "НПС-2".into(), customer: "ПАО Транснефть".into(), author: "ГИП".into() },
        });
        assert!(dash.score >= 50 && dash.score <= 100);
        assert_eq!(dash.checks.len(), 6);
        assert_eq!(dash.bundle_files.len(), 11);
        assert!((dash.rf_share_pct - 100.0).abs() < 0.1);
    }

    #[test]
    fn v120_real_cad_dimensions_depth_check_and_gost_2755_sld() {
        let cat = load_test_catalog();
        let meta = models::ProjectMeta {
            project: "ШУ-120".into(),
            object: "Насосная станция".into(),
            customer: "ООО Инжиниринг".into(),
            author: "ГИП".into(),
        };

        // 1. Паспортные габариты устройств (Ш×В×Г мм) и зазоры охлаждения
        let rows = vec![
            models::ExportRow { b: "i".into(), s: "ВА88-32 3P 100А".into(), n: "Выключатель в литом корпусе IEK ВА88-32 3P 100А".into(), role: "Ввод".into(), q: 1.0, p: Some(6800.0), u: String::new() },
            models::ExportRow { b: "mw".into(), s: "HDR-60-24".into(), n: "Блок питания Mean Well HDR-60-24".into(), role: "24VDC".into(), q: 1.0, p: Some(3200.0), u: String::new() },
            models::ExportRow { b: "mw".into(), s: "NDR-120-24".into(), n: "Блок питания Mean Well NDR-120-24".into(), role: "24VDC силовое".into(), q: 1.0, p: Some(5400.0), u: String::new() },
            models::ExportRow { b: "o".into(), s: "ПЛК210-03-CS".into(), n: "Контроллер ОВЕН ПЛК210-03-CS".into(), role: "ПЛК".into(), q: 1.0, p: Some(49800.0), u: String::new() },
            models::ExportRow { b: "o".into(), s: "МВ210-214".into(), n: "Модуль ввода ОВЕН МВ210-214 (32 DI)".into(), role: "Ввод DI".into(), q: 1.0, p: Some(15200.0), u: String::new() },
            models::ExportRow { b: "ka".into(), s: "КА5131Ex".into(), n: "Барьер искрозащиты КонтрАвт КА5131Ex".into(), role: "Exi".into(), q: 2.0, p: Some(9850.0), u: String::new() },
            models::ExportRow { b: "in".into(), s: "GD20-004G-4".into(), n: "Преобразователь частоты INVT GD20-004G-4 4 кВт".into(), role: "Насос М1".into(), q: 1.0, p: Some(22900.0), u: String::new() },
            models::ExportRow { b: "mr".into(), s: "Меркурий 231 AM-01".into(), n: "Счётчик электроэнергии 3Ф Меркурий 231".into(), role: "Учёт".into(), q: 1.0, p: Some(4600.0), u: String::new() },
            models::ExportRow { b: "i".into(), s: "ОПС1-C 3P".into(), n: "УЗИП IEK ОПС1-C 3P".into(), role: "УЗИП".into(), q: 1.0, p: Some(3900.0), u: String::new() },
            models::ExportRow { b: "i".into(), s: "АВДТ32 C16 30мА".into(), n: "Дифавтомат IEK АВДТ32 2P C16 30мА".into(), role: "Розетки".into(), q: 1.0, p: Some(1950.0), u: String::new() },
        ];

        let auto_lay = wizards::layout::calc_layout(&cat, &wizards::layout::LayoutReq {
            rows: rows.clone(),
            cab_h: 800.0, cab_w: 600.0, cab_d: 250.0, auto_size: true,
            ip: "IP54".into(), spare_pct: 25, add_ducts: true, add_terminals: true,
        });
        assert!(auto_lay.depth_ok && auto_lay.cab_d >= 300.0, "expected >=300mm depth for 166mm VFD, got {}", auto_lay.cab_d);
        assert!((auto_lay.max_dev_depth_mm - 166.0).abs() < 1.0, "expected 166mm VFD depth, got {}", auto_lay.max_dev_depth_mm);
        assert!(auto_lay.svg.contains("Сбоку · Г") && auto_lay.svg.contains("охл. 100 мм") && auto_lay.svg.contains("дуга 50 мм"));
        assert!(auto_lay.device_legend.iter().any(|d| d.cad_ref.contains("105×124×83")));
        assert!(auto_lay.device_legend.iter().any(|d| d.cad_ref.contains("52.5×90×54.5")));
        assert!(auto_lay.device_legend.iter().any(|d| d.cad_ref.contains("12.5×114.5×112.5")));

        // 2. Ручной слишком мелкий шкаф (Г=200 мм) должен выявить коллизию глубины!
        let shallow_lay = wizards::layout::calc_layout(&cat, &wizards::layout::LayoutReq {
            rows: rows.clone(),
            cab_h: 1000.0, cab_w: 800.0, cab_d: 200.0, auto_size: false,
            ip: "IP54".into(), spare_pct: 25, add_ducts: true, add_terminals: true,
        });
        assert!(!shallow_lay.depth_ok && shallow_lay.depth_clearance_mm < 0.0, "expected depth collision for 200mm cabinet");

        // 3. AutoCAD R2010 DXF компоновки с детализированными чертежами, видом сбоку и экспликацией
        let lay_dxf = dxf::build_layout_dxf(&cat, &wizards::layout::LayoutReq {
            rows: rows.clone(),
            cab_h: 1000.0, cab_w: 800.0, cab_d: 300.0, auto_size: true,
            ip: "IP54".into(), spare_pct: 25, add_ducts: true, add_terminals: true,
        }, &meta);
        assert!(lay_dxf.contains("AC1024") && lay_dxf.contains("ШxВxГ, мм") && lay_dxf.contains("Зазор Δ=") && lay_dxf.trim_end().ends_with("EOF"));

        // 4. Строгая однолинейная схема ГОСТ 2.702-2011 / ГОСТ 2.755-87 (SVG + DXF) с ТТ TA1 (>=100А), PEN-перемычкой TN-C-S, УЗИП, ПЧ+двигатель
        let sld_req = wizards::sld::SldReq {
            rows,
            title: "ШУ-120".into(),
            supply: "3P400".into(),
            earthing: "TN-C-S".into(),
            ks: 0.75,
            cos_phi: 0.9,
        };
        let sld = wizards::sld::calc_sld(&cat, &sld_req);
        assert!(sld.has_meter && sld.has_spd && sld.incomer.cur_a >= 100.0);
        assert!(sld.svg.contains("ГОСТ 2.755-87") && sld.svg.contains("TA1 (") && sld.svg.contains("PEN") && sld.svg.contains("A 4.0 4.0") && sld.svg.contains("№ группы / Обозначение"));
        let sld_dxf = dxf::build_sld_dxf(&cat, &sld_req, &meta);
        assert!(sld_dxf.contains("AC1024") && sld_dxf.contains("ARC\n") && sld_dxf.contains("TA1 ") && sld_dxf.contains("PEN") && sld_dxf.contains("ГОСТ 2.755-87") && sld_dxf.trim_end().ends_with("EOF"));
    }

    #[test]
    fn v130_full_url_coverage_scene3d_and_perf() {
        let cat = load_test_catalog();

        // 1. 100.0% official SKU URL coverage across ALL 311,716+ items, 88 brands, and all accessories
        assert_eq!(meta::BRANDS.len(), 88);
        assert!(cat.items.len() >= 311_000, "items={}", cat.items.len());
        assert_eq!(cat.total_with_url, cat.items.len());
        assert_eq!(cat.direct_urls + cat.sku_urls, cat.items.len());
        assert_eq!(cat.url_stats.coverage_pct, 100.0);
        assert!(cat.direct_urls >= 200_000 && cat.sku_urls >= 100_000);

        for it in &cat.items {
            let u = it.u.as_deref().expect("item must have resolved https URL");
            assert!(u.starts_with("https://"), "non-https URL on {}:{}: {u}", it.b, it.s);
            assert!(!meta::is_generic_url(u), "generic/homepage URL on {}:{}: {u}", it.b, it.s);
            assert!(
                matches!(it.uk.as_deref(), Some("direct" | "sku")),
                "invalid uk on {}:{}: {:?}",
                it.b,
                it.s,
                it.uk
            );
        }
        for acc in cat.acc.values() {
            let u = acc.u.as_deref().expect("acc must have resolved https URL");
            assert!(u.starts_with("https://") && !meta::is_generic_url(u), "bad acc URL: {u}");
            assert!(matches!(acc.uk.as_deref(), Some("direct" | "sku")));
        }

        // 2. Interactive 3D Cabinet Scene3D geometry + device URLs + shallow-depth collision
        let rows = vec![
            models::ExportRow { b: "i".into(), s: "ВА88-32 3P 100А".into(), n: "Выключатель в литом корпусе IEK ВА88-32 3P 100А".into(), role: "Ввод".into(), q: 1.0, p: Some(6800.0), u: String::new() },
            models::ExportRow { b: "o".into(), s: "ПЛК210-03-CS".into(), n: "Контроллер ОВЕН ПЛК210-03-CS".into(), role: "ПЛК".into(), q: 1.0, p: Some(49800.0), u: String::new() },
            models::ExportRow { b: "in".into(), s: "GD20-004G-4".into(), n: "Преобразователь частоты INVT GD20-004G-4 4 кВт".into(), role: "Насос".into(), q: 1.0, p: Some(22900.0), u: String::new() },
            models::ExportRow { b: "mw".into(), s: "HDR-60-24".into(), n: "Блок питания Mean Well HDR-60-24".into(), role: "БП 24В".into(), q: 1.0, p: Some(3200.0), u: String::new() },
            models::ExportRow { b: "wt".into(), s: "cMT2108X2".into(), n: "Панель оператора HMI Weintek cMT2108X2 (10.1\")".into(), role: "HMI".into(), q: 1.0, p: Some(52900.0), u: String::new() },
        ];
        let lay_ok = wizards::layout::calc_layout(&cat, &wizards::layout::LayoutReq {
            rows: rows.clone(),
            cab_h: 1000.0, cab_w: 800.0, cab_d: 300.0, auto_size: true,
            ip: "IP54".into(), spare_pct: 25, add_ducts: true, add_terminals: true,
        });
        let s3d = &lay_ok.scene_3d;
        assert!(s3d.depth_ok && (s3d.plate_offset_mm - 22.0).abs() < 0.1);
        assert!(!s3d.ducts.is_empty() && !s3d.rails_3d.is_empty() && !s3d.devices.is_empty());
        assert!(!s3d.door_cutouts.is_empty() && s3d.terminals.is_some() && !s3d.glands.is_empty());
        for d in &s3d.devices {
            assert!(d.url.starts_with("https://") && !meta::is_generic_url(&d.url), "bad 3D device URL on {}: {}", d.sku, d.url);
            assert!(d.uk == "direct" || d.uk == "sku", "bad 3D device uk on {}: {}", d.sku, d.uk);
            assert!(d.w_mm > 0.0 && d.h_mm > 0.0 && d.d_mm > 0.0);
        }
        for row in &lay_ok.device_legend {
            assert!(row.url.starts_with("https://"), "bad legend URL on {}: {}", row.sku, row.url);
        }

        let lay_shallow = wizards::layout::calc_layout(&cat, &wizards::layout::LayoutReq {
            rows,
            cab_h: 1000.0, cab_w: 800.0, cab_d: 200.0, auto_size: false,
            ip: "IP54".into(), spare_pct: 25, add_ducts: true, add_terminals: true,
        });
        assert!(!lay_shallow.scene_3d.depth_ok && lay_shallow.scene_3d.depth_clearance_mm < 0.0);
        assert!(lay_shallow.scene_3d.devices.iter().any(|d| d.collision), "expected 3D collision flag on shallow 200mm cabinet");

        // 3. Fast search integrity (exact SKU, RU->EN flip, lookalike, price_asc + hide_gone)
        let r_exact = cat.search(&models::SearchParams {
            q: "6ES7214-1AG40-0XB0".into(),
            cat: String::new(), brand: String::new(), series: String::new(),
            only_priced: false, hide_gone: false, issues_only: false,
            sort: "def".into(), page: 1, limit: 10,
            filters: String::new(), ranges: String::new(), used_acc: String::new(),
            pmin: None, pmax: None,
        });
        assert_eq!(r_exact.total, 1);
        assert_eq!(r_exact.items[0].s, "6ES7214-1AG40-0XB0");
        assert!(r_exact.items[0].u.as_deref().unwrap_or("").starts_with("https://"));
        assert!(matches!(r_exact.items[0].uk.as_deref(), Some("direct" | "sku")));
        assert!(r_exact.took_us < 100_000, "exact SKU search too slow: {}us", r_exact.took_us);
    }

    #[test]
    fn v140_88_brands_ups_hvac_calcs14_wire3d_and_11file_bundle() {
        let cat = load_test_catalog();

        // 1. 88 unique industrial brands, 100.00% direct-to-SKU URL coverage, and all 8 new + 3 enriched brands
        assert_eq!(meta::BRANDS.len(), 88);
        let mut seen_b = std::collections::HashSet::new();
        for b in meta::BRANDS {
            assert!(seen_b.insert(b.id), "duplicate brand id {}", b.id);
        }
        assert!(cat.items.len() >= 311_700, "items={}", cat.items.len());
        assert_eq!(cat.total_with_url, cat.items.len());
        assert_eq!(cat.url_stats.coverage_pct, 100.0);
        for new_b in ["pm", "iv", "sl", "vt", "vz", "rm", "gt", "mz"] {
            let cnt = cat.brand_counts.get(new_b).copied().unwrap_or(0);
            assert!(cnt >= 10, "expected >=10 items for {new_b}, got {cnt}");
        }
        for (b, s) in [
            ("m", "PLC-M-CPU-1410R-DC"),
            ("m", "M680-33E040TM"),
            ("el", "АИР-10H-ДИ-1.6"),
            ("el", "ЭЛЕМЕР-БРИЗ-АИ"),
            ("t", "НШВИ-2.5-8"),
            ("t", "MG20-IP68-КВТ"),
        ] {
            let it = cat.find_bs(b, s).unwrap_or_else(|| panic!("missing {b}:{s}"));
            assert!(it.p.is_some(), "missing price on {b}:{s}");
            assert!(it.u.as_deref().unwrap_or("").starts_with("https://"));
        }

        // 2. Wizard #25: UPS & Stabilizers (online + stab, autonomy curve, SVG, 100% priced Kits)
        let u_on = wizards::ups::calc_ups(&cat, &serde_json::from_value(serde_json::json!({
            "mode": "ups_online", "phases": "1P", "load_w": 1500.0, "autonomy_min": 30.0
        })).unwrap());
        assert!(u_on.rec_kva >= 2.0 && u_on.bat_total_qty >= 3 && u_on.autonomy_curve.len() == 4);
        assert!(u_on.svg.contains("<svg") && u_on.kits.len() >= 2);
        assert!(u_on.kits.iter().any(|k| k.bom.iter().any(|r| r.b == "sl")));
        assert!(u_on.kits.iter().all(|k| k.unpriced == 0), "UPS kits should be 100% priced");

        let u_st = wizards::ups::calc_ups(&cat, &serde_json::from_value(serde_json::json!({
            "mode": "stab", "phases": "1P", "load_w": 2200.0
        })).unwrap());
        assert!(u_st.rec_kva >= 3.0 && u_st.svg.contains("<svg") && !u_st.kits.is_empty());

        // 3. Wizard #26: HVAC Ventilation & ITP (vent_water + itp_heat, I/O, P&ID SVG, 100% priced Kits)
        let hv_v = wizards::hvac::calc_hvac(&cat, &serde_json::from_value(serde_json::json!({
            "system_type": "vent_water", "supply_kw": 4.0, "supply_vfd": true, "exhaust_kw": 2.2, "has_recup": true
        })).unwrap());
        assert!(hv_v.io.total >= 10 && hv_v.svg.contains("<svg") && hv_v.kits.len() >= 2);
        assert!(hv_v.kits.iter().all(|k| k.unpriced == 0), "HVAC vent kits should be 100% priced");

        let hv_i = wizards::hvac::calc_hvac(&cat, &serde_json::from_value(serde_json::json!({
            "system_type": "itp_heat", "supply_kw": 3.0, "pump_reserve": true, "has_heat_meter": true
        })).unwrap());
        assert!(hv_i.svg.contains("<svg") && hv_i.kits.iter().any(|k| k.bom.iter().any(|r| r.b == "vz")));
        assert!(hv_i.kits.iter().all(|k| k.unpriced == 0), "HVAC ITP kits should be 100% priced");

        // 4. Calcs Cards 13 & 14 (Transformer TMG 10/0.4 kV + KVT PG/MG Glands & Lugs)
        let c14 = wizards::calcs::calc_engineering(&wizards::calcs::CalcsReq {
            tx_p_kw: 320.0, tx_cos: 0.88, tx_kz_target: 0.75, tx_n_units: 1,
            gl_cable_od_mm: 14.5, gl_core_cs_mm2: 16.0, gl_core_mat: "cu_flex".into(), gl_thread: "mg".into(),
            ..Default::default()
        });
        assert_eq!(c14.tx_std_kva, 630);
        assert_eq!(c14.tx_ct_ratio, "600/5 А");
        assert!(c14.gl_gland_size.contains("MG25") && c14.gl_lug_code.contains("НШВИ") && c14.gl_heatshrink.contains("ТУТ"));

        // 5. 3D Wire Routing (GOST R 50462) + v1.4.0 New Brand CAD Dimensions
        let mk_row = |b: &str, s: &str, role: &str| {
            let it = cat.find_bs(b, s).unwrap_or_else(|| panic!("missing {b}:{s}"));
            models::ExportRow {
                b: it.b.clone(), s: it.s.clone(), n: it.n.clone(),
                role: role.into(), q: 1.0, p: it.p, u: it.u.clone().unwrap_or_default(),
            }
        };
        let bom_v14 = vec![
            mk_row("k", "144412", "Ввод"),
            mk_row("m", "PLC-M-CPU-1410R-DC", "ПЛК ONI"),
            mk_row("iv", "IBD402M43B", "ПЧ притока"),
            mk_row("el", "ЭЛЕМЕР-БРИЗ-АИ", "Барьер Exi"),
            mk_row("pm", "БЗК-М-220", "Котельная"),
            mk_row("vz", "ТСРВ-043", "УУТЭ"),
            mk_row("mz", "MC8.32", "ИТП контроллер"),
        ];
        let lay = wizards::layout::calc_layout(&cat, &wizards::layout::LayoutReq {
            rows: bom_v14.clone(), cab_h: 1000.0, cab_w: 800.0, cab_d: 300.0, auto_size: true,
            ip: "IP54".into(), spare_pct: 25, add_ducts: true, add_terminals: true,
        });
        assert!(!lay.scene_3d.wires.is_empty(), "expected 3D wire routes in scene_3d.wires");
        assert!(lay.scene_3d.devices.len() >= 6, "expected v1.4.0 brand devices placed in 3D");

        // 6. Smart Co-Pilot Rules 16–18
        let hints = companion::analyze_spec_hints(&cat, &bom_v14);
        assert!(hints.iter().any(|h| h.id == "UPS_STAB_SUGGEST"), "Rule 16 missing");
        assert!(hints.iter().any(|h| h.id == "KVT_LUGS_GLANDS"), "Rule 17 missing");

        let hints_itp = companion::analyze_spec_hints(&cat, &[mk_row("mz", "MC8.32", "Контроллер ИТП")]);
        assert!(hints_itp.iter().any(|h| h.id == "ITP_HVAC_METERING"), "Rule 18 missing");

        // 7. Dashboard (11 unique bundle files + 18 rules) & 11-file ZIP Bundle with UTF-8 BOM CSV
        let meta = models::ProjectMeta {
            project: "ШУ-140".into(), object: "ИТП и Венткамера".into(),
            customer: "ООО ПромАвтоматика".into(), author: "ГИП".into(),
        };
        let dash = audit::project_dashboard(&cat, &audit::ProjectDashboardReq {
            rows: bom_v14.clone(), mult: 1.0, meta: meta.clone(),
        });
        assert_eq!(dash.bundle_files.len(), 11);
        assert!(dash.checks.iter().any(|c| c.title.contains("18 правил")));

        let zip_bytes = api::build_project_bundle_zip(&cat, &models::ExportXlsxRequest {
            title: "ШУ-140".into(), mult: 1.0, rows: bom_v14, meta,
        }).expect("11-file bundle zip");
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(zip_bytes)).expect("valid zip");
        assert_eq!(archive.len(), 11, "expected exactly 11 files in v1.4.0 ZIP bundle");
        let mut csv_entry = archive.by_name("11_Svodka_Ssylok_Postavshchikam.csv").expect("11th csv file");
        let mut csv_raw = Vec::new();
        std::io::Read::read_to_end(&mut csv_entry, &mut csv_raw).expect("read csv");
        assert!(csv_raw.starts_with(&[0xEF, 0xBB, 0xBF]), "CSV must have UTF-8 BOM");
        let csv_txt = std::str::from_utf8(&csv_raw[3..]).expect("valid utf-8 csv");
        assert!(csv_txt.contains("https://www.promav.ru") && csv_txt.contains("https://innovert.ru") && csv_txt.contains("https://www.vzljot.ru"));
    }
}
