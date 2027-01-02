# Rythmique : le moteur de UK drill (version 4)

> Document de conception repris du projet web Tresi le 2026-12-23. Les chemins `src/…` et `tests/…` y désignent
> l'ancien moteur JavaScript de ce projet, qui sert de référence ; ici, le style vit dans
> `crates/tresi-rhythm/src/styles/drill/`.

Date : 20 décembre 2026. Page `rythme.html` (onglet Rythmique), moteur `src/rhythm/drill-rhythm.js`,
export `src/rhythm/rhythm-midi.js`, lecture `src/rhythm/rhythm-audio.js`, test `tests/rhythm/drill-rhythm.test.mjs`.

## R&B drill, version 2 : au moteur unique (à écouter)

`rnbdrill-2` : la même batterie que la version 1, avec une histoire sur 8 mesures. La cymbale sort de la piste `perc` et prend son nom.
La 1 reste validée et jouée par défaut.

## Winners Circle drill, version 2 : au moteur unique (à écouter)

`winnersdrill-2` : la même batterie que la version 1, avec une histoire sur 8 mesures. La cymbale sort de la piste `perc` et prend son
nom. La 1 reste validée et jouée par défaut.

## Drill française, version 2 : au moteur unique (à écouter)

`drillfr-2` : la même batterie que la version 1, avec une histoire sur 8 mesures. La 1 reste validée et jouée par défaut.

## Afro-drill, version 3 : au moteur unique (à écouter)

`afrodrill-3` : la même batterie que la version 2, avec une histoire sur 8 mesures. Les bongos sortent de la piste `perc`. La 2 reste
validée et jouée par défaut.

## Drill de Chicago, version 3 : au moteur unique (à écouter)

`chicagodrill-3` : la même batterie que la version 2, avec une histoire sur 8 mesures. La cymbale sort de la piste `perc` et prend son
nom. La 2 reste validée et jouée par défaut.

## Sexy drill, version 3 : au moteur unique (à écouter)

`sexydrill-3` : la même batterie que la version 2, relevée sur 2 000 boucles, avec une histoire sur 8 mesures. Le stomp reste sur la
piste de la grosse caisse, dont il tient la place. La 2 reste validée et jouée par défaut.

## Drill de New York, version 3 : au moteur unique (à écouter)

`nydrill-3` : la même batterie que la version 2, avec une histoire sur 8 mesures. La piste `perc` est une contre-snare. La 2 reste
validée et jouée par défaut.

## UK drill, version 6 : au moteur unique (à écouter)

`drill-6` : la même batterie que la version 4, relevée sur 2 000 boucles et jouée par le moteur commun, avec une histoire sur 8
mesures. Le kick n'est jamais sur la caisse claire, et le roulement de fin mène toujours à elle. La 4 reste validée et jouée par
défaut.

## Ce que fait la page

- Elle génère une boucle de drill de 8 mesures, en cinq pistes : kick, snare, charleston, perc, 808. Chaque piste a son canal MIDI (1 à 5).
- Réglages : tempo 130 à 155 (comme la mélodie drill, depuis le 2026-12-23), Énergie 0 à 100, tonalité de la 808. Le style n'a qu'une valeur pour l'instant : Drill.
- **Code du rythme**, par exemple `drill-2-123456-140-50-0` : moteur, graine, tempo, énergie, tonalité. Même code, même boucle. C'est ce code qu'on se donne pour dire « celle-là sonne mal ».
- On l'écoute avec des sons intégrés (synthèse), ou avec ses propres sons, piste par piste. Les fichiers restent sur l'appareil (IndexedDB) et ne sont jamais envoyés en ligne. Pour la 808, la page cherche la note du son, pour la jouer juste.
- Export : un fichier à 5 pistes, ou une piste seule. Kick, snare, charleston et perc jouent un C5 (60), comme les kits pour FL Studio. La 808 joue ses notes autour de C5 et ses glissés sont écrits en pitch bend (12 demi-tons).
- **Version 2, après la première écoute de l'utilisateur** : le glissé de la 808 « faisait un truc bizarre » quand il changeait d'octave. En version 1, chaque croche de la rafale repartait de la note grave, sautait d'une octave en 90 ms et y restait. La note suivante retombait d'un coup dans le grave : l'octave montait et descendait à chaque croche, en dents de scie. En version 2, chaque croche a sa propre hauteur (l'octave, puis on redescend par degrés), et la 808 glisse de la note d'avant jusqu'à la sienne, comme un vrai portamento. Elle glisse aussi pour revenir à la note de la phrase suivante. Les codes de la version 1 restent valides : la batterie est la même, seul le glissé change.
- Le moteur de rythmique a son propre numéro de version (2) : il ne touche pas aux notes de la mélodie, des accords ni de la basse, donc la version du moteur principal (42) ne change pas.

## D'où viennent les règles

Un kit de producteur de UK drill a servi de référence : 73 fichiers MIDI (7 kicks, 9 snares, 15 charlestons, 7 percs, 8 808, 27 mélodies), tous à 140 BPM et sur 8 mesures. Ce kit se trouve dans `ref/` sur l'ordinateur de l'utilisateur.
Sa licence permet de faire des beats avec, mais interdit de le **redistribuer**. Donc :

- `ref/` est dans `.gitignore` : il n'est jamais mis en ligne ;
- aucun motif du kit n'est recopié dans Tresi. Le moteur garde seulement des moyennes, comme « le kick tombe souvent sur tel pas », et invente ses propres boucles à partir de ces règles.

Ce que disent les mesures du kit, et la règle qui en sort :

| Piste | Le kit | La règle du moteur |
| --- | --- | --- |
| Snare | Toutes partent du même squelette : le 3 de la mesure 1, puis le 4 de la mesure 2 dans 6 fichiers sur 9 (le décalage de la drill), ou le 3 dans les 3 autres. Coups très doux (force 3 à 30) juste après la snare, roulements en fin de phrase. | Squelette décalé 2 fois sur 3, sinon sur le 3. Snare d'appel parfois sur le dernier quart du temps 4 de la mesure 1. Coups doux et roulements selon l'Énergie. Les roulements mènent toujours à la snare de la mesure 2. |
| Kick | 9 à 21 coups en 8 mesures (médiane 13), toujours au début des 2 mesures, sinon décalé (pas 20, 22, 24, 26 très fréquents). | Un kick au début de chaque cellule de 2 mesures, 1 à 4 autres tirés selon les fréquences du kit. **Jamais sur une snare**, rarement juste avant. Les cellules suivent l'ordre A, B, A, B'. |
| Charleston | 7 à 12 coups par mesure, groupés 3-3-2 (pas 0, 3, 6, 8, 11, 14 presque toujours). Les coups sur le 2e quart de temps sont plus doux (médiane 58 contre 96). Roulements en triolets, triples ou quadruples croches, à la fin de la mesure 1, à la fin de la mesure 3 ou au début de la mesure 4. | Squelette 3-3-2 dans chaque mesure, coups en plus selon les fréquences du kit et l'Énergie, mêmes forces, roulements aux mêmes endroits. |
| Perc | 4 à 22 coups en 8 mesures : une ponctuation, pas une boucle. | Un motif de 2 à 4 coups dans les cellules 1 et 3, un écho en fin de boucle selon l'Énergie, à l'écart de la snare et du kick. |
| 808 | Part au début des 2 mesures, notes longues, rafales de croches en fin de phrase avec des notes de glisse vers l'aigu. Surtout la fondamentale, aussi la seconde mineure, la tierce, la quarte, la quinte, la sixte et la septième mineures. | Une note au début de chaque cellule et **à chaque kick**, quelques départs à elle, tenue jusqu'à la note suivante. Rafales de croches qui glissent vers l'aigu en fin de phrase. Mêmes intervalles. |

Le kit montre aussi pourquoi certaines combinaisons de fichiers ne vont pas ensemble : les kicks et les snares ont été écrits séparément.
Par exemple, le kick tombe souvent sur le 3 de la mesure 2, et dans un tiers des snares, la snare tombe au même endroit. Mis ensemble, ils se marchent dessus.
Le moteur, lui, écrit les pistes ensemble : le kick évite toujours la snare de sa propre boucle.

## Ce que donnent les mesures (300 graines par énergie, 8 mesures)

| | Kick | Snare | Charleston | Perc | 808 |
| --- | --- | --- | --- | --- | --- |
| Kit | 9 à 21 (médiane 13) | 9 à 28 | 58 à 96 (médiane 74) | 4 à 22 | 16 à 28 |
| Énergie 15 | 12 | 10 | 60 | 6 | 18 |
| Énergie 50 | 13 | 15 | 70 | 8 | 22 |
| Énergie 85 | 16 | 19 | 79 | 8 | 25 |

Aucun kick ne tombe sur une snare, sur 1 500 boucles.

## Version 3 : la 808 mesurée sur 46 morceaux (2026-12-24)

La drill 3 ne change que la 808 (`styles/drill/bass_v3.rs`). Le kick, la snare, le charleston et les percussions sont
ceux de la drill 2, octet par octet : la 808 tire son hasard dans son propre flux, et un test le vérifie. Les codes
`drill-2-…` rejouent toujours la drill 2 ; les nouveaux codes sont des `drill-3-…`.

Source : les 808 et kicks des grooves complets du kit JayStacksBeats, 46 morceaux de UK drill reconnus par leur titre
(`docs/mesures/JAYSTACKS.md`). Les notes à vélocité 127 du kit sont ses marqueurs de glissé : la hauteur visée, sur la
durée du glissé.

| Mesure (moyenne) | Kit UK | Drill 2 | Drill 3 |
| --- | --- | --- | --- |
| Notes par mesure | 2,4 | 2,7 | 2,5 |
| Kicks avec une 808 | 83 % | 99 % | 88 % |
| Silence | 32 % | 4 % | 25 % |
| Fondamentale | 58 % | 66 % | 60 % |
| Quinte, sixte mineure | 9,5 %, 8,5 % | 4 %, 5 % | 10 %, 8 % |
| Septième mineure | 1,5 % | 13 % | 1,7 % |
| Notes à l'octave du dessus | 19 % | 18 % | 15 % |
| Glissés par mesure | 0,5 (médiane 0) | 0,5 | 0,3 |
| Glissés qui montent | 99 % | 39 % | 100 % |
| Écart des glissés (au plus une octave) | octave 45 %, quinte et sixte 14 % chacune | octave 39 %, seconde vers le bas 37 % | octave 42 %, sixte 16 %, quinte 15 % |

Les règles :
- mêmes départs que la drill 2, mais un kick sur six environ (hors début de cellule) ne relance pas la 808 ;
- une note tient deux temps au plus (une mesure une fois sur sept environ), et une sur vingt est un coup bref : la 808
  laisse des silences ;
- les rafales répètent la note (42 %), l'octave (10 %) ou un autre degré, sans échelle qui redescend ;
- la 808 change de degré avec les intervalles mesurés et passe parfois à l'octave du dessus ;
- en fin de cellule (pas 16 à 31), une note de la fondamentale glisse vers le haut depuis sa propre hauteur ;
- la 808 ne monte jamais à plus d'une octave au-dessus de sa fondamentale : plus haut, elle sortait du grave (un test
  de la basse partagée l'a trouvé). Les glissés de plus d'une octave du kit (un quart) sont donc laissés de côté.

Dans le fichier pour FL Studio, un glissé dont la note de départ ne sonne plus est ouvert par une note d'appui à sa
hauteur, puis la note qui glisse part une quadruple croche plus tard, par-dessus (`tresi_melody::play::legato`).

**Validée à l'écoute** par l'utilisateur le 2026-12-24, sur les boucles `ukdrill-01` à `06`.

## Version 4 : les roulements de snare partent d'une croche (2026-12-26)

Réécoute de quatre boucles de drill 3, celles dont la charleston roule plus d'une noire (20 sur 3 000). Les longs
roulements de charleston sont jugés bons (« c'est pas trop long »), les percs aussi. Une seule remarque : la snare
« sonne bien jusqu'à l'avant-dernière note… comme si c'est venu un peu en retard, ou un peu en avance ».

La lecture des MIDI l'explique. Le roulement qui mène à la snare de fin de phrase durait deux ou trois pas. Sur trois
pas, il partait d'un contretemps de double croche (le pas 9 avant le 4, le pas 5 avant le 3), alors que tout le
reste de la batterie part d'une croche. Et un petit coup doux déjà posé dans son passage gardait sa place : le
roulement montait, retombait à la force 15, puis remontait.

La drill 4 fait durer ce roulement deux ou **quatre** pas, toujours depuis une croche. Elle retire les coups doux de
son passage. Elle ne change que la snare, et le kick qui l'évite : la charleston est celle de la drill 3, octet par
octet (`tests/drill4.rs`). Les codes `drill-1-…` à `drill-3-…` rejouent leur boucle. Le contrôleur n'excuse plus les
roulements de snare de la drill.

Seconde écoute des mêmes boucles, en drill 4 : la snare est bonne. Une remarque sur la charleston (boucle 530) : « le
roll de hat, il est quand même énorme… quand c'est trop long, ça devient n'importe quoi… on peut avoir deux rolls
séparés par un petit espace, mais il faut que les deux combinés ne soient pas trop longs ». Le kit place ses
roulements en fin de mesure 1, en fin de mesure 3 et au début de la mesure 4. Quand une phrase roulait aux deux
dernières places, les deux roulements d'une noire s'enchaînaient sur huit pas. Dans la drill 4, ces deux-là durent
une croche chacun, séparés par une croche de charleston. Aucune suite de coups serrés ne dépasse plus une noire
(`tests/drill4.rs`).

**Validée à l'écoute le 2026-12-26**, sous réserve de cette dernière retouche, que l'utilisateur a demandée en
validant.

## Ce qui n'est pas vérifié

- **L'écoute** : faite. La drill 2 est validée à l'écoute par l'utilisateur sur beaucoup de boucles (confirmé le 2026-12-23), la drill 3 le 2026-12-24.
- Les mélodies du kit n'ont pas servi : environ 1 mélodie sur 4 y est rapide (des cloches ou des arpèges en croches), et Tresi ne sait pas encore faire ce genre de drill. On ne le fera que si on peut le vérifier avec les chiffres du kit, sans dépendre de l'oreille.
- La note de la 808 est cherchée par autocorrélation. Pour le son KINO, elle trouve Fa#1, et une analyse de fréquences le confirme. Pour le son KARMA, la fondamentale est très faible : la page dit Do1, mais le son le plus fort est un Sol2. Sur cette page, sans mélodie, ça ne s'entend pas.
- Les autres styles (rap, boom bap, afro…) ne sont pas commencés : il n'y a pas de MIDI de référence pour eux.

## La drill française (2026-12-27) : la même batterie

Question : la drill française (Gazo, Freeze Corleone) demande-t-elle un moteur à part ? Réponse des sources : non,
sa batterie est celle de la UK drill. Ce qui la distingue est la mélodie (piano grave, céleste, chœurs, violons) et
les bruits (armes, voix, discours radio), pas la grille.

Projets lus sur YouTube (piano roll lu case par case, rien recopié) :

| Source | Caisse claire (cellule de 32 pas) | Kick | Charleston | 808 |
| --- | --- | --- | --- | --- |
| « Ce qui rend les instrus de Freeze Corleone uniques » (style de Flem, producteur de Freeze et de Gazo ; 4,4 k) | 8, 28 | 0, 20, 26 | 0, 3, 6, 10, 14 (+15) par mesure | suit la fondamentale des accords ; glissé « assez rare » chez Flem |
| Quasar, « instru drill pour Freeze Corleone » (74 k, 140 BPM) | 8, 30 (clap ; 8 seul en mesure 4) | 0, 24, 28 puis 0, 20, 26 | tous les 3 pas, coupée par endroits, roulement de 4 doubles croches 12-15 | note longue en début de cellule, notes sur les kicks, glissés en croches en fin de phrase |
| Ysos, « FAIRE une INSTRU UK DRILL » (777 k, 140 BPM) | 8, 30 (26 et 30 en fin de phrase) | non lu | « pas sur tous les temps », roulements | « énormément de glide », changements d'octave |
| fallafel, « drill pour Gazo » (13 k, 137 BPM) | illisible (rack en cours d'écriture) | — | — | notes longues et notes de glisse au-dessus |

Les mots des producteurs vont dans le même sens : Flem et Freeze « deviennent le porte-étendard d'un nouveau genre
arrivant tout droit du Royaume-Uni » ; les type beats se vendent « UK/FR drill ». Tout ce qui est lu tient dans les
règles de la drill 4 (caisse claire du 3 puis décalée, kick au début de cellule et sur 20 à 28, charleston par sauts
de 3, 808 sur les kicks qui glisse en fin de phrase).

Une seule différence mesurable avec notre moteur : deux sources sur trois posent la seconde caisse claire sur le pas
30 (le « et » du 4) ; la drill 4 la pose sur 28 (ou 24), comme le kit de UK drill. Ysos fait de la UK drill : ce
n'est donc pas un trait français. On n'y touche pas sans l'oreille de l'utilisateur (la drill 4 est validée).

Premier verdict (PR #57) : pas de style à part. **Revu le jour même** : l'utilisateur tient à deux genres distincts.
Ce qu'il entend : la UK drill glisse beaucoup, a des percussions syncopées, une charleston irrégulière (3-3-2) et une
ambiance froide ; la drill française a plus de mélodie, l'influence trap et parfois afro, une ambiance orchestrale ou
agressive, et mise sur le flow plutôt que sur le groove.

### Le style `drillfr` (validé à l'écoute le 2026-12-27)

Ce qui, dans ce qu'il dit, touche la batterie, croisé avec les sources :

| Trait | Sources | La fiche |
| --- | --- | --- |
| 808 qui glisse peu, suit les accords | Flem (« assez rare »), Quasar (petits glissés en fin de phrase) ; l'oreille | 808 à elle : début de cellule, 20, 24, 26, 28 ; notes de 6 pas ; 20 % de glissés ; fondamentale, sixte, quinte |
| Seconde caisse claire sur le « et » du 4 (pas 30) | Quasar, Ysos (Flem et Quasar mélodique : 28) | 8 puis 30, coup doux sur 26 parfois (Ysos) |
| Kick au début, puis 2 ou 3 coups dans la 2e mesure | Flem 0, 20, 26 ; Quasar 0, 24, 28 et 0, 20, 26 | 0, puis 20 et 26 une fois sur deux, 24 et 28 moins |
| Charleston plus régulière, influence trap | 3-3-2 chez Quasar mélodique, 3-3-4-4 chez Flem, petits coups à contretemps 2, 5 (Quasar mélodique), roulement en doubles croches (Quasar) ; l'oreille | 0, 3, 6, 14 sûrs ; 8, 10, 11 souvent ; 2, 5 rares et doux ; deux roulements au plus, en triples croches, pas en triolets |
| Percussions moins syncopées | « quelques percs pour faire bouncer » (Flem) ; l'oreille | absentes de 4 boucles sur 10, 2 coups par boucle |

Mesures sur 300 boucles à 142 BPM : aucun défaut du contrôleur ; par boucle de 8 mesures, kick 10,7, caisse claire
10,4, charleston 54, 808 10,6 notes, percussions 2 (présentes dans 144 boucles) ; 23 % des mesures répètent une
mesure d'avant (la drill 4 et les styles validés sont du même ordre).

Ce qui reste incertain (environ 80 %, pas 95) : la seconde caisse claire (28 ou 30, deux sources chacun) ; la 808,
lue dans deux projets seulement ; l'influence afro, laissée de côté (le style `afrodrill` existe). La mélodie, les
chœurs et les violons qui font l'essentiel de la différence ne sont pas du ressort de la batterie.

## Les drills hors du Royaume-Uni, version 2 (2026-12-27)

**Validées à l'écoute le 2026-12-27.** Ce que l'oreille en dit : la New York et la sexy drill ont « peu
d'éléments » (la sexy ressemble à la New York) ; la Chicago ressemble à la trap, ce que disent aussi les sources
(Young Chop vient de la trap) ; l'afro-drill est de la drill avec une couleur africaine. Le peu d'éléments relève
surtout de la mélodie et des couches, pas de la batterie seule. La « Brooklyn drill » est la drill de New York
(`nydrill`) : Pop Smoke, Fivio Foreign, 808Melo.

Fiches dans `crates/tresi-rhythm/src/world/data/drillvar2.rs` (les versions 1 restent dans `drillvar.rs` et leurs
codes rejouent toujours la même boucle). Projets de producteurs lus sur YouTube, case par case (rien recopié,
rien téléchargé). Cellule de 32 pas : 0 à 15 pour la 1re mesure, 16 à 31 pour la 2e.

### Drill de New York (`nydrill-2-…`, 138 à 152 BPM, 144)

| Source | Caisse claire | Kick | Charleston | Le reste |
| --- | --- | --- | --- | --- |
| Jay Cactus, « NY drill pour Fivio Foreign et Pop Smoke » (161 k, 143 BPM) | 8, 28 | 0, 3, 12, puis 0 | non lue | deux pistes de contre-snares (8, 17, 25, 28) ; 808 sur les basses du piano, qui glisse « dans elle-même » |
| Prod. JG, « bases de la drill NY/UK » (66 k, 145 BPM) | 8, 28 | 0, 20, puis 0, 20, 24, 28 | « deux sautées, une posée » | 808 sur les kicks (0, 20, 24) et croches en fin de phrase |
| JSewell, percussions de drill (12 k) | 8, puis juste avant la fin de la 2e mesure | — | 0, 3, 6, 8 par demi-mesure | une seconde snare « juste avant la snare » |

La version 2 garde le kick rare et la 808 qui glisse des mesures de kits (HELLSCAPE, LEGION, SYFER) et change : la
charleston en 3 + 3 + 2 (0, 3, 6, 8, 11, 14) au lieu de 0, 3, 6, 10, 12 ; des contre-snares moins serrées
(absentes d'une boucle sur sept, 1 à 2 coups par mesure, une juste avant la snare). Certitude : ~90 %.

### Sexy drill (`sexydrill-2-…`, 138 à 160 BPM, 150)

| Source | Ce qui est lu |
| --- | --- |
| Jay Cactus et Lifestyle, « pour Cash Cobain » (60 k) | pas de kick dans cette partie (« les percs font office de kick ») ; charleston 0, 3, 6, 8 puis 0, 3, 6, 8, 11, 14 ; rim 8 ; perc 0, 24, 27, 30 ; « deux snaps » au milieu pour le rebond |
| SlipperyHaze, « sexy drill de A à Z » (52 k, 158 BPM) | clap 8, 28 et un clap d'accent doux 14 ; le « stomp » fait le kick (0, 12, puis 24) ; la « basse sexy drill » tenue sur les fondamentales, des trous remplis de « spins » ; crash et charleston ouverte |
| Jay Cactus, « pour Ice Spice et Cash Cobain » (105 k) | « spins » 0, 6, 12 puis 2, 4, 8 ; contre-snare « avec parcimonie » ; perc toutes les 8 mesures ; « deux kicks sur les premières » |

Version 2 : stomp à la place du kick (absent d'une boucle sur cinq, 0 et 12 dans la 1re mesure) ; clap 8 puis 28
avec un accent doux sur 14 ; « spins » sur la piste perc (0, 6, 12 puis 2, 4, 8) ; charleston 0, 3, 6, 8 avec un
trou en 1re mesure, 3 + 3 + 2 en 2e ; basse longue (8 pas) qui glisse peu. Tempo plus haut (150, contre 145).
Certitude : ~85 % (le tempo varie de 145 à 158, les « spins » ne sont lus que chez deux sources).

### Drill de Chicago (`chicagodrill-2-…`, 120 à 160 BPM, 135)

| Source | Caisse claire / clap | Kick | Charleston | Le reste |
| --- | --- | --- | --- | --- |
| Young Chop, LANDR Sessions (210 k, 160 BPM) | clap 8, 24 ; snare 2, 18 | non lu | croches, un trou | 808 en notes courtes qui bougent |
| Young Chop, « Bang Bang O Block » (143 k, 122 BPM) | clap 8, 24 | non lu (petit) | dense, roulements | cloche 0, 8, 16, 24 ; crash 0 |
| Jay Cactus, « pour Chief Keef » (116 k, « 126 à 140 ») | 8, 24 et 18 ; contre-snares 14, 22, 28, 30 | 0, 10, 12, 20 | « une case sur deux » et « de gros roulements » | crash « Lex Luger » 0, 12, 24 ; 808 « presque tout le temps », quelques glissés |

Trois sources sur trois : la caisse claire tombe sur le 3 de **chaque** mesure (pas de décalage au 4 comme à
Londres). Version 2 : snare 8 et 24, snare d'appel sur le pas 2 (surtout en 2e mesure), contre-snares douces ;
kick 0, 10, 12 puis 4 ; charleston en croches, deux ou trois roulements en triolets ; crash 0, 12, 24 sur la piste
perc ; 808 longue (12 pas au plus). Certitude : ~90 % pour la batterie, ~70 % pour la 808.

### Afro-drill / Asakaa (`afrodrill-2-…`, 138 à 150 BPM, 144)

| Source | Ce qui est lu |
| --- | --- |
| Jay Cactus, « afro-drill, tout est dans les percussions » (62 k, 140 BPM) | bongo 0, 3 ; bongo 2 6, 14 ; congas 7, 8, 10, 12 ; un kick « avec un avant » ; un rim principal doublé ; 808 simple qui glisse « dans elle-même » en fin de phrase |
| Jay Cactus, afro-drill (51 k, 145 BPM) | kick 0, 10 puis 10 ; perc 3, 6 puis 6 ; rim 12 puis 14 ; « pas beaucoup de charleston, surtout des percussions » ; 808 dans certaines parties seulement |

Version 2 : kick 0, 10 puis 10 ; perc (bongos) 0, 3, 6, 14 dans chaque mesure ; congas 7, 10, 12, 15 ; charleston
rare (absente de 4 boucles sur 10) ; sans swing (règle afro) ; 808 simple. La caisse claire reste celle de la
drill (8 puis 28) : une seule source la met ailleurs (12 puis 30). **Sources minces** (deux vidéos du même
producteur ; les tutos ghanéens trouvés ont moins de 3 000 vues ; le remake de « Second Sermon » ne montre pas le
projet). Certitude : ~75 %.

### Mesures sur 300 boucles

Aucun défaut du contrôleur pour les quatre. Par boucle de 8 mesures : New York kick 13, caisse claire 8,
charleston 54, perc 10 (présente dans 258 boucles), 808 12 ; sexy drill kick 6 (237), caisse claire 10,
charleston 48, perc 8 (213), basse 9 ; Chicago kick 13, caisse claire 14, charleston 70, crash 3 (189), 808 13 ;
afro-drill kick 10, perc 20, congas 15, charleston 19 (186), 808 7. Mesures répétées : 19 à 22 %.

### Traits mélodiques vus dans les tutos (pour le futur moteur de mélodie, rien de fait)

- **New York** : orchestral et sombre (cordes tenues, piano grave doublé, violons, mellotron, chœurs, une voix
  solo), accords trouvés à l'oreille sans gamme fixe, peu de notes ; la 808 porte l'harmonie (sur les basses du piano).
- **Sexy drill** : accords R&B (septièmes, neuvièmes, renversements, plaqués « grattés »), piano électrique (DX7,
  Rhodes), nappes, orgue, cordes qui tiennent la fondamentale, voix hachées en effet « téléphone » ; souvent en mineur
  (do, fa).
- **Chicago** : nappes Nexus, piano à queue simple, cloches qui suivent la suite d'accords, un lead de dance d'une
  note, sombre ; mineur (ré♯) ; boucles de piano chez Young Chop, flûte.
- **Afro-drill** : mélodie simple et accrocheuse (cuivres de mellotron, mallets, guitare électrique claire, flûte,
  cordes ethniques), voix africaines en nappe ; autour du mi, couleur « arabe » ou diminuée.

## La Winners Circle drill et la R&B drill (2026-12-27)

**Validées à l'écoute le 2026-12-27** (« je pense que c'est bon »). Pour Nemzzz, l'utilisateur pense à la hood
trap (déjà validée) ; deux boucles lui ont été données à comparer.

Le son de Sleepy Hallow et Sheff G (leur label : Winners Circle), produit le plus souvent par Great John (New
Jersey). Les articles disent de son son qu'il est « ouvert » et laisse la place aux mélodies des rappeurs.
L'utilisateur : « il joue plus sur la snare que sur les kicks », « tu entends le kick, boum, après tu entends les
snares », une prod qui respire. Noms choisis par l'utilisateur (pas de nom de producteur).

| Source | Ce qui est lu |
| --- | --- |
| « 2055 » (Sleepy Hallow, Great John), instrumentale mesurée sur l'audio | **161 BPM** ; caisse claire 8 puis 28 (écarts de 1,86 et 1,12 s) ; charleston sur les noires (0,37 s) ; le grave revient toutes les 2,98 s (deux mesures) |
| « Everything Lit » (Sheff G, Great John), instrumentale mesurée sur l'audio | **140 BPM** ; caisse claire 8 puis 30 (écarts de 2,36 et 1,07 s) ; charleston toutes les six doubles croches (0,64 s) ; grave toutes les dix |
| Music Nick, « comment Great John fait ses instrus pour Sleepy Hallow » (21 k) | charleston clairsemée 0, 2, 6, 12, 13, 14 ; kick 0, 2 puis 0, 3 ; une charleston ouverte au début ; guitare en boucle, piano par-dessus |
| Ayy Walker, « pour Sheff G et Sleepy Hallow » (8,4 k, 134 BPM) | « le rebond classique de New York » : kick 0 puis 8, clap 8 puis 12 ; aucune charleston ; la sub copie le kick |
| Jay Cactus, « Sheff G, drill de Brooklyn » (29 k, 144 BPM) | « la seconde snare plus retardée » : 8 puis 14 ; kick 0 puis 10 ou 12 ; cymbale 0 et 8 ; « un ou deux instruments » |

**Ce qui s'est passé.** Première version (`drillmelodique`, 142 à 158 BPM) : « c'est bien ça », mais trop rapide,
« comme la drill standard ». J'ai alors cru à un tempo moitié (une mesure audio avec la voix donnait 3 s entre deux
retours de la phrase) et sorti `drillplanante` à 70-92 BPM : l'utilisateur l'aime, mais doute du tempo. Mesuré
ensuite sur les instrumentales, sans la voix : 140 et 161 BPM, la drill normale. Ce qui fait sonner Great John plus
lent, c'est le vide : une charleston très rare, un kick rare, la caisse claire devant.

**Winners Circle drill** (`winnersdrill`, 138 à 162 BPM, 150 par défaut) : kick au début de la phrase puis un coup
dans la seconde mesure (10 le plus souvent) ; caisse claire 8 puis 14, parfois doublée sur 12 ; charleston 0, 6, 12
avec parfois 4 et 8, presque sans roulement ; cymbale au début de la phrase ; 808 longue (jusqu'à une mesure) sur les
kicks. Certitude : ~85 % (tempo et caisse claire mesurés ; kick et charleston moins sûrs). Sur 300 boucles : aucun
défaut ; kick 8, caisse claire 10, charleston 30 (présente dans 267), cymbale 1 (189), 808 8 par boucle de 8
mesures ; aucune mesure identique à la précédente, 26 % identiques à une antérieure.

**R&B drill** (`rnbdrill`, 70 à 92 BPM, 80 par défaut) : le motif de la première version (kick doublé, caisse
claire 8 puis 14, charleston clairsemée avec trois doubles croches avant le temps) à moitié vitesse. Lent et suave,
comme la trap mêlée de R&B de 6LACK ; l'utilisateur pense que la drill peut le faire. Aucune source propre.

Traits mélodiques (pour le futur moteur de mélodie, rien de fait) : guitare ou piano mélancolique en boucle, souvent
un sample accéléré puis baissé, une ligne haute accrocheuse sur des basses qui changent, une résolution en fin de
boucle ; mineur (sol mineur chez Jay Cactus) ; un ou deux instruments, la variation vient des effets (filtre,
arrêt de bande) et des sections. Pour la R&B drill : accords de R&B (septièmes, neuvièmes), voix douce.
