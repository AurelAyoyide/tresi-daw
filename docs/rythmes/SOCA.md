# Famille soca (PAS FINIE)

Le kick à chaque temps qui court, la snare et la cloche qui poussent les contretemps. Moteur commun, fiches dans
`crates/tresi-rhythm/src/world/data/soca.rs`.

| Style | Code | Tempo | Ce qui le distingue |
| --- | --- | --- | --- |
| Bouyon | `bouyon-1-…` | 145 à 170 (160) | kick à chaque temps, snare sur 3 et 10, toms sur 6 et 14, charleston et cloche sur 0, 3, 8 et 11, basse sur les kicks |
| Soca | `soca-1-…` | 150 à 168 (158) | ouverte entre les temps, snare 2 et 4 et syncopes, cloche |
| Groovy soca | `groovysoca-1-…` | 110 à 135 (120) | plus lente : snare en 3 + 3 + 2, basse en tresillo |
| Kuduro | `kuduro-1-…` | 128 à 140 (134) | kick cassé (0, 3, 6, 8, 11, 14), toms, Angola |

## Bouyon, version 2 : au moteur unique (à écouter)

`bouyon-2` : la même batterie que la version 1, avec une histoire sur 8 mesures. La 1 reste validée et jouée par défaut.

## Sources

- Billboard France, « Shatta, bouyon : les Antilles influencent les plus gros hits du moment » : bouyon de la
  Dominique, années 1980, boîte à rythmes, cloche, claviers, plus rapide que le shatta.
- MusicRadar, « How to program a soca beat » ; Wikipedia, « Soca music ».
- Red Bull Music Academy, « Kuduro ».
- En local : les sons de bouyon du pack « FREE Caribbean Drum Starter Pack » (Mandragonbeat), sans MIDI.

**Reste à faire** : l'écoute.

## Le bouyon d'après les producteurs (2026-12-26)

- Mandragonbeat (l'auteur du pack local), « Common Bouyon Rhythm Patterns » : kick à chaque temps de 140 à 160 BPM,
  snare ou rim qui répondent sur le « et » du 2 et du 4, charleston fermée en croches ; roulements de snare en
  triolets avant les changements ; « Bouyon Drum Kit Breakdown » : 150 BPM, ouvertes en fin de phrase.
  <https://drumkits.mandragonbeat.com/bouyon-rhythm-patterns/>
- Nogar Beats, « How to make a bouyon beat » : 125 à 160 BPM (classique 130 à 145, moderne 150 à 160), kick à chaque
  temps ou sur le « et » du 2, cloche en ostinato, congas entre les temps, basse qui suit le kick.
  <https://nogarbeats.com/how-to-make-a-bouyon-beat/>

Le tempo par défaut passe à 150 (la plage de 125 à 165 couvre le classique et le moderne). Ce sont des pages de
vendeurs de kits : à confirmer à l'oreille.

## Le bouyon relevé dans des tutos YouTube (2026-12-26)

Lu image par image dans FL Studio (grille du channel rack et piano roll), plus la transcription :

- **SKT KOSMO, « FAIRE UNE INSTRU BOUYON »** (32 k vues) : « le BPM idéal […] dans les alentours de 160 », de 145 à
  166 ; il prend 158. Kick à chaque temps. Snare (deux couches) sur les pas 3 et 10 de chaque mesure ; contre-snare
  sur le pas 2 de la 2e mesure. Tom 1 sur le 6 ; tom 2 sur le 14, puis 10 et 11 en 2e mesure. Cloches sur le 2, le
  14, et le 6 de la 2e mesure. Charleston fermée sur 0 et 8, mi-ouverte sur 6. Il dit que les toms et les cloches
  sont « essentiels » et que toms et basses varient tout au long du morceau.
  <https://www.youtube.com/watch?v=jx8BWrdaI88>
- **Hitsound, « How To Make a Perfect BOUYON Rhythm in FL Studio »** : 145 BPM, kick « continu » à chaque temps,
  snare sur les pas 3 et 10 (lus dans le piano roll), charleston en petites rafales autour de 10, 11 et 14, un tom
  par mesure. <https://www.youtube.com/watch?v=UiBccwCUNIE>
- **Djibril, « TUTO DRUMS BOUYON »** (20 k vues, consignes écrites à l'écran) : « mettre à 160 BPM », kick sur les 4
  temps, snare sur les pas 3 et 10, toms sur 6 et 14, crash au début du motif, charleston en croches avec 5 et 15.
  <https://www.youtube.com/watch?v=YvkWVgwEVTA>
- Deux vidéos courtes regardées et écartées : l'une montre une mélodie, l'autre est filmée au téléphone, illisible.

Les trois tutos s'accordent sur la snare 3 et 10 (et deux sur les toms 6 et 14) ; tempo par défaut 155, plage 140 à
168 ; le guide de Mandragonbeat (snare sur le « et » du 2 et du 4, soit
6 et 14) décrit plutôt les coups que portent ici le tom et la cloche. La fiche suit les deux tutos.

## Le bouyon contrôlé sur 300 boucles (2026-12-26)

Compté sur 300 boucles (145, 155 et 165 BPM, énergies 30, 50 et 80) avant l'écoute :

- aucune note hors de la grille, aucun doublon du même son au même tick, aucun défaut du contrôleur ;
- la charleston fermée se tait sous l'ouverte (le moteur commun le fait maintenant pour tous les styles) ;
- l'ouverte : une place fixe (pas 6), 0,4 par mesure, absente 40 % ;
- le rim devient rare : seconde mesure de cellule seulement, absent 45 % (avant : dans toutes les boucles) ;
- l'ordre des cellules est tiré par boucle (A B A C, A A B C, A B C D…) au lieu d'être toujours A B A C : les
  mesures répétées note pour note passent de 29 % à 22 %.

**Reste à faire** : l'écoute des 12 boucles les plus risquées (`ecoute/A-ECOUTER.txt`).

## Le bouyon d'après dix MIDI fournis par l'utilisateur (2026-12-26)

À l'écoute, les douze premières boucles ne sonnaient « pas bouyon ». L'utilisateur a fourni dix fichiers MIDI faits
dans un séquenceur en ligne (six motifs distincts, 158 à 165 BPM, le plus souvent 160). Mesuré, sans recopier :

- kick à chaque temps partout ; snare sur les pas 3 et 10 partout (DJ Sam ajoute 14 et 15 une mesure sur deux) ;
- toms sur 6 et 14 partout (souvent doublés d'une ouverte chez DJ Sam) ;
- une ligne de percussion sur 0, 3, 8 et 11, avec une reprise sur le 15 : la charleston fermée chez DJ Sam (cloche
  sur 0, 3, 8 et 10), trois sons accordés dans les autres ;
- **aucune charleston en croches** : c'était la grosse erreur de la première fiche ;
- basse (DJ Sam) sur les temps, tenue, reprise sur 14 ou 15.

La fiche suit ces mesures ; le tempo passe à 145-170, 160 par défaut.

## Le bouyon validé à l'écoute (2026-12-26)

L'utilisateur, sur les dix boucles du 2e essai : « Tout sonne bouyon […] J'ai des variations du genre, je kiffe. »
Le bouyon est le premier style du catalogue validé. Plus tard, hors de la boucle : l'arrangement, les sons, la
mélodie, et les formes plus longues que 8 mesures (roulements de transition placés dans le morceau). Le bouyon
« classique », plus lent (130 à 145 BPM d'après Nogar Beats), n'a pas encore de source mesurée.
