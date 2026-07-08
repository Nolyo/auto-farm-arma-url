import { useCallback, useEffect, useRef, useState } from "react";
import * as api from "./api";
import type { Action, Config, Settings } from "./types";
import { ActionList } from "./components/ActionList";
import { ActionEditor } from "./components/ActionEditor";
import { HotkeyInput } from "./components/HotkeyInput";
import { PositionPicker } from "./components/PositionPicker";
import { prettyHotkey } from "./keys";
import "./App.css";

export default function App() {
  const [config, setConfig] = useState<Config | null>(null);
  const [activeId, setActiveId] = useState<string | null>(null);
  const [toast, setToast] = useState<string | null>(null);
  const saveTimer = useRef<number | undefined>(undefined);
  const toastTimer = useRef<number | undefined>(undefined);

  const showToast = useCallback((message: string) => {
    setToast(message);
    window.clearTimeout(toastTimer.current);
    toastTimer.current = window.setTimeout(() => setToast(null), 6000);
  }, []);

  useEffect(() => {
    api.getConfig().then(setConfig).catch((e) => showToast(String(e)));
    api.getRunning().then(setActiveId).catch(() => {});
    const subscriptions = [
      api.onActionStarted((id) => setActiveId(id)),
      api.onActionStopped((id) =>
        setActiveId((current) => (current === id ? null : current)),
      ),
      api.onActionError((message) => showToast(`⚠ ${message}`)),
      api.onHotkeyErrors((errors) => showToast(`⚠ ${errors.join(" — ")}`)),
    ];
    return () => {
      subscriptions.forEach((p) => p.then((unlisten) => unlisten()));
    };
  }, [showToast]);

  // Mise à jour optimiste + sauvegarde différée (on tape dans les champs).
  const updateAction = useCallback(
    (action: Action) => {
      setConfig((c) =>
        c
          ? {
              ...c,
              actions: c.actions.map((a) => (a.id === action.id ? action : a)),
            }
          : c,
      );
      window.clearTimeout(saveTimer.current);
      saveTimer.current = window.setTimeout(() => {
        api.saveAction(action).catch((e) => showToast(`⚠ ${e}`));
      }, 400);
    },
    [showToast],
  );

  const addAction = useCallback(() => {
    const action: Action = {
      id: crypto.randomUUID(),
      name: "Nouvelle action",
      hotkey: null,
      loop_sequence: false,
      steps: [],
    };
    api.saveAction(action).then(setConfig).catch((e) => showToast(`⚠ ${e}`));
  }, [showToast]);

  const removeAction = useCallback(
    (id: string) => {
      api.deleteAction(id).then(setConfig).catch((e) => showToast(`⚠ ${e}`));
    },
    [showToast],
  );

  const duplicateAction = useCallback(
    (source: Action) => {
      const action: Action = {
        ...source,
        id: crypto.randomUUID(),
        name: `${source.name} (copie)`,
        // Pas de copie du raccourci : deux actions sur la même touche.
        hotkey: null,
        steps: structuredClone(source.steps),
      };
      api.saveAction(action).then(setConfig).catch((e) => showToast(`⚠ ${e}`));
    },
    [showToast],
  );

  const select = useCallback(
    (id: string) => {
      setConfig((c) => (c ? { ...c, selected_action_id: id } : c));
      api.selectAction(id).catch((e) => showToast(`⚠ ${e}`));
    },
    [showToast],
  );

  const updateSettings = useCallback(
    (settings: Settings) => {
      setConfig((c) => (c ? { ...c, settings } : c));
      api.saveSettings(settings).catch((e) => showToast(`⚠ ${e}`));
    },
    [showToast],
  );

  if (!config) {
    return <main className="loading">Chargement…</main>;
  }

  const selected =
    config.actions.find((a) => a.id === config.selected_action_id) ?? null;
  const active = config.actions.find((a) => a.id === activeId) ?? null;
  const { settings } = config;

  return (
    <main className="app">
      <div className="columns">
        <aside className="left">
          <ActionList
            actions={config.actions}
            selectedId={config.selected_action_id}
            activeId={activeId}
            onSelect={select}
            onAdd={addAction}
          />

          <section className="settings">
            <h2>Réglages</h2>
            <label>
              Raccourci principal
              <HotkeyInput
                value={settings.master_hotkey}
                onChange={(v) =>
                  v && updateSettings({ ...settings, master_hotkey: v })
                }
              />
            </label>
            <p className="hint">
              Active/désactive l'action sélectionnée, depuis le jeu.
            </p>
            <label>
              Raccourci panique
              <HotkeyInput
                value={settings.panic_hotkey}
                onChange={(v) =>
                  v && updateSettings({ ...settings, panic_hotkey: v })
                }
              />
            </label>
            <p className="hint">Stoppe tout immédiatement.</p>
            <label>
              Touche de capture
              <HotkeyInput
                value={settings.capture_key}
                onChange={(v) =>
                  v && updateSettings({ ...settings, capture_key: v })
                }
              />
            </label>
            <p className="hint">Utilisée pour enregistrer une position écran.</p>
            <label className="checkbox">
              <input
                type="checkbox"
                checked={settings.beep}
                onChange={(e) =>
                  updateSettings({ ...settings, beep: e.target.checked })
                }
              />
              Bip à l'activation/désactivation
            </label>
            <label className="checkbox">
              <input
                type="checkbox"
                checked={settings.indicator.enabled}
                onChange={(e) =>
                  updateSettings({
                    ...settings,
                    indicator: {
                      ...settings.indicator,
                      enabled: e.target.checked,
                    },
                  })
                }
              />
              Indicateur visuel à l'écran
            </label>
            {settings.indicator.enabled && (
              <label>
                Position de l'indicateur
                <PositionPicker
                  x={settings.indicator.x}
                  y={settings.indicator.y}
                  captureKey={settings.capture_key}
                  onCaptured={(x, y) =>
                    updateSettings({
                      ...settings,
                      indicator: { ...settings.indicator, x, y },
                    })
                  }
                />
              </label>
            )}
            <p className="hint">
              Pastille toujours affichée : verte quand une macro tourne. Jeu en
              fenêtré ou plein écran fenêtré (pas de plein écran exclusif).
            </p>
          </section>
        </aside>

        <section className="right">
          {selected ? (
            <ActionEditor
              key={selected.id}
              action={selected}
              isActive={selected.id === activeId}
              captureKey={settings.capture_key}
              onChange={updateAction}
              onDelete={() => removeAction(selected.id)}
              onDuplicate={() => duplicateAction(selected)}
              onToggle={() => api.toggleAction(selected.id)}
            />
          ) : (
            <p className="empty">Sélectionne ou crée une action à gauche.</p>
          )}
        </section>
      </div>

      <footer className={active ? "statusbar running" : "statusbar"}>
        {active ? (
          <>
            <span className="status-dot" />
            <span>
              <strong>{active.name}</strong> en cours…
            </span>
            <button type="button" className="danger" onClick={() => api.stopAll()}>
              ■ STOP ({prettyHotkey(settings.panic_hotkey)})
            </button>
          </>
        ) : (
          <span className="idle">
            Inactif — sélectionne une action et appuie sur{" "}
            <kbd>{prettyHotkey(settings.master_hotkey)}</kbd>
          </span>
        )}
        {toast && <span className="toast">{toast}</span>}
      </footer>
    </main>
  );
}
