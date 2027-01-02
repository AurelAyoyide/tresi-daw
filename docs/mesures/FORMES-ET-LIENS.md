# Comment de vraies batteries tiennent ensemble : liens, formes, fins de phrase

Mesuré le 2027-01-02 pour le moteur unique. Les fichiers restent hors du dépôt (`tresi-sources`) ; seuls les chiffres sont
ici. Scripts : `scripts/mesures_batterie/` (`mes.py`, `cond.py`, `tab.py`).

## Les sources

| Groupe | Morceaux | Style | Rôle |
| --- | --- | --- | --- |
| « American Dream » (21 Savage, 2024) | 13, un fichier par élément, 8 mesures | **trap d'Atlanta**, sûr (artiste, album titré) | règles |
| Billboard, sans la drill, la rage ni la pop | 19 (21 Savage, Lil Baby, Travis Scott, Drake, DaBaby…), surtout 4 mesures | trap, titres connus | règles de position ; trop court pour la forme sur 8 mesures |
| Lil Uzi Vert (plusieurs albums) | 65, un fichier par élément, 8 mesures | trap mélodique, Philadelphie, mêlée d'autres sons | contrôle |
| « Utopia » (Travis Scott) et « EA » (Young Nudy) | 18 | mélange de styles | contrôle |
| Memphis des années 90 | **0 batterie MIDI complète** | | voir plus bas |

Ce sont des reproductions faites par les auteurs des kits, pas les sessions d'origine. Un fichier est une boucle, pas le morceau
entier. Une boucle écrite sur 4 mesures est comptée comme répétée.

## Trap : les liens entre pistes

« Rapport » : coups joués ensemble, divisés par ce qu'on obtient en prenant la seconde piste dans un autre morceau. 1 veut
dire aucun lien propre au morceau. Le hasard est jugé sur 2 000 mélanges.

| Paire | American Dream | Billboard | Uzi | Conclusion |
| --- | --- | --- | --- | --- |
| kick / 808 | 1,24 (p 0,002) | 1,36 (p 0,02) | 1,41 (p < 0,001) | **lien net**, à écrire ensemble |
| kick / charleston | 1,00 | 0,99 | 1,01 | **aucun lien**, dans les trois groupes |
| kick / caisse claire | 0,60 (p 0,06) | 0,73 | 0,98 | le kick laisse la place au contretemps : 0 à 7 % de kicks dessus |
| perc / 808 | trop peu | 0,96 | 0,66 (p 0,03) | la perc va plutôt dans les trous |
| perc / clap | trop peu | trop peu | 0 coup commun sur 14 morceaux (p 0,58) | tendance, pas une preuve |
| doubles croches et roulements / kick, 808, snare | rien de sûr | rien de sûr | 1,05 à 1,10 | aucun lien prouvé |

**Ce que ça corrige.** On pensait que l'absence de lien kick / charleston dans nos moteurs était un défaut. Les vrais
morceaux n'en ont pas non plus. Le moteur ne doit donc pas inventer ce lien. Le gain est ailleurs : kick et 808, perc, forme.

## Trap : kick et 808 (17 morceaux qui ont les deux, 68 cellules de deux mesures)

| Pas de la cellule | 0 | 6 | 12 | 14 | 18 | 20 | 22 | 26 | 28 | 30 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| kick, en % des cellules | 93 | 32 | 71 | 21 | 28 | 60 | 9 | 44 | 6 | 12 |
| 808 quand il y a un kick, en % | 98 | 9 | 77 | 71 | 37 | 83 | 50 | 63 | 75 | 50 |
| 808 sans kick, en % | | 15 | 25 | 11 | 14 | 48 | 10 | 4 | 28 | 17 |

- La 808 joue aussi sous le contretemps de la 2e mesure (pas 24) : 29 %.
- L'écart entre deux kicks : **6 doubles croches** le plus souvent (85 écarts sur environ 205), puis 12, 8, 2, 4 et 14.
  Mais ces écarts viennent surtout des places elles-mêmes : face à des tirages place par place, 6 ne pèse que 1,2 fois plus, 2 et 12
  0,8 fois. L'enchaînement des kicks compte donc peu.
- Par cellule : 4 à 5 kicks (quartiles 3 et 5), 5 notes de 808 en médiane.
- Hauteur de la 808 : 54 % sur la note la plus jouée.

## Trap : la forme sur 8 mesures

À la maille de deux mesures, toute la batterie ensemble (sans la 808) :

| Forme | American Dream (12) | Uzi (56) |
| --- | --- | --- |
| A B A C (le plus souvent, seule la 8e mesure change) | **6** | 3 |
| A B A B | 3 | **29** |
| A B C D | 1 | 12 |
| A A A A | 0 | 8 |
| autres (A B C B, A B B B, A B A A, A A B A, A B B C) | 2 | 4 |

- À la maille d'une mesure, les plus fréquentes : A B C D A B C E et A B C D A B C D (Dream), A B C D A B C D puis
  A B A C A B A C (Uzi).
- À la maille de quatre mesures : 3 boucles sur 12 (Dream) et 37 sur 56 (Uzi) répètent leurs quatre premières mesures à l'identique.
- **A revient presque tel quel** : 4 % des coups changent entre les cellules 1 et 3 (3 % chez Uzi).
- **B n'est pas une copie de A** : la moitié à deux tiers des kicks changent entre les cellules 1 et 2 quand elles diffèrent.

Part des morceaux où la piste change :

| Piste | B différent de A (Dream et Billboard / Uzi) | 4e cellule différente de la 2e |
| --- | --- | --- |
| kick | 75 % / 48 % | 20 % / 17 % |
| 808 | 82 % / 57 % | 41 % / 26 % |
| clap et snare | 37 % / 26 % | 9 % / 14 % |
| charleston | 40 % / 56 % | 6 % / 6 % |
| ouverte | 31 % / 19 % | 12 % / 7 % |
| perc | 37 % / 31 % | 25 % / 5 % |

**La fin de phrase.** Entre les deux moitiés, les changements tombent surtout dans la 8e mesure : 9 sur 15 pour le kick,
18 sur 33 pour la 808, tous (10 sur 10) pour le clap et la snare. Ce sont des ajouts (808 sur 14, 10, 8 ; snare sur 2, 12, 13).

## Trap : le reste

- Contretemps sur le 3 dans tous les morceaux retenus, une fois le tempo compté à mi-vitesse.
- Coups d'appel de la snare, par cellule : aucun 51 %, 14 9 %, 18 6 %, 14 et 18 6 %, 18 et 30 5 %, 30 5 %.
- Charleston : croches 14 morceaux, dense 15, noires 3. Roulements : aucun dans la moitié des morceaux, sinon 2 à 8 en 8 mesures ;
  ils partent de 12, 4, 0, 8, puis 6.
- Perc : 8 morceaux sur 32 (29 % chez Uzi). Ouverte : 16 sur 32, environ une par mesure. **L'oreille de l'utilisateur la veut plus
  rare** (trap 7) : l'écart est connu, le moteur suit l'oreille.

## Memphis des années 90 : ce qu'on n'a pas

Aucune batterie MIDI complète du genre dans `tresi-sources` (recherche par noms d'artistes et de ville, puis lecture du kit
`raw-phonk` : ses fichiers sont des cloches ou des mélodies de phonk, ou des batteries de `$uicideboy$`, un autre style).
On a donc seulement :

| Ce qu'on sait | D'où |
| --- | --- |
| quatre grosses caisses, le clap sur le 3, des charlestons en croches, deux cloches | trois projets de tutos lus à l'image (`docs/rythmes/MEMPHIS.md`) |
| le kick change d'une moitié à l'autre pendant que la cloche reste | un seul projet (`m6lXfuxrU6E`) |
| les boucles se répètent presque sans changer ; la variété vient de coupures (charlestons muettes) et de petits effets toutes les 4 ou 8 mesures | [Output](https://output.com/blog/memphis-type-beat), un guide moderne |
| cloches et claves ; clap et snare superposés ; roulement de snare « signature » ; charlestons parfois en triolets ; 135 à 150 BPM | [Splice](https://splice.com/blog/what-is-memphis-rap/), des conseils de production |

Ce que ces sources **ne permettent pas de dire** pour Memphis : la force des liens entre pistes, la part de chaque forme sur 8 mesures,
la densité moyenne, les vélocités, le swing. Le moteur les déclare « non vérifiés ».

## Ce que personne ne nous dit, même pour la trap

- **Les vélocités** : presque toutes les pistes sont plates dans ces kits (29 charlestons sur 32, 17 kicks sur 20). Les forces viennent de la trap 7,
  validée à l'écoute.
- **Le swing** : tout est posé sur la grille ; un retard ajouté par le producteur ne se verrait pas.
- **La forme du morceau entier** : ce sont des boucles.
- **L'effet de l'Énergie** : un réglage de Tresi, sans équivalent dans les sources.
