# Phase 0 — Fondations

> **Archive.** Cette page décrit la Phase 0 terminée. Les phases 1 et 2 sont
> documentées dans [PHASE-1-2.md](PHASE-1-2.md). Le code actuel contient le
> moteur Vanilla, l'installation et le lancement ; les limites de la Phase 0 ne
> sont plus toutes valables.

## Objectifs

1. Créer le projet Tauri 2, React, TypeScript.
2. Poser l'architecture modulaire et les frontières interface / métier.
3. Créer l'interface initiale et la navigation.
4. Établir un design system sombre et clair.
5. Préparer le stockage local et les contrats IPC.
6. Vérifier par compilation et tests.

## Livré

### Interface

- Fenêtre sans cadre avec barre de titre personnalisée.
- Barre latérale groupée : Jouer, Optimiser, Outils.
- Page d'accueil avec illustration originale, profil actif, état honnête du
  launcher, aperçu des 5 étapes de démarrage et bouton Jouer explicatif.
- Pages de navigation pour toutes les sections, avec la phase prévue.
- Thème sombre par défaut, thème clair, accent ambre.
- Animations discrètes, désactivables par réglage.
- Barrière d'erreur React : une panne affiche un message, pas un écran noir.

### Moteur

- `eclat-core` : erreurs typées, chemins validés, SQLite migrateur, réglages.
- `core-profiles` : modèle de profil, validation, CRUD, profil par défaut.
- Coquille Tauri : commandes `app_info`, `get_settings`, `save_settings`,
  `list_profiles`.
- Stockage des réglages dans SQLite, un document JSON validé.
- Profil par défaut isolé dans `instances/<uuid>`.

### Fichiers principaux

```text
package.json, vite.config.ts, tsconfig.json, index.html
src/App.tsx, src/main.tsx, src/styles/globals.css
src/components/layout/{AppShell,Sidebar,TitleBar}.tsx
src/components/ui/{Badge,Button,Card,Dialog,Tooltip}.tsx
src/components/ErrorBoundary.tsx, src/components/brand/Logo.tsx
src/features/home/HomePage.tsx
src/features/placeholder/PlaceholderPage.tsx
src/lib/{ipc,defaults,cn}.ts, src/stores/app.ts, src/hooks/useTheme.ts
crates/eclat-core/{Cargo.toml,src/{lib,error,paths,db,settings}.rs}
crates/core-profiles/{Cargo.toml,src/{lib,model,repo}.rs}
src-tauri/{Cargo.toml,build.rs,tauri.conf.json,capabilities/default.json}
src-tauri/src/{main,lib,state,commands}.rs
scripts/{make-icon.mjs,setup-windows.ps1}
docs/{ARCHITECTURE,PHASE-0,WINDOWS}.md
```

## Non livré volontairement

- Téléchargement et lancement de Minecraft (Phase 2).
- Compte Microsoft (Phase 3).
- Loaders (Phase 4).
- Modrinth (Phase 5).
- Optimisation (Phase 6).
- Sauvegardes, diagnostics, matériel (Phase 7).
- Installeur et mises à jour (Phase 8).

Les pages correspondantes affichent « Cette section est volontairement vide en
Phase 0. Aucune fonctionnalité n'est simulée. » Le bouton Jouer explique la
Phase 2 au lieu de simuler un lancement.

## Vérifications effectuées

| Vérification | Résultat |
|---|---|
| `npm run build` (TypeScript strict + Vite) | Réussi |
| `cargo test --workspace` | 14 tests réussis, 0 échec |
| Icônes Tauri générées | Réussi, `.ico` et `.icns` présents |
| Aperçu navigateur | Accueil, dialogue, navigation, thème clair |
| Persistance du thème après rechargement | Vérifiée dans le navigateur |
| Erreurs console pendant le parcours | Aucune |
| Compilation du shell Tauri | Non exécutée sous Linux (WebKit absent) |
| Lancement réel de Minecraft | Non exécuté (Phase 2) |

## Limites

1. **Tauri non compilé ici.** La machine de développement est Linux, sans WebKit.
   Le shell doit être compilé sur Windows. Voir `docs/WINDOWS.md`.
2. **Aucun installeur produit.** Un `.exe` Windows ne peut pas être livré depuis
   cette machine. Deux voies : compilation Windows, ou compilation GitHub
   automatique en Phase 8.
3. **Connexion Microsoft reportée.** L'application Azure doit être créée par
   vous, puis validée par Mojang. Le délai peut être long.
4. **Mode local sans vérification.** Votre choix contredit le §10 du cahier des
   charges. Il sera implémenté comme mode local explicite, sans contourner
   l'authentification, avec un avertissement. Les serveurs en ligne refuseront
   ce mode. Aucun jeton ne sera inventé.

## Tester la Phase 0

### Aperçu navigateur

```powershell
npm install
npm run dev
```

Ouvrir `http://localhost:3000`.

Parcours à vérifier :

1. L'accueil s'affiche avec l'illustration et le profil « Mon profil ».
2. Cliquer sur JOUER : le dialogue explique la Phase 2.
3. Cliquer sur le soleil : le thème clair s'applique.
4. Recharger : le thème clair est conservé.
5. Cliquer sur Profils : la page Phase 1 s'affiche.
6. Aucune erreur rouge dans la console.

### Application Windows

```powershell
npm install
npm run desktop:dev
```

La première compilation prend plusieurs minutes. Fermer la fenêtre arrête le
serveur. Pour l'installeur :

```powershell
npm run desktop:build
```

Sortie attendue :
`src-tauri/target/release/bundle/nsis/Eclat Launcher_0.1.0_x64-setup.exe`.

## Checklist de validation

- [ ] L'interface s'ouvre sans écran noir.
- [ ] La barre de titre déplace la fenêtre.
- [ ] Les boutons Réduire, Agrandir et Fermer fonctionnent.
- [ ] Le thème clair et le thème sombre sont lisibles.
- [ ] Le bouton Jouer affiche l'explication, sans faux lancement.
- [ ] Les 10 pages de navigation s'ouvrent.
- [ ] `npm run build` et `cargo test --workspace` passent.
- [ ] Les fichiers sont bien créés sous `%APPDATA%\EclatLauncher` après le
      premier lancement Windows.

## Prochaine phase

Les phases 1 et 2 sont livrées. Voir [PHASE-1-2.md](PHASE-1-2.md) pour l'état
réel et les vérifications. La Phase 3 concerne la connexion Microsoft, après
validation de l'application par Mojang.
