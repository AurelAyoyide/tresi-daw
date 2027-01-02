# Registre des angles morts

Une ligne par dimension d'une boucle du moteur unique (`MOTEUR-UNIQUE.md`) : qui décide, d'où vient la valeur, quel test
la garde. `tests/maker_registre.rs` refuse une dimension sans ligne, une ligne sans test et un test qui n'existe pas.

| Dimension | Qui décide | D'où vient la valeur | Test qui la garde |
| --- | --- | --- | --- |
| instruments | la fiche (`sounds`), chacun avec sa preuve | morceaux, projets lus, oreille | `an_instrument_without_a_source_is_refused` |
| tempo | le code de la boucle, dans la plage de la fiche | tempos mesurés du style | `every_graded_dimension_is_moved_by_a_damage` |
| mesure | la fiche ; chaque place se compte dans sa mesure | grilles lues | `every_bar_is_six_eighths_long` |
| swing | la fiche, appliqué par `play.rs` | grilles lues (50 : droit) | `the_grid_is_kept` |
| décalages | la fiche ; une piste un peu en avance ou en retard, toujours pareil | grilles lues | `a_pushed_track_keeps_its_place` |
| densité | les tables de chaque piste ; la fiche en donne les bornes | coups comptés par mesure | `every_sheet_passes_the_gate` |
| grosse caisse | `low.rs` : douze tirages, choix selon les écarts | places et écarts comptés (trap), quatre grilles lues (Memphis) | `damaged_loops_fail` |
| basse avec la grosse caisse | `low.rs`, note par note, selon que le kick joue ou non | part des notes sous un kick et sans kick | `damaged_loops_fail` |
| hauteurs et glissés | `low.rs` (hauteurs), `play.rs` (glissés) | MIDI de 808 comptés | `damaged_loops_fail` |
| contretemps et appels | `rest.rs`, après le kick, jamais dessus | groupes de coups comptés | `damaged_loops_fail` |
| charleston | `hats.rs` : une manière par boucle | manières comptées ou lues | `damaged_loops_fail` |
| roulements | `hats.rs` : d'une croche à une croche, une noire au plus | roulements comptés, règles de l'oreille | `rolls_keep_to_the_beat` |
| percussions et couleurs | `rest.rs` : une phrase, ou un coup rare dans un trou | phrases lues, places validées à l'oreille | `rare_hits_keep_one_place_in_the_holes` |
| liens entre pistes | l'ordre d'écriture ; la fiche donne la part permise | liens mesurés | `damaged_loops_fail` |
| vélocités | `play.rs`, selon la place du coup | bornes des versions validées | `damaged_loops_fail` |
| forme sur 8 mesures | `story.rs` : une forme tirée parmi celles de la fiche | formes comptées | `a_form_that_is_not_held_is_refused` |
| contenu de B et C | `story.rs` | part des pistes qui changent, comptée | `every_sheet_passes_the_gate` |
| retouches A′ | `story.rs` : quatre coups au plus | écarts comptés entre deux reprises | `a_return_is_touched_lightly` |
| fin de phrase | `story.rs` : elle change toujours la huitième mesure | changements comptés dans la huitième mesure | `the_last_bar_ends_the_phrase` |
| énergie | la fiche : un facteur sur les chances | supposée | `too_little_variety_is_refused` |
| variété entre boucles | la porte d'entrée, sur 1 000 boucles | objectif choisi | `too_little_variety_is_refused` |
| règles propres au style | la fiche | oreille et sources du style | `every_graded_dimension_is_moved_by_a_damage` |

## Ce que les fiches supposent

Ces dimensions sont déclarées « non vérifiées » dans la fiche, avec la raison. Un test compare cette liste aux fiches.

- `trap-9` : énergie, variété entre boucles.
- `memphis-5` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `ukunder-5` : roulements, forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `jerk-5` : contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `pluggnb-5` : contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `phonk-5` : contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `driftphonk-7` : basse avec la grosse caisse, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `driftfunk-2` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `brphonk-6` : contretemps et appels, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `rage-4` : grosse caisse, roulements, forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `hoodtrap-7` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `supertrap-5` : grosse caisse, forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `drill-6` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `nydrill-3` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `sexydrill-3` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `chicagodrill-3` : basse avec la grosse caisse, forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `afrodrill-3` : charleston, forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `drillfr-2` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `winnersdrill-2` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `rnbdrill-2` : tempo, forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `compton-3` : charleston, forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `crunk-5` : contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `gfunk-4` : contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `gfunk-5` : hauteurs et glissés, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `hyphy-5` : contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `lofi-5` : basse avec la grosse caisse, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `lofi-6` : basse avec la grosse caisse, hauteurs et glissés, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `neptunes-7` : contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `newwest-4` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `ratchet-4` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `rnbwest-3` : basse avec la grosse caisse, forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `swag-7` : contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `swag-8` : hauteurs et glissés, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `westbounce-4` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `westcoast-4` : swing, basse avec la grosse caisse, forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `westcoast-5` : swing, basse avec la grosse caisse, hauteurs et glissés, forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `boombap-4` : basse avec la grosse caisse, forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `funkcarioca-4` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `funkcent-5` : contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `mandelao-5` : contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `bregafunk-5` : contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `reggaeton-3` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `reggaetonrich-2` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `reggaetonoldschool-3` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `reggaetonmoderne-3` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `neoperreo-2` : grosse caisse, contretemps et appels, charleston, forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `dembow-3` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `moombahton-3` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `dancehall-3` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `dancehall-4` : hauteurs et glissés, forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `dancehallclassique-2` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `dancehallclassique-3` : hauteurs et glissés, forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `dancehallmcgregor-4` : contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `dancehallmcgregor-5` : hauteurs et glissés, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `dancehallrim-2` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `dancehallrim-3` : hauteurs et glissés, forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `dancehalltrap-4` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `shatta-2` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `afrodancehall-3` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `afrobeats-5` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `afrobeatsclassique-2` : basse avec la grosse caisse, forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `afropop-3` : basse avec la grosse caisse, forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `afroswing-4` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `afrotrap-4` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `coupedecale-3` : basse avec la grosse caisse, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `house-5` : basse avec la grosse caisse, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `house-6` : basse avec la grosse caisse, hauteurs et glissés, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `techhouse-5` : basse avec la grosse caisse, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `afrohouse-4` : basse avec la grosse caisse, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `afrohouse-5` : basse avec la grosse caisse, hauteurs et glissés, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `ukgarage-5` : basse avec la grosse caisse, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `dnb-5` : basse avec la grosse caisse, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `jerseyclub-5` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `jerseydrill-5` : contretemps et appels, forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `gqom-5` : contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `threestep-4` : basse avec la grosse caisse, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `threestep-5` : basse avec la grosse caisse, hauteurs et glissés, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `bouyon-2` : forme sur 8 mesures, contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.
- `kompa-5` : contenu de B et C, retouches A′, fin de phrase, énergie, variété entre boucles.

## Ce qu'aucun test ne garde

- **Si la boucle plaît.** La note dit qu'une boucle tient sa fiche et n'a aucune erreur connue. Seule l'écoute dit le reste.
- **Une piste prise dans une autre bonne boucle du même style.** Une charleston de trap sur une autre boucle de trap passe : les
  vrais morceaux ne montrent aucun lien entre kick et charleston, la note n'en invente pas.
- **Le choix des sons** (one-shots, volume, effets) : hors du moteur de rythme.
- **Le décalage humain au hasard** : les kits mesurés sont calés sur la grille. Un décalage écrit dans la fiche (`push`), lui, est gardé.
- **Les vélocités des vrais morceaux** : 29 charlestons sur 32 ont une force constante dans les kits. Les bornes viennent donc
  des versions validées à l'oreille.
- **L'arrangement au-delà de 8 mesures** (intro, couplet, refrain).
- **Une nouvelle version d'un ancien style, hors du moteur unique.** La liste gelée porte sur les styles, pas sur leurs versions :
  les corrections en cours doivent encore pouvoir sortir. À fermer style par style pendant la migration.
