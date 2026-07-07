# Maintien combiné de deux touches — Design

Date : 2026-07-08
Statut : validé (besoin confirmé par l'utilisateur ; approche recommandée retenue
en son absence — révisable)

## Besoin

Pouvoir maintenir **deux touches simultanément** dans une étape de macro, par
exemple `Maj gauche + Z` pour sprinter dans Arma 3. Le maintien d'une seule
touche existe déjà (étape « Maintien de touche », durée en ms ou jusqu'à
désactivation) et couvre le besoin mono-touche.

Limite assumée : deux touches maximum (l'utilisateur a explicitement validé
« si pas possible, on reste sur une » — pas besoin de N touches).

## Approche retenue

Ajouter une **touche secondaire optionnelle** à l'étape `KeyHold` existante,
plutôt qu'une liste de touches (migration + UI plus lourde, YAGNI) ou un
nouveau type d'étape « combo » (duplication de logique, deux étapes quasi
identiques dans l'UI).

## Modèle (Rust + TypeScript)

```rust
KeyHold {
    key: String,
    /// Touche secondaire maintenue en même temps (ex: Maj pour sprinter).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    key2: Option<String>,
    duration: Hold,
},
```

```ts
| { type: "key_hold"; key: string; key2?: string | null; duration: Hold }
```

Compatibilité : les configs existantes (sans `key2`) se désérialisent en
`key2: None` grâce à `#[serde(default)]`. Côté JS, `null` et champ absent sont
équivalents (serde désérialise `null` en `None`).

## Moteur (engine.rs)

Dans le bras `Step::KeyHold` :

1. `key_down(key)` ; en cas d'erreur → échec comme avant.
2. Si `key2` présente : court délai (~15 ms, imite un appui humain), puis
   `key_down(key2)`. En cas d'erreur (touche inconnue), relâcher `key` avant
   d'échouer — ne jamais laisser une touche coincée.
3. Attente selon `duration` (inchangé : ms annulable ou infini).
4. Relâchement **dans l'ordre inverse** (`key2` puis `key`), toujours exécuté
   même en cas d'annulation.

## UI (StepEditor.tsx, ActionEditor.tsx)

- L'étape « ⌨ Maintien de touche » gagne un second sélecteur
  « Touche secondaire » avec l'option par défaut « — Aucune — »
  (valeur vide → `key2: null`).
- Le défaut de création d'étape (`NEW_STEPS.key_hold`) inclut `key2: null`.

## Tests

- `model.rs` : roundtrip sérialisation avec `key2` renseignée ;
  désérialisation d'un JSON ancien format (sans `key2`) → `None`.
- Vérification build : `cargo test`, `cargo build`, `tsc`/`vite build`.

## Hors périmètre

- Plus de deux touches maintenues.
- Décalage configurable entre les deux appuis.
- Combos pour `KeyTap` (appui bref).
