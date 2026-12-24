# Rythmique : super trap (moteur super trap 1)

**PAS FINIE** : pas encore écoutée ; un seul kit, sans morceau titré ni kick. Code :
`supertrap-1-graine-tempo-énergie-tonalité`, tempo 130 à 170 (144 par défaut). Moteur :
`crates/tresi-rhythm/src/styles/supertrap/`. Test : `crates/tresi-rhythm/tests/supertrap.rs`.

## La source

Le kit DEMON DRUMS de YUNGVLONESMOK (100 MIDI, `docs/mesures/D3M0N.md`), gardé hors du dépôt. Son style :

- **l'utilisateur le reconnaît à l'écoute comme de la super trap** (2026-12-24) ;
- un fichier d'ouverte s'appelle « SUPERTRAP », beaucoup de noms parlent d'espace (« SPACE », « NEW PLANET »,
  « PURPLE PLANET », « ALIEN ») ;
- ses mesures s'écartent nettement de la trap d'Atlanta (tableau plus bas).

Aucune source écrite ne définit le terme (recherche du 2026-12-24). Le style est construit quand même, marqué
« pas fini », comme l'a demandé l'utilisateur. Il ne prend rien à la trap, et la trap ne prend rien à ce kit.

Les fichiers du kit font presque tous 8 mesures ; chaque piste est un fichier seul (pas de groove complet).

## Ce que disent les mesures

| Élément | Kit DEMON DRUMS | Trap d'Atlanta (trap 5) |
| --- | --- | --- |
| Notes de 808 par cellule de deux mesures | 6,25 (quartiles 5 et 7,75) | 5,2 |
| Durée d'une note de 808 | médiane 2 pas (quartiles 0,33 et 4) | médiane 6 pas |
| 808 sur la fondamentale | 62 % avant le pas 24, 34 % après | 63 % partout |
| 808 hors de la grille | 12 % (des bégaiements) | aucune |
| Charleston par mesure | 14 (quartiles 9 et 19), 43 % des écarts en roulement | 10 à 12 |
| Roulements de charleston | sextolets de doubles croches 62 %, triolets 28 % | quadruples croches, triolets |
| Clap | sur le 3 de chaque mesure | sur le 3 |
| Snare | accents et remplissages sur une phrase de 4 mesures : 1,8, 4,1, 1 et 5,8 coups par mesure | coups d'appel sur 14 et 2 |
| Seconde cellule | la même 20 %, la même avec une autre 2e mesure 49 %, une autre 31 % (808) | variantes B et B' |

Places de la 808 (en % des départs) : le 1 (17), 20 (14), 12 (12), 6 (10), 26 (9), 28 et 30 (7), 24 (5).
À partir du pas 24, la 808 monte à l'octave (12 %) ou à la quinte (10 %), ou descend à la quinte du dessous (9 %).

## Les règles du moteur

- **La boucle** : 8 mesures, quatre cellules de deux mesures jouées A, B, A, B. B est la même que A, A avec une
  autre seconde mesure, ou une autre cellule, aux poids du kit (808 et charleston chacune les siens).
- **808** : le 1 sur la fondamentale, puis `3 + 4 × Énergie + 2 × tirage` départs en tout (2 à 9), aux places du
  kit ; les hauteurs du kit avant et après le pas 24. Durée selon l'écart à la note suivante, comme dans le kit
  (un tiers d'un pas seul, un pas de moins jusqu'à 3, la noire, deux pas de moins de 5 à 7, 8 pas au plus), et
  quatre notes sur dix coupées à deux pas. Quatre cellules sur dix bégaient : deux notes en triolet juste avant une
  note. Pas de glissé (3 % de notes qui se chevauchent dans le kit).
- **Kick** : **une supposition**, le kit n'en a pas. Un kick sous chaque départ de 808 sur la grille, jamais sur
  le clap.
- **Clap** : le 3 de chaque mesure ; parfois un coup de plus sur le 2 ou le 4 de la seconde mesure.
- **Snare** : la phrase de 4 mesures du kit, jouée deux fois, la dernière mesure tirée à nouveau en remplissage ;
  dans les mesures 2 et 4, un roulement de trois coups (triolets surtout) avant un coup.
- **Charleston** : par mesure, de 0 à 4 roulements d'un ou deux pas, aux écarts du kit, puis la grille remplie
  selon la place des coups du kit.
- **Ouverte** : 2 à 16 par cellule (le kit en a 5,75 par mesure, sur 4 fichiers seulement), aux places du kit.
- **Perc** : un motif du kit (sur 2, 4 et 6, par exemple), joué à chaque cellule, plus souvent avec l'Énergie.
- **L'Énergie** : son effet (plus de 808, de roulements, de snare, d'ouvertes, de perc) est une convention.

## Mesures du moteur (300 graines)

| Mesure | Kit | Énergie 15 | Énergie 50 | Énergie 85 |
| --- | --- | --- | --- | --- |
| Notes de 808 par cellule | 6,25 | 5,45 | 6,83 | 8,24 |
| 808 sur la fondamentale | 55 % | 63 % | 62 % | 59 % |
| Durée médiane de la 808 | 2 pas | 2 | 2 | 2 |
| Charlestons par mesure | 14 | 13,3 | 16,3 | 19,1 |
| Écarts de charleston en roulement | 43 % | 41 % | 51 % | 60 % |
| Snare par mesure | 3,2 | 2,2 | 3,4 | 4,4 |
| Ouvertes par mesure | 5,75 | 2,7 | 4,5 | 6,2 |

## Ce qui n'est pas vérifié

- **L'écoute** : pas faite. Le genre n'est fini qu'après elle.
- **Le kick** : supposé, comme en rage.
- Un seul kit, un seul producteur, aucun morceau titré ; le tempo (130 à 170, 144 par défaut) suit les tempos du
  kit (charlestons à 144, claps à 156).
- Le lien entre les pistes n'est pas mesuré (fichiers séparés).
- La seconde couche de charleston du kit (les 8 « LOW CUT HI HAT », plus graves et qui roulent davantage) n'est
  pas jouée.
- La hauteur des charlestons : le kit en change dans presque tous ses fichiers, Tresi les garde sur do 5.
