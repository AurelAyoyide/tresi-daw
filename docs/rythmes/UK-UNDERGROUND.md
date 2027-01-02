# Le rap UK underground (version 4 validée le 2027-01-01)

Code `ukunder-4-…`, 135 à 195 BPM (140 par défaut), famille trap.

## Version 5 : au moteur unique (à écouter)

`ukunder-5-…` reprend les grilles de la version 4 dans le moteur unique. Les sons ont leur vrai nom (`stomp`, `voice`, `triangle`) ; les
boucles sans grosse caisse le restent jusqu'au bout. La cloche ne vient que d'un morceau sur onze. La 4 reste validée et jouée par défaut.

Ce qui change, et qu'il faut écouter : deux socles où la caisse claire remplace le clap (17 boucles sur 100) n'y sont pas ; chaque
boucle finit par un remplissage ou une levée de 808, alors que la version 4 finissait sans rien six fois sur dix ; les roulements de
caisse claire ne sont plus dispersés dans la boucle.

## Version 4 : la recette (validée à l'écoute le 2027-01-01)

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
3 du tuto `dxTHPjtier4` n'a pas été lu.

## Version 3 : retirée le 2027-01-02

Elle rejouait onze morceaux note pour note. L'utilisateur l'avait validée à l'écoute le 2027-01-01, puis a accepté son retrait :
aucun style ne recopie un morceau. Les codes `ukunder-3-…` sont refusés ; son numéro reste pris et la version 4 garde le sien.
Ce que ses partitions ont appris reste ci-dessous : la version 4 s'appuie dessus.

## Le son visé

EsDeeKid, album « Rebel » (2025). Le reste de la scène (Fakemink, par exemple) n'est pas étudié.

## Ce qui le fait

- Le clap ou un coup sec au milieu de la mesure.
- Souvent aucune grosse caisse : c'est la 808, tenue, qui porte le grave.
- Une caisse claire grave en 3+3+2 puis sa réponse, dans plusieurs morceaux.
- Des voix courtes jouées comme des percussions, des toms sourds, des rafales en triolets en fin de boucle.

## Les onze morceaux lus

Sept sur onze n'ont pas de grosse caisse : la 808 y tient le grave.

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

## Choix faits (toujours vrais pour la version 4)

- Les voix rythmiques vont sur la piste `perc`, les « stomps » sur `tom`, le triangle et les petits coups sur `rim`.

## Versions d'avant

La 1 était la moyenne de l'album ; la 2, neuf modèles simplifiés sur deux mesures. Les deux restent rejouables ; la 3 ne l'est plus.
