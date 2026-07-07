//! Raccourcis globaux via hook clavier bas niveau (WH_KEYBOARD_LL).
//!
//! On n'utilise PAS RegisterHotKey (plugin global-shortcut) : Arma 3 lit le
//! clavier via DirectInput/raw input et consomme les touches avant que ce
//! mécanisme ne se déclenche — les raccourcis ne marchaient donc pas quand le
//! jeu avait le focus. Le hook bas niveau intercepte les frappes en amont
//! (même technique qu'AutoHotkey) et fonctionne en jeu. Les touches
//! correspondant à un raccourci sont bloquées (non transmises aux autres
//! applications, ex. capture d'écran Steam).

use std::collections::HashSet;
use std::sync::mpsc::{channel, Sender};
use std::sync::{Mutex, OnceLock};

use tauri::{AppHandle, Emitter, Manager};
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_RCONTROL, VK_RMENU, VK_RSHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, SetWindowsHookExW, HC_ACTION, KBDLLHOOKSTRUCT, MSG,
    WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

use crate::input::{self, INJECTION_MARKER};
use crate::AppState;

const CAPTURE_ID: &str = "capture";

#[derive(Clone)]
struct Binding {
    /// "panic", "master", "capture" ou "action:<uuid>".
    id: String,
    vk: u32,
    ctrl: bool,
    shift: bool,
    alt: bool,
}

struct HookShared {
    bindings: Vec<Binding>,
    /// Touches physiquement enfoncées, pour ignorer la répétition automatique.
    down: HashSet<u32>,
}

// Le callback du hook ne reçoit aucun contexte : état global obligatoire.
static SHARED: OnceLock<Mutex<HookShared>> = OnceLock::new();
static TX: OnceLock<Sender<String>> = OnceLock::new();

fn shared() -> &'static Mutex<HookShared> {
    SHARED.get_or_init(|| {
        Mutex::new(HookShared {
            bindings: Vec::new(),
            down: HashSet::new(),
        })
    })
}

/// "Ctrl+Shift+F6" → Binding (codes W3C, mêmes noms que input::key_to_vk).
fn parse_binding(id: &str, hotkey: &str) -> Result<Binding, String> {
    let mut ctrl = false;
    let mut shift = false;
    let mut alt = false;
    let mut vk = None;
    for part in hotkey.split('+') {
        match part {
            "Ctrl" => ctrl = true,
            "Shift" => shift = true,
            "Alt" => alt = true,
            code => {
                let (k, _) = input::key_to_vk(code)
                    .ok_or_else(|| format!("touche inconnue dans « {hotkey} »"))?;
                vk = Some(k as u32);
            }
        }
    }
    let vk = vk.ok_or_else(|| format!("raccourci invalide : « {hotkey} »"))?;
    Ok(Binding {
        id: id.to_string(),
        vk,
        ctrl,
        shift,
        alt,
    })
}

/// Modificateur physiquement enfoncé, d'après les touches vues par le hook.
/// On n'utilise PAS GetAsyncKeyState : il reflète aussi les touches injectées
/// par nos macros (ex. Maj maintenue par un combo), ce qui masquait F6/F11
/// pendant un maintien. `down` ne contient que les frappes physiques, les
/// entrées marquées INJECTION_MARKER n'y entrent jamais. `ignore_vk` exclut
/// la touche de l'événement lui-même (cas d'un raccourci sur Maj/Ctrl/Alt).
fn physical_modifier(down: &HashSet<u32>, left: u16, right: u16, ignore_vk: u32) -> bool {
    [left as u32, right as u32]
        .into_iter()
        .any(|vk| vk != ignore_vk && down.contains(&vk))
}

/// Cherche un raccourci correspondant à la touche, avec l'état exact des
/// modificateurs physiques au moment de la frappe.
fn find_match(bindings: &[Binding], down: &HashSet<u32>, vk: u32) -> Option<String> {
    let ctrl = physical_modifier(down, VK_LCONTROL.0, VK_RCONTROL.0, vk);
    let shift = physical_modifier(down, VK_LSHIFT.0, VK_RSHIFT.0, vk);
    let alt = physical_modifier(down, VK_LMENU.0, VK_RMENU.0, vk);
    bindings
        .iter()
        .find(|b| b.vk == vk && b.ctrl == ctrl && b.shift == shift && b.alt == alt)
        .map(|b| b.id.clone())
}

unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let kb = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
        // Ignore nos propres entrées simulées.
        if kb.dwExtraInfo != INJECTION_MARKER {
            let msg = wparam.0 as u32;
            let is_down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
            let is_up = msg == WM_KEYUP || msg == WM_SYSKEYUP;
            if is_down || is_up {
                let mut state = shared().lock().unwrap();
                if is_down {
                    let repeat = !state.down.insert(kb.vkCode);
                    if let Some(id) = find_match(&state.bindings, &state.down, kb.vkCode) {
                        // La répétition automatique (touche maintenue) ne
                        // re-déclenche pas, mais reste bloquée.
                        if !repeat {
                            if let Some(tx) = TX.get() {
                                let _ = tx.send(id);
                            }
                        }
                        return LRESULT(1);
                    }
                } else {
                    state.down.remove(&kb.vkCode);
                    // Bloque aussi le relâchement d'une touche de raccourci.
                    if find_match(&state.bindings, &state.down, kb.vkCode).is_some() {
                        return LRESULT(1);
                    }
                }
            }
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

fn dispatch(app: &AppHandle, id: &str) {
    match id {
        "panic" => {
            eprintln!("[hotkey] panique : arrêt de tout");
            crate::stop_everything(app);
        }
        "master" => {
            eprintln!("[hotkey] principal : toggle de l'action sélectionnée");
            crate::toggle_selected(app);
        }
        CAPTURE_ID => {
            let (x, y) = input::cursor_pos();
            eprintln!("[hotkey] position capturée : ({x}, {y})");
            let _ = app.emit("position-captured", serde_json::json!({ "x": x, "y": y }));
        }
        other => {
            if let Some(action_id) = other.strip_prefix("action:") {
                eprintln!("[hotkey] toggle de l'action {action_id}");
                crate::toggle_action_by_id(app, action_id);
            }
        }
    }
}

/// Installe le hook clavier et le thread de dispatch. À appeler une fois au
/// démarrage, avant sync().
pub fn init(app: &AppHandle) {
    let (tx, rx) = channel::<String>();
    let _ = TX.set(tx);

    // Le callback du hook doit rester ultra-rapide : le vrai travail part
    // dans ce thread de dispatch.
    let dispatch_app = app.clone();
    std::thread::spawn(move || {
        while let Ok(id) = rx.recv() {
            dispatch(&dispatch_app, &id);
        }
    });

    // Le hook bas niveau exige une boucle de messages sur son thread.
    std::thread::spawn(|| unsafe {
        match SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), None, 0) {
            Ok(_hook) => {
                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).into() {}
            }
            Err(e) => eprintln!("échec d'installation du hook clavier : {e}"),
        }
    });
}

/// Reconstruit la table des raccourcis depuis la config courante.
/// Ordre de priorité en cas de doublon : panique > principal > actions.
pub fn sync(app: &AppHandle) {
    let state = app.state::<AppState>();
    let (settings, action_hotkeys) = {
        let cfg = state.config.lock().unwrap();
        let hk: Vec<(String, String)> = cfg
            .actions
            .iter()
            .filter_map(|a| a.hotkey.clone().map(|h| (a.id.clone(), h)))
            .collect();
        (cfg.settings.clone(), hk)
    };

    let mut errors: Vec<String> = Vec::new();
    let mut bindings: Vec<Binding> = Vec::new();

    match parse_binding("panic", &settings.panic_hotkey) {
        Ok(b) => bindings.push(b),
        Err(e) => errors.push(format!("Raccourci panique : {e}")),
    }
    match parse_binding("master", &settings.master_hotkey) {
        Ok(b) => bindings.push(b),
        Err(e) => errors.push(format!("Raccourci principal : {e}")),
    }
    for (action_id, hotkey) in action_hotkeys {
        match parse_binding(&format!("action:{action_id}"), &hotkey) {
            Ok(b) => bindings.push(b),
            Err(e) => errors.push(format!("Raccourci d'action : {e}")),
        }
    }

    {
        let mut shared = shared().lock().unwrap();
        // Préserve une capture de position en cours.
        let capture = shared.bindings.iter().find(|b| b.id == CAPTURE_ID).cloned();
        shared.bindings = bindings;
        if let Some(c) = capture {
            shared.bindings.push(c);
        }
    }

    if !errors.is_empty() {
        eprintln!("erreurs de raccourcis : {errors:?}");
        let _ = app.emit("hotkey-errors", &errors);
    }
}

/// Active l'écoute de la touche de capture : au prochain appui, la position
/// du curseur est envoyée au frontend via `position-captured`.
pub fn start_capture(app: &AppHandle) -> Result<(), String> {
    let key = {
        let state = app.state::<AppState>();
        let cfg = state.config.lock().unwrap();
        cfg.settings.capture_key.clone()
    };
    let binding = parse_binding(CAPTURE_ID, &key)?;
    let mut shared = shared().lock().unwrap();
    shared.bindings.retain(|b| b.id != CAPTURE_ID);
    // En tête : prioritaire sur les autres raccourcis pendant la capture.
    shared.bindings.insert(0, binding);
    Ok(())
}

/// Désactive l'écoute de la touche de capture.
pub fn end_capture(_app: &AppHandle) -> Result<(), String> {
    shared().lock().unwrap().bindings.retain(|b| b.id != CAPTURE_ID);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_simple_key() {
        let b = parse_binding("master", "F6").unwrap();
        assert_eq!(b.vk, 0x75);
        assert!(!b.ctrl && !b.shift && !b.alt);
    }

    #[test]
    fn parse_with_modifiers() {
        let b = parse_binding("x", "Ctrl+Shift+KeyA").unwrap();
        assert_eq!(b.vk, 0x41);
        assert!(b.ctrl && b.shift && !b.alt);
    }

    #[test]
    fn parse_rejects_unknown() {
        assert!(parse_binding("x", "Banana").is_err());
        assert!(parse_binding("x", "Ctrl+").is_err());
    }

    fn set(vks: &[u32]) -> HashSet<u32> {
        vks.iter().copied().collect()
    }

    const VK_F6: u32 = 0x75;

    #[test]
    fn injected_modifiers_do_not_mask_hotkeys() {
        // Une Maj injectée par une macro (maintien combiné) n'apparaît pas
        // dans `down` : F6 sans modificateur doit toujours correspondre.
        let bindings = vec![parse_binding("master", "F6").unwrap()];
        let down = set(&[VK_F6]);
        assert_eq!(find_match(&bindings, &down, VK_F6), Some("master".into()));
    }

    #[test]
    fn physical_shift_changes_the_match() {
        let bindings = vec![
            parse_binding("plain", "F6").unwrap(),
            parse_binding("shifted", "Shift+F6").unwrap(),
        ];
        let shift_held = set(&[VK_LSHIFT.0 as u32, VK_F6]);
        assert_eq!(
            find_match(&bindings, &shift_held, VK_F6),
            Some("shifted".into())
        );
        let no_shift = set(&[VK_F6]);
        assert_eq!(find_match(&bindings, &no_shift, VK_F6), Some("plain".into()));
    }

    #[test]
    fn modifier_key_as_hotkey_matches_itself() {
        // Un raccourci posé sur Maj gauche elle-même : son propre appui ne
        // doit pas compter comme modificateur actif.
        let bindings = vec![parse_binding("capture", "ShiftLeft").unwrap()];
        let down = set(&[VK_LSHIFT.0 as u32]);
        assert_eq!(
            find_match(&bindings, &down, VK_LSHIFT.0 as u32),
            Some("capture".into())
        );
    }
}
