# Transformateur de fenêtre (`lickintosh_window_fx_v1`)

Le plugin n'a aucune animation. Il expose le transformateur de fenêtre d'Hyprland : la fenêtre est rendue dans une texture, puis dessinée par un maillage et des shaders GLSL fournis par le client. Même contrôle d'accès que le reste du plugin (liste `quickshell`, `lickintosh-fxd` par défaut).

Protocole : `protocol/lickintosh-window-fx-v1.xml`.

- `watch_windows` : chaque nouvelle fenêtre est masquée 150 ms, le temps que le client réponde, et l'événement `window_opened` donne son adresse et son app_id.
- `get_window_fx(adresse)` puis `set_program(vertex, fragment, cols, rows)`, `set_params(float[16])`, `set_margins`, `start(durée, inverse)`, `release`. Événements `finished` et `failed`.

## Shaders

Le plugin ajoute l'en-tête (`#version 300 es`) et ces déclarations :

| Nom | Contenu |
|---|---|
| `a_uv` (vertex) | 0..1 sur la fenêtre, grille cols × rows |
| `u_tex` | texture de la fenêtre |
| `u_progress` | 0..1 (1 → 0 avec `reverse`), linéaire dans le temps |
| `u_time` | secondes depuis `start` |
| `u_size` | taille du canevas en pixels |
| `u_window` | x, y, w, h de la fenêtre dans le canevas (origine en haut à gauche) |
| `u_canvas` | x, y du canevas dans le moniteur (pixels), échelle |
| `u_texrect` | u0, v0, u1, v1 de la fenêtre dans `u_tex` |
| `u_params[4]` | vec4 libres, remplis par `set_params` |
| `lk_clip(px)` | position en pixels du canevas vers `gl_Position` |
| `lk_texuv(uv)` | uv fenêtre vers uv de `u_tex` |
| `fragColor` | sortie fragment, couleurs prémultipliées |

## Aide en ligne de commande

`lickintosh-fxd [--watch]` (installé dans `~/.local/share/lickintosh/bin`) parle le protocole pour les clients sans Wayland. Sur stdout : `ready`, `opened<TAB>adresse<TAB>app_id<TAB>sortie<TAB>x<TAB>y<TAB>w<TAB>h`, `finished<TAB>adresse`, `failed<TAB>adresse<TAB>raison<TAB>message`. Sur stdin, une ligne séparée par des tabulations : `fx adresse vertex.glsl fragment.glsl cols rows durée_ms gauche haut droite bas p0 p1 …`.

Le shell l'utilise dans `src/services/WindowFx.qml` ; l'animation d'ouverture depuis le Dock est dans `src/assets/shaders/windowfx/genie.{vert,frag}`.

## Effet inversé

Avec `reverse`, la dernière image reste affichée après `finished` : le client masque ou déplace la fenêtre.
L'effet prend fin avec `release`, quand la fenêtre redevient visible après avoir été masquée, ou au bout de
6 s si elle n'a pas été masquée.

`lickintosh-fxd` : `fxr` lance l'effet inversé (mêmes champs que `fx`) ; un nouvel effet sur la même fenêtre
ou `release<TAB>adresse` libère le précédent.

## Cycle d'un effet

1. `get_window_fx(adresse)` : l'adresse est celle de `hyprctl clients` (`0x...`).
2. `set_program`, puis `set_params` et `set_margins` (facultatifs).
3. `start(durée_ms, reverse)` : le plugin redessine la fenêtre à chaque image et `u_progress` avance linéairement. Toute courbe d'accélération se fait dans le shader.
4. `finished` : en sens normal la fenêtre redevient ordinaire ; en sens inverse la dernière image reste jusqu'à `release`.

Un effet ne peut viser qu'une fenêtre encore ouverte. Pour animer une fermeture, le client joue l'effet inversé, ferme la fenêtre après `finished`, puis envoie `release`. Une application qui ferme sa fenêtre elle-même ne peut pas être animée.

## Marges et maillage

`set_margins(gauche, haut, droite, bas)` agrandit le canevas autour de la fenêtre, en pixels logiques : sans marge, rien ne peut être dessiné hors de la fenêtre. `cols` et `rows` (1 à 128) découpent la fenêtre en triangles que le vertex shader peut déplacer. Un effet calculé par pixel n'a besoin que de `1 1`.

## Erreurs

| `failed` | Cause |
|---|---|
| 0 `no_window` | adresse inconnue |
| 1 `compile` | erreur GLSL, le message contient le journal du pilote |
| 2 `invalid` | `cols`/`rows` hors limites, ou plugin déchargé |

Le plugin note le départ et la fin de chaque effet dans `$XDG_RUNTIME_DIR/lickintosh-fx.log`.

## Exemple complet : zoom et fondu

`zoom.vert` :

```glsl
out vec2 v_uv;

void main() {
    v_uv = a_uv;
    float k = mix(0.7, 1.0, 1.0 - pow(1.0 - u_progress, 3.0));
    vec2 center = u_window.xy + u_window.zw * 0.5;
    vec2 pos = center + (a_uv - 0.5) * u_window.zw * k;
    gl_Position = lk_clip(pos);
}
```

`zoom.frag` :

```glsl
in vec2 v_uv;

void main() {
    fragColor = texture(u_tex, lk_texuv(v_uv)) * u_progress;
}
```

Essai sur la fenêtre active, en fish (le processus `lickintosh-fxd` est autorisé par défaut) :

```fish
set addr (hyprctl activewindow -j | jq -r .address)
begin
    printf 'fx\t%s\t%s\t%s\t1\t1\t600\t0\t0\t0\t0\n' $addr (realpath zoom.vert) (realpath zoom.frag)
    sleep 1
end | ~/.local/share/lickintosh/bin/lickintosh-fxd
```

Pour la fermeture, remplacer `fx` par `fxr`.

## Coût

Au repos le transformateur ne fait rien. Pendant un effet, seule la fenêtre concernée est redessinée à la fréquence de l'écran.

