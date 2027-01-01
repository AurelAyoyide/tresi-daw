# Le rap UK underground (version 4 en BÊTA)

Code `ukunder-4-…`, 135 à 195 BPM (140 par défaut), famille trap.

## Version 4 : la recette (2027-01-01, pas encore écoutée)

La batterie n'est plus une fiche toute faite : `world/recipe.rs` l'assemble ingrédient par ingrédient, chacun tiré à
part sur la graine (fiche : `data/ukunder4.rs`). Aucun morceau n'est rejoué.

| Ingrédient | Façons de faire | D'où |
| --- | --- | --- |
| Socle (clap sur le 3 et caisse claire) | 9, le 3+3+2 en tête (30 sur 94) | 11 partitions, 2 tutos EsDeeKid, 2 tutos Fakemink |
| Kick | absent (55 %), sinon 5 motifs | 7 morceaux sur 11 sans kick ; tuto `8SZaUx8fNKE` |
| Charleston | absente (50 %), croches, doubles, grappes trouées | « Dirty », « Tartan », tuto `8SZaUx8fNKE` |
| Ouverte, tom, triangle, cloche | présents de 10 à 25 % des boucles | les partitions |
| Voix (`perc`) | présente dans 60 % des boucles | les partitions |
| 808 | 6 lignes tenues, levée de temps en temps | les partitions |
| Fin de phrase | rien (60 %), roulement de caisse claire ou de charleston | « 4 Raws », « Prague » |

Sources Fakemink (lues image par image dans le piano roll) : `8SZaUx8fNKE` (prodhayd, 70 k vues, 160 BPM : clap sur
le 3 plus un sur le pas 14 des mesures 4 et 8, kick `0, 12 | 2, 10`, caisse claire sur le pas 2, charleston en grappes
avec roulements) et `dxTHPjtier4` (pakzz, 41 k vues : caisse claire `2, 3, 6, 10, 13`).

Ce qui n'est pas vérifié : les poids sont des jugements tirés de peu de sources, pas des statistiques ; le clap sur le
3 du tuto `dxTHPjtier4` n'a pas été lu ; rien n'est écouté.

## Version 3 : les morceaux rejoués (validée à l'écoute le 2027-01-01)

Code `ukunder-3-…`. Les boucles sans kick sont fidèles à la partition du kit : la 808 y tient le grave. Fiches dans
`crates/tresi-rhythm/src/world/data/ukunder3.rs` et `ukunder3b.rs`, écrites par `scripts/gen_ukunder.py`.

Le son visé : EsDeeKid, album « Rebel » (2025). Le reste de la scène (Fakemink, par exemple) n'est pas étudié.

## Ce qui le fait

- Le clap ou un coup sec au milieu de la mesure.
- Souvent aucune grosse caisse : c'est la 808, tenue, qui porte le grave.
- Une caisse claire grave en 3+3+2 puis sa réponse, dans plusieurs morceaux.
- Des voix courtes jouées comme des percussions, des toms sourds, des rafales en triolets en fin de boucle.

## Version 3 : les onze morceaux rejoués

Chaque modèle joue la batterie d'un morceau sur ses huit mesures (`Fill::Written`, `Bass::Written`), triolets
compris. Les graines ne changent que la tonalité, les forces et les ornements : à Énergie basse, certains petits
éléments (ouverte, tom, voix, triangle, cloche) se taisent.

| Morceau | BPM | Vérifié dans le vrai morceau |
| --- | --- | --- |
| « Cali Man » | 195 | audio (sa grille arrive en tête), tuto Pede |
| « LV Sandals » | 190 | tuto Pede ; audio : 3e, derrière des grilles jumelles |
| « Mist » | 195 | tuto Pede ; audio : à égalité en tête |
| « Phantom » | 140 | audio en partie (4e sur 11) |
| « 4 Raws » | 144 | remake filmé `ybTiweYA67E` (même 808, même rafale) |
| « Dirty » | 145 | audio (en tête) |
| « Rottweiler » | 140 | audio (en tête) |
| « Tartan » | 140 | audio (en tête, de peu) |
| « Prague » | 140 | audio (en tête, nettement) |
| « Panic » | 170 | audio en partie (2e) |
| « 5AM » | 160 | **non confirmé** (audio : 4e à 6e) |

Méthode audio : les attaques de l'instrumentale, en trois bandes, repliées sur huit mesures, comparées aux onze
partitions à tous les décalages.

## Sources

- Les MIDI de batterie de « Rebel » d'un kit de retranscription local (`rebel-midi`). Ce ne sont pas les fichiers
  du producteur (Wraith9).
- Tutos : Jay Cactus `VkqQ-LnzuH4` et Pede `UmQP6uH7kRU`.
- Tempos mesurés : « 4 Raws » 144,1, « Phantom » 140,0, « LV Sandals » 190,0, « Mist » 194,8, « Rottweiler » et
  « Tartan » 140,0.

## Choix faits

- Les effets de transition (impacts, « FX ») ne sont pas joués : ils relèvent de l'arrangement.
- Les voix rythmiques vont sur la piste `perc`, les « stomps » sur `tom`, le triangle et les petits coups sur `rim`.
- Certains morceaux gardent les deux mêmes mesures de bout en bout, et « Prague » roule beaucoup sa charleston : le
  contrôleur l'accepte pour ce style seulement, parce que le vrai morceau le fait.
- Les forces ne sont pas celles des MIDI (elles y sont presque uniformes).

## Versions d'avant

La 1 était la moyenne de l'album ; la 2, neuf modèles simplifiés sur deux mesures. Les deux restent rejouables.
