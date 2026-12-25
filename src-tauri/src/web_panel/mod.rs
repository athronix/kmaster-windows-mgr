//! Embedded LAN web panel exposing monitoring and one-click boost over HTTP.
use serde::Serialize;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::State;

use crate::commands::boost::{last_result_with_monitor, monitor_snapshot, run_with_monitor};
use crate::commands::system_overview::{overview_cards_snapshot, overview_snapshot};
use crate::resident::runtime::ResidentState;
use crate::services::smart_boost;
use kmastermgr_core::{boost_policy, build_boost_plan, BoostOptions, CoreErrorCode};

static ENABLED: AtomicBool = AtomicBool::new(false);
static LAN_ENABLED: AtomicBool = AtomicBool::new(false);
static PORT: AtomicU16 = AtomicU16::new(0);
static TOKEN: OnceLock<Mutex<String>> = OnceLock::new();

fn token_slot() -> &'static Mutex<String> {
    TOKEN.get_or_init(|| Mutex::new(generate_token()))
}

fn generate_token() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_nanos())
        .unwrap_or_default();
    let mut state = (nanos as u64) ^ (u64::from(std::process::id()) << 32);
    let mut out = String::with_capacity(32);
    for _ in 0..32 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let nibble = ((state >> 60) & 0xf) as u8;
        out.push(char::from_digit(u32::from(nibble), 16).unwrap_or('0'));
    }
    out
}

fn current_token() -> String {
    token_slot()
        .lock()
        .map(|value| value.clone())
        .unwrap_or_default()
}

fn primary_private_ip() -> Option<IpAddr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("10.255.255.255:1").ok()?;
    socket.local_addr().ok().map(|addr| addr.ip())
}

fn is_private(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_private() || v4.is_link_local(),
        IpAddr::V6(v6) => v6.is_unique_local() || v6.is_unicast_link_local(),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebPanelStatus {
    pub enabled: bool,
    pub lan_enabled: bool,
    pub port: u16,
    pub bind_address: Option<String>,
    pub access_url: Option<String>,
    pub token: String,
}

fn access_url(address: &str, port: u16, token: &str) -> String {
    format!("http://{address}:{port}/?token={token}")
}

fn status_value() -> WebPanelStatus {
    let enabled = ENABLED.load(Ordering::Relaxed);
    let lan = LAN_ENABLED.load(Ordering::Relaxed);
    let port = PORT.load(Ordering::Relaxed);
    let bind = if enabled {
        if lan {
            primary_private_ip().map(|ip| ip.to_string())
        } else {
            Some("127.0.0.1".to_string())
        }
    } else {
        None
    };
    let token = current_token();
    WebPanelStatus {
        enabled,
        lan_enabled: lan,
        port,
        access_url: bind
            .as_ref()
            .map(|address| access_url(address, port, &token)),
        bind_address: bind,
        token,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn access_url_embeds_the_token_as_a_query_parameter() {
        let url = access_url("172.19.0.1", 47810, "abc123");
        assert_eq!(url, "http://172.19.0.1:47810/?token=abc123");
    }

    #[test]
    fn smart_boost_conflict_uses_the_documented_status_and_error_code() {
        assert_eq!(reason_phrase(409), "Conflict");
        let body = error_body("operation_busy", "smart boost is already running");
        let value: serde_json::Value = serde_json::from_str(&body).expect("error body is JSON");
        assert_eq!(value["error"]["code"], "operation_busy");
    }
}

#[tauri::command]
pub fn web_panel_status() -> WebPanelStatus {
    status_value()
}

#[tauri::command]
pub fn web_panel_rotate_token() -> WebPanelStatus {
    if let Ok(mut slot) = token_slot().lock() {
        *slot = generate_token();
    }
    status_value()
}

#[tauri::command]
pub fn web_panel_set_enabled(
    enabled: bool,
    lan: Option<bool>,
    port: Option<u16>,
    app: tauri::AppHandle,
    state: State<'_, Arc<ResidentState>>,
) -> Result<WebPanelStatus, String> {
    let lan = lan.unwrap_or(false);
    let requested_port = port.unwrap_or(47810);
    if enabled {
        if lan {
            match primary_private_ip() {
                Some(ip) if is_private(ip) => {}
                _ => return Err("no private LAN address is available".to_string()),
            }
        }
        let bind_ip = if lan {
            primary_private_ip().ok_or_else(|| "no private LAN address is available".to_string())?
        } else {
            IpAddr::V4(Ipv4Addr::LOCALHOST)
        };
        let listener = TcpListener::bind(SocketAddr::new(bind_ip, requested_port))
            .map_err(|error| format!("failed to bind web panel: {error}"))?;
        listener
            .set_nonblocking(true)
            .map_err(|error| error.to_string())?;
        PORT.store(requested_port, Ordering::Relaxed);
        LAN_ENABLED.store(lan, Ordering::Relaxed);
        ENABLED.store(true, Ordering::Relaxed);
        let resident = state.inner().clone();
        let app = app.clone();
        std::thread::spawn(move || serve(listener, resident, app));
    } else {
        ENABLED.store(false, Ordering::Relaxed);
        LAN_ENABLED.store(false, Ordering::Relaxed);
    }
    Ok(status_value())
}

fn serve(listener: TcpListener, resident: Arc<ResidentState>, app: tauri::AppHandle) {
    while ENABLED.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, _)) => {
                let resident = resident.clone();
                let app = app.clone();
                std::thread::spawn(move || {
                    let _ = handle_connection(stream, resident, app);
                });
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(120));
            }
            Err(_) => break,
        }
    }
}

fn reason_phrase(status: u16) -> &'static str {
    match status {
        200 => "OK",
        202 => "Accepted",
        400 => "Bad Request",
        401 => "Unauthorized",
        404 => "Not Found",
        405 => "Method Not Allowed",
        409 => "Conflict",
        _ => "Internal Server Error",
    }
}

fn write_json(stream: &mut TcpStream, status: u16, body: &str) -> std::io::Result<()> {
    let response = format!(
        "HTTP/1.1 {status} {}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n{body}",
        reason_phrase(status),
        body.len()
    );
    stream.write_all(response.as_bytes())
}

fn write_asset(stream: &mut TcpStream, content_type: &str, body: &[u8]) -> std::io::Result<()> {
    let header = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: public, max-age=3600\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    stream.write_all(body)
}

fn error_body(code: &str, message: &str) -> String {
    serde_json::json!({ "error": { "code": code, "message": message } }).to_string()
}

fn handle_connection(
    mut stream: TcpStream,
    resident: Arc<ResidentState>,
    app: tauri::AppHandle,
) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(3)))?;
    let mut buffer = Vec::new();
    let mut chunk = [0u8; 4096];
    let mut header_end = None;
    let mut content_length = 0usize;
    loop {
        let read = stream.read(&mut chunk)?;
        if read == 0 {
            break;
        }
        buffer.extend_from_slice(&chunk[..read]);
        if buffer.len() > 65536 {
            return write_json(
                &mut stream,
                400,
                &error_body("request_too_large", "request too large"),
            );
        }
        if header_end.is_none() {
            header_end = buffer.windows(4).position(|window| window == b"\r\n\r\n");
            if let Some(end) = header_end {
                let headers = String::from_utf8_lossy(&buffer[..end]);
                for line in headers.lines() {
                    if let Some((name, value)) = line.split_once(':') {
                        if name.eq_ignore_ascii_case("content-length") {
                            content_length = value.trim().parse().unwrap_or(0);
                        }
                    }
                }
            }
        }
        if let Some(end) = header_end {
            if buffer.len() >= end + 4 + content_length {
                break;
            }
        }
    }
    let Some(end) = header_end else {
        if buffer.is_empty() {
            return Ok(());
        }
        return write_json(
            &mut stream,
            400,
            &error_body("bad_request", "malformed HTTP request"),
        );
    };
    let header_text = String::from_utf8_lossy(&buffer[..end]);
    let body =
        String::from_utf8_lossy(&buffer[end + 4..(end + 4 + content_length).min(buffer.len())]);
    let mut lines = header_text.lines();
    let first = lines.next().unwrap_or_default();
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or_default();
    let path = parts.next().unwrap_or("/").split('?').next().unwrap_or("/");
    let mut authorization = String::new();
    for line in lines {
        if let Some((name, value)) = line.split_once(':') {
            if name.eq_ignore_ascii_case("authorization") {
                authorization = value.trim().to_string();
            }
        }
    }

    if path == "/" || path == "/index.html" {
        return write_html(&mut stream, include_str!("panel.html"));
    }
    if path == "/kmaster.png" {
        return write_asset(
            &mut stream,
            "image/png",
            include_bytes!("../../../public/kmaster.png"),
        );
    }
    if path == "/favicon.ico" {
        return write_asset(
            &mut stream,
            "image/x-icon",
            include_bytes!("../../icons/icon.ico"),
        );
    }
    if !path.starts_with("/api/v1/") {
        return write_json(&mut stream, 404, &error_body("not_found", "unknown route"));
    }
    let expected = format!("Bearer {}", current_token());
    if authorization != expected {
        return write_json(
            &mut stream,
            401,
            &error_body("unauthorized", "missing or invalid token"),
        );
    }

    match (method, path) {
        ("GET", "/api/v1/health") => write_json(
            &mut stream,
            200,
            &serde_json::json!({
                "ok": true,
                "version": "1.0.0",
                "apiVersion": "v1",
                "capabilities": {
                    "canOverview": true,
                    "canOverviewCards": true,
                    "canSmartBoost": true,
                    "canBoost": true,
                    "canSample": true,
                    "canConfigureBoost": true,
                    "elevated": false
                },
                "endpoints": [
                    "/api/v1/health",
                    "/api/v1/overview",
                    "/api/v1/overview/cards",
                    "/api/v1/overview/smart-boost/run",
                    "/api/v1/overview/smart-boost/status",
                    "/api/v1/overview/smart-boost/cancel",
                    "/api/v1/monitor/snapshot",
                    "/api/v1/boost/config",
                    "/api/v1/boost/plan",
                    "/api/v1/boost/run",
                    "/api/v1/boost/last"
                ]
            })
            .to_string(),
        ),
        ("GET", "/api/v1/boost/config") => {
            let policy = boost_policy();
            let payload = serde_json::json!({
                "schemaVersion": 1,
                "capabilities": {
                    "memoryRelease": true,
                    "processCleanup": true,
                    "preview": false,
                    "elevated": false
                },
                "defaults": {
                    "memoryRelease": true,
                    "processCleanup": false
                },
                "thresholds": {
                    "cpuYellow": policy.thresholds.cpu_yellow,
                    "cpuRed": policy.thresholds.cpu_red,
                    "memoryYellow": policy.thresholds.memory_yellow,
                    "memoryRed": policy.thresholds.memory_red,
                    "diskYellow": policy.thresholds.disk_yellow,
                    "diskRed": policy.thresholds.disk_red
                },
                "memory": {
                    "excludedNames": policy.memory.excluded_names(),
                    "minWorkingSetMb": policy.memory.min_working_set_mb,
                    "maxProcesses": policy.memory.max_processes,
                    "timeoutSeconds": policy.memory.timeout_seconds,
                    "skipForeground": policy.memory.skip_foreground
                },
                "processCleanup": {
                    "neverKill": &policy.process_cleanup.never_kill,
                    "minWorkingSetMb": policy.process_cleanup.min_working_set_mb,
                    "maxProcesses": policy.process_cleanup.max_processes,
                    "timeoutSeconds": policy.process_cleanup.timeout_seconds,
                    "skipForeground": policy.process_cleanup.skip_foreground
                }
            });
            write_json(&mut stream, 200, &payload.to_string())
        }
        ("GET", "/api/v1/overview") => {
            let snapshot = overview_snapshot(&resident);
            match serde_json::to_string(&snapshot) {
                Ok(body) => write_json(&mut stream, 200, &body),
                Err(_) => write_json(
                    &mut stream,
                    500,
                    &error_body("overview.unavailable", "overview snapshot unavailable"),
                ),
            }
        }
        ("GET", "/api/v1/overview/cards") => {
            let snapshot = overview_cards_snapshot(&resident);
            match serde_json::to_string(&snapshot) {
                Ok(body) => write_json(&mut stream, 200, &body),
                Err(_) => write_json(
                    &mut stream,
                    500,
                    &error_body("overview.unavailable", "overview cards unavailable"),
                ),
            }
        }
        ("POST", "/api/v1/overview/smart-boost/run") => {
            match smart_boost::run(app.clone(), resident.clone()) {
                Ok(snapshot) => write_json(
                    &mut stream,
                    200,
                    &serde_json::to_string(&snapshot).unwrap_or_default(),
                ),
                Err(error) if error.code() == CoreErrorCode::OperationBusy => write_json(
                    &mut stream,
                    409,
                    &error_body("operation_busy", "smart boost is already running"),
                ),
                Err(error) => {
                    log::warn!(
                        "web_panel_smart_boost_failed code={:?} error={}",
                        error.code(),
                        kmastermgr_platform::diagnostics::text(&error)
                    );
                    write_json(
                        &mut stream,
                        500,
                        &error_body("boost.unavailable", "smart boost unavailable"),
                    )
                }
            }
        }
        ("GET", "/api/v1/overview/smart-boost/status") => write_json(
            &mut stream,
            200,
            &serde_json::to_string(&smart_boost::status_snapshot()).unwrap_or_default(),
        ),
        ("POST", "/api/v1/overview/smart-boost/cancel") => write_json(
            &mut stream,
            200,
            &serde_json::to_string(&smart_boost::cancel()).unwrap_or_default(),
        ),
        ("GET", "/api/v1/monitor/snapshot") => match monitor_snapshot(&resident) {
            Ok(value) => write_json(
                &mut stream,
                200,
                &serde_json::to_string(&value).unwrap_or_default(),
            ),
            Err(message) => write_json(
                &mut stream,
                500,
                &error_body("monitor.unavailable", &message),
            ),
        },
        ("GET", "/api/v1/boost/plan") => {
            let plan = build_boost_plan(&BoostOptions::default());
            write_json(
                &mut stream,
                200,
                &serde_json::to_string(&plan).unwrap_or_default(),
            )
        }
        ("POST", "/api/v1/boost/run") => {
            let options = if body.trim().is_empty() {
                BoostOptions::default()
            } else {
                match serde_json::from_str::<BoostOptions>(&body) {
                    Ok(options) => options,
                    Err(_) => {
                        return write_json(
                            &mut stream,
                            400,
                            &error_body("invalid_request", "invalid boost options"),
                        )
                    }
                }
            };
            let response = run_with_monitor(&resident, &options);
            write_json(
                &mut stream,
                200,
                &serde_json::to_string(&response).unwrap_or_default(),
            )
        }
        ("GET", "/api/v1/boost/last") => match last_result_with_monitor(&resident) {
            Some(response) => write_json(
                &mut stream,
                200,
                &serde_json::to_string(&response).unwrap_or_default(),
            ),
            None => write_json(&mut stream, 200, "null"),
        },
        (
            _,
            "/api/v1/health"
            | "/api/v1/overview"
            | "/api/v1/overview/cards"
            | "/api/v1/overview/smart-boost/run"
            | "/api/v1/overview/smart-boost/status"
            | "/api/v1/overview/smart-boost/cancel"
            | "/api/v1/monitor/snapshot"
            | "/api/v1/boost/config"
            | "/api/v1/boost/plan"
            | "/api/v1/boost/run"
            | "/api/v1/boost/last",
        ) => write_json(
            &mut stream,
            405,
            &error_body("method_not_allowed", "method not allowed"),
        ),
        _ => write_json(&mut stream, 404, &error_body("not_found", "unknown route")),
    }
}

fn write_html(stream: &mut TcpStream, body: &str) -> std::io::Result<()> {
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(response.as_bytes())
}
