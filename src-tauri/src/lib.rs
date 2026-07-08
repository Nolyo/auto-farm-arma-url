mod engine;
mod hotkeys;
mod indicator;
mod input;
mod model;
mod store;

use std::sync::Mutex;

use tauri::{AppHandle, Emitter, Manager, State};

use engine::Engine;
use model::{Action, Config, Settings};

pub struct AppState {
    pub config: Mutex<Config>,
    pub engine: Engine,
}

/// Active/désactive une action par son id (commande UI ou raccourci dédié).
pub fn toggle_action_by_id(app: &AppHandle, id: &str) {
    let state = app.state::<AppState>();
    let (action, beep) = {
        let cfg = state.config.lock().unwrap();
        (
            cfg.actions.iter().find(|a| a.id == id).cloned(),
            cfg.settings.beep,
        )
    };
    let Some(action) = action else {
        return;
    };
    if state.engine.running_id().as_deref() == Some(id) {
        state.engine.stop();
    } else {
        if action.steps.is_empty() {
            let _ = app.emit("action-error", "Cette action n'a aucune étape.");
            return;
        }
        state.engine.start(app.clone(), action, beep);
    }
}

/// Active/désactive l'action sélectionnée dans l'UI (raccourci principal).
pub fn toggle_selected(app: &AppHandle) {
    let state = app.state::<AppState>();
    let selected = state.config.lock().unwrap().selected_action_id.clone();
    if let Some(id) = selected {
        toggle_action_by_id(app, &id);
    }
}

/// Stoppe tout immédiatement (raccourci panique).
pub fn stop_everything(app: &AppHandle) {
    let state = app.state::<AppState>();
    state.engine.stop();
}

fn persist_and_sync(app: &AppHandle, state: &State<AppState>) -> Result<Config, String> {
    let cfg = state.config.lock().unwrap().clone();
    store::save(app, &cfg)?;
    hotkeys::sync(app);
    indicator::sync(app);
    Ok(cfg)
}

#[tauri::command]
fn get_config(state: State<AppState>) -> Config {
    state.config.lock().unwrap().clone()
}

#[tauri::command]
fn get_running(state: State<AppState>) -> Option<String> {
    state.engine.running_id()
}

#[tauri::command]
fn save_action(app: AppHandle, state: State<AppState>, action: Action) -> Result<Config, String> {
    {
        let mut cfg = state.config.lock().unwrap();
        match cfg.actions.iter_mut().find(|a| a.id == action.id) {
            Some(existing) => *existing = action,
            None => {
                cfg.selected_action_id = Some(action.id.clone());
                cfg.actions.push(action);
            }
        }
    }
    persist_and_sync(&app, &state)
}

#[tauri::command]
fn delete_action(app: AppHandle, state: State<AppState>, id: String) -> Result<Config, String> {
    if state.engine.running_id().as_deref() == Some(id.as_str()) {
        state.engine.stop();
    }
    {
        let mut cfg = state.config.lock().unwrap();
        cfg.actions.retain(|a| a.id != id);
        if cfg.selected_action_id.as_deref() == Some(id.as_str()) {
            cfg.selected_action_id = cfg.actions.first().map(|a| a.id.clone());
        }
    }
    persist_and_sync(&app, &state)
}

#[tauri::command]
fn save_settings(
    app: AppHandle,
    state: State<AppState>,
    settings: Settings,
) -> Result<Config, String> {
    {
        let mut cfg = state.config.lock().unwrap();
        cfg.settings = settings;
    }
    persist_and_sync(&app, &state)
}

#[tauri::command]
fn select_action(app: AppHandle, state: State<AppState>, id: String) -> Result<Config, String> {
    {
        let mut cfg = state.config.lock().unwrap();
        if cfg.actions.iter().any(|a| a.id == id) {
            cfg.selected_action_id = Some(id);
        }
    }
    let cfg = state.config.lock().unwrap().clone();
    store::save(&app, &cfg)?;
    Ok(cfg)
}

#[tauri::command]
fn toggle_action(app: AppHandle, id: String) {
    toggle_action_by_id(&app, &id);
}

#[tauri::command]
fn stop_all(app: AppHandle) {
    stop_everything(&app);
}

#[tauri::command]
fn start_capture(app: AppHandle) -> Result<(), String> {
    hotkeys::start_capture(&app)
}

#[tauri::command]
fn end_capture(app: AppHandle) -> Result<(), String> {
    hotkeys::end_capture(&app)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let config = store::load(app.handle());
            app.manage(AppState {
                config: Mutex::new(config.clone()),
                engine: Engine::default(),
            });
            // Crée le fichier de config au premier lancement.
            let _ = store::save(app.handle(), &config);
            hotkeys::init(app.handle());
            hotkeys::sync(app.handle());
            indicator::init(app.handle());
            indicator::sync(app.handle());
            Ok(())
        })
        .on_window_event(|window, event| {
            // La fenêtre overlay (indicateur) vit en permanence et, sans ceci,
            // maintiendrait l'application en vie après fermeture de la fenêtre
            // principale (processus fantôme : pastille et raccourcis actifs).
            if window.label() == "main" {
                if let tauri::WindowEvent::CloseRequested { .. } = event {
                    let app = window.app_handle();
                    stop_everything(app);
                    // Laisse le moteur relâcher ses touches maintenues
                    // (sa boucle d'annulation tourne toutes les 25 ms).
                    std::thread::sleep(std::time::Duration::from_millis(100));
                    app.exit(0);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            get_running,
            save_action,
            delete_action,
            save_settings,
            select_action,
            toggle_action,
            stop_all,
            start_capture,
            end_capture
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
