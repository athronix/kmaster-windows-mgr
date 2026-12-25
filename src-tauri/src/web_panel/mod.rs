//! Embedded LAN web panel exposing monitoring and one-click boost over HTTP.
use serde::Serialize;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{Manager, State};
use tauri_plugin_store::StoreExt;

use crate::commands::boost::{last_result_with_monitor, monitor_snapshot, run_with_monitor};
use crate::commands::system_overview::{overview_cards_snapshot, overview_snapshot};
use crate::resident::runtime::ResidentState;
use crate::services::smart_boost;
use kmastermgr_core::{boost_policy, build_boost_plan, BoostOptions, CoreErrorCode};

const API_SERVER_CONFIG_FILE: &str = "api-server.json";
const API_SERVER_CONFIG_KEY: &str = "config";
const DEFAULT_API_SERVER_BIND_IP: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);
const DEFAULT_API_SERVER_PORT: u16 = 8765;

static TOKEN: OnceLock<Mutex<String>> = OnceLock::new();
static SERVER: OnceLock<Mutex<ServerRuntime>> = OnceLock::new();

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
    pub bind_ip: String,
    pub port: u16,
    pub bind_address: Option<String>,
    pub access_url: Option<String>,
    pub token: String,
    pub last_error: Option<String>,
}

struct ServerRuntime {
    stop: Option<Arc<AtomicBool>>,
    thread: Option<JoinHandle<()>>,
    enabled: bool,
    bind_ip: IpAddr,
    port: u16,
    last_error: Option<String>,
}

impl Default for ServerRuntime {
    fn default() -> Self {
        Self {
            stop: None,
            thread: None,
            enabled: false,
            bind_ip: DEFAULT_API_SERVER_BIND_IP,
            port: DEFAULT_API_SERVER_PORT,
            last_error: None,
        }
    }
}

fn server_slot() -> &'static Mutex<ServerRuntime> {
    SERVER.get_or_init(|| Mutex::new(ServerRuntime::default()))
}

fn lock_server() -> std::sync::MutexGuard<'static, ServerRuntime> {
    server_slot()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn access_url(address: &str, port: u16, token: &str) -> String {
    if address.contains(':') {
        format!("http://[{address}]:{port}/?token={token}")
    } else {
        format!("http://{address}:{port}/?token={token}")
    }
}

fn status_from_runtime(runtime: &ServerRuntime) -> WebPanelStatus {
    let token = current_token();
    let bind = runtime.bind_ip.to_string();
    let bind_address = runtime.enabled.then(|| bind.clone());
    WebPanelStatus {
        enabled: runtime.enabled,
        lan_enabled: !runtime.bind_ip.is_loopback(),
        bind_ip: bind.clone(),
        port: runtime.port,
        access_url: bind_address
            .as_ref()
            .map(|address| access_url(address, runtime.port, &token)),
        bind_address,
        token,
        last_error: runtime.last_error.clone(),
    }
}

fn status_value() -> WebPanelStatus {
    status_from_runtime(&lock_server())
}

fn parse_bind_config(value: &serde_json::Value) -> Result<(IpAddr, u16), String> {
    let object = value
        .as_object()
        .ok_or_else(|| "api server config is not an object".to_string())?;
    let schema_version = object
        .get("schemaVersion")
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(|| "api server config schema version is missing".to_string())?;
    if schema_version != 1 {
        return Err("unsupported api server config schema version".to_string());
    }
    let bind_ip = object
        .get("bindIp")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .and_then(|value| value.parse::<IpAddr>().ok())
        .ok_or_else(|| "api server bind ip is invalid".to_string())?;
    let port = object
        .get("port")
        .and_then(serde_json::Value::as_u64)
        .filter(|port| (1..=u64::from(u16::MAX)).contains(port))
        .ok_or_else(|| "api server port is invalid".to_string())? as u16;
    Ok((bind_ip, port))
}

fn load_bind_config(app: &tauri::AppHandle) -> (IpAddr, u16) {
    let fallback = (DEFAULT_API_SERVER_BIND_IP, DEFAULT_API_SERVER_PORT);
    let store = match app
        .store_builder(API_SERVER_CONFIG_FILE)
        .disable_auto_save()
        .build()
    {
        Ok(store) => store,
        Err(error) => {
            log::warn!(
                "api_server_config_unavailable error={}",
                kmastermgr_platform::diagnostics::text(&error)
            );
            return fallback;
        }
    };
    match store.get(API_SERVER_CONFIG_KEY) {
        Some(value) => match parse_bind_config(&value) {
            Ok(config) => config,
            Err(error) => {
                log::warn!(
                    "api_server_config_invalid error={}",
                    kmastermgr_platform::diagnostics::text(&error)
                );
                fallback
            }
        },
        None => fallback,
    }
}

fn save_bind_config(app: &tauri::AppHandle, bind_ip: IpAddr, port: u16) -> Result<(), String> {
    let store = app
        .store_builder(API_SERVER_CONFIG_FILE)
        .disable_auto_save()
        .build()
        .map_err(|error| format!("api server config unavailable: {error}"))?;
    store.set(
        API_SERVER_CONFIG_KEY,
        serde_json::json!({
            "schemaVersion": 1,
            "bindIp": bind_ip.to_string(),
            "port": port,
        }),
    );
    store
        .save()
        .map_err(|error| format!("api server config save failed: {error}"))
}

fn stop_server_locked(runtime: &mut ServerRuntime) {
    if let Some(stop) = runtime.stop.take() {
        stop.store(true, Ordering::Relaxed);
    }
    if let Some(thread) = runtime.thread.take() {
        let _ = thread.join();
    }
    runtime.enabled = false;
}

fn bind_and_start_locked(
    runtime: &mut ServerRuntime,
    bind_ip: IpAddr,
    port: u16,
    resident: &Arc<ResidentState>,
    app: &tauri::AppHandle,
) -> Result<(), String> {
    let listener = TcpListener::bind(SocketAddr::new(bind_ip, port))
        .map_err(|error| format!("failed to bind api server: {error}"))?;
    listener
        .set_nonblocking(true)
        .map_err(|error| format!("failed to configure api server listener: {error}"))?;
    let stop = Arc::new(AtomicBool::new(false));
    let thread_stop = Arc::clone(&stop);
    let thread_resident = Arc::clone(resident);
    let thread_app = app.clone();
    let thread = std::thread::spawn(move || {
        serve(listener, thread_resident, thread_app, thread_stop);
    });
    runtime.stop = Some(stop);
    runtime.thread = Some(thread);
    runtime.enabled = true;
    runtime.bind_ip = bind_ip;
    runtime.port = port;
    runtime.last_error = None;
    Ok(())
}

fn apply_bind_config(
    app: &tauri::AppHandle,
    resident: &Arc<ResidentState>,
    bind_ip: IpAddr,
    port: u16,
    persist: bool,
) -> Result<WebPanelStatus, String> {
    if port == 0 {
        return Err("api server port must be between 1 and 65535".to_string());
    }
    let mut runtime = lock_server();
    let previous_ip = runtime.bind_ip;
    let previous_port = runtime.port;
    let previous_enabled = runtime.enabled;
    if previous_enabled && previous_ip == bind_ip && previous_port == port {
        if persist {
            save_bind_config(app, bind_ip, port)?;
        }
        runtime.last_error = None;
        return Ok(status_from_runtime(&runtime));
    }
    stop_server_locked(&mut runtime);
    match bind_and_start_locked(&mut runtime, bind_ip, port, resident, app) {
        Ok(()) => {
            if persist {
                if let Err(error) = save_bind_config(app, bind_ip, port) {
                    stop_server_locked(&mut runtime);
                    runtime.bind_ip = previous_ip;
                    runtime.port = previous_port;
                    if previous_enabled {
                        if let Err(restore_error) = bind_and_start_locked(
                            &mut runtime,
                            previous_ip,
                            previous_port,
                            resident,
                            app,
                        ) {
                            runtime.last_error = Some(restore_error);
                        }
                    }
                    return Err(error);
                }
            }
            Ok(status_from_runtime(&runtime))
        }
        Err(error) => {
            runtime.bind_ip = previous_ip;
            runtime.port = previous_port;
            if previous_enabled {
                if let Err(restore_error) =
                    bind_and_start_locked(&mut runtime, previous_ip, previous_port, resident, app)
                {
                    runtime.enabled = false;
                    runtime.last_error = Some(restore_error);
                }
            } else {
                runtime.enabled = false;
                runtime.last_error = Some(error.clone());
            }
            Err(error)
        }
    }
}

/// Starts the resident API server from persisted settings (default 127.0.0.1:8765).
pub fn start_configured(app: &tauri::AppHandle) {
    let resident = app.state::<Arc<ResidentState>>().inner().clone();
    let (bind_ip, port) = load_bind_config(app);
    let mut runtime = lock_server();
    stop_server_locked(&mut runtime);
    runtime.bind_ip = bind_ip;
    runtime.port = port;
    match bind_and_start_locked(&mut runtime, bind_ip, port, &resident, app) {
        Ok(()) => log::info!("api_server_started bind_ip={bind_ip} port={port}"),
        Err(error) => {
            runtime.enabled = false;
            runtime.last_error = Some(error.clone());
            log::warn!(
                "api_server_start_failed bind_ip={bind_ip} port={port} error={}",
                kmastermgr_platform::diagnostics::text(&error)
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn access_url_embeds_the_token_as_a_query_parameter() {
        let url = access_url("172.19.0.1", 47810, "abc123");
        assert_eq!(url, "http://172.19.0.1:47810/?token=abc123");
        let ipv6 = access_url("::1", 8765, "abc123");
        assert_eq!(ipv6, "http://[::1]:8765/?token=abc123");
    }

    #[test]
    fn api_server_bind_config_uses_documented_defaults_and_validates_values() {
        assert_eq!(DEFAULT_API_SERVER_BIND_IP, IpAddr::V4(Ipv4Addr::LOCALHOST));
        assert_eq!(DEFAULT_API_SERVER_PORT, 8765);
        assert_eq!(
            parse_bind_config(&serde_json::json!({
                "schemaVersion": 1,
                "bindIp": " 192.168.1.20 ",
                "port": 9000
            })),
            Ok(("192.168.1.20".parse::<IpAddr>().unwrap(), 9000))
        );
        assert!(parse_bind_config(&serde_json::json!({
            "schemaVersion": 2,
            "bindIp": "127.0.0.1",
            "port": 8765
        }))
        .is_err());
        assert!(parse_bind_config(&serde_json::json!({
            "schemaVersion": 1,
            "bindIp": "not-an-ip",
            "port": 8765
        }))
        .is_err());
        assert!(parse_bind_config(&serde_json::json!({
            "schemaVersion": 1,
            "bindIp": "127.0.0.1",
            "port": 0
        }))
        .is_err());
        assert!(parse_bind_config(&serde_json::json!({
            "schemaVersion": 1,
            "bindIp": "127.0.0.1",
            "port": 65536
        }))
        .is_err());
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
pub fn web_panel_set_config(
    bind_ip: String,
    port: u16,
    app: tauri::AppHandle,
    state: State<'_, Arc<ResidentState>>,
) -> Result<WebPanelStatus, String> {
    let trimmed = bind_ip.trim();
    let parsed = trimmed
        .parse::<IpAddr>()
        .map_err(|_| "api server bind ip is invalid".to_string())?;
    let status = apply_bind_config(&app, state.inner(), parsed, port, true)?;
    log::info!(
        "api_server_config_applied bind_ip={} port={} enabled={}",
        parsed,
        port,
        status.enabled
    );
    Ok(status)
}

#[tauri::command]
pub fn web_panel_set_enabled(
    enabled: bool,
    lan: Option<bool>,
    port: Option<u16>,
    app: tauri::AppHandle,
    state: State<'_, Arc<ResidentState>>,
) -> Result<WebPanelStatus, String> {
    if enabled {
        let bind_ip = if lan.unwrap_or(false) {
            match primary_private_ip() {
                Some(ip) if is_private(ip) => ip,
                _ => return Err("no private LAN address is available".to_string()),
            }
        } else {
            DEFAULT_API_SERVER_BIND_IP
        };
        let requested_port = port.unwrap_or_else(|| lock_server().port);
        let status = apply_bind_config(&app, state.inner(), bind_ip, requested_port, true)?;
        log::info!(
            "api_server_enabled bind_ip={} port={} enabled={}",
            bind_ip,
            requested_port,
            status.enabled
        );
        Ok(status)
    } else {
        let mut runtime = lock_server();
        stop_server_locked(&mut runtime);
        runtime.last_error = None;
        log::info!(
            "api_server_disabled bind_ip={} port={}",
            runtime.bind_ip,
            runtime.port
        );
        Ok(status_from_runtime(&runtime))
    }
}

fn serve(
    listener: TcpListener,
    resident: Arc<ResidentState>,
    app: tauri::AppHandle,
    stop: Arc<AtomicBool>,
) {
    while !stop.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, _)) => {
                let resident = resident.clone();
                let app = app.clone();
                std::thread::spawn(move || {
                    let _ = handle_connection(stream, resident, app);
                });
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(60));
            }
            Err(error) => {
                log::warn!(
                    "api_server_accept_failed error={}",
                    kmastermgr_platform::diagnostics::text(&error)
                );
                break;
            }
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
