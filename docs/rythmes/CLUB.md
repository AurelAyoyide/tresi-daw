# Famille club (PAS FINIE)

Moteur commun, fiches dans `crates/tresi-rhythm/src/world/data/club.rs`.

| Style | Code | Tempo | Ce qui le distingue |
| --- | --- | --- | --- |
| Jersey club | `jerseyclub-3-…`, validé le 2026-12-29 | 125 à 165 (140) | kick 0, 4, 8, 11, 14 à chaque mesure, clap 10 et 12 une mesure sur deux, grincement sur les temps |
| Jersey drill | `jerseydrill-3-…`, validé le 2026-12-29 | 124 à 150 (145) | partie jersey ou partie drill (kick 0, 3, 6, 8, 11, 14), charleston serrée, 808 qui glisse |
| Baltimore club | `baltimore-1-…` | 125 à 136 (130) | kick 1, 2, 3 puis 3 doubles croches syncopées |
| Footwork | `footwork-1-…` | 155 à 165 (160) | kick en triolets de croches, clap sur le 3, mi-vitesse |
| Bounce (Nouvelle-Orléans) | `bounce-1-…` | 95 à 106 (100) | le rythme Triggerman : kick 1, « et » du 2, 3 ; snare 2 et 4 |

## Jersey drill, version 5 : au moteur unique (à écouter)

`jerseydrill-5` : les ingrédients de la version 4, tirés à part comme avant. La 4 reste validée et jouée par défaut.

## Jersey club, version 5 : au moteur unique (à écouter)

`jerseyclub-5` : les ingrédients de la version 4, tirés à part comme avant. La 4 reste validée et jouée par défaut.

## Sources

- Mesure locale : kit « HELLSCAPE » (jersey) : 808 et kick sur 0, 4, 8, 11, 14 dans 75 à 100 % des cellules.
  Les moyennes seulement, aucun motif recopié.
- MusicRadar, « How to make Jersey club ».
- Red Bull Music Academy : Baltimore club, footwork.
- Wikipedia, « Bounce music » (Triggerman, Show Boys « Drag Rap »).

**Reste à faire** : l'écoute (jersey club et jersey drill en version 2, voir plus bas) ; le jersey et le Baltimore vivent de chops vocaux que Tresi ne fait pas.

## Jersey club et jersey drill, version 2 (2026-12-29, à écouter)

À la première écoute de la version 1, l'utilisateur a pris le jersey club pour du jersey drill : les deux se
ressemblaient trop, et la version 1 affaiblissait le kick du jersey une mesure sur deux. La version 2 lit les grilles
dans quatre tutos (dans les pixels de la vidéo, pas par pas) et un tempo dans le son d'un morceau. Fiches :
`crates/tresi-rhythm/src/world/data/jersey2.rs`.

- Le kick du jersey, 0, 4, 8, 11, 14, revient à **chaque mesure** dans les quatre tutos : `ColdF1sh` « How to make
  Jersey Club drums » (`2Y9syeyV_3k`, 740 k), « How to ACTUALLY make Jersey Club » (`0XC1prems00`, 453 k, 165 BPM),
  Jay Cactus « Sampled Jersey Drill » (`bvh_1aNzLiQ`, 98 k) et « Sampled Jersey Club », fait pour Bandmanrill
  (`i3JJNeBdmRM`, 241 k).
- **Jersey club**, trois modèles : `ColdF1sh` (clap 10 et 12 dans la première mesure, charleston sur les contretemps
  2, 6, 10, 14 avec des coups en plus, le grincement de lit « rocking chair » sur chaque temps, piste perc) ; Jay
  Cactus, partie jersey (snap 10 et 12 dans la deuxième mesure, charleston ouverte 0 et 8) ; Native Instruments (la
  caisse claire suit le kick sur 8 et 11). 808 courte, sans glisse. Tempo 135 à 165 (150) : 165 dans le tuto 453 k,
  vers 150 pour « Just Wanna Rock » (mesure peu nette).
- **Jersey drill**, trois modèles, tous sur une 808 longue qui glisse souvent : Jay Cactus partie jersey (comme
  ci-dessus) ; Jay Cactus partie drill (kick 0, 3, 6, 8, 11, 14 lu dans le rouleau de notes, charleston serrée en
  triolets, caisse claire de la drill sur le 3) ; Bandmanrill (kick du jersey sous la charleston de la drill). Tempo
  135 à 150 (142) : « Notti Bop » (Kyle Richh, Jenn Carter, `TaTa`) mesuré à 142.
- Limites : la caisse claire de la partie drill vient de la drill (le tuto ne la montrait pas assez net) ; les mesures
  du son de « Heartbroken », « Real Hips » et « Copy and Paste » n'ont rien donné de net (morceaux trop chargés).
  Les chops de voix et le grincement réel restent à faire côté sons.

## Version 3 (2026-12-29, VALIDÉE à l'écoute : « ça sonne comme ça devrait sonner »)

Les modèles de la version 2, plus deux (fiches : `data/jersey3.rs`) et des tempos mesurés dans le son :

- **Jersey club** : Lay Bankz, « Tell Ur Girlfriend » (instrumentale `nlidC8KY6gk`, 135 BPM, très net) : kick du
  jersey, clap clair sur 12, un coup sur 6, peu de charleston. Tempos mesurés : 135 (Lay Bankz), 128 (DJ Sliink,
  « Break From Jersey »), vers 150 (« Football Anthem », « Just Wanna Rock », peu nets) ; tutos à 165. Défaut 140.
- **Jersey drill** : Jay Cactus pour Sdot Go (`6_Oa2fiCfD4`, 101 k, 145 BPM) : kick 0, 3, 6, 8, 12, qui est le rebond du
  jersey (4-4-3-3-2) commencé à la moitié de la mesure ; « No More Excuses » (Kyle Richh, Sdot Go) montre le même
  cycle dans le son. Charleston très serrée (doubles croches et triolets). « Breaking The Code » (Kyle Richh, 145)
  montre la charleston 0, 3, 6, 8, 11, 14 des autres modèles. Tempos mesurés : 145 (« Breaking The Code », « Throw A
  Few »), 142 (« Notti Bop »), 140 (« No More Excuses »), 124 (« Bent ») ; défaut 145.
- Piège de la mesure : 140,62, 148,02, 152,02, 156,24, 160,72, 165,44, 170,46 et 175,78 sortent pour tous les
  morceaux ; ce sont des échos de la méthode, pas des tempos.
- Reste incertain : la caisse claire de la partie drill (celle de la drill, sur le 3) ; les chops de voix et le
  grincement réel (côté sons).

## Les positions des producteurs (2026-12-26)

Native Instruments, « Jersey club » : kick 0, 4, 8, 11, 14 (comme la mesure du kit local), snare sur 8 et 11, plus 10
une mesure sur deux, charleston fermée sur le 2 et le 4, coups d'ornement sur 2 et 6. Le jersey club perd son clap du
2 et du 4 au profit de cette snare. <https://www.native-instruments.com/blogs/blog/jersey-club>
