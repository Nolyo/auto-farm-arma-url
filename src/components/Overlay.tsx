import { useEffect, useState } from "react";
import * as api from "../api";

/**
 * Contenu de la fenêtre overlay (indicateur visuel) : pastille grise au
 * repos, verte + nom de l'action pendant l'exécution. L'état vient des
 * événements action-started/action-stopped diffusés à toutes les fenêtres.
 */
export function Overlay() {
  const [runningName, setRunningName] = useState<string | null>(null);

  useEffect(() => {
    // Jeton anti-course : un stop qui arrive pendant la résolution du nom
    // (get_config est asynchrone) ne doit pas être écrasé par celle-ci.
    let seq = 0;

    const resolveName = async (id: string | null) => {
      const mySeq = ++seq;
      if (!id) {
        setRunningName(null);
        return;
      }
      const config = await api.getConfig().catch(() => null);
      if (mySeq !== seq) return;
      const action = config?.actions.find((a) => a.id === id);
      setRunningName(action ? action.name : "Macro");
    };

    api.getRunning().then(resolveName).catch(() => {});
    const subscriptions = [
      api.onActionStarted((id) => void resolveName(id)),
      api.onActionStopped(() => {
        seq += 1;
        setRunningName(null);
      }),
    ];
    return () => {
      subscriptions.forEach((p) => p.then((unlisten) => unlisten()));
    };
  }, []);

  return (
    <div className={runningName ? "indicator running" : "indicator"}>
      <span className="dot" />
      {runningName && <span className="name">{runningName}</span>}
    </div>
  );
}
