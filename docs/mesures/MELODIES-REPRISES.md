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

## La suite d'accords (la note la plus grave de chaque mesure)

| | Trap | UK drill | Nos accords avant ce réglage |
| --- | --- | --- | --- |
| La suite revient toutes les 1, 2 ou 4 mesures | 76 % (1 : 10, 2 : 25, 4 : 41) | 100 % (1 : 10, 2 : 5, 4 : 12) | 0 % |
| Elle ne revient qu'au bout de 8 mesures | 24 % | 0 % | 100 % |
| Un seul accord sur toute la boucle | 10 % | 37 % | 0 % |
| La basse change à chaque mesure (7 changements sur 7) | 38 % | 37 % | 0 % |

## Ce qu'on en fait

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
