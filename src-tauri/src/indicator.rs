//! Indicateur visuel d'exécution : petite fenêtre overlay toujours au premier
//! plan, transparente et traversante aux clics, qui affiche l'état du moteur
//! (pastille grise au repos, verte + nom de l'action en cours). Visible
//! au-dessus du jeu en fenêtré ou plein écran fenêtré uniquement — pas en
//! plein écran exclusif.

use tauri::{AppHandle, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder};

use crate::AppState;

const LABEL: &str = "indicator";

/// Crée la fenêtre overlay, cachée. À appeler UNE fois, dans setup() : créer
/// une fenêtre depuis une commande synchrone bloque l'application sur Windows
/// (la commande tourne sur le thread principal et attend la boucle
/// d'événements… qu'elle bloque elle-même — deadlock wry#583). Au démarrage,
/// la boucle n'a pas encore commencé : la création est simplement mise en
/// attente.
pub fn init(app: &AppHandle) {
    let built = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("overlay.html".into()))
        .title("Indicateur ArmaMacro")
        .inner_size(240.0, 44.0)
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        // Ne vole jamais le focus au jeu.
        .focused(false)
        .shadow(false)
        .visible(false)
        .build();
    match built {
        Ok(win) => {
            // Les clics traversent l'indicateur jusqu'au jeu.
            let _ = win.set_ignore_cursor_events(true);
        }
        Err(e) => eprintln!("création de l'indicateur impossible : {e}"),
    }
}

/// Applique les réglages courants : positionne et affiche la fenêtre si
/// l'indicateur est activé, la cache sinon. Uniquement des opérations non
/// bloquantes (messages postés à la boucle d'événements) : sûr depuis une
/// commande synchrone, contrairement à la création (voir init).
pub fn sync(app: &AppHandle) {
    let settings = {
        let state = app.state::<AppState>();
        let cfg = state.config.lock().unwrap();
        cfg.settings.indicator
    };

    let Some(win) = app.get_webview_window(LABEL) else {
        return;
    };
    if settings.enabled {
        let _ = win.set_position(PhysicalPosition::new(settings.x, settings.y));
        let _ = win.show();
    } else {
        let _ = win.hide();
    }
}
