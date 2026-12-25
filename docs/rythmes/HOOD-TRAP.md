# Rythmique : hood trap (moteurs hood trap 1 et 2)

État : **PAS FINI**. Le moteur 1 a été écouté et jugé « pas bon » ; le moteur 2 (2026-12-26) attend l'écoute. Code :
`hoodtrap-2-graine-tempo-énergie-tonalité`, tempo 140 à 180 (171 par défaut) ; un code `hoodtrap-1-…` rejoue
toujours sa boucle. Le style vit dans `crates/tresi-rhythm/src/styles/hoodtrap/` ; il appartient à la famille trap.
Pistes : kick, clap (moteur 2 seulement), snare, charleston, charleston ouverte, 808.

## La source

Le dossier « Hoodtrap » du kit JayStacksBeats (`docs/mesures/JAYSTACKS.md`), gardé hors du dépôt. C'est une source
plus faible que les morceaux titrés de la UK drill : le nom du style vient du producteur, et un seul producteur joue.

- **10 grooves complets à 171 BPM** (85,5 ressentis) : les fichiers kick, 808, snare et charleston ouverte de même
  numéro vont ensemble (le kick n et la 808 n ont les mêmes départs). Les charlestons 5 à 14, au même tempo, sont
  supposées aller avec les grooves 1 à 10 : seuls leurs chiffres d'ensemble servent, jamais leur lien avec le kick.
- Les autres fichiers du dossier ne sont pas mesurés : trois claps à 127 et 145 BPM, des charlestons de 132 à 155
  BPM ou sans tempo, six 808 mélodiques de 148 à 155 BPM ou sans tempo, sans kick qui va avec.
- Chaque fichier fait 4 mesures : une cellule de deux mesures jouée deux fois (9 grooves sur 10 à l'identique, un
  seul change la snare de sa dernière mesure).

## Ce que disent les mesures (10 cellules de deux mesures)

| Piste | Ce que fait le kit |
| --- | --- |
| Kick | 5,9 par cellule (de 2 à 11), toujours sur le 1 ; puis surtout les pas 12, 6, 20, 26, 22. Des kicks collés et quelques doubles croches impaires. |
| 808 | Elle part avec chaque kick (une cellule sur dix met toute sa 808 une double croche après), toujours sur la fondamentale. Elle tient jusqu'à la note suivante, 12 pas au plus. Trois cellules sur dix ont un glissé vers le bas, deux pas après une note : deux fois l'octave du dessous, une fois un ton. |
| Snare | Pas de contretemps fixe. Des accents : le 1 et le pas 28 dans les 10 cellules, puis 6 et 12 (8 fois), 22 (6), 20 (4) ; 6,1 accents par cellule, 61 % sur un kick. 4,2 notes fantômes par cellule (vélocité 27 à 115). 0,7 roulement de quatre triples croches par cellule, qui tombe sur un accent. |
| Charleston | 17,6 coups sur la grille par cellule, chaque temps une figure de quatre doubles croches (« x.x. » 13 fois sur 80, « x... » et « xxx. » 8, « x.xx » et « xxxx » 7, un temps vide 6). 1,6 roulement par cellule, surtout en quadruples croches (12 sur 16), sur deux pas, au début ou au milieu du temps ; la force monte (8), descend (5) ou reste plate (3). |
| Ouverte | 3,5 par cellule (de 2 à 6), surtout sur 12 (8 fois) et 28 (5) ; 24 sur 35 sonnent avec une fermée. |

Deux charlestons du kit changent de hauteur dans leurs roulements : Tresi garde la batterie sur do 5 (60), elles ne
sont pas reprises.

## Les règles du moteur

| Piste | La règle |
| --- | --- |
| Kick et 808 | Une cellule de deux mesures : le 1, puis des kicks tirés aux poids du kit, de 2 à 11 en tout selon l'Énergie. La 808 part avec chacun (une cellule sur dix, une double croche après), sur la fondamentale, tenue jusqu'à la suivante (12 pas au plus). Trois fois sur dix, une note qui tient au moins trois pas laisse la place, deux pas après elle, à un glissé vers l'octave du dessous (deux fois sur trois) ou vers le ton du dessous. |
| Snare | Accents (vélocité 116 à 127) sur le 1 et le pas 28, puis de 1 à 7 autres aux poids du kit, trois fois plus souvent sur un kick ; de 0 à 9 notes fantômes (vélocité 30 à 110), jamais sur un accent ; de 0 à 2 roulements de quatre triples croches qui tombent sur un accent. La dernière cellule finit parfois sur un roulement vers son pas 28. |
| Charleston | Chaque temps tire une figure du kit ; l'Énergie rend les figures pleines et les roulements plus fréquents, les figures creuses plus rares (à 50, les poids du kit). Roulements en quadruples, triples ou octuples croches, en crescendo, decrescendo ou plats. |
| Ouverte | De 1 à 6 par cellule, aux pas du kit, sur sa propre piste. |

La boucle joue la cellule A trois fois, puis A avec le remplissage de la snare : c'est ce que fait le kit. Pas de
swing.

## Mesures du moteur (300 graines, Énergie 50, première cellule)

| Mesure (par cellule) | Kit | Hood trap 1 |
| --- | --- | --- |
| Kicks | 5,9 | 5,5 |
| Accents de snare | 6,1 | 6,1 |
| Accents sur un kick | 61 % | 56 % |
| Charlestons sur la grille | 17,6 | 17,5 |
| Ouvertes | 3,5 | 3,5 |
| 808 sur un kick | 90 % (une cellule décalée) | 93 % |

Le test `crates/tresi-rhythm/tests/hoodtrap.rs` vérifie ces chiffres, les accents des pas 0 et 28, la cellule qui se
répète, la 808 sur sa fondamentale, et fige l'empreinte de trois boucles : une boucle qui change demande un hood
trap 2.

## Un contrôle : deux fichiers « Flint Type » (2026-12-24)

Le kit de ProofOnTheTrack (`docs/mesures/PROOF-SINISTER.md`) a une 808 et une charleston nommées « Flint Type »,
à 189 BPM, hors du kit JayStacksBeats. Ce sont deux fichiers seuls, sans kick ni snare :

- **808** : deux notes par cellule (pas 0 et 20), tenues. Le hood trap 1 en joue une sous chaque kick, environ six
  par cellule : ce fichier est bien plus sobre.
- **Charleston** : des croches régulières avec trois roulements courts par deux mesures, environ 9 coups par mesure.
  Le hood trap 1 en joue 17,5 par cellule (8,8 par mesure) : même densité.

Deux fichiers ne font pas une règle : le hood trap 1 ne change pas. Ils disent seulement que la 808 du style peut
être bien plus clairsemée que dans le kit JayStacksBeats, et que le tempo monte au-delà des 180 du moteur. C'est à
garder pour un hood trap 2, si un kit avec des grooves complets de Flint ou de Detroit arrive.

## L'écoute et deux nouveaux kits (2026-12-26)

**À l'écoute, le hood trap 1 n'est « pas bon »** (l'utilisateur, 2026-12-25). Deux nouveaux kits le recoupent
(`docs/mesures/KITS-2026-12-26.md`) : le dossier HOODTRAP de JSewell Beats (10 808 et 5 percussions de 8 mesures,
161 à 172 BPM) et le Money Pack de JayStacksBeats.

- **Le rebond.** Le style joue un coup toutes les six doubles croches sur deux mesures : les pas 0, 6, 12, 20 et 26.
  Les percussions de JSewell le jouent en entier dans 100 % de leurs cellules, sa 808 dans 57 %, avec la 808 et la
  percussion ensemble. Le hood trap 1, qui tire ses kicks un par un, ne le joue entier que dans 8 % de ses cellules.
- **La forme.** Chez JSewell, la boucle de 8 mesures suit A B A C A B A D mesure par mesure. Le hood trap 1 rejoue sa
  cellule quatre fois (A A A A'), et 69 % de ses mesures de batterie sont des copies.
- **Le clap sur le 3.** Les claps de JayStacks (3 fichiers, non mesurés jusque-là) et le « JERK CLAP » du Money Pack
  frappent le 3 de chaque mesure (pas 8 et 24). Le hood trap 1 n'a pas de clap.

## Le moteur hood trap 2 (2026-12-26)

Mesuré sur les 15 MIDI de 8 mesures de JSewell (`styles/hoodtrap/bounce.rs`) :

- **Les mesures impaires** jouent le rebond 0, 6, 12 (51 mesures sur 60), parfois avec un coup au pas 2 (8) ou 10 (1).
  La figure est tirée une fois et revient dans les quatre mesures impaires, comme dans le kit.
- **Les mesures paires** lui répondent par une des 15 figures du kit (4-10 : 19 fois sur 60, 2-4-10 : 12,
  4-10-14 : 7, mesure vide : 4…), dans un des 6 ordres mesurés : B B B B (4 fichiers sur 15), B C D E (4),
  B C B C (3), B B C B (2), B C B D (1), B C B B (1). L'Énergie favorise les figures denses.
- **La 808** part avec chaque kick, tient jusqu'au suivant (12 pas au plus) et joue la fondamentale ou son octave
  (26 % des notes du kit à l'octave) ; un pas de la mesure garde sa hauteur d'une mesure à l'autre, le 1 reste sur la
  fondamentale. Un glissé vers le bas dans trois boucles sur dix (le kit de JayStacks). Le kit de JSewell joue aussi
  18 % de ses notes un demi-ton au-dessus : laissé, car la basse partagée suit l'accord et les ramènerait de toute
  façon sur une note de l'accord.
- **La snare** est celle du moteur 1, avec des accents toujours joués sur les pas 0, 6, 12 et 28 de la cellule (les
  snares de JayStacks : 0 et 6 dans 10 cellules sur 10, 12 dans 9, 28 dans 10). Elle se tire sur la première cellule
  et se répète, la dernière finissant parfois sur un roulement.
- **La charleston** est celle du moteur 1 (le kit de JSewell n'en a pas).
- **Le clap** frappe le 3 de chaque mesure dans quatre boucles sur dix : les claps de JayStacks et du Money Pack le
  jouent tous, ses grooves complets jamais. Le chiffre est un choix.

Mesures du moteur 2 (24 boucles d'écoute, `tresi-ecoute`) :

| | JSewell | Hood trap 1 | Hood trap 2 |
| --- | --- | --- | --- |
| Rebond entier, kick et 808 | 57 % (808), 100 % (percussions) | 8 % | 65 % |
| Mesures de kick copiées d'une plus tôt | 58 % (calculé sur ses ordres) | 75 % | 58 % |
| Mesures de snare copiées | 52 % (percussions) | 67 % | 69 % |
| Mesures de charleston copiées | pas de charleston | 75 % | 75 % |

La snare et la charleston restent des cellules répétées : c'est ce que font les fichiers du kit de JayStacks, mais
la snare répète plus que les percussions de JSewell. À revoir après l'écoute si la boucle sonne encore « type beat ».

## Ce qui n'est pas vérifié

- **L'écoute du moteur 2** : pas faite. Le genre n'est fini qu'après elle.
- Un seul kit, un seul producteur, 10 cellules : le tempo (140 à 180) et l'effet de l'Énergie sont des conventions.
- Le lien entre la charleston et le reste n'est pas mesuré (numéros de fichiers différents).
- Pas de perc ; le clap du moteur 2 joue dans quatre boucles sur dix, un choix et non une mesure.
