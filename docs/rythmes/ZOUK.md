# Famille zouk et kompa (PAS FINIE)

Lente et roulée : la cloche ou le rim tiennent le motif, le kick sur le 1 et le 3. Moteur commun, fiches dans
`crates/tresi-rhythm/src/world/data/zouk.rs`.

| Style | Code | Tempo | Ce qui le distingue |
| --- | --- | --- | --- |
| Kompa | `kompa-4-…` (recette avec une forme) | 76 à 120 (84) | kick sur chaque temps, rim en 3 + 3 + 2, tom grave 6 et 14, congas qui répondent |
| Zouk | `zouk-1-…` | 86 à 108 (96) | rim en tresillo, snare sur le 4, basse 1, « a » du 2, 3 |
| Kizomba, ghetto zouk | `kizomba-1-…` | 80 à 98 (88) | kick 0, 6, 8 ; rim en 3 + 3 + 2 ; 808 |
| Kadans | `kadans-1-…` | 108 à 126 (116) | cloche, snare 2 et 4, plus rapide |

## Kompa, version 5 : au moteur unique (à écouter)

`kompa-5` : les ingrédients de la version 4, tirés à part comme avant. La 4 reste validée et jouée par défaut.

## Sources

- SongBPM (« Magie Nan Caille » de 100 % Konpa : 115 BPM), Shazam (« Kompa Dance » : 109), Melodigging, « Compas ».
- Wikipedia : « Compas », « Zouk », « Kizomba ».
- En local : `kompa_Loop_Perc_01.wav` et les sons de kompa (cloche, conga, tom, shaker) du pack Mandragonbeat.

**Reste à faire** : l'écoute.

## Mesure de la boucle locale (2026-12-26)

`kompa_Loop_Perc_01.wav` (pack Mandragonbeat, 3 min 15) : tempo trouvé par un peigne fin sur l'enveloppe des attaques,
**113 BPM** ; les percussions jouent des croches, jamais de doubles croches, plus appuyées sur la première moitié de
la mesure (61 à 86 % des mesures) que sur la seconde (14 à 43 %). La cloche du kompa passe des noires aux croches
(entre-temps à 60 %).

## Les positions trouvées (2026-12-26)

- Kompa : une notation de forum de percussionnistes (mycongaplace, 2006) : cloche sur 0, 3, 4, 8, 10, 12, charleston
  fermée sur 0, 2, 3, 5, 8, 10, 11, 13 et ouverte sur 6 et 14, slaps de conga sur 4 et 8, tom grave étouffé sur le 4.
  Une seule source : à confirmer à l'oreille. <https://www.mycongaplace.com/forum/eng/viewtopic.php?p=20765>
- Zouk : Wikipedia, « Tresillo » : le rim joue un 3 + 3 + 2 presque constant (déjà dans la fiche), la charleston le
  cinquillo (0, 2, 3, 5, 6 par demi-mesure, conversion de la notation de l'article). La charleston du zouk le prend.
- Kizomba, ghetto zouk : les sources se contredisent (snare sur le 3, ou sur le 2 et le 4) : rien ne change.

## Le kompa relevé dans un tuto YouTube (2026-12-26)

**Samy Beatz, « How to Make Smooth Konpa Beats from Scratch »** (46 k vues), grille du channel rack lue image par
image : deux kicks à chaque temps (« fill each 4 steps ») ; « Kale » sur 0, 2, 3, 5, 6, 8, 10, 11, 13, 14 (le
cinquillo, deux fois par mesure) ; snare « Nou Mele » sur 0, 6, 11, 14 puis 3, 6, 11, 14 ; « Zouk Tom » sur 6 et 14.
<https://www.youtube.com/watch?v=WxkheWeeNmY>

Le cinquillo recoupe la notation de mycongaplace (fermée sur 0, 2, 3, 5, 8, 10, 11, 13 ; ouverte sur 6 et 14). Le
kompa prend ce kick à chaque temps, cette snare et ce tom ; la cloche reste celle de mycongaplace.

## Le zouk relevé dans un tuto YouTube (2026-12-26)

**Guto Keys, « [TUTO] Comment faire une bonne base instru zouk kompa sur FL STUDIO »** (31 k vues), projet à **85
BPM**, grille lue image par image : cross-stick sur 0, 3, 6, 8, 11, 14 (la cellule 3 + 3 + 2, deux fois par mesure,
comme la fiche) ; cloche « Kloch » sur 0, 3, 8, 11 et une autre sur le 14 ; tambours grave sur 1, 13, 14, 15 et aigu
sur 5, 6 ; slap de conga sur 9 et 12 puis 8 et 11 ; kick à chaque temps. <https://www.youtube.com/watch?v=Ecp5skIIGQE>

Le zouk prend le kick à chaque temps (le 4 un peu moins sûr) et cette cloche ; plage de tempo élargie à 82.

## La kizomba relevée dans un tuto YouTube (2026-12-26)

**Guto Keys, « Comment faire une bonne base instru kizomba sur FL Studio »** (4,9 k vues), projet à **92 BPM**,
channel rack lu sur l'image à 7 min (32 pas, deux mesures) :

| Piste | Mesure 1 | Mesure 2 |
| --- | --- | --- |
| kick | 0, 4, 8, 12, 14 | 0, 4, 8, 11, 14 |
| rim | 3, 6, 11, 14 | 3, 6, 11, 14 |
| tom | 6, 14 | 6, 14 |
| charleston fermée | 0, 3, 6, 8, 11, 14 | 0, 3, 6, 8, 11, 14 |
| charleston ouverte | 11 | — |
| congas | 1, 8, 9, 11 | 1, 8, 9, 11, 15 |
| percussion | 2, 10 | 2, 10 |

<https://www.youtube.com/watch?v=nJjzC5R6UWw>

La fiche suit ce tableau. L'ancienne (kick 0, 6, 8 sans source) rejoignait déjà le rim 3, 6, 11, 14. Il n'y a plus de
snare sur 4 et 12 : le tuto n'en met pas. Tempo par défaut 90.

**Second tuto, Malcom Beatz, « How to Create a Rhythm for Kizomba (Drums) »** (4,4 k vues), lu sur l'image à 4 min
10 : kick à chaque temps ; charleston sur 0, 3, 6, 8, 11, 14 ; second kick sur 6 et 14 ; rimshot sur 0, 3, 8, 11 ;
conga sur 3 et 11. <https://www.youtube.com/watch?v=HJKy9BuiGxc>

Les deux tutos s'accordent sur le kick, la charleston et la frappe grave sur 6 et 14. Le rim diffère : 3, 6, 11, 14
chez Guto Keys, 0, 3, 8, 11 chez Malcom Beatz. La fiche garde le premier.

## Kompa : la recette `kompa-3-…` (bêta, 2027-01-02)

`kompa-2` a été refusée à l'écoute : trop rapide, pas reconnue, et « c'est la même pattern qu'on entend et qu'on
réentend ». L'utilisateur avait raison sur les deux points.

**Le tempo.** La mesure de `kompa-2` cherchait entre 95 et 130 BPM : elle trouvait 112, qui est 84 × 4/3. Refaite de
70 à 135 BPM :

| Morceau | Tempo |
| --- | --- |
| T-Vice « Che Devan », Klass « Map Marye » et « Pale Pou Tèt Ou » | 84 |
| Instrumentales `XEXuAaGk5Tc` et `3z3W-bfAYEs` | 84 et 82 |
| Joé Dwèt Filé « Fem Voyé », « Rihanna », « 4 Kampé » | 82, 88, 92 |
| Harmonik « Incroyable » | 82 |
| Enposib « Overdose », « Defo » ; Rutshelle Guillaume et Kaï « Tolere w » | 87, 88, 88 |
| Nu Look « What about Tmrw » ; T-Vice « An Nou Kite » | 90, 93 |
| Carimi « Ayiti » ; Zafem « Savalou » | 96, 100 |
| Batteries seules `1LeXaHrZXxk`, `vCBP2D4Rb34`, `8kZcFx1lKOM` | 82, 80, 90 (annoncés dans leur titre) |
| Tutos Samy Beatz, `-xdOMP6yZUs`, Guto Keys, `WFkFo--5-2E` | 82, 80, 85, 90 (affichés dans FL Studio) |

Pour « Defo », « Incroyable » et « What about Tmrw » la mesure seule hésite avec les 4/3 (117, 109, 120). Tabou Combo
et Nu Look « My Feelings » restent trop flous pour conclure.

**La batterie**, lue mesure par mesure sur les trois batteries seules et dans le tuto « How To Make KONPA Drums from
Scratch » (`WFkFo--5-2E`, 64 pas) :

- kick 0, 4, 8, 12 ; tom 6 et 14 ;
- « kale » appuyé sur 0, 3, 6, 8, 11, 14 et doux sur 2, 5, 10, 13 ; ouvert une fois toutes les deux mesures, sur le 14 ;
- cloche 0, 3, 4, 8, 10, 12, comme la notation de mycongaplace ;
- conga grave 0, 1, 15, puis une descente de 9 à 15 une mesure sur deux. La batterie seule à 90 BPM fait la même chose ;
- une phrase de huit mesures, avec une coupe ou un remplissage au bout (la charleston de « 4 Kampé » se coupe aux
  mesures 8, 10 et 12).

**La basse.** Le kompa a une basse (guitare basse, ou grave de synthé), pas une 808 de trap : notes courtes, sans glissé.
Guto Keys (`-xdOMP6yZUs`, 80 BPM, rack complet) joue 0, 6, 10, 14, avec le 13 en plus une mesure sur deux. Samy Beatz joue
un grave rare : 0, puis 14. Dans les morceaux mesurés le grave s'entend aussi sur le 6 et le 14, mais le tom y tombe en même
temps. La première ligne de `kompa-3` (0, 6, 8…) a été remplacée.

**Vérifié** : tempo, kick, rim, tom, « kale », cloche, congas, basse (deux tutos). **Retiré** : le shaker, absent des quatre tutos.

| Élément | Kompa 3 |
| --- | --- |
| Tempo | 10 / 10 |
| Kick | 19 / 20 |
| Rim, caisse | 14 / 15 |
| Charleston | 13 / 15 |
| Petits sons | 13 / 15 |
| Basse | 12 / 15 |
| Variété | 9 / 10 |
| **Total** | **90** |

Cette note juge la batterie sur le papier : `kompa-2` avait eu la même et elle était fausse. Seule l'écoute tranche.

## Kompa : la recette `kompa-2-…` (refusée à l'écoute le 2027-01-02)

**Ses tempos (112) et sa note sont faux, voir `kompa-3` ci-dessus.** Gardé pour mémoire.

Mesuré dans le son le 2027-01-02 : 40 secondes par morceau à partir de la 60e, six bandes de fréquences, repliées
sur une grille de 32 pas (un pas = une double croche). Les petits sons se lisent mal dans un morceau complet : ce qui
n'est confirmé par aucune grille de tuto est dit « non vérifié ».

| Morceau | Tempo mesuré |
| --- | --- |
| Carimi « Ayiti (Bang Bang) » `EjhlgdfhfWk` | 96 |
| T-Vice « An Nou Kite » `y6hnhCU9dpg` | 112 |
| T-Vice « Che Devan » `6KJZjQdJ-Is` | 112 |
| Klass « Map Marye » `wrrSzHft6Mo` | 112 |
| Klass « Pale Pou Tèt Ou » `vwiaayYDc5g` | 112 |
| Tabou Combo `LU-7ylzsPC4` | 112 |
| Instrumentale kompa `3z3W-bfAYEs` | 109 |
| Instrumentale afro kompa `XEXuAaGk5Tc` | 112 |
| Nu Look « My Feelings » `-5M1gjmZS18` | 117 |

Deux tutos FL Studio lus dans l'image, qui s'accordent : Samy Beatz (`WxkheWeeNmY`) et un projet kompa moderne
(`-xdOMP6yZUs`) : kick sur chaque temps, rim 0, 3, 6, 8, 11, 14, tom 6 et 14, cloche 0, 3, 10, cinquillo.

**Vérifié** : tempo (112 sur six morceaux sur neuf), kick, rim, tom, cinquillo, cloche (d'après les tutos : dans les
morceaux complets les grilles sont brouillées). **Non vérifié** : la basse, le shaker, les congas.

| Élément | Kompa |
| --- | --- |
| Tempo | 10 / 10 |
| Kick | 19 / 20 |
| Clap, caisse | 14 / 15 |
| Charleston | 13 / 15 |
| Petits sons | 12 / 15 |
| Basse | 10 / 15 |
| Variété | 10 / 10 |
| **Total** | **88, retirée** |

## Kompa, version 4 (validée le 2027-01-02) : le shaker

`kompa-4` est `kompa-3` avec son shaker. La version 3 l'avait retiré parce que les quatre tutos n'en montrent pas ;
l'utilisateur a corrigé : « pour le kompa, il y a le shaker, mais c'est utilisé de manière plus subtile ». Les `tcha-tcha`
(maracas) sont dans le compas direct depuis ses débuts et les kits de kompa ont des shakers (`INSTRUMENTS.md`). Il joue en
fond, plus doux que les notes fantômes du « kale », appuyé sur le 1 et le 3, dans quatre boucles sur cinq.
