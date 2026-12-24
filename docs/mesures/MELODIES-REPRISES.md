# Mesures : comment une vraie mélodie de boucle se répète

Mesuré le 2026-12-24 sur deux kits gardés hors du dépôt (seuls les chiffres sont ici, jamais les notes) :

- **Trap** : les 100 mélodies de JRHITMAKER (`Documents/Rendu/tresi-sources/jrhitmaker-infrared`), 140 BPM, 8
  mesures, un seul instrument qui joue thème, accords et basse ensemble.
- **UK drill** : les 27 mélodies « MELODY X CHORDS » du kit PRODBYLJS (`melodymind/ref/`, le kit de UK drill du
  moteur 43), 140 BPM, 8 mesures, mélodie et accords ensemble.

Les scripts (Python, `mido`) comparent les mesures note pour note : départ en double croche et hauteur.

## Mesures différentes sur 8

| | Trap | UK drill | Notre mélodie avant ce réglage |
| --- | --- | --- | --- |
| Médiane | 4 | 4 | 6 |
| Les mesures 5 à 8 rejouent les mesures 1 à 4 | 28 % | 62 % | 0 % |
| Le rythme seul se répète chaque mesure ou toutes les deux mesures | 38 % | 52 % | — |

## Les formes, par phrases de deux mesures

Une lettre par phrase de deux mesures ; une même lettre, la même phrase note pour note.

| Forme | Trap | UK drill | Notre mélodie avant ce réglage |
| --- | --- | --- | --- |
| A B C D (toutes différentes) | 40 % | 15 % | 66 % |
| A B A B | 24 % | 41 % | 0 % |
| A A B B | 19 % | 0 % | 0 % |
| A B C B | 6 % | 7 % | 0 % |
| A A A A | 4 % | 19 % | 0 % |
| A B A C | 1 % | 15 % | 21 % |
| autres | 6 % | 4 % | 13 % |

La quatrième phrase :

| | Trap | UK drill | Notre mélodie avant ce réglage |
| --- | --- | --- | --- |
| rejoue une phrase d'avant | 55 % | 67 % | 0 % |
| garde la 1re mesure d'une phrase d'avant et change la 2e | 20 % | 11 % | 18 % |
| ressemble à une phrase d'avant (plus de la moitié des notes) | 20 % | 22 % | 0 % |
| est neuve | 5 % | 0 % | 82 % |

Dans la trap, la forme « A B C D » est donc le plus souvent A B A' B' : la quatrième phrase n'y est presque jamais
neuve.

Ces formes comptent toutes les notes, accords compris : une phrase reprise sur d'autres accords y compte pour neuve.
Elles sont remplacées par celles de la ligne du dessus (ci-dessous), la mélodie qu'on entend.

## La ligne du dessus : formes, rythme, notes (mesuré le 2026-12-24, second passage)

La ligne du dessus est la note la plus haute de chaque attaque. Une lettre par phrase de deux mesures ; une même
lettre, la même phrase note pour note.

| Forme de la ligne du dessus | Trap | UK drill |
| --- | --- | --- |
| A B A B | 26 % | 33 % |
| A A B B | 21 % | 0 % |
| A B C D | 21 % (13 gardent le début d'une phrase d'avant, 8 toutes neuves) | 11 % |
| A A A A | 14 % | 26 % |
| A A B C | 8 % | 4 % |
| A B C B | 6 % | 11 % |
| A B A C | 1 % | 15 % |
| autres | 3 % | 0 % |

La quatrième phrase rejoue une phrase d'avant dans 70 % des boucles (trap et UK drill) ; elle ne garde même pas la
première moitié d'une phrase d'avant dans 12 % et 19 %.

**Le motif tient d'abord au rythme.** Le nombre de rythmes de phrase différents sur les quatre phrases :

| | 1 | 2 | 3 | 4 |
| --- | --- | --- | --- | --- |
| Trap (kit) | 39 % | 43 % | 13 % | 5 % |
| Notre trap avant ce réglage | 6 % | 27 % | 29 % | 38 % |
| UK drill (kit) | 52 % | 30 % | 15 % | 4 % |
| Notre UK drill avant ce réglage | 4 % | 37 % | 46 % | 13 % |

Une phrase aux notes neuves garde le rythme de l'accroche dans 33 % des cas en trap et 38 % en UK drill (le moteur :
12 % et 9 %). Le choix se fait par boucle : toutes ses phrases neuves le gardent dans 29 % des boucles de trap qui en
ont (35 % en UK drill), certaines seulement dans 16 % (20 %), aucune dans 55 % (45 %). Une phrase variée (même
début, fin changée) garde le rythme de sa fin dans 37 % des cas en trap, 33 % en UK drill.

**Les transformations du moteur 47 sont rares.** Une phrase de même rythme dont toutes les notes montent ou descendent
d'un même nombre de degrés (transposée) : 6 mélodies de trap sur 100, 2 de UK drill sur 27. Renversée : 1 mélodie de
UK drill, aucune de trap. La variation courante garde le rythme et change environ un quart des notes, le plus
souvent d'une octave (36 % des notes changées en trap), sinon d'un à cinq demi-tons.

**Les notes contre l'accord.** Environ la moitié des appuis (début et milieu de mesure) ne sont pas des notes de
l'accord sonnant dessous (52 % en trap, 47 % en UK drill) ; 15 % des notes tenues de trap frottent (à un demi-ton
d'une note de l'accord sans en être), 8 % de UK drill. Mesure approchée : l'accord est lu dans les notes qui sonnent
sous la mélodie.

## La suite d'accords (la note la plus grave de chaque mesure)

| | Trap | UK drill | Nos accords avant ce réglage |
| --- | --- | --- | --- |
| La suite revient toutes les 1, 2 ou 4 mesures | 76 % (1 : 10, 2 : 25, 4 : 41) | 100 % (1 : 10, 2 : 5, 4 : 12) | 0 % |
| Elle ne revient qu'au bout de 8 mesures | 24 % | 0 % | 100 % |
| Un seul accord sur toute la boucle | 10 % | 37 % | 0 % |
| La basse change à chaque mesure (7 changements sur 7) | 38 % | 37 % | 0 % |

## La mélodie rapide de UK drill (mesuré le 2026-12-24)

Une mélodie est rapide si sa ligne du dessus joue au moins 4 attaques par mesure (médiane) en notes d'une croche au
plus. 8 des 27 mélodies de PRODBYLJS le sont (le moteur 43 en comptait 6).

| | Kit (8 mélodies) | Notre UK drill (15 rapides sur 48 boucles) |
| --- | --- | --- |
| Part des boucles | 30 % | 31 % |
| Sur la grille des croches | 100 % | 100 % |
| Attaques par mesure (médiane) | 5 (de 4 à 8) | 6 (de 4 à 8) |
| Durée d'une note | une croche | une croche |
| Rythmes de mesure différents | 1 dans 6 mélodies sur 8 | 1 (la dernière mesure respire parfois) |
| Mesures différentes sur 8 (médiane) | 2,5 | 2 |
| Hauteurs par mesure (médiane) | 4 à 5 | 4 |
| Intervalles plus grands que la tierce majeure | 49 % | 51 % |
| Registre (médianes du plus grave et du plus aigu) | 73 et 85 | 78 et 86 |

## Le toucher, les appuis et les ornements (mesuré le 2026-12-24)

Sur la ligne du dessus des mêmes mélodies, comparée à nos boucles (40 par style, mélodie et accords lus ensemble).
Scripts du bloc-notes : `human.py`, `nudge.py`, `late.py`, `appog.py`, `tens.py`.

| | Kit trap | Notre trap | Kit UK drill | Notre UK drill |
| --- | --- | --- | --- | --- |
| Écart type des forces d'une mélodie (médiane) | 8,7 | réglé sur 8,7 | 5,2 | réglé sur 5,2 |
| Force sur les temps contre hors des temps | 78 / 79 | sans appui | 87 / 76 | appui de 11 |
| Mélodies jouées en arrière du temps | 31 % | réglé sur 31 % | 19 % (5) | réglé sur 19 % |
| Dans celles-ci, notes en retard | 35 % | réglé sur 35 % | 29 % | réglé sur 29 % |
| Retard (médiane, plus grand), en millièmes de temps | 42, 115 | tiré de 10 à 115 | 21, 73 | tiré de 10 à 73 |
| Notes en avance | 21 sur 7 283 | aucune | aucune | aucune |
| Phrases rejouées qui gardent leurs forces | 108 sur 111 | toutes | 27 sur 44 | toutes |
| Appoggiatures (note étrangère sur un temps, résolue d'un degré vers le bas) | 1,4 % des notes d'un temps | 1,0 % | 1,9 % | 0 % |
| Passages chromatiques (un demi-ton bref entre deux notes à un ton) | aucun sur 190 paires | aucun | aucun sur 50 | aucun |
| Ornements (une triple croche juste avant une note voisine) | 9 notes sur 4 478 | aucun | aucun | aucun |
| Notes tenues qui sont une 9e, 11e ou 13e de l'accord (aucune ne frotte dans les kits) | 17 % | 16 % | 27 % | 7 %, puis 28 % |

Les appoggiatures, les passages chromatiques et les ornements du moteur 47 ne se mesurent pas dans ces deux genres :
on ne les ajoute pas ici. Les retards ne sont pas un tremblement : ils tiennent à des mélodies entières jouées en
arrière, et toujours en retard.

## Ce qu'on en fait

- **Les reprises transposées** (fait le 2026-12-24) : `crates/tresi-melody/src/lead/replay.rs`, à la part de la
  fiche (`transposed_repeat_percent` : 5 en trap et en UK drill), une reprise sur d'autres accords décalée d'un ou deux
  degrés vers l'accord du moment. Mélodies qui en ont : 7 % en trap (kit 6 %, avant 1 %), 7 % en UK drill (kit 7 %,
  avant aucune). Test : `crates/tresi-melody/tests/transposed.rs`.
- **Les tensions tenues de UK drill** (fait le 2026-12-24) : `crates/tresi-melody/src/lead/tension.rs`, à la part
  de la fiche (`held_tension_percent` : 80 des appuis tenus, qui donnent 28 % des notes tenues). Les réglages du rythme
  gardé de la UK drill sont recalés (25 et 10) pour rester sur le kit. Test : `crates/tresi-melody/tests/tension.rs`.
- **Le toucher** (fait le 2026-12-24) : `Touch` de la fiche, joué par `crates/tresi-melody/src/lead/notes.rs`, tiré
  du contenu de la phrase pour qu'une reprise garde ses forces. Test : `crates/tresi-melody/tests/touch.rs`.
- **La mélodie rapide de UK drill** (fait le 2026-12-24) : `crates/tresi-melody/src/lead/ostinato.rs`, à la part de
  la fiche (`ostinato_percent` : 30, penchée par l'Énergie comme au moteur 43). Sous elle, ni arpège ni
  contre-mélodie ; l'arpège de convention de la fiche UK drill, qui tenait lieu de motif rapide, est retiré. Test :
  `crates/tresi-melody/tests/ostinato.rs`.

- **Le motif tient au rythme** (fait le 2026-12-24) : la fiche dit la part des boucles dont toutes les phrases aux
  notes neuves gardent le rythme de l'accroche, et la part des autres phrases qui le gardent seules
  (`rhythm_loop_percent`, `kept_rhythm_percent` : 29 et 10 en trap, 35 et 15 en UK drill) ; une fin variée le garde
  à la même part (`crates/tresi-melody/src/lead/replay.rs`). Sur 300 sessions : une phrase neuve garde le rythme dans
  32 % des cas en trap, 36 % en UK drill ; 73 % et 76 % des boucles ont un ou deux rythmes (kits : 82 %). Test :
  `crates/tresi-melody/tests/kept_rhythm.rs`.
- **Les formes de la ligne du dessus** (fait le 2026-12-24) : les fiches trap et UK drill tirent les formes du tableau
  ci-dessus (forme nouvelle `Abcd`), et une phrase reprise se rejoue note pour note, même sur d'autres accords, puisque
  ces formes comptent la reprise note pour note (`literal_repeat_percent` : 100 ; les autres styles recalent leurs
  reprises comme avant). Une forme est tirée une fois par mélodie : les huit versions qu'on trie l'ont toutes. Le tri,
  qui veut une mélodie qui monte vers un sommet, écartait les boucles qui reprennent leur phrase (la quatrième rejouée
  dans 55 % des mélodies de trap gardées, 68 % des versions écrites). La quatrième phrase se rejoue maintenant dans
  62 % des boucles de trap et 69 % de UK drill (kits : 70 %). Une reprise sur un autre accord garde ses appuis hors
  de l'accord et ses notes tenues qui frottent, moins que dans les kits : 98 % des appuis sont sur l'accord, 7 % des
  notes tenues de trap frottent et 4 % de UK drill (`crates/tresi-melody/tests/lead.rs`) ; le heurt contre une note
  empruntée de l'accord reste interdit.

- **Les formes de la mélodie** (fait le 2026-12-24) : la fiche trap et la fiche UK drill tirent les formes mesurées
  (`crates/tresi-style/src/records/trap.rs`, `uk_drill.rs`) ; le moteur sait reprendre une phrase telle quelle ou
  avec sa fin changée (`crates/tresi-melody/src/lead/form.rs`). Le test `crates/tresi-melody/tests/repeats.rs`
  vérifie la part de reprises et de fins neuves face au kit.
- **La suite d'accords** (fait le 2026-12-24) : nos accords s'étalaient sur toute la boucle sans jamais revenir
  (un accord par mesure de mélodie, soit deux mesures en mi-vitesse), si bien qu'une phrase reprise tombait sur un
  autre accord et changeait ses notes. La fiche tire maintenant la durée des accords (`ChordPace`) : une mesure de
  batterie (la suite revient toutes les 4 mesures), une mesure de mélodie, ou un seul accord tenu, avec les poids
  mesurés en trap et en UK drill ; les autres styles gardent une mesure de mélodie. Le test
  `chords_turn_as_often_as_in_the_kits` (`crates/tresi-harmony/tests/plan.rs`) vérifie les parts.
- **Résultat sur les boucles d'écoute** (6 par style) : en trap, A B A B 2, A A B B 1, A B A C 1, A B C D 2 ; la
  quatrième phrase rejoue une phrase d'avant dans 3 boucles sur 6, garde sa première mesure dans les 3 autres,
  n'est jamais neuve.
- **La couche d'accords rejoue le tour** (fait le 2026-12-24) : même à la bonne allure, nos accords ne se
  répétaient pas, car chaque venue d'un accord retirait ses notes ajoutées (septième, neuvième, quinte omise) et sa
  place. Un accord qui revient rejoue maintenant les notes de sa première venue (`crates/tresi-melody/src/chords.rs`,
  test `crates/tresi-melody/tests/chord_cycle.rs`). Sur les boucles d'écoute, la couche d'accords se répète toutes
  les 4 mesures dans 4 trap sur 6 (une tient un seul accord, une change toutes les deux mesures) et dans 4 UK drill
  sur 6 (deux tiennent un seul accord, la dernière suit une suite de huit accords).
