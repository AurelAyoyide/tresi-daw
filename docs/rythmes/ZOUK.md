# Famille zouk et kompa (PAS FINIE)

Lente et roulée : la cloche ou le rim tiennent le motif, le kick sur le 1 et le 3. Moteur commun, fiches dans
`crates/tresi-rhythm/src/world/data/zouk.rs`.

| Style | Code | Tempo | Ce qui le distingue |
| --- | --- | --- | --- |
| Kompa | `kompa-1-…` | 105 à 120 (112) | cloche sur les temps, kick 1 et 3, toms et congas, shaker |
| Zouk | `zouk-1-…` | 86 à 108 (96) | rim en tresillo, snare sur le 4, basse 1, « a » du 2, 3 |
| Kizomba, ghetto zouk | `kizomba-1-…` | 80 à 98 (88) | kick 0, 6, 8 ; rim en 3 + 3 + 2 ; 808 |
| Kadans | `kadans-1-…` | 108 à 126 (116) | cloche, snare 2 et 4, plus rapide |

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
