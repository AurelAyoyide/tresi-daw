# Rythmique : le moteur de UK drill (version 2)

> Document de conception repris du projet web Tresi le 2026-12-23. Les chemins `src/…` et `tests/…` y désignent
> l'ancien moteur JavaScript de ce projet, qui sert de référence ; ici, le style vit dans
> `crates/tresi-rhythm/src/styles/drill/`.

Date : 20 décembre 2026. Page `rythme.html` (onglet Rythmique), moteur `src/rhythm/drill-rhythm.js`,
export `src/rhythm/rhythm-midi.js`, lecture `src/rhythm/rhythm-audio.js`, test `tests/rhythm/drill-rhythm.test.mjs`.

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

## Ce qui n'est pas vérifié

- **L'écoute** : faite. La drill 2 est validée à l'écoute par l'utilisateur sur beaucoup de boucles (confirmé le 2026-12-23).
- Les mélodies du kit n'ont pas servi : environ 1 mélodie sur 4 y est rapide (des cloches ou des arpèges en croches), et Tresi ne sait pas encore faire ce genre de drill. On ne le fera que si on peut le vérifier avec les chiffres du kit, sans dépendre de l'oreille.
- La note de la 808 est cherchée par autocorrélation. Pour le son KINO, elle trouve Fa#1, et une analyse de fréquences le confirme. Pour le son KARMA, la fondamentale est très faible : la page dit Do1, mais le son le plus fort est un Sol2. Sur cette page, sans mélodie, ça ne s'entend pas.
- Les autres styles (rap, boom bap, afro…) ne sont pas commencés : il n'y a pas de MIDI de référence pour eux.
