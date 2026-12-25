# Les vraies mélodies contre celle de Tresi (2026-12-26)

À l'écoute (2026-12-25), la mélodie de Tresi sonnait « basique ». Cette page mesure pourquoi, en comparant la ligne
du dessus des vraies mélodies des kits du 2026-12-25 (`KITS-2026-12-25.md`) à celle de 24 boucles d'écoute par style.

## Les sources

| Source | Fichiers | Genre | Sûr ? |
| --- | --- | --- | --- |
| Billboard, morceaux de trap titrés (21 Savage, Drake, Lil Baby, Travis Scott…) | 34 leads à une note | trap | oui : titres et artistes |
| JRHITMAKER (déjà mesuré, `JRHITMAKER.md`) | 99 | trap | oui |
| pxnk0r collection vol. 2 | 429 | trap probable (même famille que Misraith) | non |
| Misraith | 25 | trap, d'une scène plus jeune (page du kit) | oui, mais gardé à part |
| Smash29k (leads) | 7 | inconnu | non |

Règle du projet : on ne règle un style que sur une source sûre. Seule la trap est réglée ici (Billboard). Les sources
inconnues servent seulement à voir ce que **toutes** les vraies mélodies font, quel que soit le genre.

## Ce qui a été mesuré

Médianes par fichier, la ligne du dessus seulement (la note la plus haute à chaque attaque), sur la boucle repliée.

| Mesure | pxnk0r | Misraith | Smash29k | Billboard trap | JRHITMAKER | Tresi trap avant | Tresi trap après |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Attaques par mesure | 5,5 | 5,0 | 3,0 | 3,5 | 4,5 | 2,0 | 2,9 |
| Silence | 4 % | 19 % | 49 % | 12,5 % | 6 % | 59 % | 49 % |
| Notes répétées | 0 % | 4 % | 17 % | 3 % | 0 % | 22 % | 9,5 % |
| Sauts de 5 demi-tons ou plus | 45 % | 24 % | 21 % | 7 % | 54 % | 18 % | 16 % |
| Étendue (demi-tons) | 15 | 14 | 8 | 9 | 23 | 8 | 10,5 |
| Changements de sens | 57 % | 47 % | 32 % | 50 % | 59 % | 33 % | 42 % |
| Mesures rejouées note pour note | 75 % | 75 % | 50 % | 50 % | 50 % | 25 % | 37,5 % |
| Notes suivies d'un silence | 3,5 % | 34 % | 33 % | 0 % | 6 % | 69 % | 66 % |

En secondes, sur les 34 leads de trap de Billboard : **1,76 attaque par seconde**, durée médiane **0,24 s**, 50 % de
notes d'une croche ou moins, aucune note de deux temps, 9 % de silence. Tresi trap avant : 1,17 attaque par seconde
et 59 % de silence. Après : 1,71 attaque par seconde, 0,24 s, 50 %, mais encore 49 % de silence.

## Ce que ça dit

Toutes les vraies sources sont d'accord sur quatre points, et Tresi était à côté sur les quatre :

1. **Elles changent de note à presque chaque attaque** (0 à 4 % de notes répétées, 17 % pour Smash29k). Tresi en
   rejouait 17 à 25 %.
2. **Elles jouent lié** : peu ou pas de silence entre deux notes d'une phrase. Tresi laissait un trou derrière plus de
   la moitié des notes.
3. **Elles bougent plus** : plus de changements de sens, une étendue plus large.
4. **Elles se répètent plus** : la moitié ou les trois quarts des mesures rejouent une mesure d'avant note pour note.

## Ce qui a changé dans le moteur

- **Moins de notes répétées.** Un pas dans la gamme rejoue la même note 3 fois sur 100 (12 avant). Sur un appui,
  rejouer la note d'avant coûte autant que s'en éloigner de quatre demi-tons. Une retouche (accord, frottement,
  emprunt) qui retombe sur la note d'avant prend la note de l'accord la plus proche. Les notes reprises d'une phrase
  d'avant et la dernière note d'une phrase ne sont pas touchées.
- **Les silences au vrai tempo.** Une mélodie à mi-vitesse (au-dessus de 115 BPM en trap) se compose sur des cases de
  deux doubles croches. L'entrée de la phrase et le souffle de fin se comptaient en cases, donc doublaient. Ils se
  comptent maintenant en doubles croches du vrai tempo. En rage, le silence passe de 42 à 32 %.
- **La trap suit Billboard** (PAS FINI) : 1,76 attaque par seconde, 0,24 s, 50 % de notes courtes, 2 % de notes
  longues. La fiche suivait JRHITMAKER (1,24 attaque, 0,3 s).
- **Une mélodie en arrière du temps se tire une fois par boucle**, pas pour chacune des 8 versions comparées. Avant,
  le tri écartait les versions en arrière quand la mélodie devenait plus dense (18 % au lieu de 31 %).

## Ce qui n'a pas marché, et ce qui reste

- **Jouer plus lié en allongeant les notes** (chaque note tient jusqu'à la suivante, ou relâchée à 95 % au lieu de
  75 %) : les notes deviennent trop longues pour la durée médiane mesurée (0,52 s au lieu de 0,31 en UK drill). Les
  vraies mélodies sont liées **parce qu'elles enchaînent des traits rapides** : durées courtes et collées. Pour y
  arriver, il faut que le rythme du lead écrive des traits de doubles croches, pas qu'on allonge ses notes. C'est le
  prochain gros chantier, à juger à l'oreille.
- **Le silence de la trap reste à 49 %** contre 9 % chez Billboard, pour la même raison.
- **Les mesures rejouées note pour note** : les vraies sources en ont 50 à 75 %, parce qu'un lead de kit est fait
  pour tourner en boucle. À l'écoute, l'utilisateur ne veut pas de ces copies (« ça fait type beat », 2026-12-26) :
  c'est son oreille qui décide, pas les kits. Voir plus bas.
- **Hood trap et super trap** ont la fiche de mélodie de l'ancienne trap. Aucune source sûre pour les régler.

## Plus de mesures copiées (2026-12-26)

Une phrase reprise (A) devient A' : même rythme, mêmes notes, sauf une note brève par mesure de batterie, d'un ou
deux degrés, jamais à plus d'une quinte de ses voisines, sur l'accord si elle tombe sur un appui
(`lead::replay::ornament`). La réponse et la phrase variée, qui recopient le début de l'accroche, font de même. Une
reprise transposée n'est déjà plus une copie, elle ne change pas. Le motif rapide de UK drill change l'ordre de ses
notes d'une mesure à l'autre.

Médianes sur 24 boucles par style, mesures de mélodie identiques à une mesure plus tôt :

| Style | Avant | Après |
| --- | --- | --- |
| Trap | 37,5 % | 0 % |
| UK drill | 62,5 % | 12,5 % |
| Rage | 18,8 % | 12,5 % |
| Boom bap | 25 % | 12,5 % |
| Hood trap | 12,5 % | 12,5 % |
| Super trap | 12,5 % | 12,5 % |

Les 12,5 % qui restent sont une mesure sur huit, en général une mesure presque vide. Les tests de reprise comptent
maintenant une phrase A' comme une reprise (`tests/common.rs`, `replays`). La trap reprend une phrase transposée à
10 % (5 % avant) pour rester près du kit (6 mélodies sur 100).

**La batterie, pas encore touchée.** Ses cellules de deux mesures suivent l'ordre A B A B' : les mesures 5 et 6
rejouent les mesures 1 et 2. Un quart des mesures de batterie est donc une copie (hood trap : 69 %, super trap :
37,5 %). La changer demande une nouvelle version de chaque moteur de rythme.

## Les traits (2026-12-26)

Toutes les vraies mélodies mesurées enchaînent des **traits** : au moins trois notes liées, à une croche ou moins
l'une de l'autre. Tresi n'en écrivait aucun en trap, en rage ni en UK drill : ses notes tirées une à une sur les cases
les plus appuyées tombaient rarement côte à côte.

Médianes par fichier ; un trait compte au moins 3 notes, sans silence d'une double croche entre elles.

| Mesure | pxnk0r | Misraith | Smash29k | Billboard trap | JRHITMAKER | Tresi trap avant | Tresi trap après | Tresi UK drill avant | Tresi UK drill après |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Notes dans un trait | 67,5 % | 36 % | 54,5 % | 50 % | 62 % | 0 % | 50 % | 0 % | 60 % |
| Traits par 8 mesures | 4,0 | 2,0 | 4,4 | 4,0 | 6,0 | 0 | 4,1 | 0 | 2,0 |
| Notes détachées | 3,5 % | 34 % | 33 % | 0 % | 6 % | 63 % | 50 % | 58 % | 58 % |

Ce qui change (`lead::run`) : une phrase aux notes neuves enchaîne un trait à la part de la fiche (`run_percent`) :
de 3 à 5 notes, une croche du vrai tempo l'une de l'autre, jamais piquées, le départ tiré selon le poids des cases.
Le trait prend sa place dans les attaques de la phrase (la vitesse ne change pas) et en laisse toujours au moins
deux libres : sans elles, toutes les phrases d'une boucle prenaient le même rythme. En mi-vitesse, des croches qui
se suivent ne comptent plus comme des doubles croches (la règle des trois doubles croches de suite au plus).

- **Trap** : 80 % (Billboard, source sûre). Comme deux phrases tombent plus souvent sur le même rythme, la part des
  boucles qui gardent le rythme de l'accroche partout passe de 29 à 18 % pour rester près du kit.
- **UK drill** : 80 %, PAS FINI (aucune mélodie sûre de UK drill).
- **Rage, hood trap, super trap** : 0. Leurs phrases ont trop peu de notes (2 à 4) pour un trait qui en laisse deux
  libres. Leur mélodie ne change pas.
- **Boom bap** : 0. Jugé « parfait » à l'écoute ; il enchaîne déjà des notes rapprochées (26 % dans un trait).

Ce qui reste : le **silence** (44 % en trap contre 12,5 % chez Billboard) et les notes détachées viennent maintenant
surtout des trous entre les traits : Tresi joue 3 attaques par mesure en trap, les vraies mélodies 3,5 à 5,5.

Scripts de mesure : hors du dépôt (`leads.py`, `bbfeel.py` dans le dossier de travail), sur les kits extraits dans
`tresi-sources/`.
