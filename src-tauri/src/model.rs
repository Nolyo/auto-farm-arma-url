use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum MouseButton {
    Left,
    Right,
}

/// Nombre de répétitions d'une étape : N fois ou jusqu'à désactivation.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "mode", content = "value", rename_all = "lowercase")]
pub enum Repeat {
    Times(u32),
    Infinite,
}

/// Durée d'un maintien de touche : X ms ou jusqu'à désactivation.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "mode", content = "value", rename_all = "lowercase")]
pub enum Hold {
    Ms(u64),
    Infinite,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Step {
    MouseClick {
        button: MouseButton,
        x: i32,
        y: i32,
        repeat: Repeat,
        interval_ms: u64,
    },
    KeyTap {
        key: String,
        repeat: Repeat,
        interval_ms: u64,
    },
    KeyHold {
        key: String,
        /// Touche secondaire maintenue en même temps (ex: Maj pour sprinter).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        key2: Option<String>,
        duration: Hold,
    },
    Wait {
        duration_ms: u64,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Action {
    pub id: String,
    pub name: String,
    /// Raccourci global dédié, format "Ctrl+F7" (codes clavier W3C), optionnel.
    pub hotkey: Option<String>,
    /// Répéter toute la séquence jusqu'à désactivation.
    pub loop_sequence: bool,
    pub steps: Vec<Step>,
}

/// Réglages de l'indicateur visuel d'exécution (fenêtre overlay).
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct IndicatorSettings {
    pub enabled: bool,
    /// Coin haut-gauche de l'overlay (coordonnées écran virtuel, multi-écrans).
    pub x: i32,
    pub y: i32,
}

impl Default for IndicatorSettings {
    fn default() -> Self {
        IndicatorSettings {
            enabled: false,
            x: 40,
            y: 40,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    /// Raccourci qui active/désactive l'action sélectionnée dans l'UI.
    pub master_hotkey: String,
    /// Raccourci qui stoppe tout immédiatement.
    pub panic_hotkey: String,
    /// Touche utilisée pour capturer une position à l'écran.
    pub capture_key: String,
    /// Bip sonore à l'activation/désactivation.
    pub beep: bool,
    /// Indicateur visuel : default obligatoire, store::load remplace toute
    /// config illisible par les valeurs d'usine (perte des actions sinon).
    #[serde(default)]
    pub indicator: IndicatorSettings,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    pub actions: Vec<Action>,
    pub settings: Settings,
    pub selected_action_id: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        let peche = Action {
            id: "example-peche".into(),
            name: "Pêche".into(),
            hotkey: None,
            loop_sequence: false,
            steps: vec![
                Step::MouseClick {
                    button: MouseButton::Left,
                    x: 960,
                    y: 540,
                    repeat: Repeat::Times(1),
                    interval_ms: 500,
                },
                Step::KeyHold {
                    key: "PageDown".into(),
                    key2: None,
                    duration: Hold::Infinite,
                },
            ],
        };
        let minerai = Action {
            id: "example-minerai".into(),
            name: "Déchargement minerai".into(),
            hotkey: None,
            loop_sequence: false,
            steps: vec![Step::MouseClick {
                button: MouseButton::Right,
                x: 960,
                y: 540,
                repeat: Repeat::Infinite,
                interval_ms: 1500,
            }],
        };
        Config {
            selected_action_id: Some(peche.id.clone()),
            actions: vec![peche, minerai],
            settings: Settings {
                master_hotkey: "F6".into(),
                // Pas F12 : capture d'écran Steam par défaut.
                panic_hotkey: "F11".into(),
                capture_key: "F9".into(),
                beep: true,
                indicator: IndicatorSettings::default(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_serialization_roundtrip() {
        let steps = vec![
            Step::MouseClick {
                button: MouseButton::Right,
                x: 100,
                y: 200,
                repeat: Repeat::Infinite,
                interval_ms: 1500,
            },
            Step::KeyTap {
                key: "PageDown".into(),
                repeat: Repeat::Times(10),
                interval_ms: 100,
            },
            Step::KeyHold {
                key: "PageDown".into(),
                key2: Some("ShiftLeft".into()),
                duration: Hold::Ms(30000),
            },
            Step::Wait { duration_ms: 2000 },
        ];
        let json = serde_json::to_string(&steps).unwrap();
        let back: Vec<Step> = serde_json::from_str(&json).unwrap();
        assert_eq!(steps, back);
    }

    #[test]
    fn settings_without_indicator_still_deserialize() {
        // Ancien format, sans bloc indicator : compat avec les configs
        // sauvegardées (sinon store::load repartirait des valeurs d'usine).
        let json = r#"{"master_hotkey":"F6","panic_hotkey":"F11","capture_key":"F9","beep":true}"#;
        let settings: Settings = serde_json::from_str(json).unwrap();
        assert_eq!(settings.indicator, IndicatorSettings::default());
        assert!(!settings.indicator.enabled);
    }

    #[test]
    fn key_hold_without_key2_still_deserializes() {
        // Ancien format, sans champ key2 : compat avec les configs sauvegardées.
        let json = r#"{"type":"key_hold","key":"KeyZ","duration":{"mode":"infinite"}}"#;
        let step: Step = serde_json::from_str(json).unwrap();
        assert_eq!(
            step,
            Step::KeyHold {
                key: "KeyZ".into(),
                key2: None,
                duration: Hold::Infinite,
            }
        );
        // key2 explicitement null (envoyé par le frontend) : idem.
        let json = r#"{"type":"key_hold","key":"KeyZ","key2":null,"duration":{"mode":"infinite"}}"#;
        let step: Step = serde_json::from_str(json).unwrap();
        assert!(matches!(step, Step::KeyHold { key2: None, .. }));
    }

    #[test]
    fn default_config_has_examples() {
        let config = Config::default();
        assert_eq!(config.actions.len(), 2);
        assert!(config.selected_action_id.is_some());
    }
}
