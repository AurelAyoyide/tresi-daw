# Rythmique : trap d'Atlanta (moteur trap 9)

> Document de conception repris du projet web Tresi le 2026-12-23. Les chemins `src/…` et `tests/…` y désignent
> l'ancien moteur JavaScript de ce projet, qui sert de référence ; ici, le style vit dans
> `crates/tresi-rhythm/src/styles/trap/`.

Le type trap classique d'Atlanta de la page Rythmique. Les autres types (trap mélodique, rage, plugg) viendront après,
comme variantes de la trap d'Atlanta (voir `docs/RYTHMIQUE-FEUILLE-DE-ROUTE.md`).

Date : 22 décembre 2026. Moteur : `src/rhythm/trap-rhythm.js`. Test : `tests/rhythm/trap-rhythm.test.mjs`.
Code : `trap-3-graine-tempo-énergie-tonalité`, tempo 130 à 160 (140 par défaut). Les codes `trap-1-…` et `trap-2-…`
restent lus et rejouent exactement la boucle de leur version (huit empreintes SHA-256 figées dans le test).

## Version 9 : le moteur unique (validée à l'écoute le 2027-01-02)

`trap-9` est composée par le moteur unique (`MOTEUR-UNIQUE.md`) d'après 17 à 68 morceaux mesurés (`../mesures/FORMES-ET-LIENS.md`) : le
kick et la 808 s'écrivent ensemble, la boucle répond et finit sa phrase. L'ouverte, la perc et les forces restent celles que la
trap 7 a fait valider. L'utilisateur l'a validée le 2027-01-02 (« je valide la trap du moteur ») : elle devient la version par défaut,
et les codes `trap-1-…` à `trap-7-…` rejouent toujours leur boucle. Le numéro 8 n'existe pas : ce code sert d'exemple de code refusé.

## Version 7 : l'ouverte rare, à une seule place (2026-12-26)

Écoute de quatre boucles de trap 6, les plus risquées selon le contrôleur. La batterie est jugée bonne, sauf
l'ouverte : « très très récurrent… je ne pense pas qu'on utilise des open hats comme ça, peu importe le genre ». La
charleston « sonne un peu des fois comme la drill », mais elle peut rester.

La lecture des MIDI le confirme : deux ouvertes par mesure (sur 4 et 12, ou sur 0 et 12), dans chacune des
8 mesures. C'est ce que mesuraient les stems `AngelicVibes` (1,2 à 1,9 par mesure), et c'est le seul kit à en jouer
autant. Les vidéos de super trap en jouent une toutes les deux à quatre mesures, le kit de rage 0,6 à 1,2 par
mesure, et l'écoute a déjà fait baisser les ouvertes du hood trap et de la rage. **Ici, l'oreille et les autres
sources l'emportent sur ce kit.**

La trap 7 (`styles/trap/v3/open7.rs`) garde les places mesurées (12, puis 4, puis 0) et en tire **une pour la
boucle**. Elle la joue selon une figure fixe : aucune ouverte, une par phrase de quatre mesures (mesures 4 et 8, ou
2 et 6), ou une mesure sur deux. Elle n'en met jamais dans un roulement. Cela fait de 0,2 à 0,4 ouverte par mesure,
au lieu de 1,2 à 1,9. Le kick, le clap, la snare et la 808 sont ceux de la trap 6 (`tests/trap7.rs`), et les codes
`trap-1-…` à `trap-6-…` rejouent leur boucle.

**La perc.** L'utilisateur a demandé : « est-ce qu'on a besoin d'autant de percussions ? ». Mesure de chaque piste sur
300 boucles par genre : la perc de la trap 6 jouait 1,3 coup par mesure, **dans toutes les boucles**. La rage en joue
0,6, la drill 0,9, le hood trap 0,4 et la super trap 0,8, et la super trap n'en a pas dans une boucle sur trois. Les
kits de trap mesurés en jouent 0,88 en tout et 1,5 dans les boucles qui en ont : environ 4 boucles sur 10 n'en ont
pas. Un premier correctif retirait la perc de 4 boucles sur 10 et gardait celle de la trap 6 dans les autres. À
l'écoute, ce n'était pas assez : « 1,3 par mesure, c'est insensé… les percs sont là comme des ear candies ». Les guides
de production placent ces ornements dans les silences et les transitions, sans charger la batterie
([Audient](https://audient.com/tutorial/ear-candy-production-tips/),
[Soundtrap](https://blog.soundtrap.com/what-is-ear-candy/),
[eMastered](https://emastered.com/blog/trap-drum-patterns)). **Ici aussi, l'oreille et ces guides l'emportent sur
les stems mesurés.**

Dans la trap 7, la perc (`styles/ornament.rs`) manque dans 4 boucles sur 10. Dans les autres, elle joue un seul
coup en fin de mesure de transition (pas 14, 12 ou 10, le même pour toute la boucle) : à la 8e mesure seule, aux 4e
et 8e, ou à la 2e mesure de chaque cellule. Cela fait de 1 à 4 coups par boucle, au lieu d'environ 10.

**Validée à l'écoute le 2026-12-26** sur les quatre mêmes boucles, refaites en trap 7 : « c'est carré ».

## Version 6 : jamais deux snares au même instant (2026-12-26)

Le contrôleur (`crates/tresi-rhythm/src/critic.rs`, voir `docs/rythmes/SUPER-TRAP.md`) a trouvé un vrai défaut dans
la trap 4 et la trap 5 : le roulement de snare de fin de boucle retombait parfois sur un coup d'appel déjà posé au
même tick, et les deux coups sonnaient ensemble. C'était le cas de 197 boucles sur 3 000. La trap 6 ne garde que le
plus fort des deux. Rien d'autre ne change : sur 300 graines, le kick, le clap, la charleston, l'ouverte, la perc et
la 808 sont ceux de la trap 5 (`tests/trap6.rs`). Les codes `trap-4-…` et `trap-5-…` rejouent leur boucle, défaut
compris.

## Version 5 : une 808 mesurée sur des MIDI de 808 (2026-12-24)

La trap 5 ne change que la 808 et, avec elle, le kick (`styles/trap/v3/profile.rs`) : le clap, la snare, la
charleston, l'ouverte et la perc sont ceux de la trap 4, octet par octet (un test le vérifie). Les codes `trap-4-…`
rejouent toujours la trap 4, validée à l'écoute ; les nouveaux codes sont des `trap-5-…`.

**Pourquoi.** Les stems de la trap 3 donnaient 2,2 notes de 808 par cellule de deux mesures. Tous les MIDI de 808
arrivés le 2026-12-24 en jouent deux à trois fois plus, de 125 à 170 BPM :

| Kit (`docs/mesures/`) | Fichiers | Notes de 808 par cellule (médiane) | Source du style |
| --- | --- | --- | --- |
| ProofOnTheTrack, Sinister | 24 | 5,2 (5) | noms « Wheezy Type », « 4Pf, Lil Baby Type » : la trap d'Atlanta |
| « MIDI DRUM KIT », sans auteur | 6 (sans le fichier « DRILL ») | 6 (6) | aucune, styles mélangés : contrôle seulement |
| che, « POSE FOR THE PIC » (rage) | 1 | 6 | un morceau de rage : contrôle |

Seul le kit de ProofOnTheTrack donne les règles : c'est le seul dont les fichiers disent leur style. Les autres
confirment l'ordre de grandeur. Le kit de macshooter49 (110 BPM, sans snare pour situer le contretemps) n'est pas
compté. Le kit DEMON DRUMS de YUNGVLONESMOK non plus : c'est probablement de la « super trap », un autre style
(`docs/mesures/D3M0N.md`).

**Les règles.** Mêmes cellules, mêmes variantes B et B', mêmes glissés et mêmes tenues que la trap 4. Changent :

- le nombre de départs en plus du 1 : `0,8 + 5 × Énergie + 2 × tirage`, arrondi, de 0 à 7 (trap 4 : de 0 à 4) ;
- leurs places, aux poids du kit : 20 (17 %), 6 (13 %), 26 (8 %), 30, 12, 14, 28, 29, 24, 22, 18, 27 ;
- leurs hauteurs, aux poids du kit : fondamentale 63 %, quinte 11 %, tierce mineure 6,6 %, seconde 5,6 %, quarte
  4,6 %, triton, sixte mineure du dessous, seconde du dessous, seconde mineure, sixte mineure ;
- moins de kicks seuls (base 0,4 au lieu de 0,9), parce qu'une 808 plus fournie porte déjà plus de kicks : le total
  reste proche de celui des stems de la trap 4, validée (4,5 par cellule), la seule source sûre pour le kick. Le
  kit de KC Supreme donne aussi 4,5 de 125 à 170 BPM, mais son style n'est pas sûr (aucun nom de style, des
  fichiers de 56 à 179 BPM) : il ne sert que de contrôle. Le réglage visait 4,8, la moyenne de tout ce kit, avant
  que son style ne soit mis en doute ; l'écart (4,8 contre 4,5) tient dans la dispersion et ne demande pas de
  trap 6.

| Mesure (300 graines) | Kit | Trap 4 (Énergie 50) | Trap 5 (Énergie 15 / 50 / 85) |
| --- | --- | --- | --- |
| Notes de 808 par cellule | 5,2 | 2,7 | 3,7 / 5,4 / 7,2 |
| Kicks par cellule | 4,5 (stems de la trap 4 ; KC Supreme en contrôle) | 4,2 | 3,3 / 4,8 / 6,4 |
| Notes de 808 sur la fondamentale | 63 % | 64 % | 73 % / 70 % / 67 % |
| Départs de 808 sur un pas impair | 12 % | 0 % | 5 % / 7 % / 8 % |
| Départs de 808 avec un kick | inconnu (fichiers séparés) | 70 % | 62 % / 61 % / 63 % |

Ce que ces kits ne disent pas : le lien entre la 808 et le kick (aucun groove complet) et les glissés (rien ne se
chevauche dans ces MIDI). La trap 5 garde donc les règles de la trap 4 pour les deux.

Ce qu'ils disent aussi, sans que la trap 5 le reprenne : leurs roulements de charleston changent d'un producteur à
l'autre (quadruples croches chez ProofOnTheTrack, triolets de doubles croches chez KC Supreme, de style incertain ; les sextolets de
YUNGVLONESMOK sont ceux de la super trap probable) et presque toutes leurs charlestons changent de hauteur. La
charleston de la trap 4, validée, reste.

**Pas encore écoutée.** La trap 4 reste celle qui a été validée. Le test `crates/tresi-rhythm/tests/trap808.rs`
vérifie ces chiffres et fige trois boucles.

## Version 4 : la perc sur les croches (2026-12-22)

À l'écoute du code `trap-3-118743-140-50-0`, la première perc (pas 5 des mesures 1 et 5) sonnait à côté du temps.
Les stems mettaient un peu de perc sur les pas 5 et 13 (une double croche entre deux croches) ; avec nos sons, ça
casse la vibe. La version 4 garde les règles de la version 3 et ne pose la perc que sur les croches (pas pairs :
14, 4, 6, 0, 2, 8, 12, mêmes poids). Code `trap-4-…` ; les codes `trap-3-…` rejouent leur boucle d'origine
(empreintes figées dans `tests/rhythm/trap-rhythm.test.mjs`).

## Version 3 : les stems mesurés élément par élément

Les kits AngelicVibes sont livrés **un fichier par élément** (kick, clap, snare, charleston, ouverte, perc, 808). La
version 3 les mesure fichier par fichier : chaque coup est trouvé dans son propre fichier, sans deviner par bandes de
fréquences. Deux pièges corrigés par rapport à la version 2 :

- **La 808 compressée par le kick** (sidechain) : chaque note de 808 démarre bas puis remonte environ 0,8 double
  croche plus tard. Compté comme deux notes, ça double le nombre de notes et les met hors grille. La version 3 fusionne
  ces deux départs en une note.
- **La chute de hauteur à l'attaque** d'une 808 (2,5 demi-tons en médiane, sur environ un quart des notes) n'est pas
  un glissé : c'est le son de la 808. Un glissé, c'est une note qui part de la hauteur de la précédente. Mesuré ainsi :
  **7 %** des notes, pas 49 %.

Mesures sur 13 kits AngelicVibes de 130 à 150 BPM (52 cellules de deux mesures), plus les deux boucles Cymatics Orchid
Trap à 140 et 152 BPM et les deux à 85/89 BPM lues en demi-temps (170/178) pour la charleston :

- **808** : 2,2 notes par cellule de deux mesures (2,7 dans les cellules qui en ont), toujours sur un pas pair. Départs :
  le début de la cellule, puis 12 (le 4 de la 1re mesure, 0,37 par cellule), 26 (0,25), 20 (0,23), 24 (sous le clap de
  la 2e mesure, 0,19), 6 et 18 (0,12). Écart médian entre deux départs : **12 doubles croches** (quartiles 6 et 16).
  **Deux départs sur trois tombent sur un kick**, mais un kick sur trois seulement a une 808 : le batteur ajoute ses
  propres kicks autour de la ligne de basse.
- **Kick** : 4,5 par cellule. La 2e mesure a ses propres pas : sur la cellule, 0 (toujours), 26 (0,56), 20 (0,54), 12
  (0,50), 6 (0,35), 18 (0,31), puis 28, 10, 22, 30. Jamais sur le clap. Kicks collés : 2 %. Une mesure est identique à
  celle d'il y a quatre mesures 8 fois sur 10 (la phrase de 4 mesures se répète).
- **Charleston** : trois manières selon la boucle, **en noires** (~4,5 coups par mesure), **en croches** (~8) ou
  **dense** (~12). Une boucle dense n'est pas en doubles croches droites : seules 0,6 double croche isolée par mesure,
  et **28 % des coups sont dans un roulement**. **0,5 roulement par mesure** : triples croches 62 %, triolets de doubles
  croches 25 %, triolets de triples croches 11 %, quadruples croches 2 % ; durée médiane 1,5 double croche (90 % sous
  4) ; plat 70 %, decrescendo 25 %, crescendo 5 % ; le roulement retombe surtout juste avant ou sur le clap, au début
  de la mesure suivante, sur le 2. Ouvertes : 1,2 à 1,9 par mesure, sur 12 (0,45), 4 (0,35), 0 (0,25), puis 8 et 14.
- **Snare / clap** : le clap sur le 3 de chaque mesure ; des coups en plus sur 14 (0,12 par mesure) et 2 (0,10) ; un
  coup sur cinq hors grille (roulements de snare en quadruples croches ou triolets).
- **Perc** : 1,8 coup par mesure en moyenne (médiane 1), répartis sur 14, 4, 0, 6, 8, 2, 12 ; elle double un kick une
  fois sur quatre.

### Ce que la version 2 faisait mal (même mesure appliquée au moteur, 300 graines, énergie 50)

| | Mesuré (stems) | Version 2 | Version 3 |
|---|---|---|---|
| Notes de 808 par cellule | 2,2 (2,7 hors silences) | 4,8 | 2,7 |
| 808 sur un pas impair | 0 % | 25 % | 0 % |
| Départs de 808 sur un kick | 66 % | 40 % | 71 % |
| Notes de 808 glissées | 7 % | 47 % | 7 % |
| Kicks par cellule | 4,5 | 4,2 | 4,2 |
| Doubles croches isolées de charleston par mesure | 0,6 | 1,3 | 1,2 |
| Mesures avec un roulement | ~0,5 roulement par mesure | 0,25 | 0,59 |

La 808 de la version 2 était trop chargée et trop glissante : c'est la 808 de la drill, pas celle d'Atlanta.

## Les règles du moteur (version 3)

| Piste | La règle |
| --- | --- |
| 808 et kick | Écrits ensemble, par cellule de deux mesures. La 808 démarre au début de la cellule sur la fondamentale, puis 0 à 4 départs tirés aux pas 12, 26, 20, 24, 6, 18, 30, 28 (jamais collés). Un départ de 808 hors clap a un kick avec lui 4 fois sur 10 ; le kick ajoute 0 à 5 coups à lui, tirés aux pas 26, 20, 12, 6, 28, 10, 18, 22, 30, 4, 2 ; jamais sur le clap, jamais collés. Chaque note de 808 tient jusqu'à la suivante (16 doubles croches au plus). Hauteurs : la fondamentale, puis −2, +3, +5, −5, +1, +7… Glissé depuis la note précédente sur 4 à 11 % des notes selon l'Énergie. B change une note de 808, un kick et parfois une hauteur ; B' change B. |
| Snare (clap) | Comme en version 2 : le clap sur le 3 de chaque mesure, des coups d'appel sur 2 ou 14, un roulement de snare en fin de boucle (doubles, triples ou quadruples croches). |
| Charleston | Une manière pour toute la boucle (noires, croches ou dense ; l'Énergie pousse vers dense), deux mesures types et la variante de la 8e mesure. Roulements : 0,2 à 0,95 par mesure selon la manière et l'Énergie, triples croches surtout, retombant avant le clap, au début de la mesure suivante, sur le 2 ou le 4 ; plats, en decrescendo ou rarement en crescendo. Ouvertes surtout sur 12, 4 et 0. |
| Perc | 1 à 5 coups par cellule, tirés aux pas 14, 4, 6, 0, 2, 8, 12, 5, 13 dans l'une ou l'autre mesure ; elle peut doubler un kick ou le clap. |

### Mesures du moteur (300 graines)

| Énergie | Kicks par cellule | 808 par cellule | 808 sur un kick | Notes glissées | Charleston par mesure | Mesures avec roulement |
|---|---|---|---|---|---|---|
| 15 | 3,1 | 2,2 | 71 % | 4 % | 8,7 | 42 % |
| 50 | 4,2 | 2,7 | 71 % | 7 % | 9,9 | 59 % |
| 85 | 5,2 | 3,2 | 70 % | 11 % | 11,2 | 76 % |

## Version 2 (codes trap-2-…) : d'où venaient les règles

Deux sources :

1. **Les guides de production croisés** (version 1) : tempo 130 à 160 joué en demi-temps (clap sur le 3), kick sur le 1
   puis décalé, charleston en croches avec des passages en doubles croches et des roulements, percussion en
   ponctuation, pas de swing. Sources : [Native Instruments](https://blog.native-instruments.com/how-to-make-a-trap-beat/),
   [MusicRadar, hi-hats](https://www.musicradar.com/how-to/how-to-program-mixed-resolution-trap-style-hi-hat-patterns),
   [MusicRadar, 10 tricks](https://www.musicradar.com/tuition/tech/10-tricks-every-trap-producer-should-know-638684),
   [eMastered, drum patterns](https://emastered.com/blog/trap-drum-patterns),
   [eMastered, hi-hat patterns](https://emastered.com/blog/trap-hi-hat-patterns),
   [LANDR, hats](https://blog.landr.com/trap-hats),
   [Splice, ATL Trap](https://splice.com/blog/the-sound-atl-trap).
2. **Des mesures sur des boucles audio fournies par l'utilisateur** (zips dans Downloads, hors de git). Aucun des cinq
   zips ne contient de README ni de licence : on n'a gardé que des statistiques agrégées, aucun motif, aucun audio,
   aucun MIDI. Les dossiers extraits pour l'analyse ont été supprimés après mesure ; les zips n'ont pas été modifiés.

Boucles retenues pour la batterie : **15 boucles de stems séparés** (13 AngelicVibes, 2 Cymatics Orchid Trap) soit
**128 mesures**. Pour la 808 : **13 boucles AngelicVibes** (104 mesures) ; Cymatics Orchid Stems Pt1 n'a pas de stem 808.

- **Kick** : 1,98 coup par mesure. Sur la grille des croches : pas 0 (0,38/mesure), 12 (0,37), 4 (0,33), 10 (0,33), puis
  6 (0,23), 2 (0,17), 14 (0,11) ; le pas 8 (le clap) est quasi absent. Un seul loop sur 15 met quelques kicks en
  double croche.
- **Snare / clap** : le clap tombe sur le **3 de chaque mesure** (pas 8) dans presque toutes les boucles ; des coups
  de snare ou de clap en plus tombent surtout sur le « et » du 1 (pas 2) et le « et » du 4 (pas 14).
- **Charleston** : 8,2 coups par mesure en moyenne (charlestons fermées et ouvertes). Les croches sont la base (6 à 7
  par mesure), les doubles croches surtout aux pas 7 (0,42/mesure) et 5 (0,31), puis 1, 3, 9, 11, 13, 15. Des
  roulements (triples croches, triolets) dans la moitié des boucles environ. La charleston **ouverte** tombe surtout
  sur les pas **4** (0,30) et **12** (0,29), puis 0 (0,16), 8 (0,12), 14 (0,09).
- **Perc** (rim, shaker, snap) : 0,88 coup par mesure sur l'ensemble (1,5 dans les boucles qui en ont), surtout sur les
  pas **6** et **14**, puis 4 et 2 ; elle double parfois un kick.
- **808** : **2,33 notes par mesure** (médiane 2,38, de 1,12 à 3,25 selon la boucle). Ce n'est pas une note par kick :
  **44 %** des départs tombent sur un pas de kick, 76 % sur un pas pair, et les départs se répartissent sur 0 (18 %),
  12 (16 %), 10 (9 %), 14 (10 %), 4 (8 %), 8 (6 %)… Les notes sont longues : longueur médiane **5,6 doubles croches**,
  60 % durent 4 pas ou plus, 31 % 8 pas ou plus. **49 %** des notes glissent (amplitude médiane 3,9 demi-tons).
  Hauteurs relatives à la fondamentale : 0 (41 %), −3, +5, +2, −5, −4…
- Écarté : les loops mélangés de Clark Audio (150, 155, 160 BPM) et de Cymatics Orchid V3 n'ont été lus que par bandes
  de fréquences (le grave du clap déborde dans la bande kick, donc seuls le clap sur 8 et les croches de charleston en
  sortent proprement) ; les loops Cymatics à 110–125 BPM sont hors plage de tempo, celles à 85/89 BPM sont en demi-temps
  (équivalent 170/178), le 184 BPM d'AngelicVibes est hors trap. Cymatics Orchid Stems and MIDI Pt2 ne contient que
  des mélodies et des MIDI, aucun stem de batterie : non analysé.

## Les règles de la version 2

Grille : 8 mesures de 4/4 en doubles croches, 4 cellules de 2 mesures : A, B, A, B' (B' porte le remplissage).

| Piste | La règle |
| --- | --- |
| Snare (clap) | Sur le 3 de chaque mesure (pas 8), fort. Des coups d'appel sur le « et » du 1 ou du 4 (pas 2 ou 14), rarement 10 ou 6 ; avec de l'Énergie, un roulement de snare en fin de boucle. |
| Kick | Sur le 1 de chaque cellule, puis 1 à 3 coups tirés aux pas 12, 4, 10, 6, 2, 14 (quelques doubles croches rares). **Jamais sur le clap** (pas 8). Deux kicks collés interdits. B change un kick de sa 2e mesure, B' un autre. |
| Charleston | Croches (pas toutes, selon les fréquences mesurées), doubles croches aux pas 7, 5, 1, 3, 9, 11, 13, 15, plus fréquentes avec l'Énergie. Roulements en fin de temps ou de mesure (triples croches, triolets), en crescendo ou decrescendo. Charlestons ouvertes surtout sur les pas 4 et 12, puis 0, 8 et 14, dans la plupart des mesures. |
| Perc | 1 à 4 pas par cellule (souvent 1 à 3), tirés aux pas 6, 14, 4, 2, 12, 0 ; **jamais sur le clap**, mais elle peut doubler un kick. Rejouée sur A, variée sur B et B'. |
| 808 | Ligne indépendante du kick : 1 à 4 notes par mesure, départs tirés aux pas 0, 12, 14, 10, 8, 4, 2, 6 ou en contretemps (pas impairs), avec une préférence pour les pas de kick proches (≈ 4 départs sur 10). Chaque note tient jusqu'à la suivante (12 doubles croches au plus). Fondamentale au début de chaque cellule, hauteurs 0, −3, +5, +2, −5… Glissé sur environ la moitié des notes (depuis la note précédente ou un voisin à 5 demi-tons au plus). |

Pas de crash ni de toms : ils appartiennent à l'arrangement. La trap reste droite (pas de swing) hors des roulements.

## Mesures de la version 2 (300 graines)

| Énergie | Kicks par mesure | 808 par mesure | Notes de 808 glissées | Boucles avec roulements | Départs de 808 sur un kick |
|---|---|---|---|---|---|
| 15 | 1,75 | 1,83 | 34 % | 60 % | 38 % |
| 50 | 2,13 | 2,38 | 47 % | 80 % | 41 % |
| 85 | 2,49 | 2,85 | 62 % | 96 % | 44 % |

À l'énergie 50, sur 900 boucles : longueur médiane des 808 6 doubles croches, 72 % durent 4 pas ou plus, 37 % 8 pas ou
plus ; 71 % des départs de 808 sur un pas pair ; fondamentale 42 % ; les coups de kick hors pas 0 arrivent surtout aux
pas 4, 10 et 12. Les tests figent aussi les empreintes SHA-256 de quatre boucles `trap-1-…` pour garantir que la
version 1 ne bouge pas.

La version 2 avait aussi un défaut corrigé le 22 décembre 2026 (commit 35ae77a) : ses coups de batterie n'avaient pas
de durée (NaN), la batterie s'affichait vide et ne sonnait pas.

## Ce qui n'est pas vérifié

- **L'écoute** : faite. La trap 4 est validée à l'écoute par l'utilisateur sur beaucoup de boucles (confirmé le 2026-12-23).
- Le nombre de boucles est petit (13 kits AngelicVibes pour la 808 et le kick, un seul producteur pour la 808).
- **La hauteur de la 808** est la mesure la moins sûre : l'autocorrélation se trompe parfois d'octave sur une 808
  saturée, et un tiers des notes n'a pas de hauteur lisible. On ne garde que la part de la fondamentale (près d'une
  note sur deux) ; les autres intervalles suivent la gamme mineure plutôt que la mesure.
- Les loops mélangés (Clark Audio, Cymatics Orchid V3) ne sont pas dans les statistiques.
- **Les canaux** (fait le 2026-12-22) : la trap a 7 pistes, comme ses stems (kick, clap, snare, charleston,
  charleston ouverte, perc, 808 ; un canal MIDI chacune). Le moteur écrit toujours 5 pistes ; `splitTrapTracks`
  (src/rhythm/rhythm-styles.js) les répartit sans changer une note : le clap du 3 de chaque mesure va sur la piste
  clap, les autres coups (appels, roulements) restent sur la snare, les ouvertes quittent la charleston. Mesuré sur
  les 8 kits AngelicVibes qui ont un clap et une snare : le clap joue le 3 (64 coups sur le pas 8, contre 8 pour la
  snare), la snare joue les autres pas (66 coups, contre 30 pour le clap). Les codes trap-1, trap-2 et trap-3 gardent
  leurs notes. La drill et le boom bap restent à 5 pistes.
- Le tempo et la tonalité ne changent pas les règles : la même graine à un autre tempo donne le même motif.
