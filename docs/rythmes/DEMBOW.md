# Famille dembow (finie le 2026-12-26)

Le motif 3 + 3 + 2 (tresillo) de la snare ou du rim, sur un kick à chaque temps. Joué par le moteur commun
(`crates/tresi-rhythm/src/world/`), fiches dans `src/world/data/reggaeton.rs`, `dembow.rs` et `dembow2.rs`.

| Style | Code | Tempo | Ce qui le distingue |
| --- | --- | --- | --- |
| Reggaeton classique | `reggaeton-2-…` | 85 à 105 (95) | le dembow « pareo » des années 2000 : kick à chaque temps, palito sur 2 et 10, snare 3, 6, 11, 14 et son roulement de fin de phrase, charleston en croches |
| Reggaeton rich | `reggaetonrich-1-…` | 88 à 102 (95) | le dembow de « Rakata » : un tic par paires (0, 1, 4, 5, 8, 9, 12, 13), shaker sur les kicks |
| Reggaeton old school | `reggaetonoldschool-2-…` | 85 à 100 (92) | le plus ancien (« Tiburón ») : snare sur 0, 3, 6, 8, 11, 14, charleston en doubles croches, tom 0, 2, 6, 7, 8, 10, conga plus rare |
| Reggaeton moderne | `reggaetonmoderne-2-…` | 80 à 100 (90) | un seul kick, plus de palito ni de charleston, shaker léger, kick qui avance parfois au pas 11 |
| Neoperreo | `neoperreo-1-…` | 88 à 110 (98) | dembow dépouillé, charlestons de la trap, 808 lourde (moins sûr : aucune position relevée) |
| Dembow dominicain | `dembow-2-…` | 110 à 135 (120) | plus rapide, snare sur 0, 3, 6, 8, 11, 14, charleston qui bouge, maraca, congas |
| Moombahton | `moombahton-2-…` | 96 à 118 (105) | kick à chaque temps, snare du dembow, rim et shaker sur les six coups, cloche sur 0 et 8 |

## Moombahton, version 3 : au moteur unique (à écouter)

`moombahton-3` : la même batterie que la version 2, avec une histoire sur 8 mesures. La 2 reste validée et jouée par défaut.

## Dembow dominicain, version 3 : au moteur unique (à écouter)

`dembow-3` : la même batterie que la version 2, avec une histoire sur 8 mesures. La 2 reste validée et jouée par défaut.

## Neoperreo, version 2 : au moteur unique (à écouter)

`neoperreo-2` : la même batterie que la version 1, avec une histoire sur 8 mesures. Ses sources sont toujours aussi minces. La 1 reste
validée et jouée par défaut.

## Reggaeton moderne, version 3 : au moteur unique (à écouter)

`reggaetonmoderne-3` : la même batterie que la version 2, avec une histoire sur 8 mesures. La 2 reste validée et jouée par défaut.

## Reggaeton old school, version 3 : au moteur unique (à écouter)

`reggaetonoldschool-3` : la même batterie que la version 2, avec une histoire sur 8 mesures. La 2 reste validée et jouée par défaut.

## Reggaeton « Rich », version 2 : au moteur unique (à écouter)

`reggaetonrich-2` : la même batterie que la version 1, avec une histoire sur 8 mesures. La 1 reste validée et jouée par défaut.

## Reggaeton, version 3 : au moteur unique (à écouter)

`reggaeton-3` : la même batterie que la version 2, avec une histoire sur 8 mesures. Le timbal sort de la piste `perc` et prend son nom.
La 2 reste validée et jouée par défaut.

## Le classement du reggaeton (2026-12-26)

- **Wikipedia** (« Reggaeton ») : sous-genres alternatif, cubatón, dembow dominicain, malianteo, neoperreo,
  pop-reggaeton, romántico ; fusions bachatón, cumbiatón, moombahton, trapeton. Le perreo est la danse (et le nom du
  son qui l'accompagne), pas un rythme à part ; malianteo et romántico se distinguent par les paroles. Le dembow
  dominicain est « un dembow accéléré » ; le moombahton se joue « en général de 100 à 110 BPM ».
- **Les producteurs** distinguent trois dembows dans le reggaeton des années 2000 (Crivas et CarlitosWayz12, chacun de
  son côté) : le dembow « de toujours » ou « pareo », le « Rich » (« Rakata », d'après « Murder She Wrote ») et le plus
  ancien (« Tiburón »). Le reggaeton d'aujourd'hui a perdu le palito et le second kick (Crivas).
- D'où sept styles : les quatre reggaetons, le neoperreo, le dembow dominicain, le moombahton. Laissés de côté, faute
  de projet lu : trapeton, cubatón, cumbiatón, bachatón, le perreo mexicain (« La Obsesión Factory ») et le RKT
  argentin (cumbia), qui ont des tutos à lire plus tard.

## Les reggaetons relevés sur `YouTube` (2026-12-26)

Grille de FL : pas gris 0 à 3 et 8 à 11, rouges 4 à 7 et 12 à 15.

- **Crivas, « Los 3 mejores DEMBOWS de REGGAETON y como hacerlos »** (70 k vues, 90 à 95 BPM), lu image par image :
  le dembow « de toujours » (kick « tom » sur 0 et 8, second kick sur 4 et 12, palito sur 2 et 10, snare sur 3, 6,
  11, 14) ; le « Rich » (kick et shaker sur 0, 4, 8, 12, tic sur 0, 1, 4, 5, 8, 9, 12, 13) ; le plus ancien (kick à
  chaque temps, snare sur 0, 3, 6, 8, 11, 14, charleston sur tous les pas jusqu'à la dernière snare, un tom).
  <https://www.youtube.com/watch?v=AXEoRA8kTt0>
- **CarlitosWayz12, « How to Make a '3 Types' Reggaeton Beat Dembows »** (199 k vues, 95 BPM), transcription : les
  mêmes trois. « Pareo » : kick sur 0 et 8, second kick sur 4 et 12, charleston en croches, palitos, snare 3, 6, 11,
  14, timbales et un roulement de timbal. « Classic » (« Tiburón ») : snare sur 0, 3, 6, 8, 11, 14 (deux de plus à la
  fin), charleston, conga sur 2, 7, 10, 15. « Rich » : kick à chaque temps, une cloche deux pas sur quatre (trois pour
  varier), snare du dembow. <https://www.youtube.com/watch?v=spH_xJC_n1E>
- **Tainy, « How to Create a Reggaetón Track » (Pitchfork)** (1,2 M de vues, Ableton) : « Falta » à **82 BPM**, le kick
  en deux sons, l'un sur 0 et 8, l'autre sur 4 et 12 ; deux couches de snare. <https://www.youtube.com/watch?v=zz21GIt7CUk>
- **Servida Music, « How To Make Reggaeton Beats In FL Studio! »** (532 k vues) : kick à chaque temps (le dernier
  avance au pas 11 de la seconde mesure), deux snares sur 3, 6, 11, 14, un shaker en boucle, une perc.
  <https://www.youtube.com/watch?v=WvVrDUEHpPU>
- Neoperreo : **Pr0d.4DF, « Como hacer Neo Perreo como Soto Asa… »** (17 k vues) : une boucle de batterie à 90 BPM,
  des sons d'hyperpop, des charlestons « de trap » ; aucune position lisible. Les tutos de perreo (Crivas, Veguzzi)
  découpent aussi des boucles toutes faites. <https://www.youtube.com/watch?v=VyiWxx9j3DY>

## Dembow dominicain et moombahton relevés sur `YouTube` (2026-12-26)

- **Veguzzi, « Como Hacer DEMBOW en FL STUDIO 20 en 10 MINUTOS » (estilo El Alfa)** (647 k vues, **120 BPM**) : trois
  snares sur 0, 3, 6, 8, 11, 14 (un pas 9 de plus dans la seconde mesure), deux kicks à chaque temps, des shakers.
  <https://www.youtube.com/watch?v=u5K-FIDfbgk>
- **Las2k, « COMO HACER DEMBOW DOMINICANO EN 2024 »** (56 k vues) : 118 à 130 BPM, beaucoup de palitos et de
  charlestons « qui bougent », un snap, une maraca, une conga ; certains n'ont pas de kick.
  <https://www.youtube.com/watch?v=QegrqDuZxRc>
- **Veguzzi, « Como Hacer Beat de Moombahton en FL Studio 20 »** (52 k vues, 98 BPM) : kick à chaque temps, snares 3,
  6, 11, 14, shaker, rim et rim métal sur 0, 3, 6, 8, 11, 14, triangle sur 0, 8, 14, métal sur 0 et 8.
  <https://www.youtube.com/watch?v=24wJY_XCx3I>
- **Retrohandz, « How to make FAT and GROOVY Moombahton Drum »** (12 k vues, Studio One) : kick à chaque temps (trois
  coups de plus en fin de mesure), snare 3, 6, 11, 14, une perc sur 0 et 8, une autre sur 2, 5, 10, 13.
  <https://www.youtube.com/watch?v=d8vk4UzxNn8>

## Après la première écoute : les instruments de chaque style (2026-12-26)

L'utilisateur a validé les sept styles et demandé que chacun ait ses propres instruments. Relu source par source :
- **old school 2** : Crivas pose un tom (« el tonsito ») sur 0, 2, 6, 7, 8, 10 (5:39 de la vidéo) ; il manquait. La
  conga de CarlitosWayz12 devient plus rare pour lui laisser la place.
- **moderne 2** : aucune source n'a de charleston (Tainy, Servida Music, Crivas) ; elle part.
- **dembow dominicain** : Las2k parle de palitos, mais aucun canal de son projet n'en porte le nom (snares, charlestons,
  snap, cabasa) et sa grille ne se lit pas sûrement. Rien d'ajouté plutôt qu'inventer.
- 300 boucles par version : aucun défaut, aucun doublon, aucune note hors grille, 25 et 27 % de mesures répétées.

## Avant la première écoute (2026-12-26)

300 boucles par style, au tempo par défaut : aucun défaut du contrôleur, aucun doublon, aucune note hors de la grille
(sauf les roulements en triples croches du neoperreo), de 21 à 26 % de mesures répétées note pour note, 300 boucles
différentes sur 300. La perc du reggaeton classique et du moderne reste un ornement (absente 4 fois sur 10, 3 coups).
Les versions 1 du reggaeton, du dembow dominicain et du moombahton rejouent leurs anciens codes.

## Sources

- Berklee, « Dembow Explained » : le dembow vient du morceau « Dem Bow » de Shabba Ranks (1990), un rebond 3 + 3 + 2.
  <https://www.berklee.edu/news/dembow-explained-19-songs-featuring-iconic-rhythm>
- MusicRadar, « How to produce a reggaeton beat » : kick à chaque temps, snare qui coupe chaque demi-mesure en
  3 + 3 + 2, 90 à 100 BPM. <https://www.musicradar.com/news/beat-building-how-to-produce-a-reggaeton-beat>
- Soundtrap, « The Art of Dancehall » : snare ou clap sur les pas 4, 7, 12 et 15 (en comptant de 1), les mêmes que
  le dembow. <https://blog.soundtrap.com/?p=1599>

## Reggaeton 1 (`reggaeton-1-…`, avant les projets relevés)

| Piste | Ce qu'elle joue |
| --- | --- |
| Kick | chaque temps (pas 0, 4, 8, 12), un rare coup sur le pas 14 |
| Snare | le dembow, pas 3, 6, 11, 14 ; fin de phrase en doubles croches (mesures 4 et 8) |
| Clap | doublure sur 6 et 14, dans 6 boucles sur 10 |
| Hi-hat | croches, quelques doubles croches |
| Perc | un timbal sur 7 ou 15, dans 6 boucles sur 10 |
| 808 | 0, 8 toujours ; 3, 6, 11, 14 souvent : elle suit le dembow |

Tempo : 85 à 105 BPM, 95 par défaut.

**Reste à faire** : l'écoute de l'utilisateur. Aucune source MIDI de reggaeton en local (les « Drum Patterns MIDI
Multitracks » des téléchargements sont illisibles et ne viennent d'aucun producteur).

## Mesures sur les boucles WAV locales (2026-12-26)

Attaques détectées par bande (grave, médium, aigu), ramenées sur la grille des doubles croches ; le tempo vient de la
durée des boucles (`kits/onsets.py` dans le bloc-notes de la session, rien de recopié, aucun fichier publié).

- **« Dembow Nuevos Colores 2 »**, 20 boucles de batterie, 80 mesures, **120 BPM** : les pas 0, 3, 4, 6, 8, 11, 12,
  14 jouent dans 80 à 95 % des mesures, le 2 et le 10 dans 25 à 60 %, les doubles croches impaires dans 10 à 30 %.
  C'est le kick à chaque temps sous la snare en 3 + 3 + 2. Le dembow dominicain passe à 120 par défaut, sa
  charleston perd ses doubles croches impaires (de 60 à 20 %).
- Le même pack, 16 boucles de percussions : 0, 2, 3, 6, 10, 14 dans 65 à 90 %, 8, 11, 12 vers 55 % : les congas du
  dembow dominicain suivent ces pas.
- **« MegaDembowPack 2017 »**, dossier « Parte 3 », 26 boucles, 44 mesures, **97 BPM** : les mêmes pas (0, 3, 4, 6,
  8, 11, 12, 14 dans 84 à 98 %) au tempo du reggaeton. La fiche du reggaeton les avait déjà.
- Le même pack, 6 boucles de basse (28 mesures, 120 BPM) : la basse attaque 0, 4, 6, 8, 12, 14 dans 50 à 64 % des
  mesures, presque jamais le 3 ni le 11 (moins de 15 %). Le dembow dominicain a sa propre basse ; celle du
  reggaeton ne change pas (rien de mesuré à 95).

## MegaDembowPack, « Parte 2 » (2026-12-26)

16 boucles marquées « BPM 104.500 » (21 mesures). Pourcentage des mesures où chaque pas sonne :

| Bande | Pas forts |
| --- | --- |
| grave (kick) | 0, 8 (100), 12 (95), 4 (90) ; 3, 6, 11, 14 (52-57) |
| médium (caisse) | 6 (86), 14 (90), 3 (71), 11 (62) ; 8 (86) déborde du kick |
| aigu (charleston) | croches 0, 2, 6, 8, 10, 14 (90-95) ; 3, 11 (71) |

Même motif que le reggaeton de la fiche (kick à chaque temps, caisse sur 3, 6, 11, 14, charleston en croches), joué
plus vite. La fiche ne change pas ; sa plage de tempo (jusqu'à 105) couvre ces boucles.

## MegaDembowPack, « parte 4 extras » (mesuré le 2026-12-26)

19 boucles WAV lisibles sur 21 (33 mesures), tempo médian **95,9 BPM** (de 92,8 à 106,8). Part des mesures où chaque
pas joue, par bande :

| Pas | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 |
| --- | -- | -- | -- | -- | -- | -- | -- | -- | -- | -- | -- | -- | -- | -- | -- | -- |
| grave | 97 | 3 | 15 | 58 | 91 | 30 | 88 | 33 | 94 | 3 | 18 | 58 | 100 | 18 | 82 | 30 |
| médium | 79 | 6 | 52 | 85 | 45 | 21 | 73 | 6 | 76 | 18 | 36 | 70 | 36 | 6 | 94 | 0 |
| aigu | 91 | 15 | 88 | 97 | 88 | 21 | 88 | 18 | 85 | 30 | 94 | 91 | 85 | 18 | 100 | 3 |

Le grave tient les quatre temps (91 à 100 %), le médium la snare du dembow (3, 6, 11, 14, de 70 à 94 %). C'est le
motif du reggaeton à son tempo (fiche : défaut 95).

## MegaDembowPack, « Parte 1 » (« Dembow 2012 », mesuré le 2026-12-26)

30 boucles (les mp3 décodés en WAV dans le bloc-notes, 44 mesures), tempo médian **124,2 BPM** : c'est le dembow
dominicain. Grave sur 0 (98 %) et 8 (91 %), puis 3, 4, 6, 11, 12, 14 (55 à 86 %) ; médium sur 0, 3, 6, 8, 11, 14
(84 à 98 %). Le motif et la plage de la fiche (110 à 135, défaut 120) tiennent. Le décodage du mp3 ajoute quelques
millisecondes de silence : le tempo est à ±1 BPM près.

## MegaDembowPack, « Librerias dembow » (mesuré le 2026-12-26)

Ce dossier tient surtout des sons isolés (1 618 WAV). Ses 94 fichiers nommés « loop » donnent 65 boucles uniques, dont
42 lisibles (119 mesures), tempo médian **94,8 BPM**. Les pas sont flous : grave de 49 à 87 % sur les temps et de 37
à 52 % sur 2, 6, 10 et 14, parce que le dossier mêle boucles de batterie, de basse et de percussion. Cela confirme le
tempo du reggaeton, sans rien trancher de plus.
