import { useState } from "react";
import type { Action, Step } from "../types";
import { HotkeyInput } from "./HotkeyInput";
import { StepEditor } from "./StepEditor";

interface Props {
  action: Action;
  isActive: boolean;
  captureKey: string;
  onChange: (action: Action) => void;
  onDelete: () => void;
  onDuplicate: () => void;
  onToggle: () => void;
}

const NEW_STEPS: Record<Step["type"], () => Step> = {
  mouse_click: () => ({
    type: "mouse_click",
    button: "right",
    x: 960,
    y: 540,
    repeat: { mode: "infinite" },
    interval_ms: 1000,
  }),
  key_tap: () => ({
    type: "key_tap",
    key: "PageDown",
    repeat: { mode: "times", value: 1 },
    interval_ms: 200,
  }),
  key_hold: () => ({
    type: "key_hold",
    key: "PageDown",
    key2: null,
    duration: { mode: "infinite" },
  }),
  wait: () => ({ type: "wait", duration_ms: 1000 }),
};

export function ActionEditor({
  action,
  isActive,
  captureKey,
  onChange,
  onDelete,
  onDuplicate,
  onToggle,
}: Props) {
  const [confirmDelete, setConfirmDelete] = useState(false);

  const updateStep = (index: number, step: Step) => {
    const steps = action.steps.slice();
    steps[index] = step;
    onChange({ ...action, steps });
  };

  const deleteStep = (index: number) => {
    onChange({ ...action, steps: action.steps.filter((_, i) => i !== index) });
  };

  const moveStep = (index: number, direction: -1 | 1) => {
    const target = index + direction;
    if (target < 0 || target >= action.steps.length) return;
    const steps = action.steps.slice();
    [steps[index], steps[target]] = [steps[target], steps[index]];
    onChange({ ...action, steps });
  };

  const addStep = (type: Step["type"]) => {
    onChange({ ...action, steps: [...action.steps, NEW_STEPS[type]()] });
  };

  return (
    <div className="action-editor">
      <div className="editor-header">
        <input
          className="action-name-input"
          value={action.name}
          onChange={(e) => onChange({ ...action, name: e.target.value })}
        />
        <button
          type="button"
          className={isActive ? "toggle running" : "toggle"}
          onClick={onToggle}
        >
          {isActive ? "■ Arrêter" : "▶ Lancer"}
        </button>
      </div>

      <div className="editor-options">
        <label>
          Raccourci dédié
          <HotkeyInput
            value={action.hotkey}
            allowClear
            placeholder="Aucun — cliquer puis appuyer"
            onChange={(hotkey) => onChange({ ...action, hotkey })}
          />
        </label>
        <label className="checkbox">
          <input
            type="checkbox"
            checked={action.loop_sequence}
            onChange={(e) =>
              onChange({ ...action, loop_sequence: e.target.checked })
            }
          />
          Répéter toute la séquence jusqu'à désactivation
        </label>
      </div>

      <h3>Étapes</h3>
      <div className="steps">
        {action.steps.map((step, i) => (
          <StepEditor
            key={i}
            step={step}
            index={i}
            count={action.steps.length}
            captureKey={captureKey}
            onChange={(s) => updateStep(i, s)}
            onDelete={() => deleteStep(i)}
            onMove={(d) => moveStep(i, d)}
          />
        ))}
        {action.steps.length === 0 && (
          <p className="empty">Aucune étape — ajoute la première ci-dessous.</p>
        )}
      </div>

      <div className="add-step">
        <span>Ajouter :</span>
        <button type="button" onClick={() => addStep("mouse_click")}>
          🖱 Clic souris
        </button>
        <button type="button" onClick={() => addStep("key_tap")}>
          ⌨ Appui touche
        </button>
        <button type="button" onClick={() => addStep("key_hold")}>
          ⌨ Maintien touche
        </button>
        <button type="button" onClick={() => addStep("wait")}>
          ⏱ Attente
        </button>
      </div>

      <div className="editor-footer">
        <button type="button" className="ghost" onClick={onDuplicate}>
          ⧉ Dupliquer cette action
        </button>
        {confirmDelete ? (
          <span className="inline-group">
            <span>Supprimer « {action.name} » ?</span>
            <button type="button" className="danger" onClick={onDelete}>
              Oui, supprimer
            </button>
            <button type="button" className="ghost" onClick={() => setConfirmDelete(false)}>
              Annuler
            </button>
          </span>
        ) : (
          <button
            type="button"
            className="ghost danger"
            onClick={() => setConfirmDelete(true)}
          >
            Supprimer cette action
          </button>
        )}
      </div>
    </div>
  );
}
