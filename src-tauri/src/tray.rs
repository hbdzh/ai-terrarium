#![cfg(all(any(target_os = "windows", target_os = "macos"), not(target_env = "ohos")))]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Wry};

use crate::engine::TerrariumEngine;
use crate::models::{EngineState, StreamEvent};

const MENU_SHOW: &str = "tray_show";
const MENU_STATUS: &str = "tray_status";
const MENU_TOGGLE_ENGINE: &str = "tray_toggle_engine";
const MENU_SETTINGS: &str = "tray_settings";
const MENU_QUIT: &str = "tray_quit";

#[cfg(target_os = "macos")]
const TRAY_ICON_BYTES: &[u8] = include_bytes!("../icons/64x64.png");
#[cfg(not(target_os = "macos"))]
const TRAY_ICON_BYTES: &[u8] = include_bytes!("../icons/32x32.png");

pub struct TrayController {
    close_to_tray: AtomicBool,
    allow_exit: AtomicBool,
    tray_icon: TrayIcon<Wry>,
    status_item: MenuItem<Wry>,
    toggle_engine_item: MenuItem<Wry>,
}

impl TrayController {
    pub fn set_close_to_tray(&self, enabled: bool) {
        self.close_to_tray.store(enabled, Ordering::Relaxed);
    }

    pub fn should_close_to_tray(&self) -> bool {
        self.close_to_tray.load(Ordering::Relaxed) && !self.allow_exit.load(Ordering::Relaxed)
    }

    pub fn mark_allow_exit(&self) {
        self.allow_exit.store(true, Ordering::Relaxed);
    }

    pub fn sync_engine_state(&self, state: EngineState) {
        let (status_text, toggle_text, tooltip_text) = match state {
            EngineState::Running => (
                "状态：推演运行中",
                "暂停推演",
                "AI 生态观察箱 · 运行中",
            ),
            EngineState::Stepping => (
                "状态：单步推演中",
                "暂停推演",
                "AI 生态观察箱 · 单步推演中",
            ),
            EngineState::Paused => (
                "状态：已暂停",
                "继续推演",
                "AI 生态观察箱 · 已暂停",
            ),
            EngineState::Idle => (
                "状态：空闲",
                "开始推演",
                "AI 生态观察箱 · 空闲",
            ),
        };
        let _ = self.status_item.set_text(status_text);
        let _ = self.toggle_engine_item.set_text(toggle_text);
        let _ = self.tray_icon.set_tooltip(Some(tooltip_text));
    }
}

pub fn show_and_focus_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
    }
}

pub fn setup_tray(
    app: &AppHandle,
    engine: Arc<TerrariumEngine>,
    close_to_tray: bool,
) -> tauri::Result<Arc<TrayController>> {
    let show_item = MenuItem::with_id(app, MENU_SHOW, "显示主窗口", true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let status_item = MenuItem::with_id(app, MENU_STATUS, "状态：空闲", false, None::<&str>)?;
    let toggle_engine_item =
        MenuItem::with_id(app, MENU_TOGGLE_ENGINE, "开始推演", true, None::<&str>)?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let settings_item = MenuItem::with_id(app, MENU_SETTINGS, "设置...", true, None::<&str>)?;
    let sep3 = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItem::with_id(app, MENU_QUIT, "退出 AI Terrarium", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[
            &show_item,
            &sep1,
            &status_item,
            &toggle_engine_item,
            &sep2,
            &settings_item,
            &sep3,
            &quit_item,
        ],
    )?;

    let icon = tauri::image::Image::from_bytes(TRAY_ICON_BYTES).or_else(|_| {
        app.default_window_icon()
            .cloned()
            .ok_or_else(|| tauri::Error::AssetNotFound("tray icon".to_string()))
    })?;

    #[allow(unused_mut)]
    let mut builder = TrayIconBuilder::with_id("main-tray")
        .icon(icon)
        .menu(&menu)
        .tooltip("AI 生态观察箱 · AI Terrarium")
        .show_menu_on_left_click(cfg!(target_os = "macos"));

    #[cfg(target_os = "macos")]
    {
        builder = builder.icon_as_template(false);
    }

    let engine_for_menu = Arc::clone(&engine);
    let tray_icon = builder
        .on_menu_event(move |app_handle, event| match event.id().as_ref() {
            MENU_SHOW => {
                show_and_focus_main_window(app_handle);
            }
            MENU_TOGGLE_ENGINE => {
                let eng = Arc::clone(&engine_for_menu);
                tauri::async_runtime::spawn(async move {
                    match eng.current_state() {
                        EngineState::Running | EngineState::Stepping => {
                            eng.pause(None).await;
                        }
                        EngineState::Idle | EngineState::Paused => {
                            eng.start().await;
                        }
                    }
                });
            }
            MENU_SETTINGS => {
                show_and_focus_main_window(app_handle);
                let _ = app_handle.emit("terrarium://open-settings", ());
            }
            MENU_QUIT => {
                if let Some(ctrl) = app_handle.try_state::<Arc<TrayController>>() {
                    ctrl.mark_allow_exit();
                }
                let app_clone = app_handle.clone();
                let eng = Arc::clone(&engine_for_menu);
                tauri::async_runtime::spawn(async move {
                    if matches!(
                        eng.current_state(),
                        EngineState::Running | EngineState::Stepping
                    ) {
                        let _ = tokio::time::timeout(
                            std::time::Duration::from_millis(300),
                            eng.pause(None),
                        )
                        .await;
                    }
                    app_clone.exit(0);
                });
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            #[cfg(target_os = "windows")]
            match event {
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
                | TrayIconEvent::DoubleClick {
                    button: MouseButton::Left,
                    ..
                } => {
                    show_and_focus_main_window(tray.app_handle());
                }
                _ => {}
            }
            #[cfg(not(target_os = "windows"))]
            let _ = (tray, event);
        })
        .build(app)?;

    let controller = Arc::new(TrayController {
        close_to_tray: AtomicBool::new(close_to_tray),
        allow_exit: AtomicBool::new(false),
        tray_icon,
        status_item,
        toggle_engine_item,
    });
    controller.sync_engine_state(engine.current_state());

    let mut rx = engine.subscribe_events();
    let ctrl_weak = Arc::downgrade(&controller);
    tauri::async_runtime::spawn(async move {
        loop {
            match rx.recv().await {
                Ok(StreamEvent::StateChanged { state, .. }) => {
                    if let Some(ctrl) = ctrl_weak.upgrade() {
                        ctrl.sync_engine_state(state);
                    } else {
                        break;
                    }
                }
                Ok(_) => {}
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
            }
        }
    });

    Ok(controller)
}
