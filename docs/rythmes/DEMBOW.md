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
