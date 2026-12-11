use jellyh::assets::{mime_for, resolve_asset};

#[test]
fn sert_les_fichiers_embarques() {
    let index = resolve_asset("/www/index.html").expect("index.html embarqué");
    assert!(std::str::from_utf8(index).unwrap().contains("JellyH"));
    assert!(resolve_asset("desktop.js").is_some());
    assert!(resolve_asset("www/config.json").is_some());
}

#[test]
fn ignore_la_query_string() {
    assert!(resolve_asset("www/main.jellyfin.bundle.js?669def11d7791d1397d9").is_some());
}

#[test]
fn refuse_le_chemin_vide_et_inexistant() {
    assert!(resolve_asset("").is_none());
    assert!(resolve_asset("www/inexistant.js").is_none());
}

#[test]
fn refuse_les_evasions_de_chemin() {
    assert!(resolve_asset("www/../../etc/passwd").is_none());
    assert!(resolve_asset("/www/..%2f..%2fetc/passwd").is_none());
    assert!(resolve_asset("www/%2e%2e/etc/passwd").is_none());
    assert!(resolve_asset("www\\..\\etc\\passwd").is_none());
    assert!(resolve_asset("www/a\0b").is_none());
    assert!(resolve_asset("../assets/www/index.html").is_none());
}

#[test]
fn types_mime_par_extension() {
    assert_eq!(mime_for("x.html"), "text/html; charset=utf-8");
    assert_eq!(mime_for("x.js"), "text/javascript; charset=utf-8");
    assert_eq!(mime_for("x.css"), "text/css; charset=utf-8");
    assert_eq!(mime_for("x.json"), "application/json");
    assert_eq!(mime_for("x.png"), "image/png");
    assert_eq!(mime_for("x.woff2"), "font/woff2");
    assert_eq!(mime_for("x.webmanifest"), "application/manifest+json");
    assert_eq!(mime_for("x.bin"), "application/octet-stream");
    assert_eq!(mime_for("pasdextension"), "application/octet-stream");
}
