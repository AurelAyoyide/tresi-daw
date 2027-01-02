# Rythmique : super trap (moteur super trap 4)

**Finie le 2026-12-26** (super trap 4). Moteur 1 écouté le 2026-12-26 (« ça y ressemble assez »), puis corrigé jusqu'au moteur 4. Code :
`supertrap-4-graine-tempo-énergie-tonalité`, tempo 130 à 170 (144 par défaut). Moteur :
`crates/tresi-rhythm/src/styles/supertrap/`. Test : `crates/tresi-rhythm/tests/supertrap.rs`.

## Super trap, version 5 : au moteur unique (à écouter)

`supertrap-5` : la même batterie que la version 4, relevée sur 2 000 boucles et jouée par le moteur commun, avec une histoire sur 8
mesures. La charleston change toujours de hauteur. Les bégaiements de la 808, hors de la grille, ne sont pas repris. La 4 reste validée
et jouée par défaut.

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

## L'écoute et deux vidéos de recette : le moteur 2 (2026-12-26)

L'utilisateur a écouté 12 boucles du moteur 1 et les a comparées à des super traps sur YouTube : « ça y ressemble
assez » ; les mélodies de super trap sont « grésillantes », et les charlestons sont nombreuses. Les sites écrits ne
définissent toujours pas le genre ; deux vidéos « how to make supertrap » (94 000 et 52 000 vues, 153 et 154 BPM) ont
été relevées image par image :

| | Vidéo 1 | Vidéo 2 | Moteur 1 |
| --- | --- | --- | --- |
| Charlestons | denses, roulements, **chaque coup à une hauteur différente**, roulements qui glissent | croches régulières | denses, roulements, hauteur fixe |
| Ouvertes | une toutes les 2 à 4 mesures | aucune | 4,5 par mesure |
| Snare, clap | un coup sur le 3, une seconde snare de temps en temps | clap régulier | clap sur le 3, snare de remplissage |
| 808 | une longue et grave, une rapide qui bégaie et glisse | courtes, sauts d'octave | courtes, bégaiements |
| Mélodie | synthé, nappe, pluck en croches, lead | nappe, arpège, lead en accords (Serum), cloches | celle de la trap |

Le moteur 2 (`styles/supertrap/v2.rs`) garde le moteur 1 et change :

- **la hauteur des charlestons** : chaque cellule tire la sienne autour de do 5, un coup sur quatre s'en écarte, les
  roulements glissent d'un demi-ton par coup ;
- **des coups graves** (la couche « LOW CUT HI HAT » du kit) : quatre cellules sur dix, les roulements descendent
  d'une quinte ou d'une octave à partir de leur troisième coup ;
- **des croches simples** dans une cellule sur quatre, sans roulement (vidéo 2) ;
- **de 0 à 3 ouvertes par cellule** au lieu de 2 à 16 ;
- **une seconde snare** sur le 2 ou le 4 de la seconde mesure, une cellule sur deux (vidéo 1).

Le lecteur (`tresi-lecteur`) joue maintenant la hauteur des coups, comme un sampler de FL Studio. Les parts et les
hauteurs sont des choix. La mélodie (synthés saturés en couches) reste à faire avec la phase mélodie.

### Première écoute du moteur 2 (2026-12-26) et ses corrections

Trois boucles sur douze notées « pas bon » : « les roulements de charleston pas tout le temps dans les temps et trop
répétitifs » (05), « le 2e roulement de snare pas dans les temps pour les 808 » (07), « les ouvertes pas très
conventionnelles » (08). Les fichiers MIDI montrent que chaque coup tombait sur une vraie subdivision (triolet,
sextolet) ; ce qui sonnait faux, c'est **où** les roulements partaient : n'importe quel pas, souvent un contretemps,
pour retomber sur un pas impair, et la même cellule rejouée quatre fois. Corrigé dans le moteur 2 :

- chaque roulement de charleston part d'une croche et dure une croche (parfois une noire) : il retombe sur une
  croche ; les roulements de 12es de pas, presque un bourdonnement, ne sont plus tirés ;
- la snare et la 808 ne roulent que vers une croche (`land_on_eighths`) ;
- la seconde moitié de la boucle retire la seconde mesure de ses cellules de charleston six fois sur dix ;
- les ouvertes suivent une figure fixe pour la boucle : aucune, une sur le contretemps du 2 ou du 4, ou une par mesure.

Une règle vaut maintenant pour tous les genres (`tests/rules.rs`) : chaque note des moteurs actuels part sur une
subdivision du temps (multiple de 15 ou de 20 ticks à 480 par noire). Seul le swing du boom bap s'en écarte, exprès.
La mélodie de la trap et de la UK drill joue certaines notes légèrement en retard (au plus 0,115 temps, mesuré sur
de vraies mélodies) : c'est le petit décalage voulu, qui reste dans les temps.

### Deuxième écoute du moteur 2 (2026-12-26) : 1 bonne sur 10, et le contrôleur

La règle des subdivisions ne suffisait pas : une note peut tomber sur une subdivision et sonner à côté. Les avis
disaient « trop de roulements de charleston », « trop longs », « de la pagaille », « le 2ᵉ roulement de snare pas
dans les temps », « la première snare pas dans les temps ». La lecture des MIDI l'a confirmé : des roulements de
charleston de 2 à 4 pas au 1/6 de pas, jusqu'à deux par mesure ; des roulements de snare en triolets de noire
(2/3 de pas) qui partaient d'un contretemps ; des snares fortes seules sur un contretemps de double croche (le pas 13) ;
deux coups de snare au même tick.

Corrections, toujours dans la version 2 (la PR n'est pas fusionnée) :

- au plus **un roulement de charleston par mesure**, plus souvent avec l'Énergie (de 20 % à 60 %), qui part d'une
  croche et dure une croche, en triples croches, en triolets de triples croches ou en triolets de doubles croches ;
- les roulements de snare et de 808 sont **refaits** sur la croche qui précède la note où ils retombent (en triples
  croches ou en triolets de doubles croches pour la snare, en triolets pour la 808) ; au plus 3 pour la snare et un
  par cellule de deux mesures pour la 808 ; une snare forte seule sur un contretemps recule d'une double croche.

**Le contrôleur** (`crates/tresi-rhythm/src/critic.rs`) cherche ces erreurs dans une boucle avant toute écoute : note
hors des temps, deux coups au même tick, coup fort isolé sur un contretemps, roulement parti hors d'une croche ou
plus long qu'une noire, trop de roulements, quatre cellules identiques. `tests/critic.rs` le passe sur 100 boucles
de chaque genre. Ce que l'oreille a déjà validé dans un genre y est écrit à part, avec sa raison (les triolets de
la drill, les roulements de la rage et de la trap 4). Un vrai défaut ancien y est aussi, figé : deux snares au même
tick dans 4 boucles sur 100 de la trap 4. `tresi-ecoute` ne donne plus que les boucles les plus risquées, choisies
parmi cinq fois plus de candidates.

## Moteur 3 : deux ou trois roulements de charleston, répartis (2026-12-26)

Troisième écoute du moteur 2 : « hihat trop, au pire on aura 2,5 roll bien spread sur les 8 mesures », et « pareil »
sur deux autres boucles. Le moteur 2 pouvait rouler une fois par mesure, et ses cellules répétées multipliaient
les roulements (jusqu'à 8 par boucle).

Le moteur 3 (`styles/supertrap/v3.rs`) retire les roulements de charleston du moteur 2 et en pose **deux ou trois
par boucle**, un par cellule de deux mesures choisie : deux cellules à deux mesures d'écart, ou trois sur quatre
(plus souvent avec l'Énergie, environ une boucle sur deux). Le roulement tombe le plus souvent dans la seconde
mesure de sa cellule. Il part d'une croche, le plus souvent celle qui précède le clap du 3 ou la fin de la mesure,
et dure une croche, en triples croches, en triolets de triples croches ou en triolets de doubles croches. Il
retombe toujours sur une croche jouée. Les autres pistes sont celles du moteur 2, octet par octet
(`tests/supertrap3.rs`), et les codes `supertrap-1-…` et `supertrap-2-…` rejouent leur boucle.

## Moteur 4 : les leçons de la trap, avant d'écouter (2026-12-26)

Avant d'envoyer la super trap 3 à l'écoute, ses pistes ont été comptées sur 300 boucles, comme celles de la trap
qui venait d'être corrigée. On y retrouvait les deux défauts relevés sur la trap 6. **La perc** reprenait un motif du
kit dans chaque cellule, soit de 8 à 12 coups par boucle, dans deux boucles sur trois. **L'ouverte** pouvait jouer
deux fois par cellule. À l'écoute de la trap, l'ouverte « très très récurrente » ne passait pas, ni la perc à
1,3 coup par mesure (« les percs sont là comme des ear candies »).

La super trap 4 (`styles/supertrap/v4.rs`) applique les mêmes corrections. La perc devient l'ornement partagé avec la
trap 7 (`styles/ornament.rs`) : absente de 4 boucles sur 10, sinon un coup en fin de mesure de transition, de 1 à 4
par boucle. L'ouverte est limitée à une par cellule (au plus 4 par boucle), jamais dans un roulement, et la
charleston fermée ne joue plus sous une ouverte. Les roulements de charleston restent ceux de la super trap 3. Le
kick, le clap, la snare et la 808 sont ceux de la super trap 3 (`tests/supertrap4.rs`).

## Ce qui n'est pas vérifié

- **L'écoute du moteur 2** : pas faite.
- **Le kick** : supposé, comme en rage.
- Un seul kit, un seul producteur, aucun morceau titré ; le tempo (130 à 170, 144 par défaut) suit les tempos du
  kit (charlestons à 144, claps à 156).
- Le lien entre les pistes n'est pas mesuré (fichiers séparés).
