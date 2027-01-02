# Rythmique : hood trap (moteurs hood trap 1 à 4)

État : **PAS FINI**. Les moteurs 1 et 2 ont été écoutés et jugés faux (« ce n'est pas le genre ») ; le moteur 3 « y
ressemble fortement » à l'écoute (2026-12-26), avec trop peu de variations ; le moteur 4 attend l'écoute. Code :
`hoodtrap-4-graine-tempo-énergie-tonalité`, tempo 140 à 180 (165 par défaut) ; un code `hoodtrap-1-…` à
`hoodtrap-3-…` rejoue toujours sa boucle. Le style vit dans `crates/tresi-rhythm/src/styles/hoodtrap/` ; il
appartient à la famille trap. Pistes du moteur 4 : kick, snare, clap (un coup doux), FX (sur la piste perc), 808.

## Hood trap, version 7 : au moteur unique (à écouter)

`hoodtrap-7` : la même batterie que la version 6, relevée sur 2 000 boucles et jouée par le moteur commun, avec une histoire sur 8
mesures. La caisse claire suit toujours la 808. Deux détails ne sont pas repris : l'effet en plus sur le 2, une mesure sur deux, et le roulement de clap de la mesure 8, rare. Les effets sortent de la piste `perc`. La 6 reste validée et jouée par défaut.

## Un artiste de référence

Le 2026-12-27, l'utilisateur a comparé deux boucles de hood trap 6 (avec mélodie) au rappeur de Manchester Nemzzz :
« oui ça y ressemble vraiment ». Nemzzz sert donc de référence à l'oreille pour ce style (la presse décrit ses
morceaux comme du rap UK rebondissant, tourné vers la drill, avec des 808 qui tournent et des voix samplées).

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

## Le moteur hood trap 3 (2026-12-26) : ce que les boucles audio ont montré

**À l'écoute, le moteur 2 n'était « pas le genre »** (l'utilisateur, avec les sons du pack de JSewell chargés dans
FL Studio). Les 6 boucles audio « Hoodtrapper Drum Loop » du pack HELLSCAPE (158 à 167 BPM, 8 ou 16 mesures) ont
été découpées en doubles croches et en trois bandes (graves sous 120 Hz, médiums de 180 à 3 000 Hz, aigus au-dessus
de 7 000 Hz), la montée d'énergie notée à chaque pas. Elles disent toutes la même chose :

- **Toute la batterie frappe ensemble, seulement sur le rebond.** Les trois bandes frappent aux mêmes pas : 0, 6,
  12 dans les mesures impaires, 4 et 10 dans les paires, avec un coup de plus ici ou là (2, 6, 8, 12, 14), souvent
  plus doux. Le kick, la 808 et la snare (ou la percussion) sont un seul coup superposé.
- **Pas de charleston.** Les aigus sont muets entre les coups : pas de charleston continue, pas de roulement, pas
  d'ouverte.
- **Pas de snare sur le 3, pas de note fantôme.** Seul un coup doux tombe sur le 3 des mesures impaires, dans deux
  boucles sur six.
- **De 5 à 7 coups par paire de mesures.**

Le moteur 1 avait été construit sur les charlestons, les roulements et les notes fantômes du kit de JayStacks ; le
moteur 2 n'avait changé que le kick et la 808. Le moteur 3 (`styles/hoodtrap/v3.rs`) ne garde que le rebond :

- le kick et la 808 sont ceux du moteur 2 (`bounce.rs`, les figures et les ordres mesurés sur les MIDI de JSewell) ;
- la snare frappe exactement avec le kick, forte sur le rebond (0, 6, 12, puis 4, 10), plus douce sur les ajouts ;
- un coup doux (vélocité 48 à 72) sur le 3 des mesures impaires dans une boucle sur trois, sur la piste clap ;
- aucune charleston ;
- le tempo par défaut passe de 171 à 165 BPM (les boucles audio de 158 à 167, les MIDI de JSewell de 161 à 172).

Un seul producteur, mais trois sources qui s'accordent : ses MIDI de percussion (le rebond seul, jamais de
roulement), ses boucles audio, et l'oreille de l'utilisateur, qui y reconnaît ce qu'il entend dans les « type beats ».

## Le moteur hood trap 4 (2026-12-26) : ce qu'il y a autour de la batterie

L'utilisateur a jugé le moteur 3 très proche du genre, mais s'étonnait qu'il n'y ait « qu'un kick, une snare, et
puis rien », et proposait quelques roulements. Recherche faite (guides de production, contenus des kits) :

- **La batterie seule est bien aussi nue** dans les 6 boucles du pack : ce qui remplit l'espace est ailleurs.
- **Les voix découpées** (« vox ») sont le gros manque : le pack HELLSCAPE en a 28, un kit hood trap gratuit en
  annonce 36, et les guides les placent dans les trous de la batterie. Tresi n'écrit pas d'audio.
- **Les effets** : le pack a 24 FX (impacts, montées, coups de feu, « Use for Bounce », « Snare Roll FX »,
  « Open Hat FX »), et les guides conseillent montées et roulements de snare pour les transitions.
- **La mélodie** vient souvent d'un sample sombre ou « cinématique » ; la 808 est saturée (un réglage du son, pas
  des notes).
- Le guide de Soundtrap décrit une snare sur le 2 et le 4 et des charlestons qui roulent : c'est la trap en
  général, contredit par les boucles du pack, donc écarté.

**À l'écoute** (2026-12-26), l'utilisateur doutait de la place des effets et entendait, dans les vraies boucles,
plus de variations et parfois des charlestons. Les 6 boucles audio ont été réanalysées plus finement (attaques
détectées jusqu'à 40 dB sous le coup le plus fort) :

- **Pas de charleston à part** dans ces 6 boucles : chaque attaque aiguë tombe avec un coup grave. Le kit de
  JayStacks, l'autre producteur de hood trap, en a 19 fichiers : les deux manières existent.
- **Une couche de coups doux** varie d'une boucle à l'autre : rien (boucles 2, 3, 5), le 3 de certaines mesures,
  assez fort (boucle 1 : 6 mesures sur 16), le 3 de chaque mesure, doux (boucle 4), le 3 des mesures impaires et les
  pas 6 et 12 des paires (boucle 6).

Le moteur 4 (`styles/hoodtrap/v4.rs`) garde le moteur 3 et ajoute :

- **la couche douce**, sur la piste clap, tirée parmi ces quatre modèles aux poids des 6 boucles (3, 1, 1, 1) ;
- **des charlestons dans une boucle sur trois**, avec les figures du kit de JayStacks (`hat.rs`) ;
- **un roulement de snare rare et court** en triples croches sur les deux derniers pas d'une mesure (sur les quatre
  une fois sur trois) : à la fin de la 8e mesure dans une boucle sur quatre, de la 4e dans une sur dix ;
- **un impact sur le 1 de la boucle** (la piste perc, nommée « FX », fichier `fx` dans `tresi-ecoute`), seul repère
  où poser un effet ou une vox du pack. Le second impact, au milieu, est retiré : sa place n'était pas mesurée.

La part des charlestons, les roulements et l'impact sont des choix, à régler à l'écoute.

## La mélodie, mesurée sur les 9 boucles « Hoodtrapper » (2026-12-26)

Les 9 boucles de mélodie d'ELYSIUM (audio, 140 à 161 BPM, la tonalité dans le nom) ont été mesurées : notes
jouées (chroma), son tenu ou piqué (énergie), ressemblance d'une mesure à l'autre.

| Ce qui est mesuré | Les 9 boucles | La fiche du hood trap |
| --- | --- | --- |
| La seconde mineure (bII) | dans les 9 ; le triton dans 7 | phrygien 3, mineur harmonique 1, mineur 1 (plus de majeur) |
| Les accords | un motif d'une ou deux mesures | i et bII qui alternent (`phrygian_sway`, 2), i bII bvii bII (1), deux suites mineures de la trap (1 chacune) |
| Le son | tenu (nappe, cordes, chœur) dans 7 sur 9 | la nappe joue dans 8 boucles sur 10 (0,4 avant), l'arpège dans 15 sur 100 (0,3) |
| La forme | 7 sur 9 répètent leur mesure (ressemblance de 0,94 à 1) | A B A B' d'abord (3), puis A A A B, A A B A, A B A C |

Les attaques par mesure ne se mesurent pas bien sur un son tenu et polyphonique : le rythme de la mélodie reste celui
de la trap. La 808 de JSewell joue aussi le bII (18 % de ses notes), ce qui recoupe les gammes.

## Le moteur hood trap 5 (2026-12-26) : trois vidéos de recette

L'utilisateur a trouvé trois courtes vidéos d'un même producteur (YouTube, « Making a EsDeeKid x HoodTrap Type Beat »,
132 et 142 BPM) qui montrent le step sequencer de FL Studio page par page (8 mesures, 2 par page). Chaque case a été
relevée sur des images extraites de la vidéo (pas de son : seulement ce qui est écrit à l'écran).

| Piste | Vidéo 1 (142 BPM) | Vidéo 2, « sad » (132 BPM) | Vidéo 3 (132 BPM) |
| --- | --- | --- | --- |
| Snare du rebond | 0 6 12 20, et 26 une page sur deux | 0 6 12 20 (snare #2) | 0 6 12 20, parfois 4 et 26 |
| Coup sur le 3 | clap 8 et 24 | snare 8 et 24, parfois 30 | snare #2 8 et 24, parfois 30 |
| Grosse caisse | 0 20 26 | 0 20, ou 0 6 20 26 | 0 14 20, ou 0 12 14 20 26 |
| Charleston ouverte | 8 de la première mesure | 4, et 24 26 29 en fin de page | 0 et 12, parfois 30 |
| Charlestons | 4 doubles croches à la fin des mesures 4 et 8 | figure clairsemée avec doublés | doublé sur 4 et 5 |
| 808 | notes longues sur 0 et 20 (et 26) | notes longues, change de note par page | suit la grosse caisse |
| Autre | vox sur 4, roulement de clap à la fin | rim sur 18, ouverte #2 sur 0 | perc 14 et 18, vox tous les 8 pas depuis 4 |

Ce que les trois vidéos ont en commun, et qui recoupe les 6 boucles de JSewell : **le rebond est porté par la
snare**, et **un second coup (clap ou snare) tombe sur le 3 de chaque mesure**. Ce qui change : la grosse caisse ne
joue souvent qu'une partie du rebond, et les charlestons (ouvertes ou fermées) sont des accents, pas un tapis.
Réserve : un seul producteur, des « type beats ».

Le moteur 5 (`styles/hoodtrap/v5.rs`) garde le moteur 4 et ajoute :

- **une grosse caisse allégée** quatre fois sur dix (le 1 des mesures impaires et les coups des paires), avec une
  fois sur trois une levée sur le pas 14 ;
- **le coup fort sur chaque 3** quatre fois sur dix (sinon la couche douce de JSewell), parfois avec une levée au pas
  14 des mesures paires ;
- **une charleston ouverte** dans une boucle sur deux, sur un des trois placements des vidéos ;
- **quatre manières de jouer les charlestons** : aucune (3), celles du kit de JayStacks (1), la fin de phrase seule
  (1, avec parfois un roulement de clap à la fin de la 8e mesure), le doublé des pas 4 et 5 (1) ;
- **la piste d'effets** marque une boucle sur deux le 2 de chaque mesure impaire, où les vidéos posent leur vox.

Les parts sont des choix (trois vidéos ne font pas une statistique), à régler à l'écoute.

## Le moteur hood trap 6 (2026-12-26) : les retouches de l'écoute

L'utilisateur a noté 30 boucles du moteur 5 sur 48 : **27 bonnes, 3 pas bonnes** (`ecoute/AVIS.md`). Trois remarques
revenaient, même sur des boucles bonnes ; le moteur 6 (`styles/hoodtrap/v6.rs`) y répond :

| Remarque | Boucles | La retouche |
| --- | --- | --- |
| « pas de clap », « il manque des trucs » | 11, 35, 38, 39 | une boucle sans couche douce reçoit un clap léger sur le 3 des mesures 4 et 8 et d'une mesure sur deux des autres : plus aucune boucle sans clap |
| « trop de clap » | 12 | le coup fort sur chaque 3 passe de 4 boucles sur 10 à 3 |
| « trop répétitif », « même pattern pour la snare et le kick » | 12, 38, 46 | la grosse caisse s'allège ou non à chaque moitié de boucle ; 6 fois sur 10 les pages 1 et 3 perdent leur dernier coup (snare, kick et 808), comme la première vidéo |
| « trop de roulements sur la hihat » | 10 | les charlestons du kit de JayStacks jouent deux fois moins, et sans roulement |
| « pas des open hats partout » | 42 | la charleston ouverte dans 3 boucles sur 10 (1 sur 2 avant) |

**Validé le 2026-12-26** : l'utilisateur a aimé toutes les boucles écoutées du moteur 5 et a jugé le genre fini. Le
moteur 6 ne change que ce que ses remarques visaient ; ses boucles n'ont pas été notées une par une. Une remarque sur
une boucle du moteur 6 se corrige dans un moteur 7.

## Ce qui n'est pas vérifié

- **L'écoute du moteur 4** : pas faite. Le genre n'est fini qu'après elle.
- **Les variations** : un seul producteur (15 MIDI, 6 boucles audio). D'autres boucles ou MIDI de hood trap
  élargiraient les figures.
- **Le rythme de la mélodie** reprend encore la fiche de la trap (les boucles sont des sons tenus, mal mesurables).
- Un seul kit, un seul producteur, 10 cellules : le tempo (140 à 180) et l'effet de l'Énergie sont des conventions.
- Le lien entre la charleston et le reste n'est pas mesuré (numéros de fichiers différents).
- Pas de perc ; le clap du moteur 2 joue dans quatre boucles sur dix, un choix et non une mesure.
