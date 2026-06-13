# ArmaMacro

Petit outil Windows pour automatiser les tâches répétitives d'Arma 3 RP
(déchargement de minerais, pêche…). Tu programmes des **actions** — des
séquences d'étapes clavier/souris — et tu les actives/désactives avec un
raccourci clavier global, sans quitter le jeu.

## Fonctionnalités

- **Actions composables** : chaque action est une suite d'étapes :
  - 🖱 Clic souris (gauche/droit) à une position écran enregistrée, répété
    N fois ou jusqu'à désactivation, avec intervalle configurable
  - ⌨ Appui touche (répété)
  - ⌨ Maintien de touche (pendant X ms ou jusqu'à désactivation)
  - ⏱ Attente
  - Option « répéter toute la séquence » en boucle
- **Raccourcis globaux** (fonctionnent dans le jeu) :
  - Raccourci principal (défaut `F6`) : active/désactive l'action sélectionnée
  - Raccourci dédié optionnel par action
  - Raccourci panique (défaut `F11`) : stoppe tout immédiatement
- **Capture de position** : place ta souris (même en jeu) et appuie sur la
  touche de capture (défaut `F9`) — compatible multi-écrans
- Bip optionnel à l'activation/désactivation, état visible dans la fenêtre
- Configuration sauvegardée automatiquement (`%APPDATA%\com.nolyo.armamacro\config.json`)

## Utilisation type

**Pêche** : étape 1 = clic gauche ×1 à la position capturée, étape 2 =
maintien de Page Bas jusqu'à désactivation. Tu lances avec `F6`, tu
re-appuies sur `F6` quand l'hameçon est remonté.

**Déchargement minerai** : une seule étape = clic droit à la position du menu
d'interaction, répété jusqu'à désactivation, intervalle ~1500 ms.

## Développement

```powershell
npm install
npm run tauri dev      # lancer en mode développement
npm run tauri build    # produire le .exe / l'installeur (src-tauri/target/release)
cargo test --manifest-path src-tauri/Cargo.toml   # tests Rust
```

## Notes techniques

- Les raccourcis globaux utilisent un **hook clavier bas niveau**
  (`WH_KEYBOARD_LL`, comme AutoHotkey), pas `RegisterHotKey` : Arma 3
  consomme le clavier via DirectInput et `RegisterHotKey` ne se déclenche
  pas quand le jeu a le focus. Les touches de raccourci sont bloquées pour
  les autres applications (évite par ex. la capture d'écran Steam).
- L'injection clavier utilise `SendInput` avec **scan codes**
  (`KEYEVENTF_SCANCODE`) : indispensable pour qu'Arma 3 (DirectInput)
  reconnaisse les touches simulées. Nos entrées simulées sont marquées
  (`dwExtraInfo`) et ignorées par le hook pour éviter tout auto-déclenchement.
- Arma 3 doit tourner en **fenêtré ou borderless** de préférence.
- Si le jeu est lancé **en administrateur**, Windows (UIPI) bloque les
  entrées simulées : lance alors ArmaMacro en administrateur aussi.
- Les noms de touches utilisent les codes W3C (`KeyA`, `PageDown`, `F6`…),
  identiques entre le frontend et la table Rust (`src-tauri/src/input.rs`).
