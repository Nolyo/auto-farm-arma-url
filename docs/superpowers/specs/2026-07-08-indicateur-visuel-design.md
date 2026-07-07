# Indicateur visuel d'exécution — Design

Date : 2026-07-08
Statut : validé sur le besoin (demande explicite) ; détails d'affichage choisis
en l'absence de l'utilisateur — révisables (voir « Décisions prises seul »)

## Besoin

Savoir d'un coup d'œil si une macro tourne, sans quitter le jeu des yeux :
« parfois la pêche je m'embrouille ». L'utilisateur veut choisir la position de
l'indicateur à l'écran, avec le même mécanisme de capture que les positions de
clic (touche F9). Pas de détection de pixels — un simple témoin d'état.

Bonus embarqué dans le même lot : bouton « Dupliquer cette action ».

## Décisions prises seul (utilisateur absent)

- **Toujours visible quand activé** : pastille grise quand rien ne tourne,
  verte pulsante quand une macro tourne. L'absence d'indicateur ne peut jamais
  signifier « arrêté » — c'est l'anti-ambiguïté maximal.
- **Nom de l'action affiché** pendant l'exécution (l'utilisateur a plusieurs
  actions : Pêche, Déchargement minerai…), rien qu'une pastille au repos.

## Architecture

### Fenêtre overlay (nouveau module Rust `indicator.rs`)

Une seconde WebviewWindow Tauri, label `indicator` :
sans décorations, transparente, toujours au premier plan, absente de la barre
des tâches, non focusable à la création, non redimensionnable, et
**click-through** (`set_ignore_cursor_events(true)`) — les clics passent au
jeu à travers elle. Taille fixe ~240×44 logique.

`indicator::sync(app)` : crée la fenêtre si besoin, la positionne
(`PhysicalPosition`, coordonnées écran virtuel — cohérent avec la capture
multi-écrans) et l'affiche si `settings.indicator.enabled`, sinon la cache.
Appelé au démarrage (setup) et après chaque sauvegarde de config
(`persist_and_sync`).

Limite connue : visible au-dessus du jeu en mode fenêtré ou plein écran
fenêtré uniquement (pas en plein écran exclusif). Sur multi-écrans, on peut
aussi la placer sur le second écran.

### Page overlay dédiée (Vite multi-pages)

`overlay.html` à la racine, entrée Rollup séparée dans `vite.config.ts`,
rendu par `src/overlay-main.tsx` → composant `Overlay` + `overlay.css` propre
(fond transparent). On ne réutilise PAS `App.css` (le `body` y est opaque).
La fenêtre Rust charge `WebviewUrl::App("overlay.html")` — valide en dev
(serveur Vite) comme en prod (dist). Un fragment `#overlay` sur `index.html`
n'est pas fiable via `WebviewUrl::App` (chemin, pas URL), d'où la page dédiée.

Le composant `Overlay` : au montage, `get_running` + `get_config` pour l'état
initial ; puis écoute des événements existants `action-started` /
`action-stopped` (diffusés à toutes les fenêtres par `app.emit`). Le nom de
l'action est résolu via `get_config` à chaque événement.

**Capabilities** : ajouter `"indicator"` à `windows` dans
`src-tauri/capabilities/default.json`, sinon la fenêtre ne peut ni invoquer
les commandes ni écouter les événements.

### Modèle

```rust
#[derive(Clone, Copy, ...)]
pub struct IndicatorSettings { pub enabled: bool, pub x: i32, pub y: i32 }
impl Default { enabled: false, x: 40, y: 40 }

// Dans Settings :
#[serde(default)]
pub indicator: IndicatorSettings,
```

`#[serde(default)]` est **impératif** : `store::load` remplace toute config
illisible par les valeurs par défaut — sans default, la mise à jour effacerait
les actions de l'utilisateur. Miroir TypeScript dans `types.ts`.

### Réglages (App.tsx)

Dans le panneau Réglages : case « Indicateur visuel à l'écran » ; quand elle
est cochée, une ligne « Position » réutilisant `PositionPicker` tel quel
(capture F9, coordonnées écran virtuel). La position capturée devient le coin
haut-gauche de la fenêtre overlay.

### Duplication d'action

Bouton « ⧉ Dupliquer » dans le pied de l'éditeur d'action : copie l'action
avec un nouvel id, nom suffixé « (copie) », **hotkey remis à null** (évite un
doublon de raccourci). `save_action` sélectionne automatiquement la nouvelle
action.

## Tests

- `model.rs` : un JSON `Settings` ancien format (sans `indicator`) se
  désérialise avec les défauts ; roundtrip avec indicator activé.
- `cargo test`, `tsc`, build Vite (2 pages), build Tauri.
- Vérification visuelle (utilisateur) : pastille visible en jeu fenêtré,
  passe au vert au lancement, clics traversants, position capturée respectée.

## Hors périmètre

- Détection de pixels / conditions visuelles.
- Personnalisation (taille, couleurs, opacité) de l'indicateur.
- Compteurs (durée, boucles) dans l'overlay — extension future naturelle.
