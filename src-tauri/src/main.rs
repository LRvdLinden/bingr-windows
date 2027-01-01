// Bingr voor Windows: een lichte schil (Tauri v2, WebView2) rond de webspeler op https://bingr.online/web/
// (het adres staat in ui/app.js).
//
// - Start op de lokale pagina ui/index.html; die gaat door naar de webspeler zodra bingr.online bereikbaar is en toont
//   anders een offline-melding (met automatisch opnieuw proberen). Valt de verbinding later weg (laden mislukt), dan
//   komt dezelfde melding terug (WebView2 NavigationCompleted).
// - In het venster blijven alleen de webspeler en de accountpagina's van bingr.online; andere links (support, betalen,
//   Trakt, Plex, TMDb …) openen in de standaardbrowser.
// - Volledig scherm: het HTML5-volledig-scherm van de speler maakt ook het venster volledig scherm (WebView2
//   ContainsFullScreenElementChanged); F11 zet de hele pagina volledig scherm (inject.js).
// - Mediatoetsen (afspelen/pauze, stop, volgende, vorige) gaan naar de MediaSession-acties van de speler (inject.js). De
//   globale sneltoetsen liggen alleen bij Bingr zolang het venster focus heeft of er iets afspeelt (WebView2
//   IsDocumentPlayingAudio; media.rs). Daarbuiten zijn ze vrij voor Spotify e.d.
// - Eén exemplaar tegelijk; venstergrootte en -positie worden onthouden.
// Geen IPC: de pagina's krijgen geen toegang tot Tauri-commando's (geen capabilities).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::webview::{NewWindowResponse, PageLoadEvent};
use tauri::{AppHandle, Manager, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Shortcut, ShortcutState};
use tauri_plugin_opener::OpenerExt;

mod media;
mod nav;
use nav::{external_ok, in_app, is_local, server_error, show_offline};
use std::sync::atomic::{AtomicBool, Ordering};

const MAIN: &str = "main";
const INJECT: &str = include_str!("inject.js");
const KEYS: [(Code, &str); 4] = [
    (Code::MediaPlayPause, "playpause"),
    (Code::MediaStop, "stop"),
    (Code::MediaTrackNext, "next"),
    (Code::MediaTrackPrevious, "prev"),
];

// toestand voor de globale mediatoetsen (media.rs): venster heeft focus, er speelt iets, de toetsen zijn nu van ons
static FOCUSED: AtomicBool = AtomicBool::new(true);
static PLAYING: AtomicBool = AtomicBool::new(false);
static GRABBED: AtomicBool = AtomicBool::new(false);

/// Externe links naar de standaardbrowser (alleen http/https/mailto).
fn open_external(app: &AppHandle, u: &Url) {
    if external_ok(u) {
        let _ = app.opener().open_url(u.as_str(), None::<&str>);
    }
}

fn offline_url() -> Url {
    #[cfg(windows)]
    let base = "http://tauri.localhost/index.html";
    #[cfg(not(windows))]
    let base = "tauri://localhost/index.html";
    Url::parse(&format!("{base}?offline=1")).expect("offline-url")
}

/// Logboek voor de rooktest in CI (BINGR_DEBUG_LOG=<bestand>): alleen geladen adressen, zonder query. Alleen in debug-builds en
/// in de aparte rooktest-build (`--features smoke-log`, zie .github/workflows/build.yml); de installer die gebruikers krijgen
/// heeft dit niet (build 235).
#[cfg(any(debug_assertions, feature = "smoke-log"))]
fn debug_log(line: &str) {
    if let Ok(p) = std::env::var("BINGR_DEBUG_LOG") {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) {
            let _ = writeln!(f, "{line}");
        }
    }
}

#[cfg(not(any(debug_assertions, feature = "smoke-log")))]
fn debug_log(_line: &str) {}

/// Mediatoetsen vastleggen of vrijgeven volgens media::step (op de hoofdthread: RegisterHotKey hoort daar).
fn sync_shortcuts(app: &AppHandle) {
    let a = app.clone();
    let _ = app.run_on_main_thread(move || {
        let gs = a.global_shortcut();
        match media::step(GRABBED.load(Ordering::SeqCst), FOCUSED.load(Ordering::SeqCst), PLAYING.load(Ordering::SeqCst)) {
            media::Step::Register => {
                for (code, _) in KEYS {
                    // een andere app kan een toets al hebben; fout = stil overslaan
                    match gs.register(Shortcut::new(None, code)) {
                        Ok(()) => debug_log(&format!("shortcut {code:?} ok")),
                        Err(e) => debug_log(&format!("shortcut {code:?} niet vrij: {e}")),
                    }
                }
                GRABBED.store(true, Ordering::SeqCst);
            }
            media::Step::Unregister => {
                for (code, _) in KEYS {
                    if gs.is_registered(Shortcut::new(None, code)) {
                        let _ = gs.unregister(Shortcut::new(None, code));
                    }
                }
                debug_log("shortcuts vrijgegeven");
                GRABBED.store(false, Ordering::SeqCst);
            }
            media::Step::Keep => {}
        }
    });
}

fn media_key(app: &AppHandle, action: &str) {
    debug_log(&format!("media {action}"));
    if let Some(w) = app.get_webview_window(MAIN) {
        let _ = w.eval(format!("window.__bingrMediaKey && window.__bingrMediaKey('{action}')"));
    }
}

fn show(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(MAIN) {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

#[cfg(windows)]
fn hook_webview2(win: &WebviewWindow) {
    use webview2_com::{
        ContainsFullScreenElementChangedEventHandler, IsDocumentPlayingAudioChangedEventHandler, NavigationCompletedEventHandler,
    };
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2NavigationCompletedEventArgs2, ICoreWebView2_8,
        COREWEBVIEW2_WEB_ERROR_STATUS, COREWEBVIEW2_WEB_ERROR_STATUS_CANNOT_CONNECT,
        COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_COMMON_NAME_IS_INCORRECT, COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_EXPIRED,
        COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_IS_INVALID, COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_REVOKED,
        COREWEBVIEW2_WEB_ERROR_STATUS_CLIENT_CERTIFICATE_CONTAINS_ERRORS,
        COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_ABORTED, COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_RESET,
        COREWEBVIEW2_WEB_ERROR_STATUS_DISCONNECTED, COREWEBVIEW2_WEB_ERROR_STATUS_HOST_NAME_NOT_RESOLVED,
        COREWEBVIEW2_WEB_ERROR_STATUS_SERVER_UNREACHABLE, COREWEBVIEW2_WEB_ERROR_STATUS_TIMEOUT,
    };
    use windows_core::{Interface, BOOL};

    let w = win.clone();
    let _ = win.with_webview(move |pw| unsafe {
        let Ok(core) = pw.controller().CoreWebView2() else { return };

        // HTML5-volledig-scherm van de speler -> venster volledig scherm (en terug, ook met Esc)
        let wf = w.clone();
        let mut token = 0i64;
        let _ = core.add_ContainsFullScreenElementChanged(
            &ContainsFullScreenElementChangedEventHandler::create(Box::new(move |sender, _| {
                if let Some(s) = sender {
                    let mut fs = BOOL::default();
                    s.ContainsFullScreenElement(&mut fs)?;
                    let on = fs.as_bool();
                    debug_log(&format!("fullscreen {on}"));
                    let wf = wf.clone();
                    // niet binnen de WebView2-callback zelf: via de event loop
                    std::thread::spawn(move || {
                        let _ = wf.set_fullscreen(on);
                    });
                }
                Ok(())
            })),
            &mut token,
        );

        // laden van bingr.online mislukt (geen verbinding, TLS-/certificaatfout) of een 5xx van de server -> offline-melding
        // (de pagina probeert het vanzelf opnieuw; build 235: 5xx telt niet als online, certificaatfouten ook naar offline)
        let wn = w.clone();
        let mut token2 = 0i64;
        let _ = core.add_NavigationCompleted(
            &NavigationCompletedEventHandler::create(Box::new(move |_sender, args| {
                if let Some(a) = args {
                    let mut ok = BOOL::default();
                    a.IsSuccess(&mut ok)?;
                    let mut st = COREWEBVIEW2_WEB_ERROR_STATUS::default();
                    let mut http = 0i32;
                    if ok.as_bool() {
                        if let Ok(a2) = a.cast::<ICoreWebView2NavigationCompletedEventArgs2>() {
                            let _ = a2.HttpStatusCode(&mut http);
                        }
                    } else {
                        a.WebErrorStatus(&mut st)?;
                    }
                    let net_or_tls = [
                        COREWEBVIEW2_WEB_ERROR_STATUS_CANNOT_CONNECT,
                        COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_ABORTED,
                        COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_RESET,
                        COREWEBVIEW2_WEB_ERROR_STATUS_DISCONNECTED,
                        COREWEBVIEW2_WEB_ERROR_STATUS_HOST_NAME_NOT_RESOLVED,
                        COREWEBVIEW2_WEB_ERROR_STATUS_SERVER_UNREACHABLE,
                        COREWEBVIEW2_WEB_ERROR_STATUS_TIMEOUT,
                        COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_COMMON_NAME_IS_INCORRECT,
                        COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_EXPIRED,
                        COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_IS_INVALID,
                        COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_REVOKED,
                        COREWEBVIEW2_WEB_ERROR_STATUS_CLIENT_CERTIFICATE_CONTAINS_ERRORS,
                    ]
                    .contains(&st);
                    if !ok.as_bool() || server_error(http) {
                        debug_log(&format!("navigation-failed {} http {}", st.0, http));
                    }
                    if show_offline(ok.as_bool(), net_or_tls, http) {
                        let wn = wn.clone();
                        std::thread::spawn(move || {
                            let _ = wn.navigate(offline_url());
                        });
                    }
                }
                Ok(())
            })),
            &mut token2,
        );

        // er speelt iets (beeld met geluid): dan blijven de mediatoetsen bij Bingr, ook zonder focus (media.rs)
        let ah = w.app_handle().clone();
        if let Ok(c8) = core.cast::<ICoreWebView2_8>() {
            let mut token3 = 0i64;
            let _ = c8.add_IsDocumentPlayingAudioChanged(
                &IsDocumentPlayingAudioChangedEventHandler::create(Box::new(move |sender, _| {
                    if let Some(s) = sender {
                        if let Ok(s8) = s.cast::<ICoreWebView2_8>() {
                            let mut playing = BOOL::default();
                            s8.IsDocumentPlayingAudio(&mut playing)?;
                            PLAYING.store(playing.as_bool(), Ordering::SeqCst);
                            debug_log(&format!("playing {}", playing.as_bool()));
                            sync_shortcuts(&ah);
                        }
                    }
                    Ok(())
                })),
                &mut token3,
            );
        }
    });
}

#[cfg(not(windows))]
fn hook_webview2(_win: &WebviewWindow) {}

fn main() {
    tauri::Builder::default()
        // tweede start: het bestaande venster naar voren
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show(app)))
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, sc, ev| {
                    if ev.state() != ShortcutState::Pressed {
                        return;
                    }
                    if let Some((_, a)) = KEYS.iter().find(|(c, _)| *sc == Shortcut::new(None, *c)) {
                        media_key(app, a);
                    }
                })
                .build(),
        )
        .setup(move |app| {
            let handle = app.handle().clone();
            let nav_handle = handle.clone();
            let nw_handle = handle.clone();
            let win = WebviewWindowBuilder::new(app, MAIN, WebviewUrl::App("index.html".into()))
                .title("Bingr")
                .inner_size(1280.0, 800.0)
                .min_inner_size(480.0, 320.0)
                .background_color(tauri::window::Color(0, 0, 0, 255))
                .initialization_script(INJECT)
                .on_navigation(move |u| {
                    if in_app(u) {
                        return true;
                    }
                    open_external(&nav_handle, u);
                    false
                })
                .on_new_window(move |u, _features| {
                    // window.open / target=_blank: bingr.online-pagina's in hetzelfde venster, de rest in de browser
                    if in_app(&u) && !is_local(&u) {
                        if let Some(w) = nw_handle.get_webview_window(MAIN) {
                            let _ = w.navigate(u);
                        }
                    } else {
                        open_external(&nw_handle, &u);
                    }
                    NewWindowResponse::Deny
                })
                .on_page_load(|_w, p| {
                    if p.event() == PageLoadEvent::Finished {
                        let u = p.url();
                        debug_log(&format!("loaded {}://{}{}", u.scheme(), u.host_str().unwrap_or(""), u.path()));
                    }
                })
                .build()?;
            hook_webview2(&win);

            // mediatoetsen alleen bij focus of tijdens afspelen (media.rs): focuswissel volgen; nu heeft het venster focus
            let focus_handle = handle.clone();
            win.on_window_event(move |e| {
                if let tauri::WindowEvent::Focused(f) = e {
                    FOCUSED.store(*f, Ordering::SeqCst);
                    sync_shortcuts(&focus_handle);
                }
            });
            sync_shortcuts(&handle);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Bingr kon niet starten");
}
