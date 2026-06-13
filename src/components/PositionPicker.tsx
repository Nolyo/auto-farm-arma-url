import { useEffect, useRef, useState } from "react";
import type { UnlistenFn } from "@tauri-apps/api/event";
import * as api from "../api";
import { keyLabel } from "../keys";

interface Props {
  x: number;
  y: number;
  captureKey: string;
  onCaptured: (x: number, y: number) => void;
}

/**
 * Capture d'une position écran : pendant la capture, la touche dédiée
 * (réglages) est écoutée globalement — on peut donc viser dans le jeu.
 */
export function PositionPicker({ x, y, captureKey, onCaptured }: Props) {
  const [capturing, setCapturing] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const onCapturedRef = useRef(onCaptured);
  onCapturedRef.current = onCaptured;

  useEffect(() => {
    if (!capturing) return;
    let cancelled = false;
    let unlisten: UnlistenFn | undefined;

    api
      .onPositionCaptured((pos) => {
        onCapturedRef.current(pos.x, pos.y);
        setCapturing(false);
      })
      .then((un) => {
        unlisten = un;
        if (cancelled) un();
      });

    api.startCapture().catch((e) => {
      setError(String(e));
      setCapturing(false);
    });

    return () => {
      cancelled = true;
      unlisten?.();
      api.endCapture().catch(() => {});
    };
  }, [capturing]);

  return (
    <span className="position-picker">
      <span className="coords">
        ({x}, {y})
      </span>
      {capturing ? (
        <>
          <span className="capture-hint">
            Place ta souris puis appuie sur <kbd>{keyLabel(captureKey)}</kbd>
          </span>
          <button type="button" className="ghost" onClick={() => setCapturing(false)}>
            Annuler
          </button>
        </>
      ) : (
        <button
          type="button"
          onClick={() => {
            setError(null);
            setCapturing(true);
          }}
        >
          📍 Capturer
        </button>
      )}
      {error && <span className="error">{error}</span>}
    </span>
  );
}
