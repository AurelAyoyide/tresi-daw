# Famille house et techno (PAS FINIE)

Le kick à chaque temps, le clap sur le 2 et le 4, la charleston ouverte entre les temps (une règle que la house
contredit : les règles d'oreille de la trap veulent une ouverte rare ; ici elle joue à chaque entre-temps, c'est le
genre). Moteur commun, fiches dans `crates/tresi-rhythm/src/world/data/house.rs`.

| Style | Code | Tempo | Ce qui le distingue |
| --- | --- | --- | --- |
| House | `house-2-…` (recette) | 118 à 130 (121) | kick à chaque temps, clap 2 et 4, ouverte entre les temps, fermée en doubles croches, basse entre les kicks |
| Deep house | `deephouse-1-…` | 115 à 125 (121) | plus doux, swing 57 %, shaker |
| Afro house | `afrohouse-2-…` (recette) | 118 à 126 (120) | shaker, congas et toms par-dessus le kick à chaque temps |
| Tech house | `techhouse-2-…` (recette) | 122 à 130 (125) | rim syncopé, basse courte qui roule |
| Techno | `techno-1-…` | 125 à 140 (132) | pas de basse, clap une boucle sur deux de moins, rim et toms qui changent |
| Disco | `disco-1-…` | 110 à 126 (118) | snare sur le 2 et le 4, basse en octaves sur chaque croche |

## Afro house, versions 4 et 5 : au moteur unique (à écouter)

`afrohouse-4` et `afrohouse-5` (avec les glissés de basse) : les ingrédients de la version 3, tirés à part comme avant. La 3 reste
validée et jouée par défaut.

## Tech house, version 5 : au moteur unique (à écouter)

`techhouse-5` : les ingrédients de la version 4, tirés à part comme avant. La 4 reste validée et jouée par défaut.

## House, versions 5 et 6 : au moteur unique (à écouter)

`house-5` et `house-6` (avec les glissés de basse) : les ingrédients de la version 4, tirés à part comme avant. La 4 reste validée et
jouée par défaut.

## Sources

- MusicRadar, « How to program a house beat » et « How to program a techno beat ».
- Attack Magazine, série « Beat Dissected » (house, tech house, techno).
- Roland, la 909 : kick à chaque temps, ouverte entre les temps, clap sur le 2 et le 4.

**Reste à faire** : l'écoute ; aucun kit house en local.

## Les trois recettes du 2027-01-02 (bêta)

Mesuré dans le son le 2027-01-02 : 40 secondes par morceau à partir de la 60e, six bandes de fréquences, repliées
sur une grille de 32 pas (un pas = une double croche). Les petits sons se lisent mal dans un morceau complet : ce qui
n'est confirmé par aucune grille de tuto est dit « non vérifié ».

## Version 3 des trois recettes (2027-01-02 ; `afrohouse-3` validée à l'écoute)

Sons revus (`INSTRUMENTS.md`) : les percussions vagues de la house et de la tech house sont retirées, faute de source.

`house-3`, `afrohouse-3` et `techhouse-3` : les recettes de la version 2 avec une forme (`FORME.md`). Revérifié coup par
coup sur les 20 mesures de morceaux, en cherchant le tempo de 62 à 180 BPM : les tempos tiennent, le kick est sur les
quatre temps, le clap sur le 4 et le 12, la charleston sur 2, 6, 10, 14. Non vérifié : la basse.

## House : la recette `house-2-…` (bêta, 2027-01-02)

| Morceau | Tempo mesuré |
| --- | --- |
| Robin S « Show Me Love » `7HP9Z_3exGE` | 120 |
| Marshall Jefferson « Move Your Body » `QAR8cq5Bl94` | 123 |
| Inner City « Good Life » `KJxJxr9RlKM` | 121 |
| Crystal Waters « Gypsy Woman » `_KztNIg4cvE` | 120 |
| CeCe Peniston « Finally » `PnvzR1hQGs0` | 124 |
| MK « 17 » `OaFavPu3o0c` | 122 |
| CamelPhat « Cola » `qke-jOUqSXU` | 122 |

Projet FL Studio lu dans l'image (`ow50UeQotVg`) : kick 0, 4, 8, 12 ; charleston 2, 6, 10, 14 ; caisse claire 4 et
12, fantômes sur 15 et 1. **Vérifié** : tempo (121 par défaut), kick, clap, ouverte. **Non vérifié** : les
percussions, le shaker, le détail des lignes de basse.

## Afro house : la recette `afrohouse-2-…` (bêta, 2027-01-02)

| Morceau | Tempo mesuré |
| --- | --- |
| Adam Port « Move » `95dB-ObZ7Ho` | 120 |
| Black Coffee « Drive » `32HANv-bdJs` | 118 |
| Zerb « Mwaki » `pc0crl_oETA` | 120 |
| Caiiro « The Akan » `7iRMb01JDi8` | 120 |
| MoBlack « Yamore » `fjX258XsDFM` | 120 |
| Master KG « Jerusalema » `fCZVL_8D048` | 124 |
| Sun-EL Musician `VTKcoUPjBoU` | 120 |

Tuto FL Studio « Hugel style » lu dans l'image (`_9Q_i4Dyj5s`, 120 BPM) : peaux sur 0, 3, 6, 10, 12 ; claps sur 3,
7, 10, 14 ; rim sur 3, 6, 10 ; toms sur 2 et 11. Les congas et rims de la recette tombent sur ces places.
**Vérifié** : tempo, kick sur les quatre temps, clap 4 et 12, shaker en doubles croches, places des percussions.
**Non vérifié** : leurs forces, la basse note par note.

## Tech house : la recette `techhouse-2-…` (bêta, 2027-01-02)

| Morceau | Tempo mesuré |
| --- | --- |
| Fisher « Losing It » `o3WdLtpWM_c` | 125 |
| Chris Lake « Turn Off The Lights » `E_wxPpRSgho` | 125 |
| Chris Lake, autre envoi du même titre `ahSdkFlepJg` | 125 |
| Mau P « Drugs From Amsterdam » `lOtl4W_ZCu4` | 125 |
| Dom Dolla « Take It » `bjLd95gBano` | 123 |
| Dom Dolla, autre envoi `NcS9OkHyB0w` | 123 |

Quatre morceaux différents. Tuto FL Studio lu dans l'image (`zIz2QblOmQU`) : kick sur chaque temps, ouverte 2, 6, 10,
14, clap 4 et 12 avec une levée sur 15, motif en doubles croches, roulement de caisse en fin de deux mesures.
**Vérifié** : tempo, kick, clap, ouverte, doubles croches. **Non vérifié** : les places du rim (entendues dans les
morceaux, sans grille), les percussions, la basse note par note.

| Élément | House | Afro house | Tech house |
| --- | --- | --- | --- |
| Tempo | 10 / 10 | 10 / 10 | 10 / 10 |
| Kick | 20 / 20 | 20 / 20 | 20 / 20 |
| Clap, caisse | 15 / 15 | 14 / 15 | 15 / 15 |
| Charleston | 14 / 15 | 13 / 15 | 14 / 15 |
| Petits sons | 12 / 15 | 14 / 15 | 12 / 15 |
| Basse | 13 / 15 | 12 / 15 | 12 / 15 |
| Variété | 9 / 10 | 10 / 10 | 9 / 10 |
| **Total** | **93** | **93** | **92** |

## Version 4 de la house et de la tech house (validée le 2027-01-02)

`house-4` et `techhouse-4` : les versions 3 avec des congas douces, sur les pas que le kick et le clap laissent libres
(`INSTRUMENTS.md`). La « percussion » sans nom des versions 2 devient ainsi un instrument précis.
