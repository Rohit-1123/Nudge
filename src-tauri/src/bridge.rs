//! Local WebSocket for the browser extension: loopback only, extension origins only, token first.
use crate::{blocker, focus::App, db, rules, win};
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use serde_json::json;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};
use tokio::{net::{TcpListener, TcpStream}, sync::mpsc, time};
use tokio_tungstenite::{
    accept_hdr_async_with_config,
    tungstenite::{
        handshake::server::{ErrorResponse, Request, Response},
        http::StatusCode,
        protocol::WebSocketConfig,
        Message,
    },
};

/// Debug builds can move it, so a test copy runs beside the installed app.
pub fn port() -> u16 {
    let test = if cfg!(debug_assertions) { std::env::var("NUDGE_PORT").ok() } else { None };
    test.and_then(|p| p.parse().ok()).unwrap_or(47821)
}

/// Leaves the code beside the extension, so loading that folder is the whole setup.
/// Web pages can't read it: the manifest exposes no files to them.
pub fn share_token(app: &AppHandle) {
    if cfg!(debug_assertions) {
        return; // the development folder is the repository
    }
    let token = db::get::<String>(&app.state::<App>().db.lock().unwrap(), "token");
    let file = app.path().resource_dir().map(|d| d.join("extension").join("pairing.json"));
    if let Ok(f) = file {
        if let Err(e) = std::fs::write(f, json!({ "token": token }).to_string()) {
            log!("automatic pairing is off: {e}");
        }
    }
}

/// True when websites are on the blocklist but no browser is connected to enforce it.
pub fn blind(app: &AppHandle) -> bool {
    let st = app.state::<App>();
    let rules = db::rules(&st.db.lock().unwrap()).unwrap_or_default();
    st.browsers.lock().unwrap().is_empty() && rules.iter().any(|r| r.enabled && !r.allow && r.kind == "site")
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", rename_all_fields = "camelCase")]
enum Incoming {
    Hello { token: String },
    Hit { tab_id: i64, address: String, index: u32, count: u32 },
    Pong,
}

pub fn serve(app: AppHandle) {
    share_token(&app);
    let port = port();
    tauri::async_runtime::spawn(async move {
        let listener = loop {
            let (l, problem) = match TcpListener::bind(("127.0.0.1", port)).await {
                Ok(l) => (Some(l), None),
                Err(e) => (None, Some(format!("Another program is using port {port} ({e}). Close it and Nudge will connect within a minute."))),
            };
            let old = std::mem::replace(&mut *app.state::<App>().bridge_error.lock().unwrap(), problem.clone());
            if old != problem {
                if let Some(p) = &problem {
                    log!("{p}");
                }
                let _ = app.emit("bridge", ());
            }
            match l {
                Some(l) => break l,
                None => time::sleep(Duration::from_secs(30)).await,
            }
        };
        loop {
            match listener.accept().await {
                Ok((stream, from)) => {
                    let app = app.clone();
                    tauri::async_runtime::spawn(async move { client(app, stream, from.port()).await });
                }
                Err(_) => time::sleep(Duration::from_millis(500)).await,
            }
        }
    });
}

/// What the extension needs right now: nothing at all unless a focus session is running.
fn state(app: &AppHandle) -> String {
    let st = app.state::<App>();
    let (active, category) = {
        let core = st.core.lock().unwrap();
        let cat = core.timer.session.as_ref().map(|s| s.category.clone()).unwrap_or_default();
        (core.timer.focusing(), cat)
    };
    let rules = if active { blocker::rules_now(app) } else { vec![] };
    let rules: Vec<_> = rules
        .iter()
        .filter(|r| rules::applies(r, "site", &category))
        .map(|r| json!({ "pattern": r.pattern, "allow": r.allow }))
        .collect();
    json!({ "type": "state", "active": active, "rules": rules, "version": app.package_info().version.to_string() }).to_string()
}

fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |d, (x, y)| d | (x ^ y)) == 0
}

async fn client(app: AppHandle, stream: TcpStream, from: u16) {
    #[allow(clippy::result_large_err)]
    let check = |req: &Request, res: Response| -> Result<Response, ErrorResponse> {
        let origin = req.headers().get("origin").and_then(|o| o.to_str().ok()).unwrap_or("");
        if origin.starts_with("chrome-extension://") {
            return Ok(res);
        }
        let mut no = ErrorResponse::new(None);
        *no.status_mut() = StatusCode::FORBIDDEN;
        Err(no)
    };
    let cfg = WebSocketConfig::default().max_message_size(Some(16 * 1024)).max_frame_size(Some(16 * 1024));
    let shake = accept_hdr_async_with_config(stream, check, Some(cfg));
    let Ok(Ok(mut ws)) = time::timeout(Duration::from_secs(5), shake).await else { return };

    let hello = time::timeout(Duration::from_secs(5), ws.next()).await;
    let expected = db::get::<String>(&app.state::<App>().db.lock().unwrap(), "token").unwrap_or_default();
    let paired = matches!(&hello, Ok(Some(Ok(Message::Text(t))))
        if matches!(serde_json::from_str(t), Ok(Incoming::Hello { token }) if !expected.is_empty() && same(&token, &expected)));
    if !paired {
        let _ = ws.send(Message::text(json!({ "type": "denied" }).to_string())).await;
        let _ = ws.close(None).await;
        return;
    }

    let st = app.state::<App>();
    let mut changed = st.bridge.subscribe();
    let (tx, mut replies) = mpsc::unbounded_channel::<String>();
    let exe = win::peer_exe(from, port()).unwrap_or_default();
    st.browsers.lock().unwrap().push(exe.clone());
    let _ = app.emit("bridge", ());

    // Traffic under every 30 s keeps the extension's worker alive while it is connected.
    let mut beat = time::interval(Duration::from_secs(20));
    beat.tick().await;
    let mut out = Some(state(&app));
    loop {
        if let Some(text) = out.take() {
            if ws.send(Message::text(text)).await.is_err() {
                break;
            }
        }
        tokio::select! {
            m = ws.next() => match m {
                Some(Ok(Message::Text(t))) => {
                    if let Ok(Incoming::Hit { tab_id, address, index, count }) = serde_json::from_str(&t) {
                        let (app, reply) = (app.clone(), tx.clone());
                        let tab = blocker::Target::Tab { id: tab_id, index, count, reply };
                        std::thread::spawn(move || blocker::hit(&app, &address, tab));
                    }
                }
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                Some(Ok(_)) => {}
            },
            r = changed.recv() => match r {
                // A new token drops everyone who paired with the old one.
                Ok(true) => break,
                _ => out = Some(state(&app)),
            },
            Some(text) = replies.recv() => out = Some(text),
            _ = beat.tick() => out = Some(json!({ "type": "ping" }).to_string()),
        }
    }
    {
        let mut all = st.browsers.lock().unwrap();
        if let Some(i) = all.iter().position(|b| *b == exe) {
            all.swap_remove(i);
        }
    }
    let _ = app.emit("bridge", ());
}
