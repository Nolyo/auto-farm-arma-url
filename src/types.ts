// Types miroirs du modèle Rust (src-tauri/src/model.rs) — la sérialisation
// serde (tags "mode"/"type") doit rester strictement identique des deux côtés.

export type MouseButton = "left" | "right";

export type Repeat = { mode: "times"; value: number } | { mode: "infinite" };

export type Hold = { mode: "ms"; value: number } | { mode: "infinite" };

export type Step =
  | {
      type: "mouse_click";
      button: MouseButton;
      x: number;
      y: number;
      repeat: Repeat;
      interval_ms: number;
    }
  | { type: "key_tap"; key: string; repeat: Repeat; interval_ms: number }
  | { type: "key_hold"; key: string; key2?: string | null; duration: Hold }
  | { type: "wait"; duration_ms: number };

export type StepType = Step["type"];

export interface Action {
  id: string;
  name: string;
  hotkey: string | null;
  loop_sequence: boolean;
  steps: Step[];
}

export interface IndicatorSettings {
  enabled: boolean;
  x: number;
  y: number;
}

export interface Settings {
  master_hotkey: string;
  panic_hotkey: string;
  capture_key: string;
  beep: boolean;
  indicator: IndicatorSettings;
}

export interface Config {
  actions: Action[];
  settings: Settings;
  selected_action_id: string | null;
}
