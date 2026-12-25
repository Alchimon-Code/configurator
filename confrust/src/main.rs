mod api;
mod catalog;
mod meta;
mod models;
mod wizards;
mod xlsx;

use catalog::{resolve_data_path, Catalog};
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
    no_browser: bool,
}

fn parse_args() -> CliArgs {
    let mut host = "127.0.0.1".to_string();
    let mut port = 8080u16;
    let mut data = None;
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

    let app = api::build_router(cat);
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

    fn load_test_catalog() -> Catalog {
        Catalog::load_embedded().expect("Встроенный каталог должен загружаться без ошибок")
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
        assert_eq!(meta::BRANDS.len(), 42);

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
        });
        assert!(res.total >= 1);
        assert_eq!(res.items[0].s, "6ES7214-1AG40-0XB0");
        assert!(res.items[0].p.is_some());
    }

    #[test]
    fn wizards_siemens_meanwell_delta_work() {
        let cat = load_test_catalog();
        let sig = wizards::signals::calc_signals(
            &cat,
            &wizards::signals::SignalsReq {
                di: 60, d_o: 0, ai: 0, ait: 0, ao: 0, fdi: 0, res: 0,
                out: "trans".into(), max16: false, onboard: true,
                owen_arch: "eth".into(), regul_mode: "r500".into(),
                si_mode: "s1200".into(), red: false, paz: false,
            },
        );
        assert_eq!(sig.kits.len(), 8);
        let si = sig.kits.iter().find(|k| k.id == "siemens").expect("siemens kit");
        assert!(si.bom.iter().any(|r| r.s.starts_with("6ES7214")));
        assert!(si.bom.iter().any(|r| r.s.starts_with("6ES7221")));

        let drv = wizards::drive::calc_drive(
            &cat,
            &wizards::drive::DriveReq {
                kw: 4.0, phs: "3Ф 380В".into(), duty: "norm".into(),
                mode: "vfd".into(), add_cb: true, add_motor: false,
            },
        );
        assert!(drv.kits.iter().any(|k| k.brand == "si"));
        assert!(drv.kits.iter().any(|k| k.brand == "dl"));

        let eui = wizards::led_eui::calc_eui(
            &cat,
            &wizards::led_eui::EuiReq {
                tab: "led".into(), sock: 12, sw1: 4, sw2: 2, f1: 6, f2: 4,
                color: "white".into(), led_len: 15.0, led_wpm: 14.4,
                led_v: 24, led_res: 25.0, psu_type: "din".into(), led_dim: "none".into(),
            },
        );
        let mw = eui.kits.iter().find(|k| k.brand == "mw").expect("mw kit");
        assert!(mw.bom.iter().any(|r| r.s == "NDR-480-24"));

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

        let xbytes = xlsx::build_xlsx(&models::ExportXlsxRequest {
            title: "Test".into(),
            mult: 1.0,
            rows: vec![models::ExportRow {
                b: "si".into(), s: "6ES7214-1AG40-0XB0".into(),
                n: "CPU 1214C".into(), role: "ЦПУ".into(), q: 1.0,
                p: Some(51219.0), u: "https://www.siemens-pro.ru".into(),
            }],
        }).expect("xlsx ok");
        assert_eq!(&xbytes[0..2], b"PK");
    }
}
