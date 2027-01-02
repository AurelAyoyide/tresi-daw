# Le moteur unique

Un seul moteur (`crates/tresi-rhythm/src/maker/`) compose comme un beatmaker, dans un ordre fixe. Décidé le 2027-01-02. Il joue
la trap (`trap-9`) et la Memphis (`memphis-5`), validées à l'écoute le 2027-01-02 et versions par défaut. Les anciens moteurs
jouent tout le reste. La migration des autres styles est décidée ; son ordre est dans `docs/REGLES.md`.

## Comment il compose

Chaque étape lit les précédentes.

1. **L'idée** : la forme, la famille de grosse caisse, la manière de la charleston.
2. **Le kick et la basse, ensemble** : douze kicks tirés, un choisi ; puis la basse, note par note.
3. **Le contretemps et ses appels**, jamais sur un kick.
4. **La charleston** et ses roulements.
5. **Les couleurs** : une cloche qui répond, une ouverte et une percussion rares dans les trous.
6. **L'histoire sur 8 mesures** : B répond à A, A revient parfois retouché, la huitième mesure finit la phrase.
7. **Huit essais au plus**, notés. Le premier sans faute gagne, sinon le meilleur.

Le hasard vient toujours de la graine et ne choisit qu'entre des options de la fiche. Même code, même boucle.

## Ajouter un style

Écrire une fiche `Sheet` dans `src/maker/data/`, puis l'ajouter à `SHEETS`. Chaque champ est obligatoire et porte sa preuve
(`Measured`, `Read`, `Heard` ou `Unverified` avec la raison) : en oublier un ne compile pas. La porte (`maker/gate.rs`) refuse
ensuite un son sans source, une preuve vide, une forme non tenue, une erreur connue, une note sous 85 et trop peu de variété.
`tests/maker_barrieres.rs` essaie chaque refus sur un mauvais cas. Une fiche sans `validated_on` s'écoute
avec son code, mais n'est jamais la version par défaut.

Un nouveau style ne peut pas passer à côté : `tests/hors_moteur.txt` gèle les 130 styles des anciens moteurs, et la CI compare
cette liste à celle de `main`. Elle ne peut que raccourcir.

Sa carte d'identité (`docs/cartes/<préfixe>.md`) dit quels sons appartiennent au genre : obligatoire (dans chaque boucle), possible (parfois, ou pas
encore joué) ou interdit, avec une source par son. « Interdit » demande une source qui le dit ; sinon, écrire « aucun connu ». Un son qui n'a
pas de piste dans Tresi s'écrit avec la piste « aucune » (`tests/cartes.rs`).

## La note

Seize dimensions, de 0 à 100. Le total est le milieu entre la moyenne et la pire : une dimension ratée suffit à faire tomber la
boucle. Elle se calcule sur la boucle finie, donc aussi sur les anciennes versions.

| Boucles | Reçues (85 ou plus) |
| --- | --- |
| trap 7, les quatre boucles jugées « c'est carré » | 4 sur 4 |
| trap 7, 200 graines | 146 sur 200 |
| Memphis 3, 200 graines | 200 sur 200 |
| Memphis 4, 200 graines | 180 sur 200 |
| onze dégâts volontaires, 100 graines chacun, sur trap 7, trap 9, Memphis 3, 4 et 5 | 2 sur 100 au plus |

Avant sa validation, la Memphis 4 ne passait que 90 fois sur 200 : la note refusait deux réponses de cloche qu'elle ne
connaissait pas. L'oreille les a validées, la fiche les admet donc, sans les jouer. **La note apprend de l'oreille, elle ne la
devance pas.**

Les coûts ont été réglés pour que les boucles validées passent : ce tableau montre que la note sépare les deux groupes, pas
qu'elle les a devinés. Les trap 7 refusées jouent surtout 7 ou 8 kicks en deux mesures (les morceaux : 3 à 5) ou des roulements
partis hors d'une croche. **Comme le moteur garde l'essai le mieux noté, ses propres boucles ont presque toujours 100 : cette
note est un garde-fou, pas une preuve de qualité.**

## Les pilotes face aux versions validées

600 graines par version, mesures hors de la note : `cargo run -p tresi-rhythm --example comparer_pilotes -- trap 7 9`.

| Trap | trap 7 (validée) | trap 9 (validée) | Vrais morceaux |
| --- | --- | --- | --- |
| écart moyen des places du kick aux 17 morceaux | 10,8 points | 3,1 points | 0 |
| kicks en deux mesures | 4,9 | 4,0 | 3 à 5 |
| notes de 808 en deux mesures | 5,6 | 4,7 | environ 5 |
| boucles avec percussion | 59 % | 38 % | 25 à 29 % |
| mesures différentes sur 8 | 5,6 | 5,1 | pas compté |
| lignes de kick différentes sur 600 | 597 | 543 | |

La trap 9 est plus proche des morceaux mesurés, mais sa fiche vient de ces mêmes morceaux : c'est attendu, et cela ne dit pas
qu'elle sonne mieux. Elle est un peu moins variée que la trap 7. L'utilisateur l'a validée à l'écoute le 2027-01-02.

| Memphis | memphis 3 (validée) | memphis 4 (validée) | memphis 5 (validée) |
| --- | --- | --- | --- |
| mesures différentes sur 8 | 3,3 | 7,5 | 5,1 |
| la grosse caisse change de A à B | 0 % | 41 % | 50 % |
| la grosse caisse change à la fin | 0 % | 67 % | 69 % |
| lignes de kick différentes sur 600 | 4 | 199 | 223 |

**Face à la Memphis 4, sa vraie référence, les mesures ne montrent rien de mieux.** La 5 joue un peu plus de lignes de kick (223
contre 199), mais moins de mesures différentes dans une boucle (5,1 contre 7,5). Les deux ont la même densité et les mêmes
sources. Aucune batterie Memphis complète n'existe pour dire laquelle est la plus fidèle, et les guides lus disent que ces
boucles se répètent beaucoup. L'utilisateur a écouté la 5 et l'a validée le 2027-01-02 (« c'est bon ») : elle devient la version
par défaut.
