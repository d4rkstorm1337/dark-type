# DARK-TYPE

Shoot'em up 3D à scroll horizontal (esprit **R-Type**), écrit en **Rust / Bevy 0.20 / wgpu / Vulkan**,
avec des vaisseaux et ennemis modélisés dans **Blender 5.2** et exportés en GLB, **10 niveaux**
avec **10 boss de fin de niveau** aux thèmes visuels distincts, une bande-son **chiptune / cracktro**
(thème de menu `MAK.XM` fourni par le joueur + musiques/SFX synthétisés), un **mode 2 joueurs
coopératif** avec touches configurables, une **jauge de coque de 20 impacts**, un équilibrage
accessible et un **mode cheat** invincible.

![Menu DARK-TYPE](docs/screenshots/menu.png)
![Credits](docs/screenshots/menu_credits.png)
![Gameplay 2 joueurs](docs/screenshots/gameplay_2p.png)
![Boss Goliath Cruiser](docs/screenshots/boss_orbit.png)
![Boss Verdant Leviathan](docs/screenshots/boss_emerald.png)
![Boss Omega Overlord](docs/screenshots/boss_omega.png)
![Configuration des touches](docs/screenshots/controls.png)

## Lancer le jeu

```bash
cargo run --release
```

Prérequis : Rust récent (1.100 testé), Vulkan, Linux X11 (testé) ou Windows.
Les assets (GLB, textures, audio) sont dans `assets/` et chargés au lancement.
La configuration des touches est enregistrée dans `controls.cfg` (créé au premier lancement).

### Commandes par défaut

| Contexte | Touche | Action |
|---|---|---|
| Menu | **Souris** (survol + clic) ou **Flèches + Entrée/Espace** | Naviguer et activer les boutons |
| Menu | Entrée / Espace (sur `PRESS START TO PLAY`) | Lancer la mission |
| Menu | **2** | Basculer 1 joueur / 2 joueurs |
| Menu | **C** | Ouvrir la configuration des touches / joueurs |
| Menu | Bouton **CREDITS** | Afficher les crédits (Échap / Entrée / RETOUR pour fermer) |
| Menu | Bouton **QUITTER** | Quitter le jeu |
| Menu ou partie | **F8** | Activer / désactiver le **mode cheat** (vaisseau invincible) |
| Partie | Échap / P | Pause |
| Partout | F1 | Qualité graphique (Bas / Moyen / Élevé / Ultra) |
| Pause | M | Retour au menu |
| Game Over / Victoire | Entrée / Espace | Rejouer ; Échap / M : menu |

Touches de jeu par défaut (toutes reconfigurables dans l'écran **C**) :

| Joueur | Haut | Bas | Gauche | Droite | Tir |
|---|---|---|---|---|---|
| **Joueur 1** | W (Z sur AZERTY) | S | A (Q sur AZERTY) | D | Espace |
| **Joueur 2** | Flèche haut | Flèche bas | Flèche gauche | Flèche droite | M |

## Écran d'accueil DARK-TYPE

- L'illustration d'accueil **DARK-TYPE** fournie par le joueur est utilisée en plein écran
  (`assets/ui/menu_source.jpg` d'origine, `assets/ui/menu_bg.png` retouché par
  `tools/prep_menu_art.py`). L'ancien bouton « PRESS START TO PLAY » et sa ligne de sous-menu
  incrustés dans l'image sont effacés par diffusion harmonique puis remplacés par une zone
  spatiale étoilée, afin d'afficher de vrais boutons interactifs sans doublon.
- Un **champ d'étoiles animé** (80 étoiles scintillantes en UI, vitesses et tailles variées)
  défile par-dessus l'illustration.
- **Tous les boutons** reprennent le style du « PRESS START TO PLAY » d'origine : plaque
  hexagonale sombre translucide, bordure cyan lumineuse, halo, chevrons latéraux et trame de
  balayage. Images générées en 2 états (normal / survol-sélection) :
  `assets/ui/btn_main*.png` et `assets/ui/btn_small*.png`.
- Boutons disponibles :
  - **PRESS START TO PLAY** (bouton principal) : lance la mission.
  - **MODE : 1 JOUEUR / 2 JOUEURS** : bascule le mode coopératif (aussi touche `2`).
  - **OPTIONS** : ouvre la configuration des touches/joueurs (aussi touche `C`).
  - **CREDITS** : ouvre les crédits / about dans une **mini-cracktro** animée (voir section suivante).
  - **QUITTER** : quitte le jeu.
- Navigation **souris** (survol + clic via picking UI Bevy) et **clavier** (flèches pour la
  sélection, Entrée/Espace pour valider) ; le bouton sélectionné/survolé utilise la variante
  lumineuse. Police **Rajdhani Bold** (SIL Open Font License, licence dans
  `assets/fonts/OFL-Rajdhani.txt`).
- Pied de page dynamique : qualité, ray tracing, état du cheat et rappel des raccourcis.

## Mini-cracktro des crédits (CREDITS / ABOUT)

Le bouton **CREDITS** (ou l'écran « about ») lance une mini-cracktro de style début des
années 2000, avec les crédits du projet animés par-dessus des effets GPU et UI :

- **Shader UI plein écran** (`assets/shaders/cracktro.wesl`, matériau `CracktroMaterial`
  dans `src/cracktro.rs`), avec une collection d'effets classiques de démo :
  - **starfield radial warp** sur 3 couches (étoiles filant vers l'extérieur) + étoiles fixes
    scintillantes ;
  - **plasma organique animé** (`plasma_field`) : volutes colorées magenta/cyan/violet/or
    en déformation sinusoïdale et veines lumineuses, en fond et renforcé sur les bords
    derrière les vectorballs et les VU-mètres ;
  - **Rotozoom** : damier psychédélique tournant et zoomant en arrière-plan ;
  - **Tunnel** : couloir torique en perspective avec alvéoles et lueurs pulsées sur les bords ;
  - **Floorcasting** : sol en perspective avec damier et lignes néon fuyant vers l'horizon ;
  - **Kefrens Bars** : barres horizontales ondulantes et colorées derrière les crédits ;
  - **Twister** : deux rubans vrillés en damier de chaque côté de l'écran ;
  - **Dot-matrix / Shadebobs** : métaballes mobiles quantifiées sur une grille de LED ;
  - **Lens / Magnifier** : deux loupes circulaires animées (grossissement ~2×, anneau néon,
    reflet) qui magnifient toute la scène de fond ;
  - **Flat / Gouraud / Phong Shading** : trois cubes 3D tournants en démonstration sous la
    tagline (facettes plates cyan, dégradé lissé magenta, reflet spéculaire doré) ;
  - **copper bars** arc-en-ciel animées en bas de l'écran (et rappel en haut) ;
  - **glitchs horizontaux** aléatoires (tranches raster décalées) + salve de glitch à l'ouverture ;
  - **CRT** : scanlines, barre de balayage qui remonte, flicker, grain, vignette, aberration
    chromatique sur les bords, flash rythmique léger.
- **Logo pixel « DARK-TYPE »** (police Press Start 2P) dont chaque lettre ondule, tourne
  légèrement et cycle arc-en-ciel, suivi de « P R E S E N T S » pulsé.
- **Crédits** en lignes ondulantes (translation sinusoïdale + teintes cyan/cuivre animées) :
  illustration, modèles Blender, textures, musiques/SFX, moteur Bevy, ray tracing, polices,
  remerciements.
- **Tagline démo** « 100% HOMEMADE V!BE CODE & GFX - l'ia çay nul » qui pulse en doré.
- **Vectorballs 3D** (196 boules vectorielles ombrées, sprite sphérique procédural
  `assets/ui/vectorball.png` teinté par boule avec halo), réparties en six grappes sur les
  côtés. Elles **changent de forme toutes les 30 secondes** (morphing fluide de 1,8 s avec
  interpolation des positions et des teintes) parmi **13 formes différentes** :
  tore noué (2,3), double hélice ADN, cube filaire, octaèdre filaire, gyroscope à trois
  anneaux, Saturne (noyau + anneau), sphère/globe de Fibonacci, étoile à 5 branches
  extrudée, pyramide, galaxie spirale à 3 bras, cœur 3D, ruban de Möbius arc-en-ciel et
  cristal/bipyramide hexagonale ; rotation 3D projetée en perspective, taille, luminosité
  et alpha selon la profondeur.
- **VU-mètres stéréo** : deux panneaux stylés en verre/métal (`assets/ui/vu_panel.png`, halo cyan,
  reflet diagonal, graduations colorées), sans titre ni étiquette de canal. Chaque canal affiche 12
  LED arrondies (`assets/ui/vu_led.png`) teintées vert/jaune/rouge, et une ligne de crête lumineuse
  (`assets/ui/vu_peak.png`) qui monte et redescend avec maintien. Le niveau est synthétisé en rythme
  sur le tempo 125 BPM du thème de menu `MAK.XM` (pulsation kick + oscillations par canal).
- **Bouncing scroller sur les rasters du bas** : par-dessus les copper bars (bandeau
  translucide clippé à ~89 % de la hauteur, police pixel agrandie à 2,9 vh), un second
  défilement horizontal (30 vh/s) fait rebondir chaque caractère en sauts paraboliques décalés
  avec bascule et couleur or/vert/cyan : message « Greeting to the old school scene : CORE,
  RAZOR1911 we know who you are :) ».
- **Logos « IDIOT-SQUAD »** : deux logos tournants (`assets/ui/idiot_squad_logo.png`, généré
  par `tools/prep_menu_art.py`) avec drapeau pirate (tête de mort et os croisés sur drapeau
  noir à liseré doré, mât doré) et texte pixel néon dégradé or/orange/rose, halo cyan/rose
  et étoiles scintillantes ; ils tournoient en sens inverse dans les coins supérieurs gauche
  et droit, avec pulsation et léger flottement.
- **Sine scroller** en bas : long texte pixel défilant **lentement** en boucle (16 vh/s, ~3,5×
  plus lent qu'avant) dans un bandeau bordé cyan clippé. Chaque caractère est un nœud texte
  indépendant positionné sur une **onde sinusoïdale** (amplitude ~1,15 vh, longueur d'onde ~17 vh,
  phase mobile, légère rotation suivant la pente) et sa teinte ondule le long de la vague.
  Derrière le texte, un **starfield horizontal** de 64 traînées lumineuses filantes (vitesses et
  longueurs variables, scintillement et teintes cyan/bleu) défile dans le bandeau clippé.
- Bouton **RETOUR** dans le même style hexagonal que le menu + invite clignotante
  `ECHAP / ENTREE / CLIC SUR RETOUR : QUITTER LA DEMO`.
- Police pixel **Press Start 2P** (SIL OFL, `assets/fonts/PressStart2P-Regular.ttf` et licence
  `OFL-PressStart2P.txt`), en plus de Rajdhani Bold pour le corps des crédits.
- L'animation tourne uniquement quand l'overlay CREDITS est ouvert (le shader reçoit le temps
  global et l'âge d'ouverture via un uniforme `params`).

## Mode 2 joueurs et configuration des touches

- **Coopératif local à 2** : activable avec la touche **2** au menu ou dans l'écran de configuration
  (`C`). Le vaisseau P2 apparaît avec des flammes dorées, une lumière dorée et des marqueurs
  d'ailes dorés pour le distinguer du P1 (cyan).
- Chaque joueur a sa propre **jauge de coque**, ses **vies**, son **arme** et ses **drones Force**.
  Le score, le combo et les boss sont partagés.
- Écran **`C` — CONFIGURATION DES TOUCHES** : liste JOUEURS + les 5 actions de P1 et P2.
  Flèches haut/bas pour naviguer, Entrée/Espace pour capturer une nouvelle touche (ou Gauche/Droite
  sur la ligne JOUEURS pour basculer 1/2), **R** pour restaurer les défauts, **Échap** pour sauvegarder
  et revenir au menu. Les doublons entre joueurs/actions sont refusés, Échap/F1/F8 sont réservées.
- Sauvegarde persistante dans `controls.cfg` (format texte simple `p1_up=KeyW`, `players=2`, …).
- En 2 joueurs, les ennemis et le boss ciblent le joueur le plus proche ; la caméra suit la moyenne
  des vaisseaux actifs ; un joueur à 0 vie passe « HORS JEU » et peut être réanimé au chapitre
  suivant ; la partie s'arrête quand tous les joueurs sont hors jeu.
- En benchmark : `--players 2` force le mode 2 joueurs (le bot pilote les deux vaisseaux).

### AppImage Linux (x86_64)
```bash
bash tools/build_appimage.sh
# → dist/DARK-TYPE-x86_64.AppImage (~59 Mo)
./dist/DARK-TYPE-x86_64.AppImage
```
Le script compile la release, embarque le binaire strippé, les assets, `libasound`/`libgcc_s`,
l’icône et le `.desktop`, puis génère l’AppImage avec `appimagetool`. Le binaire recherche ses
assets via `APPDIR` ou `../share/dark-type/assets`, donc l’AppImage se lance depuis n’importe
quel dossier (écrit `controls.cfg` dans le dossier courant). Compatibilité limitée par la glibc
de compilation (2.44 ici) ; Vulkan et les pilotes graphiques restent fournis par le système.

### Exécutable Windows (x86_64)
```bash
# une fois : rustup target add x86_64-pc-windows-msvc && cargo install cargo-xwin --locked
bash tools/build_windows.sh
# → dist/DARK-TYPE-windows-x64/DARK-TYPE.exe + assets/
# → dist/DARK-TYPE-windows-x64.zip (~55 Mo)
```
Compilation croisée MSVC via `cargo-xwin` (clang-cl/lld), CRT statique (`+crt-static`, aucun
runtime Visual C++ à installer) et sous-système GUI (pas de console). Le dossier
`dist/DARK-TYPE-windows-x64/` contient `DARK-TYPE.exe`, `assets/` et `LISEZMOI.txt` ; il suffit
de lancer l’exe sur Windows 10/11 64 bits avec un GPU Vulkan/DX12.

## Jauge de coque (20 impacts), bonus d'énergie et cheat

- Chaque vaisseau possède une **jauge de coque de 20 points** (affichée en barre + `COQUE x / 20`
  dans le HUD, barre cyan pour P1, dorée pour P2) et commence avec **5 vies**.
- Chaque impact ennemi (projectile ou collision directe avec un ennemi/boss) retire **1 point**
  de coque. Une invulnérabilité de 0,75 s après impact évite les multi-hits sur une même rafale.
  À 5 points ou moins, la barre passe au rouge.
- Quand la coque atteint 0 : le vaisseau est détruit, **une vie** est consommée, le vaisseau
  réapparaît avec la coque pleine, 3,5 s d'invulnérabilité et **une arme perd un niveau** (min. 1).
  À 0 vie, le joueur est éliminé (HORS JEU) ; Game Over quand tous les joueurs sont éliminés.
- Au passage de chapitre : coque restaurée à 20 pour tous, +1 vie (max 9), et les joueurs HORS JEU
  sont réanimés avec 1 vie.
- **Bonus d'énergie** (cellule verte en croix, **+8 coque**, max 20) : lâché par les ennemis avec
  18 % de chance dès qu'un joueur est blessé, garanti tous les 3 kills si un joueur a perdu de la
  coque, et toujours par les Diviseurs dans ce cas. Si la coque est déjà pleine, donne +1000 points.
- **Bonus de vie** (cristal doré/rouge, +1 vie max 9) : 4 % de chance sur un kill quand un joueur
  a moins de 9 vies.
- Les **cristaux d'arme** sont garantis sur les bombardiers, au 2e kill et tous les 9 kills, et les
  chances de drop des autres ennemis ont été augmentées.
- **Équilibrage accessible** : PV ennemis réduits d'environ 55 % (Drone 28, Intercepteur 38,
  Artilleur 95, Diviseur 90, Astéroïde 55, Bombardier 230), montée en puissance par niveau réduite
  (×1 + 0,10/niveau), projectiles ennemis 18 % plus lents et 12 % plus petits, cadences de tir
  allégées, PV des boss réduits de 1200 à 2700 et motifs de boss ralentis.
- **Mode cheat** : `--cheat` (ou `--god`) au lancement, ou touche **F8** en jeu/menu. Le vaisseau
  est invincible (aucun impact ne réduit la coque), le HUD affiche `[CHEAT: INVINCIBLE]` et un
  message confirme l'activation/désactivation. `--benchmark` active aussi le cheat pour le bot.

## Contenu de jeu

- **10 niveaux / chapitres** avec thèmes visuels distincts (planètes procédurales, nébuleuses,
  éclairages, décors et lumières d'ambiance dédiés), ~42-52 s de vagues puis un **boss de fin de
  niveau** :
  1. **ORBITAL DAWN** — planète océanique, nébuleuse bleue — *GOLIATH CRUISER*
  2. **CRIMSON BELT** — géante gazeuse, ceinture d'astéroïdes, planète volcanique — *HYDRA SENTINEL*
  3. **VOID CITADEL** — mégastructure orbitale, nébuleuse émeraude/violette — *NOVA TYRANT*
  4. **EMERALD NEBULA** — géante émeraude, cristaux et spores lumineuses — *VERDANT LEVIATHAN*
  5. **SOLAR FOUNDRY** — géante solaire, plateformes et anneaux de forge — *HELIOS FORGE*
  6. **CRYONIC ABYSS** — géante de glace, aiguilles de glace et éclats — *FROST SERAPH*
  7. **AMETHYST RIFT** — monde violet, portails prismatiques et éclats — *PRISM ARCHON*
  8. **OBSIDIAN FLEET** — planète volcanique, flotte noire et lueurs rouges — *OBSIDIAN WARLORD*
  9. **GOLDEN SPIRAL** — monde d'or, anneaux et spirales célestes — *AURELIA COLOSSUS*
  10. **OMEGA THRONE** — citadelle oméga, anneaux et monolithes écarlates — *OMEGA OVERLORD*
- **10 boss uniques** (3 GLB Blender + 7 boss procéduraux dédiés combinant coques PBR, orbes,
  cristaux, ailes, canons, couronnes, anneaux et satellites en orbite, avec lumières colorées et
  bloom), **3 phases** (66 % et 33 % de PV), annulation des projectiles à chaque phase, motifs
  variés (visées, anneaux, spirales, murs à trou, orbes auto-guidés, lances) et barre de vie dédiée.
- **5 armes × 4 niveaux** : **PULSE**, **SPREAD**, **LASER** perforant, **HOMING**,
  **FORCE** (2 puis 4 drones en orbite qui tirent automatiquement).
- **6 types d'ennemis** : drones, intercepteurs, artilleurs, bombardiers lourds, diviseurs,
  astéroïdes (3 variantes).
- **Combo x50**, score, bonus de fin de chapitre, rang final S/A/B/C, menu animé, briefing, pause,
  game over, victoire, audio intégré.

## Assets réalisés dans Blender

Tous les vaisseaux, ennemis et boss sont construits par script dans **Blender 5.2.2 LTS** puis
exportés en **GLB** (matériaux PBR + textures de panneaux intégrées) :

| Modèle | Fichier GLB | Complexité |
|---|---|---|
| Chasseur joueur | `assets/models/player.glb` | 7 425 faces, 13 matériaux |
| Drone / Intercepteur / Artilleur / Bombardier / Diviseur | `assets/models/enemy_*.glb` | 1 882 à 5 820 faces |
| Astéroïdes (3 variantes) | `assets/models/asteroid_*.glb` | 480 à 1 920 faces |
| Drone Force | `assets/models/pod.glb` | 1 146 faces |
| Boss 1 — Goliath Cruiser | `assets/models/boss_cruiser.glb` | 11 792 faces |
| Boss 2 — Hydra Sentinel | `assets/models/boss_sentinel.glb` | 18 396 faces |
| Boss 3 — Nova Tyrant | `assets/models/boss_tyrant.glb` | 12 174 faces |
| Boss 4 à 10 — Verdant Leviathan, Helios Forge, Frost Seraph, Prism Archon, Obsidian Warlord, Aurelia Colossus, Omega Overlord | procéduraux Bevy (`src/models.rs` + `boss_mats`) | compositions de primitives PBR/émissives, spinner et lumières |

- Script générateur : `tools/blender_build_assets.py` ; scène éditable :
  `assets/blender/dark_type_assets.blend`.
- Textures de coque 512×512 générées par `tools/gen_textures.py` (PIL/numpy), embarquées dans les GLB.
- Côté Bevy, les GLB sont chargés via `WorldAssetRoot` ; flammes de réacteur, bouclier, lumière
  d'appoint et marqueurs P2 restent des ajouts procéduraux alignés sur le modèle Blender.
- Aucun serveur MCP Blender/addon « Sklein » n'était configuré dans la session : Blender a été
  piloté directement en Python headless (scripts reproductibles, `.blend` et `.glb` fournis).

## Audio (chiptune / cracktro / SFX)

Le **thème du menu** est le module FastTracker II **`MAK.XM`** fourni par le joueur (titre interne
« class05 », 125 BPM, 4 canaux, 13 ordres, 13 patterns, 31 instruments, durée 1:39.84).
`tools/import_xm.py` le rend fidèlement avec `openmpt123` / libopenmpt (WAV 44,1 kHz stéréo)
puis l'encode en OGG Vorbis q6 avec `ffmpeg` vers `assets/audio/music_intro.ogg` (volume moyen
-14,2 dB, pic -2 dB). Le générateur `tools/gen_audio.py` ne régénère plus le thème du menu
(l'ancien thème synthétisé est remplacé ; `MAK.XM` reste à la racine du projet).

Le reste de la bande-son est synthétisé localement par `tools/gen_audio.py` (numpy/scipy, OGG
pour les musiques, WAV 16 bits pour les SFX) :

- `music_intro.ogg` : rendu OGG de `MAK.XM` (thème cracktro du menu et des crédits).
- `music_ch1.ogg` (150 BPM), `music_ch2.ogg` (156 BPM), `music_ch3.ogg` (160 BPM) : thèmes de chapitre.
- `music_boss.ogg` (174 BPM) : thème de boss.
- 19 SFX : tirs des 5 armes, impact, explosions, power-up, soin, dégâts/mort joueur, alarme/phase/
  explosion de boss, fin de chapitre, game over, victoire, lancement.

Les VU-mètres de la mini-cracktro sont calés sur le tempo 125 BPM de `MAK.XM`.

Intégration (`src/audio.rs`) : musique par état/chapitre/phase de boss, pause/reprise, SFX
déclenchés par les systèmes de tir, collision, ramassage, boss et transitions.

Aucun MCP **ElevenLabs** ni clé API n'était disponible : les thèmes de chapitres/boss et les SFX
sont des créations originales synthétisées localement, inspirées du style 16-bit/cracktro, sans
reprise d'œuvres R-Type ou Razor 1911. Seul le thème de menu provient du fichier `MAK.XM` fourni
par le joueur. Remplacer un fichier de `assets/audio/` ou les handles de `src/audio.rs` suffit
pour brancher une autre banque sonore.

## Rendu et performances

- HDR, Tonemapping TonyMcMapface, Bloom émissif, **TAA + SSAO + SSR** en Élevé/Ultra,
  **FXAA + MSAA 2x** en Bas, SSAO en Moyen, Vignette + aberration chromatique en Ultra,
  ombres directionnelles en Élevé/Ultra, nébuleuses/planètes procédurales, étoiles 3D, parallaxe.
- **Ray tracing matériel optionnel (`--rt`)** via Bevy Solari (`VK_KHR_ray_query`, ReSTIR + cache
  monde) ; tous les maillages opaques (GLB compris) sont ajoutés automatiquement au TLAS.

### Performances mesurées

Machine de test : **RTX 3070 8 Go** (pilote 615.71.09, Vulkan 1.4.363), 12 threads, 62 Go RAM,
Linux/KDE X11. VSync coupée (`--benchmark`), boss du chapitre 3 + bot(s), audio actif, 8 s
d'échantillonnage après 3,5 s de chauffe. Résolution réelle vérifiée dans la sortie.

| Résolution | Qualité | RT | Joueurs | FPS moyen | p99 frame | 1 % low FPS |
|---|---|---|---|---|---|---|
| 1920×1080 | Bas | non | 1 | 642,0 | 2,46 ms | 406,1 |
| 1920×1080 | Moyen | non | 1 | 513,6 | 3,05 ms | 328,3 |
| 1920×1080 | Élevé | non | 1 | **389,0** | 3,65 ms | **273,8** |
| 1920×1080 | Élevé | non | 2 | **373,9** | 4,35 ms | **230,1** |
| 1920×1080 | Ultra | non | 1 | 328,3 | 4,56 ms | 219,1 |
| 1920×1080 | Élevé | oui (Solari) | 1 | 148,4 | 9,68 ms | 103,3 |
| 3840×2160 | Élevé | non | 1 | 119,5 | 11,03 ms | 90,7 |
| 7680×2160 | Bas | non | 1 | 216,3 | 6,68 ms | 149,7 |
| 7680×2160 | Moyen | non | 1 | 104,5 | 11,89 ms | 84,1 |
| 7680×2160 | Élevé | non | 1 | **75,8** | 17,61 ms | **56,8** |
| 7680×2160 | Ultra | non | 1 | 61,0 | 20,93 ms | 47,8 |

Lecture par rapport aux cibles (extrapolation ; les autres GPU n'ont pas été mesurés ici) :
- **2080 Ti ≈ 0,85-0,95× une RTX 3070** : >330 FPS en 1080p Élevé (cible 60 FPS, ~5,5× de marge).
- **3090 ≈ 1,4-1,5× une 3070** : >500 FPS en 1080p Élevé, ~170 FPS en 4K.
- **4090 ≈ 2,2-2,6× une 3070** : la 3070 atteint déjà **75,8 FPS moyen / 56,8 FPS en 1 % low**
  en 7680×2160 Élevé ; la cible 30 FPS en 8K est couverte avec une très large marge.
- La coop 2 joueurs coûte ~4 % de FPS en 1080p Élevé (373,9 vs 389,0).

Reproduire :

```bash
./target/release/dark-type --benchmark 10 --boss --chapter 3 --width 1920 --height 1080 --quality high
./target/release/dark-type --players 2 --benchmark 8 --boss --chapter 3 --width 1920 --height 1080 --quality high
./target/release/dark-type --benchmark 8 --boss --chapter 3 --width 7680 --height 2160 --quality ultra
./target/release/dark-type --rt --benchmark 5 --boss --chapter 3 --width 1920 --height 1080 --quality high
```

## Options en ligne de commande

| Option | Effet |
|---|---|
| `--width N`, `--height N` | Résolution de la fenêtre |
| `--quality low\|medium\|high\|ultra` | Qualité de départ (F1 en jeu pour cycler) |
| `--rt` | Active le ray tracing matériel Solari (GPU RTX requis) |
| `--cheat` (ou `--god`) | Mode cheat : vaisseau invincible (aussi F8 en jeu) |
| `--players 1\|2` | Force le nombre de joueurs (écrit dans `controls.cfg`) |
| `--chapter 1..10` | Chapitre / niveau de départ (1 à 10) |
| `--autostart` | Saute le menu |
| `--autoplay` | Bot de démonstration (pilote les 2 vaisseaux en 2 joueurs) |
| `--god` | Alias de `--cheat` (utilisé par `--benchmark`) |
| `--boss` | Lance directement le boss du chapitre choisi |
| `--weapon pulse\|spread\|laser\|homing\|force`, `--level 1..4` | Arme de départ (appliquée aux joueurs actifs) |
| `--weak` | Ennemis et boss à 2 % de PV (tests de progression) |
| `--speed N` | Multiplicateur de temps virtuel (0,1 à 20) |
| `--benchmark [secondes]` | Mesure les FPS (sans VSync) et quitte ; implique autostart/autoplay/cheat |
| `--screenshot <chemin>`, `--shot-delay S` | Capture d'écran automatique après S secondes puis quitte |
| `--exit-after S` | Quitte après S secondes |
| `--seed N` | Graine aléatoire |

## Régénérer les assets

```bash
python3 tools/gen_textures.py                       # textures -> assets/textures/*.png
blender -b --python tools/blender_build_assets.py   # modèles -> assets/models/*.glb + .blend
python3 tools/gen_audio.py                          # themes chapitres/boss OGG + SFX WAV (hors menu)
python3 tools/import_xm.py                          # MAK.XM -> assets/audio/music_intro.ogg (openmpt123 + ffmpeg)
python3 tools/prep_menu_art.py                      # fond DARK-TYPE, boutons UI + sprite vectorball -> assets/ui/
```

## Architecture du code

```
src/
  main.rs      assemblage Bevy, états (dont Controls), systèmes, résolution du dossier assets
  core.rs      types partagés (états, qualité, armes, Run/PlayerRun, RNG, flash, shake, args)
  settings.rs  Settings (joueurs + touches), chargement/sauvegarde controls.cfg, labels de touches
  controls.rs  écran de configuration des touches/joueurs (navigation, capture, anti-doublon)
  assets.rs    meshes/matériaux procéduraux, textures nébuleuses/planètes, handles GLB + audio
  audio.rs     chargement audio, musique par état/chapitre/boss, pause, SFX
  models.rs    instances GLB Blender (joueur P1/P2, ennemis, boss 1-3, pod) + boss procéduraux 4-10 + flammes/bouclier
  world.rs     caméra (suit 1 ou 2 joueurs), lumières, thèmes, ciel, étoiles, astéroïdes, RT auto
  player.rs    joueurs multiples, entrées configurables, tir, bouclier, traînée, drones Force par joueur
  weapons.rs   projectiles, tirs des 5 armes, ciblage
  enemies.rs   IA ennemis (ciblage joueur le plus proche), boss 3 phases, équilibrage accessible
  waves.rs     vagues des 10 chapitres, progression, réanimation des joueurs au chapitre
  combat.rs    collisions multi-joueurs, impacts de coque, mort/respawn, drops (arme/énergie/vie)
  pickups.rs   cristaux d'arme, cellules d'énergie (+5 coque), bonus de vie (+1 vie)
  fx.rs        particules, ondes de choc, explosions différées
  hud.rs       HUD multi-joueurs (jauge de coque, vies, arme), barre de boss, overlays
  menu.rs      écran DARK-TYPE : fond, étoiles animées, boutons hexagonaux interactifs
  cracktro.rs  mini-cracktro des crédits : matériau UI, logo pixel, lignes ondulantes, sine scroller, animations
  tooling.rs   transitions d'état, entrées globales (F8 cheat...), benchmark, capture
tools/         blender_build_assets.py, gen_textures.py, gen_audio.py, import_xm.py, prep_menu_art.py
assets/        models/*.glb, textures/*.png, audio/*.ogg|wav, ui/*.png, fonts/*.ttf, shaders/cracktro.wesl, blender/*.blend
controls.cfg   configuration joueurs/touches (créée au lancement, non versionnée)
```

## Limites connues et pistes

- **Ray tracing Solari** : vrai RT matériel, mais sans DLSS Ray Reconstruction l'image RT reste
  plus douce/bruitée que le raster ; le raster reste le mode par défaut.
- **Audio** : le thème de menu est le module `MAK.XM` fourni par le joueur (rendu libopenmpt) ;
  thèmes de chapitres/boss et SFX sont synthétisés localement, pas des productions ElevenLabs ;
  pas de mixage dynamique avancé.
- Équilibrage 2 joueurs / jauge 20 impacts à affiner sur de vraies sessions humaines (les bots
  servent aux tests et benchmarks).
- Les cibles 2080 Ti / 3090 / 4090 sont extrapolées des mesures RTX 3070, pas mesurées directement.
