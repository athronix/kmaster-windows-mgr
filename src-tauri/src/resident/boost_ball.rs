//! Always-on-top desktop boost ball window kept independent from the main window.
//! Creation is lazy so headless/background launches without a visible widget do not
//! pay for a WebView until the frontend confirms the visibility preference.
use std::sync::Mutex;

use tauri::{Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder, WindowEvent};

pub const LABEL: &str = "boost-ball";

#[derive(Default)]
pub struct BoostBallState {
    creation: Mutex<()>,
}

pub fn install(app: &tauri::AppHandle) {
    app.manage(BoostBallState::default());
}

fn ensure_window(app: &tauri::AppHandle) -> tauri::Result<()> {
    let state = app.state::<BoostBallState>();
    let _creation = state
        .creation
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    if app.get_webview_window(LABEL).is_some() {
        return Ok(());
    }
    let title = crate::services::native_labels::NativeLabels::load(app).text("/common/appName");
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("boost-ball.html".into()))
        .title(title)
        .inner_size(104.0, 172.0)
        .decorations(false)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .visible(false)
        .focused(false)
        .skip_taskbar(true)
        .shadow(false)
        .transparent(true)
        .always_on_top(true)
        .build()?;
    #[cfg(windows)]
    crate::webview_recovery::install(&window);
    window.on_window_event(|event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
        }
    });
    if let (Ok(size), Ok(Some(monitor))) = (window.outer_size(), app.primary_monitor()) {
        let monitor_position = monitor.position();
        let monitor_size = monitor.size();
        let x = monitor_position.x + monitor_size.width as i32 - size.width as i32 - 16;
        let y = monitor_position.y + (monitor_size.height as i32 - size.height as i32) / 2;
        let _ = window.set_position(tauri::Position::Physical(PhysicalPosition::new(x, y)));
    }
    log::info!("boost_ball_created outcome=hidden_until_visible");
    Ok(())
}

pub fn set_visible(app: &tauri::AppHandle, visible: bool) -> tauri::Result<()> {
    if visible {
        ensure_window(app)?;
        if let Some(window) = app.get_webview_window(LABEL) {
            window.show()?;
            window.set_always_on_top(true)?;
            log::info!("boost_ball_visibility_changed visible=true");
        }
    } else if let Some(window) = app.get_webview_window(LABEL) {
        window.hide()?;
        log::info!("boost_ball_visibility_changed visible=false");
    }
    Ok(())
}

pub fn open_main(app: &tauri::AppHandle) -> tauri::Result<()> {
    super::main_window::open(
        app,
        super::main_window::Destination::Cleanup,
        "boost_ball_open_main",
    )
}
