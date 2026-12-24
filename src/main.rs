//! JellyH pour Ubuntu — client Jellyfin natif (Rust + WebKitGTK).
//! Fenêtre GTK unique, bundle web JellyH embarqué servi en loopback,
//! raccourcis clavier, instance unique, mode smoke test headless.

mod server;

use jellyh::assets::resolve_asset;
use std::cell::Cell;
use std::env;
use std::os::unix::net::{UnixListener, UnixStream};
use std::process::exit;
use std::rc::Rc;
use std::thread;
use std::time::Duration;

use gtk::gio::ApplicationFlags;
use gtk::gdk::keys::constants as k;
use gtk::gdk::ModifierType;
use gtk::gdk_pixbuf::PixbufLoader;
use gtk::glib::Propagation;
use gtk::prelude::*;
use gtk::{Application, ApplicationWindow, WindowPosition};
use url::Url;
use wry::{WebViewBuilder, WebViewBuilderExtUnix};

/// Garde de navigation : seule l'origine exacte du serveur loopback est autorisée.
/// Une comparaison de préfixe suffirait à laisser passer « http://127.0.0.1:PORT@evil.com/ ».
fn same_origin(base: &Url, candidate: &str) -> bool {
    match Url::parse(candidate) {
        Ok(url) => {
            url.scheme() == base.scheme()
                && url.host_str() == base.host_str()
                && url.port_or_known_default() == base.port_or_known_default()
        }
        Err(_) => false,
    }
}

/// Verrou d'instance unique : socket unix dans $XDG_RUNTIME_DIR (répertoire privé
/// de l'utilisateur), avec un fil qui draine le backlog pour que la détection
/// d'instance vivante reste fiable même si beaucoup de lancements échoués se succèdent.
fn acquire_single_instance() -> bool {
    let path = match env::var("XDG_RUNTIME_DIR") {
        Ok(dir) if !dir.is_empty() => format!("{dir}/jellyh-linux.sock"),
        _ => {
            let user = env::var("USER").unwrap_or_else(|_| "utilisateur".to_string());
            format!("/tmp/jellyh-linux-{user}.sock")
        }
    };
    if let Ok(listener) = UnixListener::bind(&path) {
        drain(listener);
        return true;
    }
    if UnixStream::connect(&path).is_ok() {
        return false;
    }
    let _ = std::fs::remove_file(&path);
    match UnixListener::bind(&path) {
        Ok(listener) => {
            drain(listener);
            true
        }
        Err(_) => false,
    }
}

fn drain(listener: UnixListener) {
    thread::spawn(move || {
        for stream in listener.incoming() {
            drop(stream);
        }
    });
}

fn icon_pixbuf() -> Option<gtk::gdk_pixbuf::Pixbuf> {
    let loader = PixbufLoader::new();
    loader.write(resolve_asset("icon.png")?).ok()?;
    loader.close().ok()?;
    loader.pixbuf()
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("JellyH {} (Linux)", env!("CARGO_PKG_VERSION"));
        return;
    }
    let smoke: Option<String> = args
        .iter()
        .position(|a| a == "--smoke")
        .and_then(|i| args.get(i + 1))
        .cloned();

    if smoke.is_none() && !acquire_single_instance() {
        eprintln!("JellyH est déjà ouvert.");
        return;
    }

    // En smoke, le watchdog tue le processus si le pilote ne rend pas la main.
    if smoke.is_some() {
        thread::spawn(|| {
            thread::sleep(Duration::from_secs(240));
            eprintln!("SMOKE FAIL : délai dépassé (240 s)");
            exit(2);
        });
    }

    let port = server::start();
    let base = format!("http://127.0.0.1:{port}");
    let base_url = Url::parse(&base).expect("URL loopback invalide");
    let entry = format!("{base}/www/index.html");
    let driver: Option<String> = smoke
        .as_ref()
        .map(|url| include_str!("../tests/smoke-driver.js").replace("__FIXTURE__", url));

    let app = Application::builder()
        .application_id("fr.delaguila.jellyh")
        .flags(ApplicationFlags::NON_UNIQUE)
        .build();

    let driver_for_init = driver.clone();
    let smoke_mode = driver.is_some();
    let zoom = Rc::new(Cell::new(1.0_f64));
    let fullscreen = Rc::new(Cell::new(false));

    app.connect_activate(move |application| {
        if let Some(settings) = gtk::Settings::default() {
            settings.set_gtk_application_prefer_dark_theme(true);
        }
        let window = ApplicationWindow::new(application);
        window.set_title("JellyH");
        window.set_default_size(1280, 800);
        window.set_size_request(860, 540);
        window.set_position(WindowPosition::CenterAlways);
        if let Some(pixbuf) = icon_pixbuf() {
            window.set_icon(Some(&pixbuf));
        }

        let mut builder = WebViewBuilder::new()
            .with_url(&entry)
            .with_background_color((11, 17, 24, 255))
            .with_clipboard(true)
            .with_navigation_handler({
                let base_url = base_url.clone();
                move |url: String| same_origin(&base_url, &url)
            })
            .with_ipc_handler(move |request: wry::http::Request<String>| {
                if !smoke_mode {
                    return;
                }
                let message = request.body();
                println!("{message}");
                if message.contains(r#""type":"done""#) {
                    let failed = message
                        .split(r#""failed":"#)
                        .nth(1)
                        .and_then(|rest| rest.trim_end_matches('}').parse::<u32>().ok())
                        .unwrap_or(9);
                    println!(
                        "SMOKE {} : {} échec(s)",
                        if failed == 0 { "PASS" } else { "FAIL" },
                        failed
                    );
                    exit(if failed == 0 { 0 } else { 1 });
                }
            });
        if let Some(driver) = driver_for_init.clone() {
            builder = builder.with_initialization_script(driver);
            // Stockage jeté à chaque lancement : la connexion du test reste isolée.
            builder = builder.with_incognito(true);
        }

        let webview = Rc::new(builder.build_gtk(&window).expect("Impossible de créer la WebView"));

        let zoom_keys = zoom.clone();
        let fullscreen_keys = fullscreen.clone();
        let webview_keys = webview.clone();
        window.connect_key_press_event(move |win, event| {
            let ctrl = event.state().contains(ModifierType::CONTROL_MASK)
                || event.state().contains(ModifierType::SUPER_MASK);
            let keyval = event.keyval();
            if keyval == k::F5 {
                let _ = webview_keys.reload();
                return Propagation::Stop;
            }
            if keyval == k::F11 {
                let on = !fullscreen_keys.get();
                fullscreen_keys.set(on);
                if on {
                    win.fullscreen();
                } else {
                    win.unfullscreen();
                }
                return Propagation::Stop;
            }
            if !ctrl {
                return Propagation::Proceed;
            }
            if keyval == k::q || keyval == k::w {
                win.close();
            } else if keyval == k::r {
                let _ = webview_keys.reload();
            } else if keyval == k::equal || keyval == k::plus {
                let next = (zoom_keys.get() + 0.1).min(3.0);
                zoom_keys.set(next);
                let _ = webview_keys.zoom(next);
            } else if keyval == k::minus {
                let next = (zoom_keys.get() - 0.1).max(0.5);
                zoom_keys.set(next);
                let _ = webview_keys.zoom(next);
            } else if keyval == k::_0 {
                zoom_keys.set(1.0);
                let _ = webview_keys.zoom(1.0);
            } else {
                return Propagation::Proceed;
            }
            Propagation::Stop
        });

        window.show_all();
    });

    app.run_with_args(&Vec::<String>::new());
}