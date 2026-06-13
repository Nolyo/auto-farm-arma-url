import type { Action } from "../types";
import { prettyHotkey } from "../keys";

interface Props {
  actions: Action[];
  selectedId: string | null;
  activeId: string | null;
  onSelect: (id: string) => void;
  onAdd: () => void;
}

export function ActionList({
  actions,
  selectedId,
  activeId,
  onSelect,
  onAdd,
}: Props) {
  return (
    <div className="action-list">
      <div className="action-list-header">
        <h2>Actions</h2>
        <button type="button" onClick={onAdd}>
          + Nouvelle
        </button>
      </div>
      <ul>
        {actions.map((action) => (
          <li
            key={action.id}
            className={[
              action.id === selectedId ? "selected" : "",
              action.id === activeId ? "active" : "",
            ].join(" ")}
            onClick={() => onSelect(action.id)}
          >
            <span className="action-name">{action.name}</span>
            <span className="action-meta">
              {action.id === activeId && (
                <span className="badge-active">● ACTIVE</span>
              )}
              {action.hotkey && (
                <kbd>{prettyHotkey(action.hotkey)}</kbd>
              )}
            </span>
          </li>
        ))}
        {actions.length === 0 && (
          <li className="empty">Aucune action — crée la première !</li>
        )}
      </ul>
    </div>
  );
}
