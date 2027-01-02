# Famille dancehall (PAS FINIE)

La figure de deux croches pointées et d'une croche (3 + 3 + 2), répartie entre le kick et la snare, souvent sur un
kick qui joue le 1 et le 3. Moteur commun, fiches dans `crates/tresi-rhythm/src/world/data/dancehall.rs`.

| Style | Code | Tempo | Ce qui le distingue |
| --- | --- | --- | --- |
| Dancehall | `dancehall-1-…` | 88 à 112 (100) | kick 1 et 3, croche pointée (pas 6) ; snare en 3 + 3 + 2 ; rim ; un léger swing |
| Dancehall trap | `dancehalltrap-1-…` | 85 à 108 (96) | la snare du dancehall, les charlestons de la trap (2 à 3 roulements en triolets), une 808 qui glisse |
| Shatta (**fini** le 2026-12-26) | `shatta-1-…` | 92 à 110 (100) | le dancehall de Martinique : charleston sur la cellule 3 + 3 + 2, snare sur 3, 11 et 14, kick sur le 1, le 3 et le 4, rim sec sur 6 et 14, cloche, shaker, 808 courte |
| Dancehall classique | `dancehallclassique-1-…` | 88 à 108 (96) | la figure 3 + 3 + 2 : kick 0, 3, 8, 11, snare 6 et 14, charleston en croches |
| Dancehall génération McGregor | `dancehallmcgregor-1-…` | 90 à 110 (100) | kick 0, 3, 10 ; snare 6, 12 puis 6, 14 ; charleston en doubles croches |
| Dancehall génération rimshot | `dancehallrim-1-…` | 90 à 110 (100) | kick 0 et 10 ; rim 3, 6, 12 ; charleston simple et premiers roulements |
| Afro-dancehall | `afrodancehall-1-…` | 92 à 112 (102) | la snare du dancehall sur le shaker et les congas de l'afrobeats |
| Gengetone | `gengetone-1-…` | 95 à 115 (104) | le dancehall de Nairobi, clap sur le 2 et le 4 |
| Reggae one drop | `reggae-1-…` | 66 à 90 (76) | kick et rim ensemble sur le 3 seulement, charleston en croches swinguées |

## Afro-dancehall, version 3 : au moteur unique (à écouter)

`afrodancehall-3` : la même batterie que la version 2, avec une histoire sur 8 mesures. La 2 reste validée et jouée par défaut.

## Shatta, version 2 : au moteur unique (à écouter)

`shatta-2` : la même batterie que la version 1, avec une histoire sur 8 mesures. La 1 reste validée et jouée par défaut.

## Dancehall trap, version 4 : au moteur unique (à écouter)

`dancehalltrap-4` : la même batterie que la version 3, relevée sur 2 000 boucles et jouée par le moteur commun, avec une histoire sur 8
mesures. La 3 reste validée et jouée par défaut.

## Dancehall génération rimshot, versions 2 et 3 : au moteur unique (à écouter)

`dancehallrim-2` et `dancehallrim-3` (avec les glissés de basse) : la même batterie que la version 1, avec une histoire sur 8 mesures.
La 1 reste validée et jouée par défaut.

## Dancehall génération McGregor, versions 4 et 5 : au moteur unique (à écouter)

`dancehallmcgregor-4` et `dancehallmcgregor-5` (avec les glissés de basse) : les ingrédients de la version 3, tirés à part comme avant.
La 3 reste validée et jouée par défaut.

## Dancehall classique, versions 2 et 3 : au moteur unique (à écouter)

`dancehallclassique-2` et `dancehallclassique-3` (avec les glissés de basse) : la même batterie que la version 1, avec une histoire sur
8 mesures. La 1 reste validée et jouée par défaut.

## Dancehall, versions 3 et 4 : au moteur unique (à écouter)

`dancehall-3` et `dancehall-4` (avec les glissés de basse) : la même batterie que la version 2, avec une histoire sur 8 mesures. La 2
reste validée et jouée par défaut.

## Sources

- MusicRadar, « How to program dancehall drum patterns » : deux croches pointées et une croche, réparties librement
  entre kick et snare. <https://www.musicradar.com/how-to/how-to-program-dancehall-drum-patterns>
- Soundtrap, « The Art of Dancehall » : snare ou clap sur les pas 4, 7, 12, 15 (en comptant de 1).
  <https://blog.soundtrap.com/?p=1599>
- Billboard France, « Shatta, bouyon : les Antilles influencent les plus gros hits du moment » : le shatta vient du
  dancehall, quartier Volga-Plage à Fort-de-France. <https://fr.billboard.com/?p=1684>
- Tempos du shatta autour de 100 BPM (morceaux listés sur SongBPM et songdata.io) ; un guide de dancehall trap :
  85 à 105 BPM, souvent ressenti à mi-vitesse.

**Reste à faire** : l'écoute.

## Le shatta d'après les producteurs (2026-12-26)

- Mandragonbeat, « Shatta Production Checklist » : 95 à 105 BPM, kick en sous-divisions cassées (la cellule 3 + 3 + 2),
  « le kick à chaque temps, c'est le bouyon », rim sec qui répond au kick, snare sur le 3, percussions métalliques
  courtes entre les kicks. <https://drumkits.mandragonbeat.com/shatta-production-checklist/>
- Mandragonbeat, « Shatta Drum Kit » : 90 à 110 BPM (88 à 95 aux Antilles françaises), charlestons souvent en
  triolets. <https://drumkits.mandragonbeat.com/shatta-drum-kit/>

Pages de vendeurs de kits : à confirmer à l'oreille. Aucune source MIDI de ces styles en local ; les sons de
shatta du pack « FREE Caribbean Drum Starter Pack » (Mandragonbeat) servent au lecteur (rim).

## Le dancehall d'après MusicRadar (2026-12-26)

« How to program dancehall drum patterns » : kick sur les 1re et 4e doubles croches du 1 et du 3 (0, 3, 8, 11), snare
sur la dernière croche de chaque groupe (6, 14), charleston en croches ; l'autre forme : snare sur toute la cellule
sur un kick à chaque temps. Le dancehall prend la première forme (avant : snare sur 3, 6, 11, 14).

## Le shatta relevé dans des tutos YouTube (2026-12-26)

Lu image par image dans FL Studio, plus la transcription :

- **SKT KOSMO, « FAIRE UNE INSTRU SHATTA »** (50 k vues), projet à **101 BPM** : kick à chaque temps, puis « pas sur
  le deuxième temps », seulement le 1, le 3 et le 4 ; charleston « Kompet » sur 0, 3, 6, 8, 11, 14 (la cellule
  3 + 3 + 2, deux fois par mesure) ; snare sur 3, 11, 14 ; slap sur 6 et 14 ; shaker sur 6, 7, 8, 11, 14. Il dit que
  « le minimum requis » est une snare sur ce rythme, que la basse courte est « le truc le plus important », qu'une
  charleston peut remplacer la snare par endroits, et qu'il faut éviter de « sonner trop reggaeton ».
  <https://www.youtube.com/watch?v=PvKZUVQ1hyE>
- **« {FLP} Shatta Beat in Under 2 Min EASY »** (5,7 k vues), projet « SHATTA BLAIZ FAYAH » à **98 BPM** : snare et sa
  couche sur 0, 3, 6, 8, 11, 14 ; cloche sur 3, 6, 11, 14 ; accords de clavinet sur 6 et 14 ; basse sur 0 et 8 ;
  **aucun kick**. <https://www.youtube.com/watch?v=XZF6xb5pJps>

Les deux s'accordent sur le tempo (98 à 101) et sur la cellule 3 + 3 + 2 en doubles croches. La fiche ne joue plus à
mi-vitesse ni avec la snare sur le 3 (guide de Mandragonbeat) : elle suit les deux projets.

## Le shatta avant la première écoute (2026-12-26)

Contrôlé sur 300 boucles : aucun défaut du contrôleur, aucun doublon, 15 % de mesures répétées note pour note. Le slap
sur 6 et 14 jouait à la perc à chaque mesure, contre la règle d'oreille (la perc est un ornement rare) : il passe au
rim, le « rim sec qui répond au kick » de Mandragonbeat, joué avec le rim du kit shatta. Le kit
« FREE Caribbean Drum Starter Pack » n'a que des sons, aucun rythme à mesurer ; le séquenceur en ligne d'où viennent
les MIDI de bouyon demande une vérification anti-robot, il reste à l'utilisateur d'y chercher du shatta.

## Le shatta, 2e essai (2026-12-26)

À la première écoute : « ça sonne un peu shatta », mais les roulements semblaient hors du temps. La cause : un
roulement de charleston en triolets parti du pas 10 effaçait l'accent du pas 11 de la cellule 3 + 3 + 2 et mettait des
triolets à côté (l'accent manquait dans 11 % des mesures). Un roulement ne retire plus un coup sûr qu'il ne rejoue pas
(`world/fill.rs`) ; aucun autre genre ne change. Aussi : plus de kick sur le 2e temps (le tuto le dit, l'utilisateur
aussi), basse plus courte (trois doubles croches au plus) et moins glissée (15 % au lieu de 30).

## Le shatta validé à l'écoute (2026-12-26)

Au 2e essai : « ça fait très shatta ». Les pièces de toutes les sources y sont : kick (1, 3, 4), snare (3, 11, 14),
charleston sur la cellule 3 + 3 + 2 et ses roulements en triolets, cloche, slap joué au rim, shaker, basse courte.
Aucune source ne met de clap. Restent hors batterie : les accords de clavinet sur 6 et 14 (la mélodie, mise de côté) et
la couche qui double la snare (un choix de son, pas de rythme). Il reste l'arrangement et les sons du kit shatta
(kick, snare, charleston) dans le lecteur.

## Le dancehall avant la première écoute (2026-12-26)

Contrôlé sur 300 boucles (compté sans le swing, qui déplace les doubles croches paires) : aucune note hors grille,
aucun doublon, aucun défaut du contrôleur, 22 % de mesures répétées note pour note. La perc faisait 6 coups par boucle
quand elle jouait, contre la règle d'oreille (1 à 4) : poids de 35 à 14, elle en fait 3 ou 4 et reste absente 4 fois
sur 10. Le rim doux (2, 7, 10, 15) n'a pas de source : à trancher à l'oreille.

## Le dancehall 2 et l'afro-dancehall 2, d'après des projets FL Studio (2026-12-26)

À la première écoute du dancehall 1 : « pas sûr que ce soit du dancehall », « des fois trop chargé ». Recherche :

- **Itz-Beez-Da TrackStar, « The Evolution Of Dancehall Drum Patterns »** (17 k vues, 108 BPM), quatre générations
  lues dans le channel rack : la forme 3 + 3 + 2 du vieux dancehall est « quasi éteinte » ; puis kick 0, 3, 10 et
  snare 6, 12 (14) ; puis kick 0, 10 et snare 3, 6, 12 ; aujourd'hui kick 0, 10 et rim 3, 12 (6 et 15 une mesure
  sur deux). <https://www.youtube.com/watch?v=vXufoS4s1s8>
- **WolfHillLeaks, « SIMPLE dancehall beats for Skillibeng »** (16 k vues, 104 BPM) : kick 0, 6, 10 puis 0, 9, 10 ;
  rim 3, 12 puis 3, 12, 14 ; snare sur 6 et clap sur 12 une mesure sur deux ; charlestons retirées.
  <https://www.youtube.com/watch?v=QsIZtgYSaJY>
- **Missy Melon Beats, « Learn 3 Dancehall Drum Patterns »** (13 k vues) : la forme « standard » (kick 3 + 3 + 2,
  snare sur le 3e et le 6e kick : 6 et 14) et la forme « moderne » (kick sur 0 et 10, rim sur 3 et 12).
  <https://www.youtube.com/watch?v=5oGXCOsmnaY>
- Jay Cactus (déjà cité pour le dancehall trap) : kick 0, 6, 10, snare 3, 12.
- Pages web (DancehallMag, kickdrum.io, beatkey) : kick 0, 3, 8, 11 ou 0, 2, 8, 10, clap 6 et 14 ; elles se
  contredisent entre elles et décrivent la forme ancienne.

Le **dancehall 2** suit les quatre projets : kick 0 et 10, rim 3 et 12, snare et clap une mesure sur deux,
charleston douce présente une boucle sur deux, perc rare ; 102 BPM par défaut. Le dancehall 1 rejoue ses anciens codes.

**« BADMAN GANGSTA »** (Asake et Tiakola, produit par P.Priime) : 97 BPM (Beatport, remake de BadMan Beats, projet
de DJ Toka). Projet de DJ Toka, « Beat Breakdown of ASAKE - BADMAN GANGSTA from scratch », lu dans le channel rack :
rim 6 et 14 à chaque mesure (doublé une mesure sur deux), rim sur 3 dans la seconde mesure, kick 0 puis 11 et 13
(8 et 11 plus loin), charleston 0, 3, 6, 9, 11, 13, 14 avec un petit roulement en fin des mesures 4 et 8.
<https://www.youtube.com/watch?v=2zh7vzbJIas> La presse le range dans l'afrobeats : il devient l'**afro-dancehall 2**
(97 BPM par défaut). Une seule source pour les positions, et le morceau tourne en boucle : 54 % de mesures répétées.

Contrôle sur 300 boucles : aucune note hors grille, aucun doublon, aucun défaut du contrôleur ; dancehall 2 : 28 % de
mesures répétées.

## Le classement des dancehalls, validations (2026-12-26)

Le dancehall 2 (moderne) et l'afro-dancehall 2 (« BADMAN GANGSTA ») sont validés à l'écoute : « c'est bon » sur
toutes les boucles (« topissime », « chef kiss », « incroyable », « impressionnant »). L'utilisateur veut tous les
types de dancehall, chacun bien nommé : les générations relevées chez `TrackStar` deviennent trois styles,
`dancehallclassique` (la figure 3 + 3 + 2 de `MusicRadar`, Missy Melon et `DancehallMag`), `dancehallmcgregor` et
`dancehallrim` (une seule source chacun). La forme la plus ancienne de `TrackStar` (tout sur 0, 3, 6, 10, 12) reste à
part. Le dancehall trap viendra ensuite (selon l'utilisateur, le Skillibeng récent en relève).

## Dancehall trap 2 (2026-12-26)

Relevé dans le projet FL de Jay Cactus (« Trap Dancehall Beats Are Going Crazy », vers 100 BPM) : snare sur 3 et 12,
kick sur 0, 6, 10 avec des variantes ; la charleston « rebondit comme le kick » et laisse de l'espace (un coup sur 8,
un roulement en triples croches en fin de mesure) ; une charleston plus rapide peut arriver après quatre ou huit
mesures ; la 808 glisse. Recoupé avec le Skillibeng de `WolfHillLeaks` (kick 0, 6, 10 puis 0, 9, 10) et la quatrième
génération de `TrackStar` (« surtout la trap »).

## Dancehall trap 3 et le projet relomidi (2026-12-26)

Le projet FL « Trap Dancehall » de l'utilisateur (96 BPM, lu dans le fichier `.flp`) a le même squelette que le
dancehall trap 2 (kick 0, 6, 10, snare 3 et 12, dans les huit mesures), mais une charleston en rafales : trois ou
quatre doubles croches collées, à une place qui change à chaque mesure, environ cinq coups par mesure. C'est la
charleston « qui rebondit » de Jay Cactus. Le moteur gagne un remplissage en rafales (`Fill::Bursts`) et le dancehall
trap passe en version 3 (la forme, pas les notes du projet). Sur 10 000 graines au même tempo et à la même tonalité :
10 000 boucles différentes, 6 803 squelettes kick et snare différents.

Le projet relomidi (104 BPM) a kick 0 et 10, clap 3, 6 et 12 : la figure de la génération rimshot, jouée au clap, avec
une charleston en croches et des relances. Il confirme le squelette de `dancehallrim` (deuxième source) ; sa charleston
diffère de celle de `TrackStar`, la fiche n'est pas changée.

## Un tuto vidéo de dancehall, en désaccord (2026-12-26)

**JobeatzLab, « How To Make Popular Dancehall Drum Pattern Easy »** (5,4 k vues), channel rack lu à 2 min 50 :
kick sur 0, 3, 10 ; rim sur 6 et 12, puis snare sur 12 à la seconde mesure ; plus tard dans la vidéo, le motif
change (rolls, contre-rim). <https://www.youtube.com/watch?v=h_MlFa8kXNY>

Cette source contredit MusicRadar (kick 0, 3, 8, 11 ; snare 6 et 14). Une seule petite vidéo dont le motif bouge ne
suffit pas pour changer la fiche : elle reste sur MusicRadar, et le désaccord est à trancher à l'oreille.

## L'afro-dancehall dans un tuto YouTube (2026-12-26), lecture partielle

**ePianoh, « 5 Ultimate Afrobeat Drum Patterns »**, partie afro-dancehall à 100 BPM : « most dancehall always have
constant kick » (kick à chaque temps) ; la snare est posée sur 3, 6 et 10 pendant qu'on la regarde, la fin n'est pas
lisible ; congas sur le 9. <https://www.youtube.com/watch?v=O81Efa5gpwY> La fiche n'est pas changée : c'est trop
partiel.

## La dancehall trap relevée dans un tuto YouTube (2026-12-26)

**Jay Cactus, « Trap Dancehall Beats Are Going Crazy, Here's How To Make Them »** (53 k vues), « un BPM autour de
100 ». Channel rack lu à 8 min 23, avec les sous-titres : snare sur les pas **3 et 12** ; kick « first black one,
third red one, third black one », soit **0, 6, 10**. Il conseille ensuite de varier pour ne pas répéter le même
schéma, et d'ajouter des rolls de charleston « comme dans la drill ». <https://www.youtube.com/watch?v=_QXjuMVcdjM>

La fiche suit : kick 0, 6, 10 (le 3 et le 14 en variante), snare 3 et 12 (6 et 14 en fantômes), clap sur le 12
seulement ; tempo par défaut 100 (plage 88 à 110). L'ancienne fiche (snare du dembow) n'avait pas de source.

## Génération McGregor, version 2 (bêta, 2027-01-02)

`dancehallmcgregor-2` : la grille de `TrackStar` (kick 0, 3, 10 ; caisse claire 6, 12 puis 6, 14 ; doubles croches) avec une
forme (`FORME.md`). Les trous de la charleston sont une variation à moi, pas une lecture. La percussion rare est retirée :
le projet n'en a pas.

## Génération McGregor, version 3 (validée le 2027-01-02)

`dancehallmcgregor-3` retrouve sa percussion rare, un ornement dans une boucle sur trois (`INSTRUMENTS.md`).
