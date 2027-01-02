# La forme d'une boucle

Règle de l'utilisateur (2027-01-02) : une boucle peut suivre plusieurs formes (A B A′ C et d'autres), mais jamais un
motif ennuyeux répété du début à la fin.

## Comment le moteur la fait (`world/form.rs`, joué par `world/phrase.rs`)

- La boucle a quatre cellules de deux mesures, rangées dans une forme tirée : A B A′ C, A A′ B C, A B B′ C, A B A′ B′,
  A B C A′, A B C B′ ou A A′ B A″.
- Le squelette du style ne bouge pas. B et C changent la façon de deux ou trois autres ingrédients, dont un seul qui
  remplit la grille (charleston ou shaker).
- Une section qui revient est retouchée : un coup de moins, ou un coup doux juste avant un autre.
- La phrase finit sur un événement : remplissage, charleston coupée, kick retiré ou arrêt.
- La basse garde sa première mesure et change sa réponse.
- Une boucle sortie plate malgré tout (une sur quelques milliers) est retirée au sort (`phrase::compose`).

`tests/formes.rs` refuse une boucle où deux cellules sont identiques, ou qui change moins de deux pistes.
Un nouveau style en recette s'ajoute à `shaped::SHAPED` (`world/shaped.rs`).

## La mesure sur tout le catalogue (2027-01-02)

Sur 200 boucles par style : la part de boucles **plates**, où moins de 8 % des coups de batterie changent entre les deux
premières mesures et la suite.

| Style | Avant | Après |
| --- | --- | --- |
| kompa | 95 % | 0 % |
| 3-step | 91 % | 0 % |
| gqom | 87 % | 0 % |
| afro house | 83 % | 0 % |
| tech house | 71 % | 0 % |
| UK garage | 69 % | 0 % |
| house | 49 % | 0 % |
| crunk, lo-fi | 46 % | 0 % |
| drum and bass | 22 % | 0 % |

Styles **validés** à l'écoute et pourtant souvent plats : Memphis (100 %), dancehall McGregor (50 %), pluggnb (49 %), coupé-décalé
(49 %), 2000s swag (38 %), drift phonk (32 %), jersey club (27 %), R&B West Coast (26 %). Les autres validés sont sous 25 %.
Les six premiers ont maintenant une version avec une forme, en bêta jusqu'à l'écoute : `memphis-4`, `dancehallmcgregor-2`,
`pluggnb-4`, `coupedecale-2`, `swag-5`, `driftphonk-5`. Plus aucune de leurs boucles ne répète deux mesures. Les versions
validées rejouent toujours leurs boucles.

Une autre façon de compter (moins de deux pistes qui changent en huit mesures, 200 boucles) montre d'autres validés à
reprendre : phonk sombre (100 %, seul le kick change), brega funk (46 %), jerk (40 %), funk 150 (36 %), hyphy (31 %), phonk
brésilien (28 %), mandelão (25 %), Neptunes (23 %), G-funk (22 %). Ils n'ont pas bougé.

Cette mesure compte les coups, pas le plaisir : un style peut être volontairement répétitif (la cloche du Memphis).
