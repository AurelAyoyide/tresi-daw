# Le rap UK underground (BÊTA)

Code `ukunder-2-…`, 135 à 195 BPM (140 par défaut), famille trap. Fiches dans
`crates/tresi-rhythm/src/world/data/ukunder2.rs`. La version 1 (`trapvar.rs`) était la moyenne de l'album.

Le son visé : EsDeeKid, album « Rebel » (2025). Le reste de la scène (Fakemink, par exemple) n'est pas étudié.

## Ce qui le fait

- Le clap sur le 3 de chaque mesure.
- Souvent aucune grosse caisse : c'est la 808, tenue, qui porte le grave.
- Une caisse claire grave en 3+3+2 (pas 0, 6, 12) puis sa réponse (pas 2, 4, 10).
- Charleston absente ou simple, selon le morceau.

## Les modèles (un par morceau)

| Morceau | BPM du kit | Particularité |
| --- | --- | --- |
| « Cali Man », « LV Sandals » | 195, 190 | 3+3+2, 808 tenue deux mesures |
| « Mist » | 195 | 3+3+2, 808 sur 0 puis 4 |
| « Phantom » | 140 | réponse en 4, 8, 10, grappe de charleston, une ouverte |
| « 4 Raws » | 144 | caisse claire seule sur le 3, 808 en 3+3+2 |
| « Dirty » | 145 | second coup sur le 4, charleston en croches |
| « Rottweiler » | 140 | kick rare, cloche |
| « Tartan » | 140 | charleston en doubles croches |
| « Prague » | 140 | kick fourni |
| « Panic » | 170 | un kick toutes les deux mesures |

## Sources

- Les MIDI de batterie de « Rebel » d'un kit de retranscription local (`rebel-midi`). Ce ne sont pas les fichiers
  du producteur (Wraith9).
- Tutos : Jay Cactus `VkqQ-LnzuH4` (caisse claire 0, 6, 12 et clap sur le 3) et Pede `UmQP6uH7kRU` (0, 6, 12 puis
  2, 4, 10, clap sur le 3). Les deux sont des imitations, pas les morceaux.
- Tempos mesurés sur les instrumentales en ligne : « 4 Raws » 144,1, « Phantom » 140,0, « LV Sandals » 190,0,
  « Mist » 194,8, « Rottweiler » 140,0, « Tartan » 140,0 (repli peu net). Ils confirment ceux du kit.

## Choix faits

- La relance de 808 sur le pas 14 de la seconde mesure, dans certaines cellules, est ajoutée : sans elle les
  morceaux sans charleston répètent quatre fois les deux mêmes mesures.
- « Rottweiler » garde sa cloche ; les autres percussions, voix et effets du kit ne sont pas joués.
- « 5AM » est écarté : le kit n'a ni clap ni contretemps sur le 3, la retranscription semble incomplète.

## Pas vérifié

- La place exacte de chaque coup dans les morceaux : l'instrumentale mixée ne permet pas de la lire.
- L'écoute de l'utilisateur.
