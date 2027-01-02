# Famille afro (validée à l'écoute le 2026-12-27, sauf le zouglou et l'azonto)

Un shaker qui balance, un rim ou une charleston sur le tresillo, des congas dans les trous. Moteur commun, fiches
dans `crates/tresi-rhythm/src/world/data/afro.rs` (versions 1), `afro2.rs` (versions 2 et afro-pop française),
`afro3.rs` (afrobeats 3 et 4), `afro4.rs` (afroswing 3), `afro5.rs` (afro trap 3), `afro6.rs` (afrobeats classique), `afro7.rs` (afro-pop 2), `afro8.rs` (coupé-décalé) et `afro9.rs` (zouglou).

| Style | Code | Tempo | Ce qui le distingue |
| --- | --- | --- | --- |
| Afrobeats | `afrobeats-4-…` | 95 à 118 (100) | kick à chaque temps, rim sur 0, 3, 6, 8, 11, 14, congas sur 6 et 14, percs sur 2 et 10 qui esquivent le kick, shaker dense (trois doubles croches par temps) dont la croche du milieu part en avance ; ni clap, ni caisse claire, ni charleston ; une 808 aérée |
| Afroswing (et le « bounce » nigérian) | `afroswing-3-…` | 88 à 112 (100) | kick 0 et 6 (10 parfois, 14 dans la seconde mesure), rim sur 3 et 12, clap sur le 4 dans 6 boucles sur 10, charleston rare (0, 6, 10, 14) et un ou deux roulements, charleston ouverte sur le 10 de la seconde mesure, shaker 10 et 11, percs 1, 7, 8, 14 ; droit ; basse longue au 1, reprises au 6 et au 14 |
| Afro trap | `afrotrap-3-…` | 95 à 130 (122) | plus rapide (MHD), kick à chaque temps (11 et 14 en fin de phrase), clap sur la clave 3, 6, 10, 12 (0 souvent), shaker toujours là (2, 3, 6, 7…), bambou sur les contretemps 2, 6, 10, 14, charleston en croches dans 6 boucles sur 10, sans roulements ; basse rare et longue |
| Afrobeats classique | `afrobeatsclassique-1-…` | 95 à 112 (102) | 2014-2018 (« Fall », « Ojuelegba », « Pana ») : clap empilé sur la clave 0, 3, 6, 10, 12, kick 0 et 12 (6 et 10 souvent), shaker serré, ouverte sur 6, bongo 6 et 14 ; basse tenue par demi-mesure |
| Afro-pop française | `afropop-2-…` | 85 à 105 (95) | kick à chaque temps (« comme dans la techno »), clap 3 et 6 sûrs, 11 et 14 souvent, seconde caisse claire douce sur 10, shaker serré (2, 3, 6, 7…), charleston sur le tresillo une boucle sur deux ; droite, basse à elle (supposée) |
| Coupé-décalé | `coupedecale-1-…` | 128 à 150 (135) | kick à chaque temps, rim et caisse claire sur la clave doublée 0, 3, 6, 7, 10, 12, notes douces entre, conga et claquement en croches pointées (le pas 1 joué une demie ou trois quarts de pas en retard), roulade en fin de phrase ; basse supposée |
| Zouglou | `zouglou-1-…` | 100 à 118 (109) | kick à chaque temps, rim et caisse claire 3, 6, (7), 10 puis 0, 3, 6, (7), 10, percussion sur la clave 0, 3, 6, 10, 12, tam-tam et congas rares ; plus lent et plus droit que le coupé-décalé ; basse supposée |
| Azonto | `azonto-1-…` | 110 à 128 (120) | afro-pop ghanéen : snare sur le 2 et le 4, toms qui répondent (pas encore relevé) |
| Bongo flava | `bongoflava-1-…` | 90 à 108 (98) | plus lent et plus doux, rim syncopé (pas encore relevé) |
| Champeta | `champeta-1-…` | 105 à 125 (115) | soukous de Carthagène : kick 1 et 3, snare 2 et 4, toms en contretemps (pas encore relevé) |

## Coupé-décalé, version 3 : au moteur unique (à écouter)

`coupedecale-3` : les ingrédients de la version 2, tirés à part comme avant. Le claquement sort de la piste `perc` et prend son nom. La
2 reste validée et jouée par défaut.

## Afro trap, version 4 : au moteur unique (à écouter)

`afrotrap-4` : la même batterie que la version 3, avec une histoire sur 8 mesures. La 3 reste validée et jouée par défaut.

## Afroswing, version 4 : au moteur unique (à écouter)

`afroswing-4` : la même batterie que la version 3, avec une histoire sur 8 mesures. La 3 reste validée et jouée par défaut.

## Afro-pop française, version 3 : au moteur unique (à écouter)

`afropop-3` : la même batterie que la version 2, avec une histoire sur 8 mesures. La 2 reste validée et jouée par défaut.

## Afrobeats classique, version 2 : au moteur unique (à écouter)

`afrobeatsclassique-2` : la même batterie que la version 1, avec une histoire sur 8 mesures. La 1 reste validée et jouée par défaut.

## Afrobeats, version 5 : au moteur unique (à écouter)

`afrobeats-5` : la même batterie que la version 4, avec une histoire sur 8 mesures. La 4 reste validée et jouée par défaut.

## Le zouglou (2026-12-27), source maigre

Le zouglou (Côte d'Ivoire, années 90 : Magic System, Espoir 2000) précède le coupé-décalé, avec « un rythme moins
rapide » (SKT KOSMO). Un seul projet lu, d'un petit producteur : Mister Janoh on the Beat, « Comment faire un beat
zouglou » (`blMl0xqX54c`, 610 vues, 109 BPM), lu dans le rack de FL Studio :

- kick à chaque temps ;
- rim et caisse claire superposés : 3, 6, (7), 10 en mesure 1, 0, 3, 6, (7), 10 en mesure 2 (le 7 collé au 6) ;
- une percussion sur la clave 0, 3, 6, 10, 12 à chaque mesure ;
- un tam-tam rare (2, 5, 10 ; 14 ; 1, 3) et des congas rares (6 ; 11, 12).

C'est la même clave doublée que le coupé-décalé, plus lente, sans les croches pointées. **Le moins sûr** : tout, faute
d'une seconde source (les deux autres vidéos trouvées sont du même producteur, ou une playlist illisible) ; la basse
n'est pas lue. Contrôle de 300 boucles à 109 BPM : aucun défaut, 23 % de mesures répétées.

## Le coupé-décalé (2026-12-27)

**Validé à l'écoute par l'utilisateur le 2026-12-27.**

Né à Paris au début des années 2000 dans les soirées de la Jet Set (Douk Saga, « Saga Cité », 2003), passé en Côte
d'Ivoire, revenu en France en 2025-2026 (Theodora « Miskitoko », Jeune Morty « Ivoire Feeling », Tiakola « Mélo
Décalé »). Deux projets lus, qui s'accordent sur la clave doublée :

| Source | Vues | Ce qu'elle montre |
| --- | --- | --- |
| SKT KOSMO, « Faire une prod coupé décalé », `CDsNLJACdlU` | 37 k | 134 BPM (« 130 à 150 ») ; « un kick tous les temps » ; rim et caisse claire 0, 3, 6, 7, 10, 12 à chaque mesure (lus dans la grille), une seconde caisse claire 3, 6, 7, 10 (12) ; une relance toutes les huit mesures (« des roulades ») ; bongos, toms, shaker, cloche |
| Baris Beats, « Batterie pro coupé décalé à la Elvis Second », `8WcH_bwOdlQ` | 9,7 k | 135 BPM ; caisse claire appuyée 0, 3, 6, 7, 10, 12 (6 et 10 un peu tôt), notes douces entre ; conga 0, 1½, 3, 5½, 8, 9½, 11, 13½ à chaque mesure ; claquement 0, 1¾, 3, 9¾, 12 |

Les demi-pas sont rendus par le décalage du moteur (le pas 1 de chaque temps joue une demie ou trois quarts de pas en
retard), pas par une grille plus fine. **Le moins sûr** : la basse (aucune lue), la cloche de SKT KOSMO (non placée,
laissée de côté), les roulades (approchées par des doubles croches de fin de phrase). Contrôle de 300 boucles à
135 BPM : aucun défaut, 25 % de mesures répétées.

## L'afro-pop française 2 (2026-12-27)

**Validé à l'écoute par l'utilisateur le 2026-12-27.**

La version 1 n'a jamais été écoutée, mais elle avait les deux défauts qui ont fait refuser l'afro trap 2 : une 808
sous chaque kick (`OnKicks`) et un swing de 53, qui retarde les croches du milieu. La version 2 est droite, avec une
basse à elle. Sources :

| Source | Vues | Ce qu'elle montre |
| --- | --- | --- |
| Les beatmakers de « Djadja » (Le Side), « Into the Track », `fsqcRGUnFDM` | 187 k | kick « mouvement droit, comme dans la techno » ; un clap « plutôt afro », un deuxième clap, une ligne de percussions, une ouverte (positions illisibles : clips audio trop petits) |
| « Comment faire facilement une instru pour Aya Nakamura », `ELAK30ob7Bw` | 26 k | kick « à tous les temps » ; caisse claire 3, 6, 11, 14 (pas toutes à chaque mesure) ; seconde caisse claire sur 10 à chaque mesure ; trois boucles de shaker ; une vraie 808 |
| Seventh' Beats, « Aya Nakamura Type Beat » (version 1) | 9,9 k | kick à chaque temps, charleston 0, 3, 6, 8, 11, 14 |
| « Type beat Emma'a x Aya Nakamura » (version 1) | 4,3 k | charleston 3, 6, 9, (12), ouverte sur 14 |

La basse n'est lue nulle part : elle reprend la ligne aérée de l'afrobeats (une note au 1, une reprise au 3 ou
après). Contrôle de 300 boucles à 95 BPM : aucun défaut, rien hors grille, 27 % de mesures répétées.

## L'afrobeats classique (2026-12-27)

**Validé à l'écoute par l'utilisateur le 2026-12-27.**

L'utilisateur a comparé l'afrobeats 4 à « Fall », « Ojuelegba », « Pana » et « Leg Over » : « pas la même technique,
le clap domine ». C'est juste : l'afrobeats 4 suit l'afrobeats récent (« Calm Down », rim et kick à chaque temps),
ces morceaux sont de 2014-2018. D'où un style à part, `afrobeatsclassique` (`afro6.rs`). Trois remakes lus :

| Source | Vues | Ce qu'elle montre |
| --- | --- | --- |
| « Fall » (Davido), Carlos A. Denkey, `7LrIN6ucuSg`, 104 BPM | 129 k | clap et caisse claire empilés sur 0, 3, 6, 10, 12 ; kick 0 et 12 ; charleston rare 5, 7, 8 (10, 12 en mesure 2) |
| « Ojuelegba » (Wizkid), iafrobeatz, `cdmEjhB0hJ4`, 100 BPM | 15 k | kick à chaque temps ; caisse claire 3, 10 (1 en mesure 2) ; bongo 6, 14 ; ouverte 0, 4 ; trois shakers ; basse à la guitare, une note tenue par demi-mesure |
| « Pana » (Tekno), Emerald Pinot, `OjyidFg-nio`, 100 BPM | 3,7 k | kick 0, 6, 10, 12 ; clap, « tak » et une perc empilés sur 0, 3, 6, 10, 12 ; shaker à chaque double croche ; ouverte 6 |

« Leg Over » (DavidAcekeyz, 33 k) et « Come Closer » (28 k) n'ont pas pu être lus : un motif par instrument, sans
grille visible. Le kick « à chaque temps » d'« Ojuelegba » n'est pas repris : il rapproche de l'afrobeats 4.
Contrôle de 300 boucles à 102 BPM : aucun défaut, rien hors grille, 29 % de mesures répétées.

## L'afro trap 3 (2026-12-27)

**Validé à l'écoute par l'utilisateur le 2026-12-27.**

L'afro trap 2 a été refusé (« ne ressemble pas à l'afro », « 808 trop chargée »). Une boucle imprimée montre : une 808
sous chaque kick (36 notes par boucle), des charlestons en croches serrées qui roulent en triolets comme la trap, un
shaker absent et un wood block rare. Sources, lues image par image :

| Source | Vues | Ce qu'elle montre |
| --- | --- | --- |
| Edson Business, remake de « La Puissance » (MHD), `SsNoc7pBuWo`, 123 BPM | 56 k | clap 3, 6, 10, 12 ; mélodie aiguë sur 3, 6, 10, 14 (ce que j'avais pris pour une « 808-conga ») |
| Edson Business, remake de « Ngatie Abedi » (MHD), `6gI_4-AqSFg`, 128 BPM | 34 k | kick à chaque temps ; snare et clap 0, 3, 6, 10, 12 (14 dans la seconde mesure) ; charleston en croches droites |
| Seventh' Beats, `7RutM7bhQRY`, 122 BPM | 36 k | kick à chaque temps, 11 et 14 à la fin des mesures 4 et 8 ; snare 3, 6, 11, 14 ; seconde snare, bambou et wood block sur 2, 6, 10, 14 avec un doublé par mesure (10-11, 2-3, 14-15, 6-7) ; boucle de shaker ; 808 longue, une note toutes les deux mesures |
| Kamal, « INSTRU AFRO Trap », `7uEVGEtTA80`, 122 BPM | 20 k | clave, clap et perc en couche sur 0, 3, 6, 10, 12 ; « checker » (shaker) 2, 3, 6, 7, 10, 11, 14, 15 ; tambourin ; la basse n'entre qu'au refrain |

Contrôle de 300 boucles à 122 BPM : aucun défaut, rien hors de la grille, 8 notes de basse par boucle (36 avant),
27 % de mesures répétées, 2 boucles identiques à celle de la même graine à une autre énergie.

## L'afroswing 3 : le « bounce » (2026-12-27)

**Validé à l'écoute par l'utilisateur le 2026-12-27.**

L'afroswing 2 a été refusé à l'écoute. En imprimant une de ses boucles :

- le swing du moteur (55) retarde la croche du milieu de chaque temps, donc le kick du 6, celui qui fait le rebond,
  et le rim du 3 avec lui ; les projets sont droits ou presque (Jay Cactus : 15 % de swing dans FL, qui ne touche
  que les doubles croches impaires) ;
- la 808 joue sous chaque kick, 20 notes, presque toujours la même ;
- le clap manque dans deux boucles sur trois, le shaker est épars et tiré au hasard.

Le « bounce » nigérian et l'afroswing de Londres ont le même squelette : une seule fiche pour les deux. Sources, lues
image par image (pas 0 = le 1) :

| Source | Vues | Ce qu'elle montre |
| --- | --- | --- |
| Chopstix, producteur de « Last Last » (Burna Boy), `CbbPNTrKyW4`, 88 BPM | 418 k | kick 0, 6 ; caisse (« BIGHEAD… ») 3, 12 ; une boucle de percussions et une de charleston lancées à chaque mesure ; une note de 808 en quatre mesures |
| Vesh Beats, motif « bounce » (Omah Lay), `ElV3AlcgYFw` | 143 k | « kick sur le premier et le septième pas », rim 3, 12, clap 12 (10 et 12 dans la seconde mesure) ; charleston ouverte sur le 10 de la seconde mesure ; 808 sur 0 et 6, une reprise au 14, des notes qui changent ; charleston rare (0, 6, 10 ; 0, 3, 6, 14) et un roulement |
| Jay Cactus, « Afro-Swing Beats for J Hus », `De3kOqSfQSc`, 100 BPM | 65 k | Rim 1 et Rim 2 sur 3 et 12 ; kick 0, 6, 10 (14 une fois) ; charleston « avec parcimonie pour le rebond » (0, 1, 4, 5, 10, 14), notes douces, roulements vers 10 et 11 ; Shaker 10, 11 ; Open Hat sur le 10 de la seconde mesure ; Perc 1 sur 7 et 14, Perc 2 sur le 1, Perc 3 sur 8 ; basse électrique : une note longue au 1, une reprise au 14, un changement au 6, une course rare |
| Seventh' Beats, `GRUGV0Q0zws`, 103 BPM | 24 k | kick 0, 6 puis 0, 6, 11, 12, 14 ; charleston 0, 3, 6, 8, 10, 11, 14 et petits roulements montants ; 808 longue sur 0 et 6, qui suit les accords |
| SC Tuts, motif 5 « afroswing », `QzuavrpQkz8`, 100 à 108 BPM | 103 k | rim 3, 12 (doublé) ; kick 0, 6, 10, « un kick dur » ; perc 8 ; charleston en croches et roulements « comme en trap » |
| JAE5, producteur de « Did You See » (J Hus), `gCue9SIYmN8` | 90 k | pistes Kick, Snap, Extra snap, quatre charlestons ; notes illisibles à l'image (Logic, vue d'ensemble) |

Contrôle de 300 boucles à 100 BPM (graines 1 à 100, énergies 15, 50 et 85) :

- aucun défaut ;
- seuls les roulements de charleston sont hors de la grille ;
- 14 notes de basse par boucle (20 dans la version 2) ;
- 17 % de mesures répétées (l'afrobeats 4, compté pareil : 29 %) ;
- 4 boucles identiques à celle de la même graine à une autre énergie.

## L'afrobeats 4 : le shaker et la croche avancée (2026-12-27)

**Validé à l'écoute par l'utilisateur le 2026-12-27.**

À l'écoute de l'afrobeats 3, l'utilisateur a entendu « des airs de compas ». Raison : le squelette kick à chaque temps
et rim 0, 3, 6, 8, 11, 14 est commun au compas et au zouk. Ce qui fait l'afro dans les projets, c'est le shaker :

| Source | Ce qu'elle montre |
| --- | --- |
| `hrlt4G5vaN8` (« How to add Swing/Groove to your Afrobeat Drum », 100 BPM) | shaker 0, 2, 3, 4, 6, 7, 8, 10, 11, 12, 14, 15 ; doux sur le temps, appuyé sur la double croche 3 ; la croche du milieu (2, 6, 10, 14) poussée un quart de pas en avance ; swing global « 10, 15 ou 20 % » dans FL |
| `RCtqb3O1Ccw` (« How to make afrobeat shaker loop ») | trois ou quatre coups par temps, la croche du milieu à 1,75 pas au lieu de 2 |
| `O81Efa5gpwY`, `s44HVZkGVuc`, Chopstix (`CbbPNTrKyW4`) | une boucle de shaker ou de percussions continue, en audio |
| ZUZLAND (`sOuoxAf5jDM`) | shaker appuyé sur 2, 3, 10, 11, sans le temps |

Le swing du moteur retardait la croche du milieu, à l'inverse des projets : l'afrobeats 4 est droit, et une piste peut
désormais avancer ou retarder une double croche du temps (`push` d'une `Part`). Le shaker avance sa croche du milieu
de 30 ticks. Le contrôleur ne compte plus un coup seul hors de la grille comme un roulement. Le rim n'a plus le 12 et
les congas plus le 7 : la version 3 les avait ajoutés pour varier, aucun projet ne les montre.

Contrôle de 300 boucles à 100 BPM :

- aucun défaut ;
- seule la croche avancée du shaker est hors grille ;
- 14 notes de 808 par boucle ;
- 28 % de mesures répétées ;
- 9 boucles identiques à celle de la même graine à une autre énergie.

## L'afrobeats 3, après le refus à l'écoute (2026-12-26)

L'utilisateur a refusé les quatre styles afro des versions 2. Les erreurs relevées, en imprimant une boucle :

- la 808 jouait sous chaque kick : 32 notes sur 8 mesures, avec un kick à chaque temps ;
- à énergie moyenne, les congas disparaissaient ;
- à énergie haute, une caisse claire (9, 12, 14) entrait alors qu'aucun projet n'en a ;
- aucune ligne de basse n'avait été relevée.

Sources de la version 3, lues image par image :

| Source | Vues | Ce qu'elle montre |
| --- | --- | --- |
| « Calm Down » (Rema) refait par Manifxt, `bFqbxqdilJw`, 107 BPM | 30 k | kick à chaque temps ; rim 0, 3, 6, 11, 14 ; rims doublés 3 et 11 ; low perc 6, 14 ; perc rare ; ni clap ni caisse claire |
| « 5 Ultimate Afrobeat Drum Patterns », `O81Efa5gpwY`, 95 BPM | 82 k | « constant kick » ; rim en clave 0, 3, 6, 10, 12 ; conga 2 ; rim 14 ; perc 10 ; shaker « pas obligé » ; un peu de swing |
| SC Tuts, « 6 Afrobeat drum patterns », `QzuavrpQkz8`, 100 BPM | 104 k | kick 0, 4, 8, 12 ; rim 0, 3, 6, 8, 11, 14 ; percs 2, 6 et 10, « qui esquivent le kick » |
| ZUZLAND, `sOuoxAf5jDM`, 97 BPM | 444 k | kick à chaque temps ; rim 0, 3, 6, 8, 11, 14 ; shaker 2, 3, 10, 11 ; conga 14 |
| Vesh Beats, `ElV3AlcgYFw` | 143 k | kick à chaque temps ; rim 0, 3, 6, 8, 11, 14 ; conga 6, 14 |
| `s44HVZkGVuc`, 110 BPM | 817 k | kick à chaque temps ; rimshot 0, 3 ; rims 10, 11, 14 ; slap 6 |
| Chopstix, producteur de « Last Last », `CbbPNTrKyW4`, 88 BPM | 418 k | « des batteries simples » ; une seule note de 808 en quatre mesures |
| « 3 bass patterns », `W0ucFRSvhpQ` | 12 k | basse qui suit les accords (notes longues) ; basse percussive : trois notes en deux mesures (2, 10, 14) ; les croches serrées ne servent qu'à monter vers le refrain |
| « 3 Afrobeats Bassline Grooves », `pTRnW4n6rUA` | 5 k | basse douce : une note longue au 1, une reprise au 3 ou au 4 ; deux lignes plus chargées (rythmique, profonde) pour d'autres usages |

Contrôle de 300 boucles (graines 1 à 100, énergies 15, 50 et 85, 105 BPM) :

- aucun défaut, aucune note hors grille ;
- 14 notes de 808 par boucle en moyenne (32 avant) ;
- 26 % de mesures répétées ;
- 7 boucles identiques à celle de la même graine à une autre énergie. C'est moins qu'un style validé : le dancehall rim en a 85 et 25 % de mesures répétées.

## Le classement de l'afro (2026-12-26)

- **Wikipedia** (« Afrobeats ») : sous-genres azonto, banku, pon pon, afro-adura ; formes dérivées afroswing, afro trap,
  bakosó ; fusions afropiano, afrosoca, alté. « Afro-pop » et « afro-fusion » y sont d'autres noms de l'afrobeats.
  Le motif typique est une clave 3-2 ou 2-3.
- **Afroswing** (Wikipedia) : dérivé de l'afrobeats à Londres (avec le dancehall, le grime, le rap UK), défini « par sa
  mélodie plutôt que par un tempo » ; Steel Banglez parle d'une snare « sur le troisième ».
- **Afro trap** (Wikipedia en français) : trap et musiques africaines, France, milieu des années 2010, MHD.
- **L'afro-pop française** (Aya Nakamura) mêle afrobeats, zouk, kompa et dancehall : les tutos « type Aya » prennent
  l'un ou l'autre. La fiche garde le versant afrobeats.
- D'où quatre styles relevés : l'afrobeats (la base), l'afroswing, l'afro trap et l'afro-pop française.

## Les projets relevés sur `YouTube` (2026-12-26)

Lus image par image dans le navigateur intégré, en mesurant la clarté de chaque case de la grille de FL (pas 0 = le 1,
4 = le 2, 8 = le 3, 12 = le 4). Rien n'est téléchargé.

**Afrobeats**
- « How To Make AFROBEAT Drums in FL STUDIO » (short, 817 k vues, 110 BPM) : rimshot 0, 3 ; rims 10, 11 et 14 ; slap 6 ;
  shaker ; kick sur 0, 4, 8, 12. <https://www.youtube.com/watch?v=s44HVZkGVuc>
- ZUZLAND ON THE BEAT (short, 444 k vues, 97 BPM) : kick à chaque temps, rim 0, 3, 6, 8, 11, 14, shaker 2, 3, 10, 11,
  conga 14, percs 6 et 13, snare 9, 12, 14. <https://www.youtube.com/watch?v=sOuoxAf5jDM>
- Vesh Beats, « Top 3 drum patterns for AfroBeats » (143 k vues) : kick à chaque temps, rims 0, 3, 6, 8, 11, 14, conga
  6 et 14, shakers ; un motif « bounce » (kick 0, 6, rim 3, 12, clap 12) et un motif aux congas.
  <https://www.youtube.com/watch?v=ElV3AlcgYFw>
- Avec les deux tutos déjà relevés plus bas : cinq projets d'accord sur le kick à chaque temps et ce rim.

**Afroswing**
- Jay Cactus, « How To Make Afro-Swing Beats For Artists Such as J Hus » (65 k vues, 100 BPM) : kick 0, 6, 10, deux
  rims sur 3 et 12, charlestons « avec parcimonie » et roulements, shaker, percs rares, charleston ouverte, swing.
  <https://www.youtube.com/watch?v=De3kOqSfQSc>
- Seventh' Beats, « How to Make Simple Afro Swing Beats » (24 k vues, 103 BPM) : kick 0, 6 (11, 12, 14 une mesure sur
  deux), charlestons rares. <https://www.youtube.com/watch?v=GRUGV0Q0zws>

**Afro trap**
- Edson Business, remake de « La Puissance » de MHD (56 k vues, 123 BPM) : clap 3, 6, 10, 12, kick tous les trois pas,
  une « 808-conga ». <https://www.youtube.com/watch?v=SsNoc7pBuWo>
- Edson Business, remake de « Ngatie Abedi » de MHD (34 k vues, 128 BPM) : kick à chaque temps, snare et clap 0, 3, 6,
  10, 12 (14 en plus dans la seconde mesure), charleston en croches. <https://www.youtube.com/watch?v=6gI_4-AqSFg>
- Seventh' Beats, « How to Make a Afro Trap Beat » (36 k vues, 122 BPM, « un tempo plus haut que d'habitude ») :
  bambou et wood block sur les contretemps, shaker. <https://www.youtube.com/watch?v=7RutM7bhQRY>

**Afro-pop française** (moins sûre : peu de vues, deux projets)
- Seventh' Beats, « Aya Nakamura Type Beat » (9,9 k vues, 85 BPM, « normalement autour de 90 ») : kick à chaque temps,
  charleston sur 0, 3, 6, 8, 11, 14, deux rimshots. <https://www.youtube.com/watch?v=IO91ZwHEJO0>
- « Type beat Emma'a x Aya Nakamura » (4,3 k vues, 96 BPM) : charleston sur 3, 6, 9 (12) et un roulement, clap,
  charleston ouverte, percs. <https://www.youtube.com/watch?v=6Dnq11W5Wt4>

## Avant la première écoute des versions 2 (2026-12-26)

300 boucles par style, au tempo par défaut : aucun défaut du contrôleur, aucun doublon, aucune note hors de la grille
(sauf les roulements de charleston), de 15 à 27 % de mesures répétées note pour note, de 230 à 290 squelettes
différents. Charleston ouverte dans 4 boucles sur 10 au plus, à une place fixe ; percs d'ornement absentes de 4
boucles sur 10, 2 coups en moyenne.

## Avant : les versions 1

### Sources

- Guides de production croisés : Audeobox (« How to make afrobeats in FL Studio »), Samplefocus, RouteNote,
  Violet Recording : 90 à 118 BPM selon le guide, shaker en doubles croches aux forces variées (60, 40, 70, 40 %),
  kick inégal sur le « et » du 2 et du 4, clave 3-2, rim ou snare aiguë pour le motif.
- Spotify, Loud & Clear : l'afrobeats a été multiplié par 349 entre 2014 et 2025.

**Reste à faire** : l'écoute. Le kit « Afrobeat Drumkit.zip » n'a que des sons, aucun MIDI ; les « Drum Patterns MIDI
Multitracks » des téléchargements sont illisibles.

### Les positions trouvées (2026-12-26)

Audeobox, « How to make afrobeats in FL Studio » : kick sur le 1, le « et » du 2, le 3 plus doux et le « et » du 4 une
mesure sur deux (0, 6, 8, 14), clap sur le 2 et le 4, note fantôme vers la fin du 4, charleston en croches. Une seule
source : l'afrobeats prend ce kick et ce clap, le reste ne change pas.
<https://www.audeobox.com/learn/fl-studio/how-to-make-afrobeats-in-fl-studio/>

### L'afrobeats relevé dans deux tutos YouTube (2026-12-26)

- **« 6 Afrobeat drum patterns you must know »** (103 k vues), motif « classique » à 100 BPM, channel rack lu à 4 min
  30 : rim sur 0, 3, 6, 8, 11, 14 (« deux pas d'écart », deux fois par mesure) ; kick sur 0, 4, 8, 12 (« the kick
  typically goes four steps ») ; une percussion qui évite le kick. Plage donnée : 90 à 115, parfois 120 BPM.
  <https://www.youtube.com/watch?v=QzuavrpQkz8>
- **ePianoh, « 5 Ultimate Afrobeat Drum Patterns You Must Know »** (82 k vues), motif nigérian à 95 BPM : « kick is
  always four on the floor », shakers en option. Son piano roll de percussion est trop fin à l'image pour être relevé
  note à note. <https://www.youtube.com/watch?v=O81Efa5gpwY>

Les deux vidéos s'accordent sur le kick à chaque temps, contre le kick syncopé d'Audeobox (0, 6, 8). La fiche passe
au kick à chaque temps et garde 6, 10 et 14 en légères variantes ; le rim passe à 0, 3, 6, 8, 11, 14. Le clap, le
shaker et les congas restent ceux d'Audeobox.

## Coupé-décalé, version 2 (validée le 2027-01-02)

`coupedecale-2` : les deux projets lus, séparés en ingrédients, avec une forme (`FORME.md`). Le kick et la clave ne bougent pas ;
la caisse claire, les congas, le claquement et le shaker se répondent. La basse reste supposée.
