# Famille dembow (PAS FINIE)

Le motif 3 + 3 + 2 (tresillo) de la snare ou du rim, sur un kick à chaque temps. Joué par le moteur commun
(`crates/tresi-rhythm/src/world/`), fiches dans `src/world/data/dembow.rs`.

## Sources

- Berklee, « Dembow Explained » : le dembow vient du morceau « Dem Bow » de Shabba Ranks (1990), un rebond 3 + 3 + 2.
  <https://www.berklee.edu/news/dembow-explained-19-songs-featuring-iconic-rhythm>
- MusicRadar, « How to produce a reggaeton beat » : kick à chaque temps, snare qui coupe chaque demi-mesure en
  3 + 3 + 2, 90 à 100 BPM. <https://www.musicradar.com/news/beat-building-how-to-produce-a-reggaeton-beat>
- Soundtrap, « The Art of Dancehall » : snare ou clap sur les pas 4, 7, 12 et 15 (en comptant de 1), les mêmes que
  le dembow. <https://blog.soundtrap.com/?p=1599>

## Reggaeton (`reggaeton-1-…`)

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
