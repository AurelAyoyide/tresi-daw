# Rythmes arabes, turcs et maghrébins (PAS FINIS)

Le maqsum : dum, tek, -, tek, dum, -, tek, - (en croches). Le dum joue au kick, le tek au rim (la darbouka). Moteur
commun, fiches dans `crates/tresi-rhythm/src/world/data/orient.rs`.

| Style | Code | Tempo | Ce qui le distingue |
| --- | --- | --- | --- |
| Raï | `rai-1-…` | 95 à 118 (105) | maqsum, clap 2 et 4, shaker, swing 56 % |
| Chaabi | `chaabi-1-…` | 100 à 125 (112) | roulé presque en triolets (swing 66 %), toms |
| Mahraganat | `mahraganat-1-…` | 120 à 140 (128) | électro du Caire : kick à chaque temps, tek appuyé, 808 |
| Khaleeji, pop arabe | `khaleeji-1-…` | 90 à 112 (100) | la frappe de mains en 3 + 3 + 2, swing 64 % |
| Pop turque | `popturque-1-…` | 100 à 128 (112) | maqsum sous une snare 2 et 4 |

## Sources

- Wikipedia : « Maqsum », « Arabic rhythm », « Raï », « Chaabi (Algeria) », « Mahraganat », « Khaleeji ».
- MusicRadar, « Middle Eastern percussion ».

**Reste à faire** : l'écoute. Le chaabi et le khaleeji vivent souvent en 6/8 ; ici un 4/4 très swingué qui l'imite.
Les mesures impaires (9/8 turc, 7/8 des Balkans) ne tiennent pas dans le moteur commun : voir le catalogue.
