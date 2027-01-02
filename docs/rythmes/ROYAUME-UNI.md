# Famille britannique (PAS FINIE)

Moteur commun, fiches dans `crates/tresi-rhythm/src/world/data/uk.rs`.

| Style | Code | Tempo | Ce qui le distingue |
| --- | --- | --- | --- |
| UK garage (2-step) | `ukgarage-2-…` (recette) | 130 à 138 (132) | le kick saute le 2 et le 4 (1 et « et » du 3), swing 60 %, shaker |
| Grime | `grime-1-…` | 136 à 144 (140) | mi-vitesse, snare sur le 3, kick rare, 808 |
| Dubstep | `dubstep-1-…` | 138 à 142 (140) | mi-vitesse, snare sur le 3, basse tenue qui glisse |
| Drum and bass | `dnb-2-…` (recette) | 165 à 178 (174) | kick sur le 1 et le « et » du 3, snare 2 et 4, notes fantômes |
| Jungle | `jungle-1-…` | 155 à 175 (165) | la snare d'un break découpé, beaucoup de notes fantômes, basse longue |
| UK funky | `ukfunky-1-…` | 126 à 134 (130) | kick à chaque temps, rim et toms syncopés |

## Drum and bass, version 5 : au moteur unique (à écouter)

`dnb-5` : les ingrédients de la version 4, tirés à part comme avant. La 4 reste validée et jouée par défaut.

## UK garage, version 5 : au moteur unique (à écouter)

`ukgarage-5` : les ingrédients de la version 4, tirés à part comme avant. La 4 reste validée et jouée par défaut.

## Sources

- MusicRadar : « How to program a UK garage beat », « How to make dubstep », « Drum and bass beat basics ».
- Attack Magazine, « Beat Dissected: 2-step ».
- Red Bull Music Academy, « Grime: a history ».

**Reste à faire** : l'écoute. La jungle demanderait des breaks découpés (Amen) plutôt qu'une grille ; ici une grille
qui l'imite.

## Les positions des producteurs (2026-12-26)

- Reason Studios, « How to make UK garage » : kick 0 et 10 (plus un coup doux en 2e mesure), clap 4 et 12, snares
  douces 7 et 9, ouverte 2, 6, 10, 14, fermée 3, 7, 11, 15, percussions 1, 9, 13, **swing 58 %**.
  <https://www.reasonstudios.com/news/post/how-to-make-uk-garage>
- Native Instruments, « UK garage music » : kick 1 et « et » du 3, snare 2 et 4, ouvertes entre les temps.
- MusicRadar : kick 0 et 10, rim 2 et 4, swing de 50 à 60 %.

Le UK garage suit Reason : clap sur le 2 et le 4, ouvertes et fermées séparées, snares douces, swing 58 % (avant : 60).

## Version 3 du UK garage et de la drum and bass (bêta, 2027-01-02)

Sons revus (`INSTRUMENTS.md`) : les percussions vagues sont retirées, et les notes fantômes de la drum and bass passent du rim
à la caisse claire.

`ukgarage-3` et `dnb-3` : les recettes de la version 2 avec une forme (`FORME.md`). Revérifié coup par coup : tempos,
caisse claire 4 et 12, charleston, fantômes de la drum and bass sur 7 et 9. Le kick du garage est souvent brouillé par la
basse : il repose surtout sur le tuto. Non vérifié : la basse.

## UK garage 2-step : la recette `ukgarage-2-…` (bêta, 2027-01-02)

Mesuré dans le son le 2027-01-02 : 40 secondes par morceau à partir de la 60e, six bandes de fréquences, repliées
sur une grille de 32 pas (un pas = une double croche). Les petits sons se lisent mal dans un morceau complet : ce qui
n'est confirmé par aucune grille de tuto est dit « non vérifié ».

| Morceau | Tempo mesuré |
| --- | --- |
| Artful Dodger « Re-Rewind » `M0wv_cQv8As` | 130 |
| Sweet Female Attitude « Flowers » `iR2tIyj8_y8` | 132 |
| MJ Cole « Sincere » `02KRAshCG0w` | 133 |
| Craig David « Fill Me In » `E75XqsG9dAs` | 132 |
| Wookie « Battle » `fonXU_H46pk` | 135 |
| Shanks & Bigfoot « Sweet Like Chocolate » `OQCQnARnKbc` | 131 |
| MJ Cole « Sincere », autre version `DXCtYUtjDYU` | 130 |

Tuto lu dans l'image (`S2tZsjo4GxE`, grilles complètes) : kick 0, 3, 10 ou 0, 10 ; caisse 4 et 12 ; ouverte 2, 6, 10,
14 ; fermée 0, 1, 4, 5, 8, 9, 12, 13 ; rim 7 et 9.

**Vérifié** : tempo (132 par défaut), kick sans les temps 2 et 4, caisse, charlestons, rim. **Non vérifié** : la force
exacte du swing, la basse, le shaker.

## Drum and bass : la recette `dnb-2-…` (bêta, 2027-01-02)

| Morceau | Tempo mesuré |
| --- | --- |
| Pendulum « Tarantula » `zVch_PK7SOY` | 174 |
| Roni Size « Brown Paper Bag » `cwI0gbGEyuI` | 170 |
| High Contrast « If We Ever » `Pz1W1OLkw14` | 173 |
| Chase & Status « Baddadan » `rkjNL4dX-U4` | 175 |
| Netsky « Memory Lane » `cG7cRDcPY3k` | 175 |
| Origin Unknown « Valley of the Shadows » `a5meT63flnM` | 160 |

Tuto des motifs lu dans l'image (`zXGz-M1Fo3g`) : kick 0 et 10 ou 0, 6, 10 ; caisse claire 4 et 12.

**Vérifié** : tempo (174), kick, caisse, charleston en croches. **Non vérifié** : les places des notes fantômes, la
basse.

| Élément | UK garage | Drum and bass |
| --- | --- | --- |
| Tempo | 10 / 10 | 10 / 10 |
| Kick | 19 / 20 | 19 / 20 |
| Clap, caisse | 15 / 15 | 15 / 15 |
| Charleston | 14 / 15 | 13 / 15 |
| Petits sons | 12 / 15 | 12 / 15 |
| Basse | 12 / 15 | 12 / 15 |
| Variété | 10 / 10 | 10 / 10 |
| **Total** | **92** | **91** |

## Version 4 du UK garage et de la drum and bass (validée le 2027-01-02)

`ukgarage-4` retrouve des congas (le « et » du 4, qui ramène au 1) ; `dnb-4` retrouve un rim rare et un shaker à peine audible
entre les coups de la charleston (`INSTRUMENTS.md`).
