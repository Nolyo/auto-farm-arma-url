import type { Hold, Repeat, Step } from "../types";
import { KEYS } from "../keys";
import { PositionPicker } from "./PositionPicker";

interface Props {
  step: Step;
  index: number;
  count: number;
  captureKey: string;
  onChange: (step: Step) => void;
  onDelete: () => void;
  onMove: (direction: -1 | 1) => void;
}

const STEP_TITLES: Record<Step["type"], string> = {
  mouse_click: "🖱 Clic souris",
  key_tap: "⌨ Appui touche",
  key_hold: "⌨ Maintien de touche",
  wait: "⏱ Attente",
};

export function StepEditor({
  step,
  index,
  count,
  captureKey,
  onChange,
  onDelete,
  onMove,
}: Props) {
  return (
    <div className="step">
      <div className="step-header">
        <span className="step-number">{index + 1}</span>
        <span className="step-title">{STEP_TITLES[step.type]}</span>
        <span className="step-buttons">
          <button
            type="button"
            className="ghost"
            disabled={index === 0}
            title="Monter"
            onClick={() => onMove(-1)}
          >
            ▲
          </button>
          <button
            type="button"
            className="ghost"
            disabled={index === count - 1}
            title="Descendre"
            onClick={() => onMove(1)}
          >
            ▼
          </button>
          <button type="button" className="ghost danger" title="Supprimer l'étape" onClick={onDelete}>
            ✕
          </button>
        </span>
      </div>
      <div className="step-body">{renderFields(step, captureKey, onChange)}</div>
    </div>
  );
}

function renderFields(
  step: Step,
  captureKey: string,
  onChange: (step: Step) => void,
) {
  switch (step.type) {
    case "mouse_click":
      return (
        <>
          <label>
            Bouton
            <select
              value={step.button}
              onChange={(e) =>
                onChange({ ...step, button: e.target.value as "left" | "right" })
              }
            >
              <option value="left">Clic gauche</option>
              <option value="right">Clic droit</option>
            </select>
          </label>
          <label>
            Position
            <PositionPicker
              x={step.x}
              y={step.y}
              captureKey={captureKey}
              onCaptured={(x, y) => onChange({ ...step, x, y })}
            />
          </label>
          <RepeatField
            value={step.repeat}
            onChange={(repeat) => onChange({ ...step, repeat })}
          />
          <label>
            Intervalle (ms)
            <NumberInput
              value={step.interval_ms}
              min={10}
              onChange={(interval_ms) => onChange({ ...step, interval_ms })}
            />
          </label>
        </>
      );

    case "key_tap":
      return (
        <>
          <KeyField
            value={step.key}
            onChange={(key) => onChange({ ...step, key })}
          />
          <RepeatField
            value={step.repeat}
            onChange={(repeat) => onChange({ ...step, repeat })}
          />
          <label>
            Intervalle (ms)
            <NumberInput
              value={step.interval_ms}
              min={10}
              onChange={(interval_ms) => onChange({ ...step, interval_ms })}
            />
          </label>
        </>
      );

    case "key_hold":
      return (
        <>
          <KeyField
            value={step.key}
            onChange={(key) => onChange({ ...step, key })}
          />
          <label>
            Touche secondaire
            <select
              value={step.key2 ?? ""}
              onChange={(e) =>
                onChange({ ...step, key2: e.target.value || null })
              }
            >
              <option value="">— Aucune —</option>
              {KEYS.map((k) => (
                <option key={k.code} value={k.code}>
                  {k.label}
                </option>
              ))}
            </select>
          </label>
          <label>
            Durée
            <span className="inline-group">
              <select
                value={step.duration.mode}
                onChange={(e) => {
                  const duration: Hold =
                    e.target.value === "infinite"
                      ? { mode: "infinite" }
                      : { mode: "ms", value: 5000 };
                  onChange({ ...step, duration });
                }}
              >
                <option value="ms">Pendant (ms)</option>
                <option value="infinite">Jusqu'à désactivation</option>
              </select>
              {step.duration.mode === "ms" && (
                <NumberInput
                  value={step.duration.value}
                  min={50}
                  onChange={(value) =>
                    onChange({ ...step, duration: { mode: "ms", value } })
                  }
                />
              )}
            </span>
          </label>
        </>
      );

    case "wait":
      return (
        <label>
          Durée (ms)
          <NumberInput
            value={step.duration_ms}
            min={50}
            onChange={(duration_ms) => onChange({ ...step, duration_ms })}
          />
        </label>
      );
  }
}

function KeyField({
  value,
  onChange,
}: {
  value: string;
  onChange: (key: string) => void;
}) {
  return (
    <label>
      Touche
      <select value={value} onChange={(e) => onChange(e.target.value)}>
        {KEYS.map((k) => (
          <option key={k.code} value={k.code}>
            {k.label}
          </option>
        ))}
      </select>
    </label>
  );
}

function RepeatField({
  value,
  onChange,
}: {
  value: Repeat;
  onChange: (repeat: Repeat) => void;
}) {
  return (
    <label>
      Répétitions
      <span className="inline-group">
        <select
          value={value.mode}
          onChange={(e) =>
            onChange(
              e.target.value === "infinite"
                ? { mode: "infinite" }
                : { mode: "times", value: 1 },
            )
          }
        >
          <option value="times">Nombre de fois</option>
          <option value="infinite">Jusqu'à désactivation</option>
        </select>
        {value.mode === "times" && (
          <NumberInput
            value={value.value}
            min={1}
            onChange={(n) => onChange({ mode: "times", value: n })}
          />
        )}
      </span>
    </label>
  );
}

function NumberInput({
  value,
  min,
  onChange,
}: {
  value: number;
  min: number;
  onChange: (value: number) => void;
}) {
  return (
    <input
      type="number"
      value={value}
      min={min}
      onChange={(e) => {
        const n = Number(e.target.value);
        if (Number.isFinite(n)) onChange(Math.max(min, Math.round(n)));
      }}
    />
  );
}
