//! Simulation clavier/souris via SendInput.
//!
//! Arma 3 (moteur Real Virtuality) lit le clavier via DirectInput : les touches
//! doivent être injectées en scan codes (KEYEVENTF_SCANCODE), sinon le jeu les
//! ignore. Les noms de touches utilisent les codes W3C (KeyboardEvent.code),
//! identiques côté frontend : "KeyA", "Digit1", "F6", "PageDown", …

use std::thread::sleep;
use std::time::Duration;

use windows::Win32::Foundation::POINT;
use windows::Win32::System::Diagnostics::Debug::Beep;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    MapVirtualKeyW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT,
    KEYBD_EVENT_FLAGS, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE,
    MAPVK_VK_TO_VSC, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_RIGHTDOWN,
    MOUSEEVENTF_RIGHTUP, MOUSEINPUT, MOUSE_EVENT_FLAGS, VIRTUAL_KEY,
};
use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, SetCursorPos};

use crate::model::MouseButton;

/// Marqueur placé dans dwExtraInfo de toutes nos entrées injectées : le hook
/// clavier (hotkeys.rs) les ignore pour qu'une macro ne déclenche pas
/// elle-même un raccourci.
pub const INJECTION_MARKER: usize = 0x41524D41; // "ARMA"

/// Code W3C → (virtual key code, touche étendue).
pub fn key_to_vk(code: &str) -> Option<(u16, bool)> {
    // Lettres : "KeyA".."KeyZ"
    if let Some(letter) = code.strip_prefix("Key") {
        let bytes = letter.as_bytes();
        if bytes.len() == 1 && bytes[0].is_ascii_uppercase() {
            return Some((bytes[0] as u16, false));
        }
    }
    // Chiffres : "Digit0".."Digit9"
    if let Some(digit) = code.strip_prefix("Digit") {
        let bytes = digit.as_bytes();
        if bytes.len() == 1 && bytes[0].is_ascii_digit() {
            return Some((bytes[0] as u16, false));
        }
    }
    // Pavé numérique : "Numpad0".."Numpad9"
    if let Some(num) = code.strip_prefix("Numpad") {
        if let Ok(n) = num.parse::<u16>() {
            if n <= 9 {
                return Some((0x60 + n, false));
            }
        }
    }
    // Fonctions : "F1".."F24"
    if let Some(f) = code.strip_prefix('F') {
        if let Ok(n) = f.parse::<u16>() {
            if (1..=24).contains(&n) {
                return Some((0x70 + n - 1, false));
            }
        }
    }
    let (vk, ext) = match code {
        "Space" => (0x20, false),
        "Enter" => (0x0D, false),
        "NumpadEnter" => (0x0D, true),
        "Escape" => (0x1B, false),
        "Tab" => (0x09, false),
        "Backspace" => (0x08, false),
        "CapsLock" => (0x14, false),
        "ShiftLeft" => (0xA0, false),
        "ShiftRight" => (0xA1, false),
        "ControlLeft" => (0xA2, false),
        "ControlRight" => (0xA3, true),
        "AltLeft" => (0xA4, false),
        "AltRight" => (0xA5, true),
        "PageUp" => (0x21, true),
        "PageDown" => (0x22, true),
        "End" => (0x23, true),
        "Home" => (0x24, true),
        "Insert" => (0x2D, true),
        "Delete" => (0x2E, true),
        "ArrowLeft" => (0x25, true),
        "ArrowUp" => (0x26, true),
        "ArrowRight" => (0x27, true),
        "ArrowDown" => (0x28, true),
        "NumpadAdd" => (0x6B, false),
        "NumpadSubtract" => (0x6D, false),
        "NumpadMultiply" => (0x6A, false),
        "NumpadDivide" => (0x6F, true),
        "Comma" => (0xBC, false),
        "Period" => (0xBE, false),
        "Semicolon" => (0xBA, false),
        "Minus" => (0xBD, false),
        "Equal" => (0xBB, false),
        _ => return None,
    };
    Some((vk, ext))
}

fn send(inputs: &[INPUT]) {
    unsafe {
        SendInput(inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

fn key_input(scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(0),
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: INJECTION_MARKER,
            },
        },
    }
}

fn scan_and_flags(code: &str) -> Option<(u16, KEYBD_EVENT_FLAGS)> {
    let (vk, ext) = key_to_vk(code)?;
    let scan = unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) } as u16;
    let mut flags = KEYEVENTF_SCANCODE;
    if ext {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    Some((scan, flags))
}

pub fn key_down(code: &str) -> Result<(), String> {
    let (scan, flags) = scan_and_flags(code).ok_or_else(|| format!("touche inconnue : {code}"))?;
    send(&[key_input(scan, flags)]);
    Ok(())
}

pub fn key_up(code: &str) -> Result<(), String> {
    let (scan, flags) = scan_and_flags(code).ok_or_else(|| format!("touche inconnue : {code}"))?;
    send(&[key_input(scan, flags | KEYEVENTF_KEYUP)]);
    Ok(())
}

pub fn key_tap(code: &str) -> Result<(), String> {
    key_down(code)?;
    // Petit délai pour que le jeu enregistre bien l'appui.
    sleep(Duration::from_millis(30));
    key_up(code)
}

fn mouse_input(flags: MOUSE_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: 0,
                dy: 0,
                mouseData: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: INJECTION_MARKER,
            },
        },
    }
}

/// Déplace le curseur à (x, y) (coordonnées écran virtuel, multi-écrans) et clique.
pub fn click_at(button: MouseButton, x: i32, y: i32) {
    unsafe {
        let _ = SetCursorPos(x, y);
    }
    sleep(Duration::from_millis(15));
    let (down, up) = match button {
        MouseButton::Left => (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP),
        MouseButton::Right => (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP),
    };
    send(&[mouse_input(down)]);
    sleep(Duration::from_millis(30));
    send(&[mouse_input(up)]);
}

pub fn cursor_pos() -> (i32, i32) {
    let mut pt = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut pt);
    }
    (pt.x, pt.y)
}

pub fn beep(start: bool) {
    // Win32 Beep n'a pas de réglage de volume : on adoucit en baissant la
    // fréquence (moins perçant) et en raccourcissant la durée.
    let freq = if start { 523 } else { 392 };
    unsafe {
        let _ = Beep(freq, 70);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_keys_resolve() {
        assert_eq!(key_to_vk("KeyA"), Some((0x41, false)));
        assert_eq!(key_to_vk("Digit5"), Some((0x35, false)));
        assert_eq!(key_to_vk("F6"), Some((0x75, false)));
        assert_eq!(key_to_vk("F12"), Some((0x7B, false)));
        assert_eq!(key_to_vk("PageDown"), Some((0x22, true)));
        assert_eq!(key_to_vk("Space"), Some((0x20, false)));
        assert_eq!(key_to_vk("Numpad3"), Some((0x63, false)));
    }

    #[test]
    fn unknown_keys_rejected() {
        assert_eq!(key_to_vk("Banana"), None);
        assert_eq!(key_to_vk("F25"), None);
        assert_eq!(key_to_vk(""), None);
    }
}
