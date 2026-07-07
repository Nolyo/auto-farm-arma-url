//! Moteur d'exécution : une seule action active à la fois, exécutée dans un
//! thread dédié, annulable à tout moment via un drapeau atomique.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Emitter};

use crate::input;
use crate::model::{Action, Hold, Repeat, Step};

struct Running {
    id: String,
    cancel: Arc<AtomicBool>,
}

#[derive(Clone, Default)]
pub struct Engine {
    running: Arc<Mutex<Option<Running>>>,
}

impl Engine {
    pub fn running_id(&self) -> Option<String> {
        self.running.lock().unwrap().as_ref().map(|r| r.id.clone())
    }

    /// Stoppe l'action en cours (le thread relâche ses touches et émet
    /// `action-stopped` en sortant). Retourne true si une action tournait.
    pub fn stop(&self) -> bool {
        let guard = self.running.lock().unwrap();
        match guard.as_ref() {
            Some(r) => {
                r.cancel.store(true, Ordering::SeqCst);
                true
            }
            None => false,
        }
    }

    pub fn start(&self, app: AppHandle, action: Action, beep: bool) {
        self.stop();
        let cancel = Arc::new(AtomicBool::new(false));
        *self.running.lock().unwrap() = Some(Running {
            id: action.id.clone(),
            cancel: cancel.clone(),
        });

        let engine = self.clone();
        thread::spawn(move || {
            let _ = app.emit("action-started", &action.id);
            if beep {
                input::beep(true);
            }

            run_action(&app, &action, &cancel);

            // Se retire de l'état uniquement si on est toujours l'action courante
            // (une autre a pu être démarrée entre-temps).
            {
                let mut guard = engine.running.lock().unwrap();
                if let Some(r) = guard.as_ref() {
                    if Arc::ptr_eq(&r.cancel, &cancel) {
                        *guard = None;
                    }
                }
            }
            let _ = app.emit("action-stopped", &action.id);
            if beep {
                input::beep(false);
            }
        });
    }
}

fn run_action(app: &AppHandle, action: &Action, cancel: &AtomicBool) {
    loop {
        for step in &action.steps {
            if !run_step(app, step, cancel) {
                return;
            }
        }
        if !action.loop_sequence || cancel.load(Ordering::SeqCst) {
            return;
        }
    }
}

/// Exécute une étape. Retourne false si l'action doit s'arrêter
/// (annulation ou erreur).
fn run_step(app: &AppHandle, step: &Step, cancel: &AtomicBool) -> bool {
    match step {
        Step::MouseClick {
            button,
            x,
            y,
            repeat,
            interval_ms,
        } => repeat_with_interval(*repeat, *interval_ms, cancel, || {
            input::click_at(*button, *x, *y);
            Ok(())
        })
        .unwrap_or_else(|e| fail(app, e)),

        Step::KeyTap {
            key,
            repeat,
            interval_ms,
        } => repeat_with_interval(*repeat, *interval_ms, cancel, || input::key_tap(key))
            .unwrap_or_else(|e| fail(app, e)),

        Step::KeyHold {
            key,
            key2,
            duration,
        } => {
            if let Err(e) = input::key_down(key) {
                return fail(app, e);
            }
            if let Some(key2) = key2 {
                // Léger décalage entre les deux appuis, comme un appui humain.
                thread::sleep(Duration::from_millis(15));
                if let Err(e) = input::key_down(key2) {
                    let _ = input::key_up(key);
                    return fail(app, e);
                }
            }
            let finished = match duration {
                Hold::Ms(ms) => sleep_cancellable(*ms, cancel),
                Hold::Infinite => {
                    while !cancel.load(Ordering::SeqCst) {
                        thread::sleep(Duration::from_millis(25));
                    }
                    false
                }
            };
            // Toujours relâcher les touches, même en cas d'annulation,
            // sinon elles restent coincées enfoncées.
            if let Some(key2) = key2 {
                let _ = input::key_up(key2);
            }
            let _ = input::key_up(key);
            finished
        }

        Step::Wait { duration_ms } => sleep_cancellable(*duration_ms, cancel),
    }
}

/// Répète `act` selon `repeat`, avec `interval_ms` entre chaque répétition.
/// Ok(false) = annulé, Err = erreur d'entrée (touche inconnue…).
fn repeat_with_interval(
    repeat: Repeat,
    interval_ms: u64,
    cancel: &AtomicBool,
    mut act: impl FnMut() -> Result<(), String>,
) -> Result<bool, String> {
    let interval = interval_ms.max(10);
    let mut done: u32 = 0;
    loop {
        if cancel.load(Ordering::SeqCst) {
            return Ok(false);
        }
        act()?;
        done = done.saturating_add(1);
        if let Repeat::Times(n) = repeat {
            if done >= n {
                return Ok(true);
            }
        }
        if !sleep_cancellable(interval, cancel) {
            return Ok(false);
        }
    }
}

/// Dort `ms` millisecondes par tranches, en surveillant l'annulation.
/// Retourne false si annulé pendant l'attente.
fn sleep_cancellable(ms: u64, cancel: &AtomicBool) -> bool {
    let mut remaining = ms;
    while remaining > 0 {
        if cancel.load(Ordering::SeqCst) {
            return false;
        }
        let chunk = remaining.min(25);
        thread::sleep(Duration::from_millis(chunk));
        remaining -= chunk;
    }
    !cancel.load(Ordering::SeqCst)
}

fn fail(app: &AppHandle, message: String) -> bool {
    eprintln!("erreur d'exécution : {message}");
    let _ = app.emit("action-error", &message);
    false
}
