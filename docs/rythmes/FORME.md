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
Une piste mobile entre presque toujours en B ou en C : un son rare ne doit donc pas être mobile.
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
Les six premiers ont maintenant une version avec une forme, validée à l'écoute le 2027-01-02 : `memphis-4`, `dancehallmcgregor-2`,
`pluggnb-4`, `coupedecale-2`, `swag-5`, `driftphonk-5` (puis `swag-6`, `driftphonk-6`, `dancehallmcgregor-3`, voir `INSTRUMENTS.md`). Plus aucune de leurs boucles ne répète deux mesures. Les versions
validées rejouent toujours leurs boucles.

Une autre façon de compter (moins de deux pistes qui changent en huit mesures, 200 boucles) a montré neuf autres validés plats.
Ils ont aussi une version avec une forme, validée à l'écoute le 2027-01-02 ; les versions validées rejouent toujours leurs boucles :

| Style | Version validée | Nouvelle version |
| --- | --- | --- |
| phonk sombre | 100 % | `phonk-4`, 0 % |
| brega funk | 46 % | `bregafunk-4`, 0 % |
| jerk | 40 % | `jerk-4`, 0 % |
| funk 150 | 36 % | `funkcent-4`, 0 % |
| hyphy | 31 % | `hyphy-4`, 0 % |
| phonk brésilien | 28 % | `brphonk-5`, 0 % |
| mandelão | 25 % | `mandelao-4`, 0 % |
| Neptunes | 23 % | `neptunes-6`, 0 % |
| G-funk | 22 % | `gfunk-3`, 0 % |

Restent au-dessus de 10 %, sans changement : new west et funk carioca (19 %), jersey club (17 %), R&B West Coast (15 %), rap UK
underground (13 %).

Cette mesure compte les coups, pas le plaisir : un style peut être volontairement répétitif (la cloche du Memphis).
