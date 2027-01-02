# Memphis : deux styles

Le nom « phonk de Memphis » couvre deux sons ; l'utilisateur a demandé les deux (2026-12-31).

| Style | Code | Tempo | Le son |
| --- | --- | --- | --- |
| Memphis rap (années 90) | `memphis-5-…` | 130 à 160 (144) | Three 6 Mafia, Tommy Wright III, DJ Squeeky |
| Phonk sombre | `phonk-2-…` | 104 à 140 (112) | `$uicideboy$` |

Dans les deux : mi-vitesse, clap seul sur le 3, charleston en croches, 808 sur la grosse caisse. Des rafales seulement
dans la phonk sombre.

## Phonk sombre, version 5 : au moteur unique (à écouter)

`phonk-5` : les ingrédients de la version 4, tirés à part comme avant, avec une vraie fin de phrase. La 4 reste validée et jouée par défaut.

## Memphis rap (années 90)

Grilles lues à l'image (piano roll ou channel rack), un modèle par grille. Pas sur 16 : le pas 0 est le 1.

| Modèle | Source | Grosse caisse (mesure 1, mesure 2) | Cloche |
| --- | --- | --- | --- |
| 1 | `Pj2TSdcG8yc` (104 k, 144 BPM), « From Scratch: Memphis rap » | 0, 12, 14 · 2, 6, 12 | non |
| 2 | `SmgGO_wgh6I` (50 k, 74 BPM droit), type Three 6 Mafia | 0, 6 · 2, 6 | non |
| 3 | `m6lXfuxrU6E` (417 k, 69 BPM droit), première moitié | 0, 4, 14 · 6, 10, 14 | 0, 6, 12 · 2, 8 |
| 4 | le même, seconde moitié | 0, 4, 6, 14 · 2, 4, 14 | 0, 6, 12 · 2, 8 |

Tempos des instrumentales d'époque, mesurés au spectre (comptés droit) : « Lock Down » 72, « Break Da Law » 79,
« Ridin N Da Chevy » 67, « Sippin on Syrup » 68, « Meet Yo Maker » 70, « Drive By » 74, « Murda in the 1st Degree » 71
(peu net).

## Version 2 des années 90 (`memphis-2`)

À l'écoute (2026-12-31), la version 1 « sonnait trap ». Changements : plus de rafales de charleston, la cloche dans
chaque boucle, une charleston ouverte dans une boucle sur deux (rack « DJ Squeeky », `0kCXV8Yo5W4`), 808 sans glissé.
Les grosses caisses ne changent pas. Cloche : tous les trois pas pour les modèles 3 et 4 (leur source) ; pour les
modèles 1 et 2, le MIDI « Shake It, Move It » du kit local (une phonk récente, pas une source d'époque). Ce que
disent les guides (Splice, Output) : cloche et claves, charleston plus simple que la trap, boucle courte répétée.
Le reste du son Memphis est dans les timbres (boîte à rythmes, cassette), qu'un MIDI ne porte pas.

## Phonk sombre (`$uicideboy$`)

| Modèle | Source | Grosse caisse (mesure 1, mesure 2) |
| --- | --- | --- |
| 1 | MIDI « LULLABY » (kit local `raw-phonk`) | 0, 6, 12 · 4 |
| 2 | MIDI « RUNNIN' THRU THE 7TH » | 0, 10, 12 · 4, 10, 12 |
| 3 | MIDI « PARI$ » | 0, 2, 4, 6, 12 · 4, 12 |
| 4 | tuto `EBiSHpqXMno` (30 k) | 0, 6, 12 · 0, 10, 14 |
| 5 | tuto `D7F1EQ1jmK8` (75 k) | 0, 6, 12 · 2, 4 |

Tempos mesurés au spectre : « Paris » 106, « Kill Yourself (Part III) » 106, « Antarctica » 106, « …And to Those I
Love » 114 (les MIDI disent 108 à 115). La version 1 (`phonk-1-…`, moyennes de kits, cloche) reste rejouable.

## Ce qui n'est pas vérifié

- Les coups exacts des vraies chansons : le spectre confirme le tempo, pas la grille (voix et samples mêlés).
- La charleston des modèles 2 à 4 des années 90 : écrite en croches, lue dans un seul projet et demi.

## Validation (2027-01-01)

`memphis-2` est validé à l'écoute : l'utilisateur, après avoir comparé avec des « type beats » sur YouTube, le juge
« très proche, sinon c'est ça ». La phonk sombre (`phonk-2`) est validée le même jour sur décision de l'utilisateur, sans nouvelle écoute (la
première « sonnait trap » et il dit ne pas connaître le genre) : à corriger sur les retours des utilisateurs.

## Version 4 (validée le 2027-01-02)

`memphis-4` : les quatre grosses caisses, les charlestons et les deux phrases de cloche déjà lues, avec une forme
(`FORME.md`). Deux cloches de plus sont écrites d'après ces phrases (une mesure, puis une réponse plus courte). Pas de
roulement. La version 3, validée, répétait ses deux mesures.

## Version 5 : le moteur unique (validée à l'écoute le 2027-01-02, version par défaut)

`memphis-5` est composée par le moteur unique (`MOTEUR-UNIQUE.md`) : mêmes grosses caisses, mêmes cloches et mêmes sons que la
version 3. La grosse caisse répond en B, la charleston ou le kick se coupe en fin de phrase. **Cette histoire sur 8 mesures est
supposée** : aucune batterie Memphis complète n'existe dans les sources. Une version 5 écrite dans `world` prendrait ce numéro :
un test le refuse. Les codes `memphis-1-…` à `memphis-4-…` rejouent toujours leur boucle.

## Phonk sombre, version 4 (validée le 2027-01-02)

`phonk-4` : les cinq grosses caisses et les charlestons lues, avec une forme (`FORME.md`). Une ouverte en accent et une cloche
rare (une boucle sur cinq) s'ajoutent : les sources `$uicideboy$` n'ont pas de cloche, le reste du genre en est plein. La
version 3, validée, ne changeait que son kick.
