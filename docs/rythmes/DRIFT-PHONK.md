# Le drift phonk (version 4) et le drift funk (version 1), VALIDÉS le 2027-01-02

Repris le 2027-01-02 : la version 3 avait « des airs de West Coast ». Deux styles, deux recettes (`RECETTES.md`) :

| Style | Code | Tempo | Le squelette |
| --- | --- | --- | --- |
| Drift phonk (Kordhell, SHADXWBXRN, MC ORSEN) | `driftphonk-4-…` (`data/drift4.rs`) | 105 à 140 (124) | kick sur les quatre temps, clap sur 2 et 4, charleston ouverte entre les temps, cloche partout, 808 sur le kick |
| Drift funk (Eternxlkz, S3BZS, NUEKI) | `driftfunk-1-…` (`data/driftfunk.rs`) | 120 à 140 (130) | kick sur les quatre temps, clap et basse en clave 0, 3, 6, 10 (12), frappe saturée sur le 1 et le 14 d'une mesure sur deux |

Le drift funk est un proche cousin du phonk brésilien (`brphonk`) : même tempo, même clave. Il s'en distingue par la
frappe saturée, le clap en clave et la cloche du drift.

## Drift funk, version 2 : au moteur unique (à écouter)

`driftfunk-2` : les ingrédients de la version 1. Une différence : le clap et la frappe saturée se tirent à part, alors qu'ils allaient
par paires. La 1 reste validée et jouée par défaut.

## Drift phonk, version 7 : au moteur unique (à écouter)

`driftphonk-7` : les ingrédients de la version 6. Deux différences : la 808 à contretemps tient plus longtemps, jusqu'au coup suivant ; la charleston fermée et l'ouverte se tirent à part ; l'ouverte fait
taire la fermée quand elles tombent ensemble. La 6 reste validée et jouée par défaut.

## Ce qui était faux avant

- **Le kick.** Les versions 2 et 3 le faisaient rebondir (0, 6, 14 ou 8). Avec une bande sous 85 Hz séparée, il tombe
  sur les quatre temps. C'est ce qui donnait l'air de West Coast.
- **La cloche en triolets.** Il n'y en a pas : 0 triolet dans 139 MIDI de cloche du kit `raw-phonk`. Les deux tempos à
  4/3 l'un de l'autre (120 / 160, 115 / 153) viennent des découpes en 3 doubles croches.
- **Le tempo.** 118 par défaut, trop lent : les MIDI du kit sont centrés sur 125.

## Drift phonk : les sources

Son enregistré sur 16 secondes, six bandes (sous 85 Hz, 180, 700, 2 200, 4 500, au-dessus de 8 500), replié sur deux
mesures. Netteté : 1 = flou, plus de 2 = net.

| Morceau | Tempo (netteté) | Kick sur 0, 4, 8, 12 | Clap 4, 12 | Charleston 2, 6, 10, 14 |
| --- | --- | --- | --- | --- |
| Kordhell « Murder in My Mind » `w-sQRS-Lc9k` | 120,01 (2,3) | oui | oui | oui |
| Kordhell « Live Another Day » `7pmUQJ5KAlU` | 115,00 (3,1) | oui | oui | oui |
| Kordhell « Murder Plot » `_c2NS5Om998` | 140,02 (2,2) | oui, + 10 | oui | oui |
| Kordhell « Land of Fire » `yahUpxNPK98` | 149,99 (2,2) | oui | oui | oui |
| Kordhell « Killers from the Northside » `DK6IRG4CAbw` | 96,03 (2,0) | oui | oui | doubles croches |
| Kordhell « Scopin » `VXaq77GiyEo` | 98,00 (3,2) | oui | oui | oui |
| Interworld « Rapture » `i5zR6toPVQ8` | 104,95 (3,5) | oui | oui | oui |
| SHADXWBXRN, ARCHEZ, KXNVRA « Prince of Darkness » `59fzO8BIwDg` | 124,01 (1,8) | oui | oui | oui |
| SHADXWBXRN « Knight » `ns9hFcH-glQ` | 118,00 (2,7) | oui, + 14 | oui | oui |
| MC ORSEN « Incoming » `kCWw3qLEEps` | 125,02 (4,1) | oui | oui | oui |
| Hensonn « Sahara » `pIZ0QRWK0zg` | 115,01 (2,7) | oui | brouillé | doubles croches |
| ONIMXRU, SMITHMANE « Shadow » `jqbSVBS1x0w` | 119,99 (3,8) | oui | oui | oui |
| ONIMXRU, STRAWANGLE « Psycho Cruise » `qx9SnL2FUz4` | 120,01 (3,0) | oui | oui | oui |

Lus à l'image dans des projets FL Studio refaits :
- « Murder in My Mind » `7FGyspQGQWQ` (40 k) : 120 BPM, kick 16 noires sur 4 mesures, caisse claire sur 2 et 4, 808 en
  noires sur les temps.
- « Dope Track » `OH4zUeZlqNU` (16 k) : kick sur chaque temps, clap sur 2 et 4 (doublé une fois par mesure), charleston
  ouverte sur 2, 6, 10, 14, percussions sur 2 et 5, roulement de clap en fin de phrase.

La cloche : 120 mélodies du kit `raw-phonk` (classées au plus près, à deux coups près) : croches 23 %, 0-6-7-10-12-14
7 %, 0-3-6 puis croches 7 %, 3 + 3 + 2 deux fois 7 %, temps 5 %, clave 3 %, 0-4-7-10-12-14 3 %, tous les 3 pas 3 %,
doubles croches 3 %, autres 40 %. En moyenne 7,2 coups par mesure (le moteur : 7,3) ; la mesure 2 diffère de la 1 dans
plus de deux morceaux sur trois.

Écartés (pas assez nets, ou temps fort incertain) : Interworld « Metamorphosis » (87,5), KUTE « Avoid Me 2 », KXNVRA
« Shift », DVRST « Close Eyes », SHADXWBXRN « Knight II », Kaito Shoma « Scary Garry ».

## Drift funk : les sources

| Morceau | Tempo (netteté) | Ce qu'on lit |
| --- | --- | --- |
| Eternxlkz, Rezcaze « SLAY FUNK » `-_na_qwOhFE` | 130,00 (4,1) | kick sur les temps ; clap 0, 3, 6, 10, 12 |
| Eternxlkz « TOKYO DRIFT FUNK » (instrumentale) `mZPr8DFMveQ` | 130,03 (4,3) | kick sur les temps ; clap 0, 3, 6, 8, 10, 12 |
| Eternxlkz « ENOUGH! » `4W5ir4DOtoE` | 130,03 (3,8) | kick sur les temps ; gros accent sur le 1 |
| Eternxlkz « BRODYAGA FUNK » `szJn6ayPv-4` | 130,09 (3,8) | gros accent sur le 1 ; 0, 3, 6, 10 |
| Eternxlkz « SLAY! » `qlzcHe_gusE` | 130,06 (3,0) | kick sur les temps ; gros accent sur le 1 |
| Eternxlkz « FORCE! » `VBbs2LaNjQQ` | 130,00 (2,4) | kick sur les temps ; croches |
| S3BZS « MONTAGEM - PR FUNK » `sOmLdai2ohw` | 130,03 (2,8) | kick sur les temps ; clap 0, 3, 6, 8, 10, 12, 14 |
| NUEKI, TOLCHONOV « LIE DOWN! » `z36z4uOfLbw` | 127,99 (2,5) | kick surtout sur le 1 ; clap 0, 3, 6, 10, 12 |

Lus à l'image :
- remake de « Brodyaga Funk » `V-ZOFIUN5qQ` (14 k) : kick sur chaque temps, trois basses sur 0, 3, 6, 10 (une note par
  mesure), une frappe sur le 1 de chaque mesure et le 14 de la deuxième ;
- « How to make phonk like Eternxlkz » `Wq2bsP64NxI` (87 k) : kick sur chaque temps, frappe saturée sur le 1 et le 14
  d'une mesure sur deux, deux coups sur 8 et 12, basse 0-10 ; aucune charleston ;
- « Brazilian phonk like Eternxlkz » `iFFp-tO6M9Y` (19 k) : pareil, basse 0, 10 puis 0, 2, 3, 14.

Cloche : les quatre MIDI de funk du kit jouent tous 0, 3, 6, 10, 12.

## Ma note technique, élément par élément

| Élément | Drift phonk | Drift funk |
| --- | --- | --- |
| Tempo | 10 / 10 | 10 / 10 |
| Kick | 20 / 20 | 19 / 20 |
| Clap (et frappe saturée) | 15 / 15 | 13 / 15 |
| Charleston | 13 / 15 | 12 / 15 |
| Cloche | 18 / 20 | 17 / 20 |
| 808, basse | 10 / 15 | 14 / 15 |
| Petits sons | 2 / 5 | 3 / 5 |
| **Total** | **88 / 100** | **88 / 100** |

Vérifié : 1 000 boucles de chaque, aucun défaut du contrôleur, 996 et 958 batteries différentes.

L'utilisateur a validé les deux styles le 2027-01-02, sans remarque sur une boucle précise.

Pas vérifié : le rythme de la 808 du drift phonk (un seul projet lu, plus les courbes du
grave) ; les petits sons (un projet) ; les mélodies de cloche, seules leurs places sont jouées ; les sons saturés, qui
font une grande part du genre et ne sont pas dans le moteur. La charleston ouverte joue sur chaque contretemps : c'est
la règle de ce genre, contraire à la règle « ouverte rare » des genres trap.

## Version 5 (bêta, 2027-01-02)

`driftphonk-5` : la recette de la version 4, sans rien changer à ses ingrédients, avec une forme (`FORME.md`).

`driftphonk-6`, validée à l'écoute le 2027-01-02, est la même, avec une caisse claire qui reste dans trois boucles sur dix, comme dans la version validée
(`INSTRUMENTS.md`).
