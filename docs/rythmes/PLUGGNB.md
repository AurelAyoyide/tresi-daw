# Le pluggnb (validé le 2026-12-31)

Fiche de la version 2 (2026-12-31), dans `crates/tresi-rhythm/src/world/data/pluggnb2.rs`. La version 1
(`trapvar.rs`, guides écrits, aucune grille) reste pour les anciens codes. Références : l'utilisateur n'en
connaissait pas, je les ai choisies (le son de Summrs et Autumn!, produit par goyxrd).

## Pluggnb, version 5 : au moteur unique (à écouter)

`pluggnb-5` : les ingrédients de la version 4, tirés à part comme avant. Le rim, lu dans un tuto, sort de la piste `perc` et prend son
nom. La 4 reste validée et jouée par défaut.

## Ce que les sources disent ensemble

- Un clap (ou snap) sur le 3 de chaque mesure.
- Pas de kick à part dans les grilles lues : la 808, longue, fait le rythme du grave (le moteur la double d'un kick,
  comme pour le jerk).
- Caisse claire et percussions en petites figures, surtout en fin et début de mesure.
- Charleston en croches trouées, ou en rafales de doubles.
- Tempo : 127 à 145 BPM, surtout 140 (deux projets, et trois instrumentales sur quatre mesurées à 139,98 à 140,06 ;
  la quatrième, ambiguë, donne 133).

## Les modèles

| Modèle | Source (tuto, grille lue dans les pixels) | Grave (808) | Charleston | Autres |
| --- | --- | --- | --- | --- |
| 1 | yngkane `TchdStkuQ-U` (140) | 0, 6 / 4 | croches trouées, roulements | caisse claire 14, 15 / 0, 2 ; percussion rare |
| 2 | `dg4pX7DXriA` (127) | 0, 12 / 6, 10 | rafales de doubles | percussions serrées, caisse claire en fin de phrase |
| 3 | silo, vvsmalibu `P9WebwabzEY` (145), mesures 1-2 | 0 / 4, 10 | croches trouées | caisse claire fantôme 10, 12 / 2, 6 |
| 4 | le même, mesures 3-4 | 0, 12 / 6, 10 | croches trouées | idem |
| 5 | `adXk-7UdVOs` (140), mesures 1-2 | 0, 12 / 4, 14 | croches | rim 2, 10 / 14 |
| 6 | le même, mesures 3-4 | 0, 8 / 4, 10 | croches | rim 2, 10 / 6 |

## Limites

- Chaque modèle garde deux mesures d'un projet qui en a quatre ou huit ; des coups des autres mesures sont facultatifs.
- Le clap du tuto `adXk-7UdVOs` n'a pas pu être lu : il est posé sur le 3, comme dans les trois autres.
- La piste 808 du projet silo est reconnue à ses notes graves (nom de l'échantillon : « cold sweats »), pas confirmée.
- Les notes de la 808 (les accords) ne sont pas reprises : le moteur garde les siennes.
- Aucune vraie chanson n'a été lue en grille : les instrumentales n'ont servi qu'au tempo.

**Validé** à l'écoute par l'utilisateur le 2026-12-31 (boucle préférée : la 01, grille silo et vvsmalibu). Reste hors
batterie : arrangement et sons.

## Version 4 (validée le 2027-01-02)

`pluggnb-4` : les ingrédients des six modèles lus, avec une forme (`FORME.md`). Aucun son nouveau. La version 3 reste validée.
