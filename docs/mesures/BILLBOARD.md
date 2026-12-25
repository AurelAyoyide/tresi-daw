# Mesures : la mélodie contre la batterie, dans le « Billboard Drum Kit »

Mesuré le 2026-12-25 sur le kit gardé hors du dépôt (`Documents/Rendu/tresi-sources/billboard-drum-kit`). Seuls les
chiffres sont ici, jamais les notes.

## Ce que contient le kit

32 morceaux connus de 2018 à 2021 (Drake, Travis Scott, Pop Smoke, DaBaby, Post Malone, Lil Baby…), refaits en MIDI
piste par piste : kick, snare ou clap, charleston, 808 et basse, et pour 30 d'entre eux **les pistes mélodiques du
même titre** (piano, nappe, cordes, lead, flûte, guitare). C'est le premier kit où la mélodie et la batterie viennent
d'un même morceau.

Chaque fichier garde **sa place dans le morceau entier** : la mélodie de l'intro commence à la mesure 1, la batterie
entre plus loin (au pas 384 dans « Dior », à la mesure 25). Pour comparer, chaque piste est repliée sur sa boucle :
depuis la mesure de sa première note, sur 1, 2, 4 ou 8 mesures ; pour chaque rôle, la boucle la plus remplie compte.

## Méthode

Pour chaque titre et chaque place de la mesure (16 doubles croches) : la part des mesures où la mélodie attaque, et
celle où le kick (ou la snare et le clap) frappe. On compare la mélodie d'un titre posée sur **sa** batterie à la
même mélodie posée sur la batterie **des autres titres** : l'habitude de chaque place de la mesure (les temps forts)
est la même des deux côtés, seul le lien propre au morceau change. Le hasard est jugé en mélangeant les batteries
entre les titres (20 000 tirages).

Décaler la batterie d'une mesure dans le même titre ne mesure rien : ses kicks se répètent presque à l'identique
d'une mesure à l'autre.

## Résultats (18 titres qui ont mélodie, kick et snare)

| | Sur sa batterie | Sur celle des autres | Rapport | Chance que ce soit le hasard |
| --- | --- | --- | --- | --- |
| Attaques avec un kick | 1,50 | 1,36 | **× 1,10** | 9 % |
| Attaques sur une snare | 1,16 | 1,15 | **× 1,01** | 45 % |

- La mélodie s'appuie **un peu** sur les kicks de son morceau, au-delà de l'habitude des temps forts. L'écart est
  faible et pas tout à fait sûr.
- Elle **n'évite pas** la snare, et ne la cherche pas non plus.
- La piste mélodique mesurée est souvent le sample ou la boucle d'instrument (piano, cordes), pas une ligne de chant.

## Pour Tresi

- `WITH_KICK` passe de 1,3 (une convention) à **1,1** (`crates/tresi-melody/src/lead/grid.rs`), et la règle
  « laisser la place à la snare » (× 0,6) est retirée : rien ne la soutient.
- Le choix de la batterie sous une mélodie écrite d'abord (`duo::fit`) ne compte plus que les kicks.
- **Pas fini** : 18 titres, c'est peu. À confirmer quand d'autres morceaux complets arriveront.

## Les accords (2026-12-26)

Sur les 29 pistes à accords du kit, contre les 24 boucles d'écoute de chaque style (médianes par boucle ; un accord
est au moins trois notes attaquées ensemble, à une double croche près).

| Source | Changements d'accord par mesure | Notes par accord | Accords différents par boucle |
| --- | --- | --- | --- |
| Billboard | 0,71 | 3,0 | 3 |
| Tresi trap | 0,88 | 3,5 | 4 |
| Tresi rage | 0,57 | 3,1 | 4 |
| Tresi UK drill | 0,75 | 3,0 | 3 |
| Tresi boom bap | 1,00 | 4,0 | 2 |
| Tresi hood trap, super trap | 0,57 | 3,5 | 4 |

L'harmonie de Tresi est proche des vrais morceaux : rien à changer. Le boom bap change d'accord à chaque mesure
entre deux accords de quatre notes (des septièmes), ce qui est l'usage du genre. Ce n'est pas mesuré ici : le kit
n'a pas de boom bap.
