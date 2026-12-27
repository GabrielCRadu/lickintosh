# Lickintosh 1.3 bêta

## Nouveautés

- **Animations de fenêtres** : génie, échelle, papier froissé, brûlure, goutte d'eau, verre brisé, ou aucune. Au choix dans Réglages → Apparence.
- **Barres de titre** intégrées (`plugin/bars`), fondues dans la fenêtre, avec leurs réglages.
- **Barre sur les 4 bords**, flottante ou non, avec ordre et masquage des icônes.
- **Notch et Dock positionnables** ; avec une barre latérale, la notch s'ouvre à la verticale.
- **Verre d'eau** : calme, pluie, cascade, tourbillon, lagon.
- **Capture d'écran native** : sélection, annotation, vidéo, vignette, Coup d'œil (Lens).
- **Clavier visuel natif** thématisé, dispositions au choix dans les réglages (dont Français Canada).
- **Presse-papiers natif** dans Spotlight.
- **Spotlight** : conversions d'unités, classement selon l'usage.
- **Control Center** : mode avion, partage de connexion, VPN, luminosité du clavier, zoom, veille, verrouillage, dictaphone, lecteur d'écran, changement d'utilisateur.
- **Barre** : micro, disposition du clavier, Focus, recopie d'écran.
- **Icônes teintées** (option) qui suivent la couleur d'accentuation.
- **Fastfetch Lickintosh** avec le logo.
- **Installation** : retour automatique à la version précédente si le shell ne démarre pas (`--rollback`), option `--agent`, hyprpm ou compilation locale.
- **Mode développeur** : installation séparée `lickintosh-dev`, choix d'une branche, d'une pull request ou d'un clone.
- **Site web** du projet et logo.

## Pour les développeurs de plugins

- Plugin renommé `lickintosh_capture`.
- Nouveau protocole `lickintosh_window_fx_v1` : animations de fenêtres avec ses propres shaders (`plugin/capture/docs/WINDOW-FX.md`).
- Démo Poséidon et exemples en C, QML et Rust.

## Améliorations

- Dépôt allégé : polices, icônes et curseurs livrés compressés.
- Animation de lancement dans le Dock (rebond) et de réduction (génie).
- Couleur de la barre mémorisée par application et stable.
- Flou Hyprland sans copies fantômes derrière les fenêtres translucides.
- Authentification des clients du plugin renforcée, protection sur écran verrouillé.
- Dictionnaire de traduction complété.

## Correctifs

- Super+Q fonctionne même en gardant sa configuration Hyprland.
- Pixels noirs dans les shaders de verre et d'eau.
- Démarrage du shell : écran de verrouillage, tray, locale non UTF-8, redémarrage depuis l'installateur.
- Icônes des AppImage et des applications à chemin absolu, icônes des notifications.
- Notch, IA et Dock mal placés avec une barre latérale ; micro qui débordait.
- Menus : impossible de revenir au menu principal après l'ouverture d'un sous-menu.
- Une application qui demande sa réduction (son propre bouton) restait figée.
- Écrans qui se chevauchaient après un changement d'échelle, de résolution ou de rotation ; choix de la position de chaque écran dans les réglages.
- Plugin sur pilotes NVIDIA (buffers), buffers non libérés par le module QML.

## Contributeurs

Merci à [@glimp-ly](https://github.com/glimp-ly) (sécurité et synchronisation du plugin, shaders, micro, notch, notifications, Dock), [@tom-jm69](https://github.com/tom-jm69) (performances et mémoire de la capture, NVIDIA, flou sans traînées) et [@tobianakondra](https://github.com/tobianakondra) (dispositions clavier), ainsi qu'à toutes les personnes qui ont signalé des problèmes.

## Limites connues

- Une application qui ferme elle-même sa fenêtre n'est pas animée.
- Les plugins sont à recompiler après chaque mise à jour de Hyprland (`setup.fish` le fait).
