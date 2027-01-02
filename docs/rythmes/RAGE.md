# Rythmique : la rage (finie le 2026-12-24)

> Document de conception repris du projet web Tresi le 2026-12-23. Les chemins `src/…` et `tests/…` y désignent
> l'ancien moteur JavaScript de ce projet, qui sert de référence ; ici, le style vit dans
> `crates/tresi-rhythm/src/styles/rage/`.

> **État : finie le 2026-12-24** (voir l'écoute plus bas). Avant : un seul kit mesuré (décidé avec l'utilisateur le 2026-12-23). Le style est dans la page
> Rythmique (`rage-1-…`), marqué `unfinished: true` dans `src/rhythm/rhythm-styles.js`. Il faut au moins un ou
> deux autres kits de rage, de préférence avec des MIDI de batterie, avant de le dire fini. Il n'a pas encore été
> validé à l'écoute.

> **Écoute du 2026-12-24** : l'utilisateur a comparé avec des type beats de rage. « La seule différence, c'est au
> niveau de la mélodie de synthé ; sinon la rythmique, je pense qu'on l'a. » La rythmique tient donc à l'oreille,
> kick compris ; l'écart est dans la mélodie (le lead de synthé de la rage), à traiter dans le chantier de la
> mélodie. L'utilisateur l'a dite finie le même jour.

La rage underground actuelle (Che, Boolymon, 2hollis, Pink) : une base de trap, plus dure et plus électronique.
Le genre est né en 2021 avec « Miss the Rage » (Trippie Redd et Playboi Carti), un mélange de trap et d'EDM. Ce qui
la distingue de la trap tient surtout aux **sons** (kick et 808 saturés, 808 longues, gros synthés), beaucoup moins à
la place des coups. Elle n'est **pas** rangée dans la trap de base : elle a son propre moteur
(`src/rhythm/rage-rhythm.js`) et son propre kit de sons.

## Rage, version 4 : au moteur unique (à écouter)

`rage-4` : la même batterie que la version 2, relevée sur 2 000 boucles et jouée par le moteur commun, avec une histoire sur 8 mesures.
Les frisés de charleston vont deux fois moins vite. La 2 reste validée et jouée par défaut.

## Kits mesurés

| # | Kit | Date | Ce qu'on en a tiré | Licence |
|---|---|---|---|---|
| 1 | GoSipGreen Stash Kit Vol. 1 (RENAI et avntgrd, 2026), gratuit | 2026-12-23 | 19 MIDI de batterie à 141-146 BPM, 91 sons isolés | aucune licence générale ; un mot « faites des trucs, taguez-nous » ; le dossier des boucles et samples est marqué « NOT ROYALTY FREE », il n'a pas été ouvert |
| 2 | « POSE FOR THE PIC » de che (BABYXPROD et BANGTOZZY) | 2026-12-24 | la batterie complète d'un morceau titré, 140 BPM, 10 MIDI (`docs/mesures/CHE-POSE-FOR-THE-PIC.md`) | aucune ; gardé hors du dépôt, seuls les chiffres sont ici |

Le kit se présente lui-même « dans le style de Che, Boolymon, 2hollis, Pink ». Il contient aussi 6 MIDI à 103 BPM
(dont une snare dembow, du reggaeton), 3 à 121 BPM et 6 MIDI de mélodie : **pas utilisés** pour la rage.

Seules des moyennes sont gardées ; aucun motif ni aucun son n'est recopié. Les fichiers extraits ont été supprimés après
la mesure.

## Ce que dit le kit 1 (MIDI de batterie à 141-146 BPM)

Chaque MIDI fait 8 mesures : une phrase de 4 mesures jouée deux fois, la 2e mesure de chaque paire varie.

| Élément | Mesure |
|---|---|
| Clap | sur le 3 de chaque mesure (pas 8) ; coups en plus surtout dans la 2e mesure d'une paire, sur 12, 14, 6 ou 4 |
| Snare | à part du clap : un coup sur le 2 une mesure sur deux ; un roulement en doubles croches qui monte |
| Charleston | trois manières : clairsemée (trois doubles croches sur le 1 puis 1 à 3 croches, ~5 coups par mesure) ; croches avec des frisés de 4 coups dans une double croche sur le 2 et le 4, une mesure sur deux ; croches avec une rafale de trois doubles croches (~9 coups par mesure) |
| Ouverte | une par paire de mesures (0,6 à 1,2 par mesure), surtout sur le pas 0, puis 4, puis 6, 8, 10, 12 |
| Perc et rim | rares (~0,5 par mesure), surtout sur le pas 12 de la 2e mesure |
| 808 | ~2,7 notes par mesure, toutes sur des croches ; une note longue sur le 1, puis des relances sur 12 et 14 ; hauteurs : fondamentale, puis quinte (+7), +2, +3, +8 |
| Kick | **pas de MIDI de kick dans le kit** |

Sons isolés (médianes) : kick saturé (18 % des échantillons écrêtés), ~180 ms, ~55 Hz ; 808 saturée, médiane 3,4 s ;
clap ~120 ms, 6,6 kHz ; snare ~65 ms, 4,9 kHz ; charleston ~80 ms, 8,3 kHz ; ouverte ~400 ms ; rim ~55 ms, 1,9 kHz.

## Ce que dit le kit 2 (un morceau titré, 2026-12-24)

Il confirme le kit 1 et le moteur rage 1, sans rien qui demande une rage 2 :

| Élément | Kit 2 | Rage 1 |
|---|---|---|
| Clap / snare | sur le 3 de chaque mesure, coups en plus sur 14 et 2 | sur le 3, coups en plus sur 12, 14, 6, 4 |
| Charleston | 8,5 coups par mesure, croches et doubles croches | trois manières, ~5 ou ~9 coups par mesure |
| Ouverte | une par mesure environ | 0,6 à 1,2 par mesure |
| 808 | 3 notes par mesure, sur les croches, tenues ; fondamentale, sixte mineure, quinte | ~2,7 par mesure ; fondamentale, quinte, +2, +3, +8 |
| Kick | **aucune piste de kick** | un kick sous chaque départ de 808 |

Un seul morceau ne fait pas une statistique : le kit 2 compte comme un contrôle. Il ne tranche pas la question du
kick : le grave tient sur la 808 seule (ou son échantillon porte l'attaque).

## Ce que fait le moteur rage 1

- 8 mesures, cellules de 2 mesures A B A B'. Tempo 130 à 170, 145 par défaut. Sept pistes, comme la trap.
- Les règles du tableau ci-dessus ; l'Énergie ajoute des relances de 808 et de kick, des claps, une ouverte de plus,
  des percs, la charleston en croches avec rafales, et le roulement de snare à la fin.
- Kit intégré `rage` dans `src/rhythm/rhythm-kits.js`, réglé sur les médianes des sons isolés.
- Test : `tests/rhythm/rage-rhythm.test.mjs`.

## Moteur rage 2 : l'ouverte à une seule place (2026-12-26)

Réécoute de quatre boucles de rage 1, les plus risquées selon le contrôleur. La batterie est jugée bonne (« on est
quand même bien dans la trap »), sauf les ouvertes : « l'emplacement… comme si pas dans les temps » sur trois
boucles. Sur la quatrième, la seule ouverte, sur le 1, a plu : « là où il y a le seul open hat, je kiffe ». Une
autre donnait la sensation d'être « dans le temps et en même temps pas dans le temps ».

La lecture des MIDI l'explique : la rage 1 tirait la place de l'ouverte à chaque cellule de deux mesures, parmi six
pas (0, 4, 6, 8, 10, 12). D'une cellule à l'autre, l'ouverte sautait du 1 au contretemps du 2, puis au clap du 3. Le
kit, lui, la joue surtout sur le 1.

La rage 2 (`styles/rage/v2.rs`) tire **une seule place pour toute la boucle** : le 1 (6 fois sur 10), le 2 (3 sur
10) ou le contretemps du 2 (1 sur 10), jamais sur le clap. Elle la répète à intervalle fixe : une seule fois sur la
mesure 3 (le cas aimé), toutes les quatre mesures, ou toutes les deux mesures. La charleston fermée ne joue jamais
sous une ouverte. Le kick, le clap, la snare, la perc et la 808 sont ceux de la rage 1 (`tests/rage2.rs`), et les
codes `rage-1-…` rejouent leur boucle.

**Validée à l'écoute le 2026-12-26** sur les quatre mêmes boucles, refaites en rage 2 : « c'est carré ».

## Ce qui manque (à faire avec le prochain kit de rage)

1. **Le kick** : le moteur le colle aux départs de la 808, parce que le kit 1 n'a pas de MIDI de kick. C'est une
   supposition. Le kit 2, un morceau titré, n'a pas de kick non plus : la 808 y tient le grave seule. Un kit avec un
   MIDI de kick (ou des stems) dira si le kick est là.
2. **Le tempo** : les kits sont à 140-146 BPM. Les boucles « rage » qu'on trouve en ligne vont jusqu'à 150-165. Garder
   130 à 170 tant qu'on n'a pas d'autre mesure.
3. **Les glissés de 808** : les MIDI du kit n'en ont pas (ou pas lisibles). Le moteur en met peu, comme la trap.
4. **Le son** : seuls les sons isolés d'un kit ont réglé le kit intégré. Ce qui fait la rage (les synthés, la
   saturation du mix) n'est pas dans la batterie.
5. **L'écoute** : l'utilisateur ne l'a pas encore validé dans FL Studio.
6. **Les mélodies** : la rage existe dans le moteur de mélodie (style `pluggRage`). Les 6 MIDI de mélodie du kit ont été
   mesurés (moteur 47) : les accords passent de 3 voix sur 9 demi-tons à 4 voix sur ~16 (kit : 4 à 6 voix, ~20), le tempo
   monte à 170. Reste à faire : accords encore moins larges et moins enrichis que le kit (25 % contre 72 %).

## Quand l'utilisateur apporte un nouveau zip de rage

1. Lire la licence avant d'extraire. Gratuit ou acheté, pas un pack payant piraté. Splice et Loopmasters
   interdisent l'analyse par IA.
2. Extraire **seulement** les MIDI et les sons de batterie dans un dossier vide hors du projet ; lancer Python avec `-I`.
3. Mesurer les mêmes choses que le tableau ci-dessus, garder seulement les moyennes, puis supprimer l'extraction.
   Ne pas supprimer le zip : c'est l'utilisateur qui le fait.
4. Ajouter une ligne au tableau « Kits mesurés », mettre à jour les mesures et la liste « Ce qui manque ».
5. Si les règles changent : moteur rage 2 (`RAGE_ENGINE_VERSION`), les codes `rage-1-…` doivent rejouer leur boucle
   à l'identique (garder la version 1 comme la trap garde ses versions).
6. Quand il y a assez de kits et que l'utilisateur a validé à l'écoute : retirer `unfinished`, mettre l'état « validé »
   dans `docs/RYTHMIQUE-FEUILLE-DE-ROUTE.md` et en tête de ce document.
