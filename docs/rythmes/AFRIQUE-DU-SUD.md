# Styles d'Afrique du Sud (PAS FINIS)

Moteur commun, fiches dans `crates/tresi-rhythm/src/world/data/mzansi.rs` (amapiano 2 : `mzansi2.rs`). La piste `bass808` s'appelle « Log drum »
pour l'amapiano : c'est une basse jouée comme une percussion.

| Style | Code | Tempo | Ce qui le distingue |
| --- | --- | --- | --- |
| Amapiano | `amapiano-2-…` | 108 à 118 (113 ; Kooldrink : 110 à 115) | kick doux à chaque temps, percussion grave sur 12, percussions sur 6, rims espacés de trois doubles croches (4, 7, 10), shaker continu, ouvertes entre les temps, roulement 12 à 15 une mesure sur deux, log drum syncopé |
| Private school | `privateschool-1-…` | 106 à 116 (112) | doux et jazzy, peu de log drum, rim et shaker |
| Bacardi | `bacardi-1-…` | 112 à 124 (118) | house de Pretoria : kick à chaque temps, log drum court |
| 3-step | `threestep-1-…` | 110 à 122 (116) | kick groupé par trois (pas 0, 6, 12 puis 2, 8, 14) |
| Gqom | `gqom-1-…` | 118 à 130 (124) | pas de kick à chaque temps : kick cassé, toms en 3 + 3 + 2 |
| Kwaito | `kwaito-1-…` | 98 à 116 (108) | une house ralentie |

## Sources

- Splice, « What is amapiano music? » (Kooldrink) ; Roland, « Production Hacks: Creating Amapiano Tracks » ;
  RouteNote, « How to make an amapiano beat » : 108 à 115 BPM, shaker en doubles croches, kick rare, log drum
  (préréglage « Log Drum » d'un synthé livré avec FL Studio) qui change d'une mesure à l'autre.
- Wikipedia, « Gqom » : 120 à 128 BPM, structure cassée, coupures.
- Roland : un motif proche du kwaito garde le kick à chaque temps.

**Reste à faire** : l'écoute, et un vrai son de log drum dans le lecteur (il joue aujourd'hui une 808).

## L'amapiano 2 (2026-12-27)

La version 1 venait de guides écrits (kick rare). Trois vidéos de producteurs disent autre chose : le kick tape
chaque temps, doux.

| Source | Vues | Ce qu'elle montre |
| --- | --- | --- |
| Kooldrink (Tyla), « How to make amapiano », `eRuv90hkBow` | 382 k | 110 à 115 BPM, « jamais au-dessus de 115 » ; kick doux, « le log drum mène toujours » ; ouverte pour compter, poussée un peu en retard ; roulement une mesure avant chaque partie (filmé à la caméra : aucune position lisible) |
| SC Tuts, « 6 Afrobeat drum patterns », motif 4, `QzuavrpQkz8` | 103 k | 112 BPM ; kick à chaque temps ; trois rims espacés de trois doubles croches (4, 7, 10) ; percussions 2 et 14, 5 |
| « How to make amapiano drums like a pro », `zuTJInzBygI` | 35 k | 112 BPM, rack de quatre mesures lu : kick à chaque temps ; percussion grave sur 12 à chaque mesure ; percussions sur 6 ; roulement 12, 13, 14, 15 une mesure sur deux ; rim 3 une mesure sur deux |

**Le moins sûr** : le log drum (aucun lu ; la ligne de la version 1 est gardée), le swing de 54 (gardé : Kooldrink
pousse ses ouvertes en retard, mais aucune source ne donne de chiffre), le tempo maximum de 118 (gardé pour ne pas
changer les codes publiés, alors que Kooldrink dit 115). Contrôle de 300 boucles à 112 BPM : aucun défaut, 23 % de
mesures répétées.

## Les positions des producteurs (2026-12-26)

- Roland, « Creating amapiano tracks » : kick 909 sur chaque noire (0, 4, 8, 12), ouverte sur la 3e double croche de
  chaque temps (2, 6, 10, 14), shaker en doubles croches, clave à la conga sur le 2, le « a » du 2, le « et » du 3, le
  4 (4, 7, 10, 12). <https://articles.roland.com/?p=67237>
- audio.com, « What is amapiano » (lu seulement par un moteur de recherche, non vérifié) : kick à chaque temps, rim
  sur 3, 6, 10, 14, log drum sur 0, 3, 7, 10, 13.
- Native Instruments, « Amapiano music » : kick à chaque temps, 114 BPM.

L'amapiano prend le kick à chaque temps (avant : le 1 seul sûr), le rim de audio.com, la clave de Roland à la conga
et le log drum de audio.com (la 2e mesure varie). Aucune source ne chiffre le swing : il reste à 54 %.

## Le log drum vu dans un tuto YouTube (2026-12-26)

**« How To Make The Perfect AmaPiano Log Drum Every Time »** (140 k vues), projet à **112 BPM**. Le piano roll du
log drum, lu sur l'image à 1 min 52, est creux : deux ou trois coups par mesure, posés sur le 0, le 12 et le 13 (le
0 tenu longtemps), avec quelques notes plus graves entre eux. <https://www.youtube.com/watch?v=AtZmFq8P0UI>

La résolution de l'image (environ 5 pixels par double croche) ne suffit pas pour relever chaque note sans doute. La
fiche n'est donc pas changée. Elle reste plus dense que cet exemple : c'est à confirmer à l'oreille.

## L'amapiano dans « 6 Afrobeat drum patterns you must know » (2026-12-26)

Partie amapiano à 112 BPM (vidéo de 103 k vues), channel rack lu à 21 min 40 : trois rimshots différents sur **4, 7 et
10** (« count two steps », un pas sur trois), kick doux sur **0, 4, 8, 12** ; shakers en boucle audio. « Amapiano is
typically between 108 and 115 », le plus souvent 112 ou 113. <https://www.youtube.com/watch?v=QzuavrpQkz8>

Cela confirme la fiche : kick à chaque temps, ligne de percussion sur 4, 7, 10 (et 12), tempo par défaut 113.

## Le gqom de DJ Lag (2026-12-26)

**DJ Mag, « DJ Lag Makes A Gqom Track From Scratch In FL Studio »** (63 k vues). Le projet est à **130 BPM**. La
batterie est faite de clips audio dans la playlist et la caméra filme surtout l'ordinateur : aucune grille n'est
lisible, et la vidéo n'a pas de transcription. <https://www.youtube.com/watch?v=GYeQ-2h3Jx4>

La plage du gqom passe de 118-130 à 118-134 pour garder le tempo de DJ Lag à l'intérieur ; le défaut reste 124.
