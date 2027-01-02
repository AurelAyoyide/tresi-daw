# Où en est chaque genre

Page écrite par le programme, à ne pas modifier à la main : `cargo run -p tresi-ecoute -- etat`.

- **68** genres validés à l'écoute par l'utilisateur
- **64** genres en attente (bêta) : ils jouent, mais ne sont pas validés
- **28** genres pas commencés
- **2** genres sur 132 dans le moteur unique ; les autres attendent la migration (`REGLES.md`)

« Validé » vaut pour la boucle de batterie de 8 mesures, pas pour l'arrangement ni les sons. Les simples réglages d'un
genre d'ici (trap mélodique, new jazz…) et les sources de chaque genre sont dans `rythmes/CATALOGUE.md`.

## Validés (68)

| Genre | Version | Moteur | Validé le |
| --- | --- | --- | --- |
| 2000s swag (son prodbycircus, Lil Tecca : stabs, shakers qui rebondissent, 90-110 BPM) | `swag-6` | ancien | 2027-01-02 |
| 2000s West Coast | `compton-2` | ancien | 2026-12-27 |
| 3-step | `threestep-3` | ancien | 2027-01-02 |
| afro house | `afrohouse-3` | ancien | 2027-01-02 |
| afro trap | `afrotrap-3` | ancien | 2026-12-27 |
| afro-dancehall | `afrodancehall-2` | ancien | 2026-12-26 |
| afro-drill (Asakaa) | `afrodrill-2` | ancien | 2026-12-27 |
| afro-pop française | `afropop-2` | ancien | 2026-12-27 |
| afrobeats | `afrobeats-4` | ancien | 2026-12-27 |
| afrobeats classique | `afrobeatsclassique-1` | ancien | 2026-12-27 |
| afroswing | `afroswing-3` | ancien | 2026-12-27 |
| boom bap | `boombap-2` | ancien | 2026-12-23 |
| bouyon | `bouyon-1` | ancien | 2026-12-26 |
| brega funk | `bregafunk-4` | ancien | 2027-01-02 |
| coupé-décalé | `coupedecale-2` | ancien | 2027-01-02 |
| crunk | `crunk-4` | ancien | 2027-01-02 |
| dancehall | `dancehall-2` | ancien | 2026-12-26 |
| dancehall classique | `dancehallclassique-1` | ancien | 2026-12-26 |
| dancehall génération McGregor | `dancehallmcgregor-3` | ancien | 2027-01-02 |
| dancehall génération rimshot | `dancehallrim-1` | ancien | 2026-12-26 |
| dancehall trap | `dancehalltrap-3` | ancien | 2026-12-26 |
| dembow dominicain | `dembow-2` | ancien | 2026-12-26 |
| drift funk | `driftfunk-1` | ancien | 2027-01-02 |
| drift phonk | `driftphonk-6` | ancien | 2027-01-02 |
| drill | `drill-4` | ancien | 2026-12-26 |
| drill de Chicago | `chicagodrill-2` | ancien | 2026-12-27 |
| drill de New York | `nydrill-2` | ancien | 2026-12-27 |
| drill française | `drillfr-1` | ancien | 2026-12-27 |
| drum and bass | `dnb-4` | ancien | 2027-01-02 |
| funk 150 | `funkcent-4` | ancien | 2027-01-02 |
| funk carioca (tamborzão) | `funkcarioca-3` | ancien | 2027-01-02 |
| G-funk des années 90 | `gfunk-3` | ancien | 2027-01-02 |
| gqom | `gqom-4` | ancien | 2027-01-02 |
| hood trap | `hoodtrap-6` | ancien | 2026-12-26 |
| house | `house-4` | ancien | 2027-01-02 |
| jerk | `jerk-4` | ancien | 2027-01-02 |
| jersey club | `jerseyclub-4` | ancien | 2027-01-02 |
| jersey drill | `jerseydrill-4` | ancien | 2027-01-02 |
| kompa | `kompa-4` | ancien | 2027-01-02 |
| lo-fi | `lofi-4` | ancien | 2027-01-02 |
| mandelão, automotivo | `mandelao-4` | ancien | 2027-01-02 |
| Memphis rap (années 90) | `memphis-5` | unique | 2027-01-02 |
| moombahton | `moombahton-2` | ancien | 2026-12-26 |
| neoperreo | `neoperreo-1` | ancien | 2026-12-26 |
| Neptunes (boom bap léger et futuriste des années 2000 : Clipse, Nelly, Jay-Z) | `neptunes-6` | ancien | 2027-01-02 |
| phonk brésilien | `brphonk-5` | ancien | 2027-01-02 |
| phonk sombre | `phonk-4` | ancien | 2027-01-02 |
| pluggnb | `pluggnb-4` | ancien | 2027-01-02 |
| R&B drill (drill lente et suave) | `rnbdrill-1` | ancien | 2026-12-27 |
| R&B West Coast | `rnbwest-2` | ancien | 2027-01-02 |
| rage | `rage-2` | ancien | 2026-12-26 |
| rap UK underground | `ukunder-4` | ancien | 2027-01-01 |
| reggaeton classique | `reggaeton-2` | ancien | 2026-12-26 |
| reggaeton moderne | `reggaetonmoderne-2` | ancien | 2026-12-26 |
| reggaeton old school | `reggaetonoldschool-2` | ancien | 2026-12-26 |
| reggaeton rich | `reggaetonrich-1` | ancien | 2026-12-26 |
| sexy drill | `sexydrill-2` | ancien | 2026-12-27 |
| shatta | `shatta-1` | ancien | 2026-12-26 |
| super trap | `supertrap-4` | ancien | 2026-12-26 |
| tech house | `techhouse-4` | ancien | 2027-01-02 |
| trap | `trap-9` | unique | 2027-01-02 |
| UK garage (2-step) | `ukgarage-4` | ancien | 2027-01-02 |
| West Coast bounce | `westbounce-3` | ancien | 2026-12-28 |
| West Coast club (ratchet) | `ratchet-3` | ancien | 2027-01-02 |
| West Coast d'aujourd'hui (Shoreline Mafia, Fenix Flexin, Larry June) | `westcoast-3` | ancien | 2027-01-02 |
| West Coast hyphy (Bay Area) | `hyphy-4` | ancien | 2027-01-02 |
| West Coast trap (new west) | `newwest-3` | ancien | 2027-01-02 |
| Winners Circle drill (Brooklyn aérée) | `winnersdrill-1` | ancien | 2026-12-27 |

## En attente (64)

| Genre | Version | Moteur | Ce qui manque | Document |
| --- | --- | --- | --- | --- |
| amapiano | `amapiano-2` | ancien | écoute de l'utilisateur ; version 2 : deux projets lus et Kooldrink ; le log drum n'est pas lu | `docs/rythmes/AFRIQUE-DU-SUD.md` |
| azonto | `azonto-1` | ancien | écoute de l'utilisateur ; aucune source MIDI (le kit « Afrobeat Drumkit » n'a que des sons) | `docs/rythmes/AFRO.md` |
| bacardi | `bacardi-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/AFRIQUE-DU-SUD.md` |
| bachata | `bachata-1` | ancien | écoute de l'utilisateur ; musique de groupe imitée par une batterie ; guides croisés | `docs/rythmes/LATIN.md` |
| Baltimore club | `baltimore-1` | ancien | écoute de l'utilisateur ; le jersey vient d'un kit mesuré, les autres de guides croisés | `docs/rythmes/CLUB.md` |
| bhangra | `bhangra-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/ASIE.md` |
| Bollywood dansant | `bollywood-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/ASIE.md` |
| bongo flava | `bongoflava-1` | ancien | écoute de l'utilisateur ; aucune source MIDI (le kit « Afrobeat Drumkit » n'a que des sons) | `docs/rythmes/AFRO.md` |
| bounce (Nouvelle-Orléans) | `bounce-1` | ancien | écoute de l'utilisateur ; le jersey vient d'un kit mesuré, les autres de guides croisés | `docs/rythmes/CLUB.md` |
| breakbeat, big beat | `breakbeat-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/BREAKS.md` |
| breakcore | `breakcore-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/BREAKS.md` |
| budots | `budots-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/ASIE.md` |
| chaabi | `chaabi-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/ORIENT.md` |
| champeta | `champeta-1` | ancien | écoute de l'utilisateur ; aucune source MIDI (le kit « Afrobeat Drumkit » n'a que des sons) | `docs/rythmes/AFRO.md` |
| corridos tumbados | `corridos-1` | ancien | écoute de l'utilisateur ; musique de groupe imitée par une batterie ; guides croisés | `docs/rythmes/LATIN.md` |
| cumbia | `cumbia-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/DIVERS.md` |
| cumbia villera, sonidera | `villera-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/DIVERS.md` |
| dangdut, koplo | `dangdut-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/ASIE.md` |
| deep house | `deephouse-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/HOUSE.md` |
| Detroit, Flint | `detroit-1` | ancien | écoute de l'utilisateur ; deux MIDI « Flint Type » en local, trop peu pour une mesure | `docs/rythmes/RAP-SUD.md` |
| disco | `disco-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/HOUSE.md` |
| dubstep | `dubstep-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/ROYAUME-UNI.md` |
| EDM, big room | `bigroom-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/EDM.md` |
| eurodance | `eurodance-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/EDM.md` |
| footwork | `footwork-1` | ancien | écoute de l'utilisateur ; le jersey vient d'un kit mesuré, les autres de guides croisés | `docs/rythmes/CLUB.md` |
| forró, piseiro | `forro-1` | ancien | écoute de l'utilisateur ; musique de groupe imitée par une batterie ; guides croisés | `docs/rythmes/GROUPE.md` |
| funkot | `funkot-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/EDM.md` |
| gengetone | `gengetone-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/DANCEHALL.md` |
| grime | `grime-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/ROYAUME-UNI.md` |
| groovy soca | `groovysoca-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/SOCA.md` |
| guaracha, aleteo | `guaracha-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/EDM.md` |
| gwoka, bèlè | `gwoka-1` | ancien | écoute de l'utilisateur ; musique de groupe imitée par une batterie ; guides croisés | `docs/rythmes/GROUPE.md` |
| hardstyle | `hardstyle-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/EDM.md` |
| jungle | `jungle-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/ROYAUME-UNI.md` |
| K-pop dansante | `kpop-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/DIVERS.md` |
| kadans | `kadans-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/ZOUK.md` |
| khaleeji, pop arabe | `khaleeji-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/ORIENT.md` |
| kizomba, ghetto zouk | `kizomba-1` | ancien | écoute de l'utilisateur ; positions de deux tutos (Guto Keys à 92 BPM, Malcom Beatz) | `docs/rythmes/ZOUK.md` |
| kuduro | `kuduro-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/SOCA.md` |
| kwaito | `kwaito-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/AFRIQUE-DU-SUD.md` |
| mahraganat | `mahraganat-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/ORIENT.md` |
| mbalax | `mbalax-1` | ancien | écoute de l'utilisateur ; musique de groupe imitée par une batterie ; guides croisés | `docs/rythmes/GROUPE.md` |
| merengue | `merengue-1` | ancien | écoute de l'utilisateur ; musique de groupe imitée par une batterie ; guides croisés | `docs/rythmes/LATIN.md` |
| Miami bass | `miamibass-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/DIVERS.md` |
| Philly club | `phillyclub-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/BREAKS.md` |
| plugg | `plugg-1` | ancien | écoute de l'utilisateur ; aucune batterie MIDI en local, guides croisés | `docs/rythmes/TRAP-COUSINES.md` |
| pop | `pop-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/DIVERS.md` |
| pop pendjabie | `punjabi-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/ASIE.md` |
| pop turque | `popturque-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/ORIENT.md` |
| private school | `privateschool-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/AFRIQUE-DU-SUD.md` |
| R&B des années 2000 | `rnb-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/RAP-SUD.md` |
| raï | `rai-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/ORIENT.md` |
| reggae one drop | `reggae-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/DANCEHALL.md` |
| salsa, son | `salsa-1` | ancien | écoute de l'utilisateur ; musique de groupe imitée par une batterie ; guides croisés | `docs/rythmes/LATIN.md` |
| samba, pagode | `samba-1` | ancien | écoute de l'utilisateur ; musique de groupe imitée par une batterie ; guides croisés | `docs/rythmes/GROUPE.md` |
| sertanejo | `sertanejo-1` | ancien | écoute de l'utilisateur ; musique de groupe imitée par une batterie ; guides croisés | `docs/rythmes/GROUPE.md` |
| singeli | `singeli-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/DIVERS.md` |
| soca | `soca-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/SOCA.md` |
| speed garage, bassline | `speedgarage-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/BREAKS.md` |
| techno | `techno-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/HOUSE.md` |
| trance | `trance-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/EDM.md` |
| UK funky | `ukfunky-1` | ancien | écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | `docs/rythmes/ROYAUME-UNI.md` |
| zouglou | `zouglou-1` | ancien | écoute de l'utilisateur ; un seul projet lu (Mister Janoh, 610 vues), la basse supposée | `docs/rythmes/AFRO.md` |
| zouk | `zouk-1` | ancien | écoute de l'utilisateur ; positions d'un tuto (Guto Keys, zouk-kompa à 85 BPM) et de Wikipedia | `docs/rythmes/ZOUK.md` |

## Pas commencés (28)

| Genre | D'où |
| --- | --- |
| Drill irlandaise, australienne, néerlandaise, canadienne | monde |
| Ndombolo, rumba congolaise (seben) | Congo |
| Alté, afro-fusion | Nigeria |
| Lagu timur | Est de l'Indonésie |
| Chopped & screwed (ralenti, 60-75) | Houston |
| Cloud rap (half-time, nappes) | États-Unis |
| Emo rap (SoundCloud, half-time, guitare) | États-Unis |
| Pop des années 2000 (Timbaland, Max Martin, 95-110) | États-Unis, Suède |
| Dance-pop (115-128) | États-Unis, monde |
| Synth-pop, synthwave (années 80, 100-120) | États-Unis, Royaume-Uni |
| Électro-pop (115-130) | États-Unis, monde |
| Hyperpop, digicore (140-170) | États-Unis, Royaume-Uni |
| Bedroom pop, indie pop (80-110) | États-Unis |
| Pop-punk (150-180, batterie jouée) | États-Unis |
| R&B actuel, alt-R&B (The Weeknd, SZA, 60-100) | États-Unis |
| Country moderne, country-trap (« Old Town Road ») | États-Unis |
| Rock classique (années 60-70, 100-140) | États-Unis, Royaume-Uni |
| Hard rock, heavy metal (double pédale, 100-200) | Royaume-Uni, États-Unis |
| Punk (160-200) | Royaume-Uni, États-Unis |
| Rock alternatif, grunge (années 90) | États-Unis |
| Indie rock, garage rock (années 2000) | États-Unis, Royaume-Uni |
| Funk, funk rock (ghost notes, 95-120) | États-Unis |
| Trap brasileiro (Matuê, Teto, L7nnon) | Brésil |
| Pagodão baiano (pagode de Bahia, plus rapide que celui de Rio) | Bahia |
| Arrocha | Nord-Est du Brésil |
| Glam stomp : le rythme de « Black Skinhead » (glam rock et rap : Kanye, Travis Scott, Billie Eilish) ; code `glamstomp-` | États-Unis |
| Tektonik : l'electro dansante française de la fin des années 2000 (la danse de la Tecktonik, l'electro house de l'époque) | France, Belgique |
| Logobi : la danse et le rythme d'Abidjan, cousin du coupé-décalé (ligne 49) et du zouglou (ligne 50) | Côte d'Ivoire |
