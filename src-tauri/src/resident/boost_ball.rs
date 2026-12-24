//! Always-on-top desktop boost ball window kept independent from the main window.
//! Creation is lazy so headless/background launches without a visible widget do not
//! pay for a WebView until the frontend confirms the visibility preference.
use std::sync::Mutex;

use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder,
    WindowEvent,
};

pub const LABEL: &str = "boost-ball";
const BALL_WIDTH: f64 = 56.0;
const BALL_HEIGHT: f64 = 280.0;
const TOAST_EXTRA_WIDTH: f64 = 268.0;

#[derive(Default)]
pub struct BoostBallState {
    creation: Mutex<()>,
    expanded: Mutex<bool>,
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
        .inner_size(BALL_WIDTH, BALL_HEIGHT)
        .min_inner_size(1.0, 1.0)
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
    install_menu(&window);
    window.on_window_event(|event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
        }
    });
    if let (Ok(size), Ok(Some(monitor))) = (window.outer_size(), app.primary_monitor()) {
        let monitor_position = monitor.position();
        let monitor_size = monitor.size();
        let x = monitor_position.x + monitor_size.width as i32 - size.width as i32 - 34;
        let y = monitor_position.y + (monitor_size.height as i32 - size.height as i32) / 2;
        let _ = window.set_position(tauri::Position::Physical(PhysicalPosition::new(x, y)));
    }
    log::info!("boost_ball_created outcome=hidden_until_visible");
    Ok(())
}

fn install_menu(window: &tauri::WebviewWindow) {
    let app = window.app_handle().clone();
    window.on_menu_event(move |window, event| match event.id().as_ref() {
        "boost-ball-hide" => {
            let _ = window.emit("boost-ball-menu-action", "hide");
        }
        "boost-ball-open" => {
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                if let Err(error) = super::main_window::open(
                    &app,
                    super::main_window::Destination::Main,
                    "boost_ball_menu",
                ) {
                    log::warn!("boost_ball_menu_open_failed error={error}");
                }
            });
        }
        "boost-ball-settings" => {
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                if let Err(error) = super::main_window::open(
                    &app,
                    super::main_window::Destination::Settings,
                    "boost_ball_menu",
                ) {
                    log::warn!("boost_ball_menu_settings_failed error={error}");
                }
            });
        }
        _ => {}
    });
}

pub fn show_menu(window: &tauri::WebviewWindow) -> tauri::Result<()> {
    let app = window.app_handle();
    let labels = crate::services::native_labels::NativeLabels::load(app);
    let hide = MenuItem::with_id(
        app,
        "boost-ball-hide",
        labels.text("/boostBall/hideAction"),
        true,
        None::<&str>,
    )?;
    let open = MenuItem::with_id(
        app,
        "boost-ball-open",
        labels.text("/boostBall/openMain"),
        true,
        None::<&str>,
    )?;
    let settings = MenuItem::with_id(
        app,
        "boost-ball-settings",
        labels.text("/systemStatus/settings"),
        true,
        None::<&str>,
    )?;
    let separator = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&open, &settings, &separator, &hide])?;
    log::info!("boost_ball_menu_open locale={}", labels.locale);
    window.popup_menu(&menu)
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

pub fn set_expanded(app: &tauri::AppHandle, expanded: bool) -> tauri::Result<()> {
    let Some(window) = app.get_webview_window(LABEL) else {
        return Ok(());
    };
    let state = app.state::<BoostBallState>();
    let mut current = state
        .expanded
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    if *current == expanded {
        return Ok(());
    }
    let scale = window.scale_factor()?;
    let extra = (TOAST_EXTRA_WIDTH * scale).round() as i32;
    let size = window.outer_size()?;
    let position = window.outer_position()?;
    if expanded {
        window.set_size(PhysicalSize::new(
            size.width.saturating_add(extra as u32),
            size.height,
        ))?;
        window.set_position(PhysicalPosition::new(position.x - extra, position.y))?;
    } else {
        window.set_size(PhysicalSize::new(
            size.width.saturating_sub(extra as u32),
            size.height,
        ))?;
        window.set_position(PhysicalPosition::new(position.x + extra, position.y))?;
    }
    *current = expanded;
    log::info!("boost_ball_expanded expanded={expanded}");
    Ok(())
}

pub fn open_main(app: &tauri::AppHandle) -> tauri::Result<()> {
    super::main_window::open(
        app,
        super::main_window::Destination::Main,
        "boost_ball_open_main",
    )
}
