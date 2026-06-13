// Liste des touches disponibles pour les étapes, en codes W3C
// (KeyboardEvent.code) — mêmes noms que la table Rust (input.rs).

const NAMED: Array<[string, string]> = [
  ["PageDown", "Page Bas"],
  ["PageUp", "Page Haut"],
  ["Space", "Espace"],
  ["Enter", "Entrée"],
  ["Tab", "Tab"],
  ["Backspace", "Retour arrière"],
  ["Escape", "Échap"],
  ["Home", "Début"],
  ["End", "Fin"],
  ["Insert", "Inser"],
  ["Delete", "Suppr"],
  ["ArrowUp", "Flèche Haut"],
  ["ArrowDown", "Flèche Bas"],
  ["ArrowLeft", "Flèche Gauche"],
  ["ArrowRight", "Flèche Droite"],
  ["ShiftLeft", "Maj gauche"],
  ["ControlLeft", "Ctrl gauche"],
  ["AltLeft", "Alt gauche"],
];

const NAMED_MAP = new Map(NAMED);

export const KEYS: Array<{ code: string; label: string }> = [
  ...NAMED.map(([code, label]) => ({ code, label })),
  ...Array.from({ length: 26 }, (_, i) => {
    const letter = String.fromCharCode(65 + i);
    return { code: `Key${letter}`, label: letter };
  }),
  ...Array.from({ length: 10 }, (_, i) => ({
    code: `Digit${i}`,
    label: `${i}`,
  })),
  ...Array.from({ length: 12 }, (_, i) => ({
    code: `F${i + 1}`,
    label: `F${i + 1}`,
  })),
  ...Array.from({ length: 10 }, (_, i) => ({
    code: `Numpad${i}`,
    label: `Pavé num. ${i}`,
  })),
];

export function keyLabel(code: string): string {
  const named = NAMED_MAP.get(code);
  if (named) return named;
  if (code.startsWith("Key")) return code.slice(3);
  if (code.startsWith("Digit")) return code.slice(5);
  if (code.startsWith("Numpad")) return `Pavé num. ${code.slice(6)}`;
  return code;
}

/** "Ctrl+KeyA" → "Ctrl + A", pour l'affichage des raccourcis. */
export function prettyHotkey(hotkey: string): string {
  return hotkey
    .split("+")
    .map((part) =>
      ["Ctrl", "Shift", "Alt"].includes(part) ? part : keyLabel(part),
    )
    .join(" + ");
}
