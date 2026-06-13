import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { Action, Config, Settings } from "./types";

export const getConfig = () => invoke<Config>("get_config");
export const getRunning = () => invoke<string | null>("get_running");
export const saveAction = (action: Action) =>
  invoke<Config>("save_action", { action });
export const deleteAction = (id: string) =>
  invoke<Config>("delete_action", { id });
export const saveSettings = (settings: Settings) =>
  invoke<Config>("save_settings", { settings });
export const selectAction = (id: string) =>
  invoke<Config>("select_action", { id });
export const toggleAction = (id: string) =>
  invoke<void>("toggle_action", { id });
export const stopAll = () => invoke<void>("stop_all");
export const startCapture = () => invoke<void>("start_capture");
export const endCapture = () => invoke<void>("end_capture");

export const onActionStarted = (
  cb: (id: string) => void,
): Promise<UnlistenFn> => listen<string>("action-started", (e) => cb(e.payload));

export const onActionStopped = (
  cb: (id: string) => void,
): Promise<UnlistenFn> => listen<string>("action-stopped", (e) => cb(e.payload));

export const onActionError = (
  cb: (message: string) => void,
): Promise<UnlistenFn> => listen<string>("action-error", (e) => cb(e.payload));

export const onHotkeyErrors = (
  cb: (errors: string[]) => void,
): Promise<UnlistenFn> =>
  listen<string[]>("hotkey-errors", (e) => cb(e.payload));

export const onPositionCaptured = (
  cb: (pos: { x: number; y: number }) => void,
): Promise<UnlistenFn> =>
  listen<{ x: number; y: number }>("position-captured", (e) => cb(e.payload));
