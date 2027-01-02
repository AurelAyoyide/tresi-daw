# Styles d'Afrique du Sud (PAS FINIS)

Moteur commun, fiches dans `crates/tresi-rhythm/src/world/data/mzansi.rs` (amapiano 2 : `mzansi2.rs`). La piste `bass808` s'appelle « Log drum »
pour l'amapiano : c'est une basse jouée comme une percussion.

| Style | Code | Tempo | Ce qui le distingue |
| --- | --- | --- | --- |
| Amapiano | `amapiano-2-…` | 108 à 118 (113 ; Kooldrink : 110 à 115) | kick doux à chaque temps, percussion grave sur 12, percussions sur 6, rims espacés de trois doubles croches (4, 7, 10), shaker continu, ouvertes entre les temps, roulement 12 à 15 une mesure sur deux, log drum syncopé |
| Private school | `privateschool-1-…` | 106 à 116 (112) | doux et jazzy, peu de log drum, rim et shaker |
| Bacardi | `bacardi-1-…` | 112 à 124 (118) | house de Pretoria : kick à chaque temps, log drum court |
| 3-step | `threestep-2-…` (recette) | 110 à 122 (118) | kick groupé par trois (pas 0, 6, 12 puis 2, 8, 14) |
| Gqom | `gqom-2-…` (recette) | 118 à 134 (126) | pas de kick à chaque temps : kick cassé, toms en 3 + 3 + 2 |
| Kwaito | `kwaito-1-…` | 98 à 116 (108) | une house ralentie |

## 3-step, versions 4 et 5 : au moteur unique (à écouter)

`threestep-4` et `threestep-5` (avec les glissés de basse) : les ingrédients de la version 3, tirés à part comme avant. La 3 reste
validée et jouée par défaut.

## Gqom, version 5 : au moteur unique (à écouter)

`gqom-5` : les ingrédients de la version 4, tirés à part comme avant. La voix sort de la piste `perc` et prend son nom. La 4 reste
validée et jouée par défaut.

## Sources

- Splice, « What is amapiano music? » (Kooldrink) ; Roland, « Production Hacks: Creating Amapiano Tracks » ;
  RouteNote, « How to make an amapiano beat » : 108 à 115 BPM, shaker en doubles croches, kick rare, log drum
  (préréglage « Log Drum » d'un synthé livré avec FL Studio) qui change d'une mesure à l'autre.
- Wikipedia, « Gqom » : 120 à 128 BPM, structure cassée, coupures.
- Roland : un motif proche du kwaito garde le kick à chaque temps.

**Reste à faire** : l'écoute, et un vrai son de log drum dans le lecteur (il joue aujourd'hui une 808).

## L'amapiano 2 (2026-12-27)

La version 1 venait de guides écrits (kick rare). Trois vidéos de producteurs disent autre chose : le kick tape
chaque temps, doux.

| Source | Vues | Ce qu'elle montre |
| --- | --- | --- |
| Kooldrink (Tyla), « How to make amapiano », `eRuv90hkBow` | 382 k | 110 à 115 BPM, « jamais au-dessus de 115 » ; kick doux, « le log drum mène toujours » ; ouverte pour compter, poussée un peu en retard ; roulement une mesure avant chaque partie (filmé à la caméra : aucune position lisible) |
| SC Tuts, « 6 Afrobeat drum patterns », motif 4, `QzuavrpQkz8` | 103 k | 112 BPM ; kick à chaque temps ; trois rims espacés de trois doubles croches (4, 7, 10) ; percussions 2 et 14, 5 |
| « How to make amapiano drums like a pro », `zuTJInzBygI` | 35 k | 112 BPM, rack de quatre mesures lu : kick à chaque temps ; percussion grave sur 12 à chaque mesure ; percussions sur 6 ; roulement 12, 13, 14, 15 une mesure sur deux ; rim 3 une mesure sur deux |

**Le moins sûr** : le log drum (aucun lu ; la ligne de la version 1 est gardée), le swing de 54 (gardé : Kooldrink
pousse ses ouvertes en retard, mais aucune source ne donne de chiffre), le tempo maximum de 118 (gardé pour ne pas
changer les codes publiés, alors que Kooldrink dit 115). Contrôle de 300 boucles à 112 BPM : aucun défaut, 23 % de
mesures répétées.

## Les positions des producteurs (2026-12-26)

- Roland, « Creating amapiano tracks » : kick 909 sur chaque noire (0, 4, 8, 12), ouverte sur la 3e double croche de
  chaque temps (2, 6, 10, 14), shaker en doubles croches, clave à la conga sur le 2, le « a » du 2, le « et » du 3, le
  4 (4, 7, 10, 12). <https://articles.roland.com/?p=67237>
- audio.com, « What is amapiano » (lu seulement par un moteur de recherche, non vérifié) : kick à chaque temps, rim
  sur 3, 6, 10, 14, log drum sur 0, 3, 7, 10, 13.
- Native Instruments, « Amapiano music » : kick à chaque temps, 114 BPM.

L'amapiano prend le kick à chaque temps (avant : le 1 seul sûr), le rim de audio.com, la clave de Roland à la conga
et le log drum de audio.com (la 2e mesure varie). Aucune source ne chiffre le swing : il reste à 54 %.

## Le log drum vu dans un tuto YouTube (2026-12-26)

**« How To Make The Perfect AmaPiano Log Drum Every Time »** (140 k vues), projet à **112 BPM**. Le piano roll du
log drum, lu sur l'image à 1 min 52, est creux : deux ou trois coups par mesure, posés sur le 0, le 12 et le 13 (le
0 tenu longtemps), avec quelques notes plus graves entre eux. <https://www.youtube.com/watch?v=AtZmFq8P0UI>

La résolution de l'image (environ 5 pixels par double croche) ne suffit pas pour relever chaque note sans doute. La
fiche n'est donc pas changée. Elle reste plus dense que cet exemple : c'est à confirmer à l'oreille.

## L'amapiano dans « 6 Afrobeat drum patterns you must know » (2026-12-26)

Partie amapiano à 112 BPM (vidéo de 103 k vues), channel rack lu à 21 min 40 : trois rimshots différents sur **4, 7 et
10** (« count two steps », un pas sur trois), kick doux sur **0, 4, 8, 12** ; shakers en boucle audio. « Amapiano is
typically between 108 and 115 », le plus souvent 112 ou 113. <https://www.youtube.com/watch?v=QzuavrpQkz8>

Cela confirme la fiche : kick à chaque temps, ligne de percussion sur 4, 7, 10 (et 12), tempo par défaut 113.

## Le gqom de DJ Lag (2026-12-26)

**DJ Mag, « DJ Lag Makes A Gqom Track From Scratch In FL Studio »** (63 k vues). Le projet est à **130 BPM**. La
batterie est faite de clips audio dans la playlist et la caméra filme surtout l'ordinateur : aucune grille n'est
lisible, et la vidéo n'a pas de transcription. <https://www.youtube.com/watch?v=GYeQ-2h3Jx4>

La plage du gqom passe de 118-130 à 118-134 pour garder le tempo de DJ Lag à l'intérieur ; le défaut reste 124.

## Version 3 du 3-step et du gqom (2027-01-02 ; `threestep-3` validée à l'écoute)

Sons revus (`INSTRUMENTS.md`) : le gqom perd sa charleston, qu'aucune source ne donne ; son shaker suit la figure du tuto.

Les recettes de la version 2 avec une forme (`FORME.md`) et deux corrections, trouvées en relisant les morceaux coup par
coup :

- `threestep-3` : les coups aigus tombent sur 2, 7, 10 et 15 (Kabza De Small, `Jazzworx`, `MaWhoo`, Thakzin, Ceejay) ; la
  version 2 jouait 3, 6 et 11. Le kick (0, 4, 12) et le tempo (118) tiennent ;
- `gqom-3` : une façon de plus pour les coups de caisse, 4, 7, 10 (« Omunye », « Drumming »).

Non vérifié : la basse. Le gqom reste le moins sûr des deux : ses six morceaux se ressemblent peu.

## 3-step : la recette `threestep-2-…` (bêta, 2027-01-02)

Mesuré dans le son le 2027-01-02 : 40 secondes par morceau à partir de la 60e, six bandes de fréquences, repliées
sur une grille de 32 pas (un pas = une double croche). Les petits sons se lisent mal dans un morceau complet : ce qui
n'est confirmé par aucune grille de tuto est dit « non vérifié ».

Les huit morceaux sont tous à **118,0 BPM**.

| Morceau | Tempo mesuré |
| --- | --- |
| Dlala Thukzin « iPlan » `IiD7CA5TFjQ` | 118 |
| Oscar Mbo et Jazzworx « Vuka » `tVscvvGAk-Q` | 118 |
| Ciza « Isaka (6am) » `sel1mCYFJ8U` | 118 |
| Jazzwrld, GL_Ceejay « Tholukuthi » `Cmx50Kh1lVQ` | 118 |
| MaWhoo, GL Ceejay « Bengicela » `t2_Y3Vq5yd4` | 118 |
| Thakzin « Mele Bakuzwe » `SN2JALXpSV8` | 118 |
| Thakzin « The Magnificent » `PIwBHNlZ8uk` | 118 |
| Kabza De Small et Dlala Thukzin « Uzwele » `jeLIuEWeqjk` | 118 |

Tuto FL Studio lu dans l'image (`4dH7tdQIElk`) : kick et clap sur 0, 4, 8 ; rim sur 11 et 14.

**Vérifié** : le tempo, trois kicks par mesure, le shaker en doubles croches.
**Un désaccord à connaître** : dans les morceaux, le temps qui manque est le 3 (lecture calée sur le clap du 2 et du
4) ; dans le tuto, c'est le 4. La recette joue les deux, le premier plus souvent.
**Non vérifié** : les congas, la ligne de log drum.

## Gqom : la recette `gqom-2-…` (bêta, 2027-01-02)

| Morceau | Tempo mesuré |
| --- | --- |
| DJ Lag « Ice Drop » `9ycr4BI8I94` | 127 |
| Babes Wodumo « Wololo » `hlkybvVEQ4g` | 126 |
| Distruction Boyz « Omunye » `lYE2tQxJ1mQ` | 126 |
| DJ Lag et Moses Boyd « Drumming » `8qC7PljPZ4Q` | 127 |
| Rudeboyz « Let It Flow » `1GkAIXg61qg` | 124 |
| DJ Lag « Hade Boss » `a3OPZga_Nh0` | 129 |

Tuto FL Studio lu dans l'image (`xio5RjvVISs`) : kick 0, 4, 8, 11, 14 ; caisse, tom et shaker sur 8, 11, 14 ; voix
sur 2, 6, 10, 14. Le tuto de DJ Lag (`GYeQ-2h3Jx4`) montre des fins de phrase en coups doux puis forts.

**Vérifié** : le tempo (126 par défaut), la figure 3 + 3 + 2, les deux familles de kick (« cassé » et presque sur les
quatre temps). **Non vérifié** : le dosage entre ces familles (six morceaux seulement), la charleston, la basse.

| Élément | 3-step | Gqom |
| --- | --- | --- |
| Tempo | 10 / 10 | 10 / 10 |
| Kick | 18 / 20 | 18 / 20 |
| Clap, caisse | 13 / 15 | 13 / 15 |
| Charleston | 13 / 15 | 12 / 15 |
| Petits sons | 12 / 15 | 13 / 15 |
| Basse | 12 / 15 | 12 / 15 |
| Variété | 10 / 10 | 10 / 10 |
| **Total** | **88** | **88** |

## Version 4 du gqom (validée le 2027-01-02)

`gqom-4` retrouve une charleston douce, dans moins d'une boucle sur deux : trois kits de gqom en ont (`INSTRUMENTS.md`).
