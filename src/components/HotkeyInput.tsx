import { prettyHotkey } from "../keys";

interface Props {
  value: string | null;
  placeholder?: string;
  allowClear?: boolean;
  onChange: (value: string | null) => void;
}

/** Champ qui enregistre le prochain raccourci clavier saisi (codes W3C). */
export function HotkeyInput({ value, placeholder, allowClear, onChange }: Props) {
  const handleKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    e.preventDefault();
    e.stopPropagation();
    const code = e.nativeEvent.code;
    // Un modificateur seul n'est pas un raccourci complet.
    if (/^(Control|Shift|Alt|Meta)/.test(code)) return;
    const parts: string[] = [];
    if (e.ctrlKey) parts.push("Ctrl");
    if (e.shiftKey) parts.push("Shift");
    if (e.altKey) parts.push("Alt");
    parts.push(code);
    onChange(parts.join("+"));
  };

  return (
    <span className="hotkey-input">
      <input
        readOnly
        value={value ? prettyHotkey(value) : ""}
        placeholder={placeholder ?? "Cliquer ici puis appuyer…"}
        onKeyDown={handleKeyDown}
      />
      {allowClear && value && (
        <button
          type="button"
          className="ghost"
          title="Effacer le raccourci"
          onClick={() => onChange(null)}
        >
          ✕
        </button>
      )}
    </span>
  );
}
