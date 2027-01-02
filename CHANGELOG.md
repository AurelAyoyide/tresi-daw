# Journal des changements

Toutes les évolutions notables de Tresi. Le format suit [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/) et
la numérotation suit [SemVer](https://semver.org/lang/fr/) : tant que la version commence par 0, une version mineure
peut changer une sortie.

Deux numéros vivent à côté de celui-ci et ne se confondent pas avec lui :

- **la version de chaque moteur de rythme** (`trap-5-…`, `drill-3-…`) est inscrite dans le code d'une boucle ; un
  moteur qui change sa sortie prend un nouveau numéro, et les anciens codes rejouent toujours leur boucle à l'octet
  près (`crates/tresi-rhythm/tests/golden.rs`) ;
- **la version du dépôt** (ce fichier, `Cargo.toml`) dit ce que contient l'ensemble ; chaque version publiée a son
  étiquette Git `vX.Y.Z` et sa page de publication sur GitHub.

Un test (`crates/tresi-guard/tests/changelog.rs`) vérifie que la version de `Cargo.toml` a sa section ici.

## [Non publié]

- **Kompa, version 5 (à écouter)** : `kompa-5`, au moteur unique. La 4 reste celle par défaut.
- **Bouyon, version 2 (à écouter)** : `bouyon-2`, au moteur unique. La 1 reste celle par défaut.
- **3-step, versions 4 et 5 (à écouter)** : `threestep-4` et `threestep-5` (avec les glissés de basse), au moteur unique. La 3 reste celle par défaut.
- **Gqom, version 5 (à écouter)** : `gqom-5`, au moteur unique. La 4 reste celle par défaut.
- **Jersey drill, version 5 (à écouter)** : `jerseydrill-5`, au moteur unique. La 4 reste celle par défaut.
- **Jersey club, version 5 (à écouter)** : `jerseyclub-5`, au moteur unique. La 4 reste celle par défaut.
- **Drum and bass, version 5 (à écouter)** : `dnb-5`, au moteur unique. La 4 reste celle par défaut.
- **UK garage, version 5 (à écouter)** : `ukgarage-5`, au moteur unique. La 4 reste celle par défaut.
- **Afro house, versions 4 et 5 (à écouter)** : `afrohouse-4` et `afrohouse-5` (avec les glissés de basse), au moteur unique. La 3 reste celle par défaut.
- **Tech house, version 5 (à écouter)** : `techhouse-5`, au moteur unique. La 4 reste celle par défaut.
- **House, versions 5 et 6 (à écouter)** : `house-5` et `house-6` (avec les glissés de basse), au moteur unique. La 4 reste celle par défaut.
- **Coupé-décalé, version 3 (à écouter)** : `coupedecale-3`, au moteur unique. La 2 reste celle par défaut.
- **Afro trap, version 4 (à écouter)** : `afrotrap-4`, au moteur unique. La 3 reste celle par défaut.
- **Afroswing, version 4 (à écouter)** : `afroswing-4`, au moteur unique. La 3 reste celle par défaut.
- **Afro-pop française, version 3 (à écouter)** : `afropop-3`, au moteur unique. La 2 reste celle par défaut.
- **Afrobeats classique, version 2 (à écouter)** : `afrobeatsclassique-2`, au moteur unique. La 1 reste celle par défaut.
- **Afrobeats, version 5 (à écouter)** : `afrobeats-5`, au moteur unique. La 4 reste celle par défaut.
- **Afro-dancehall, version 3 (à écouter)** : `afrodancehall-3`, au moteur unique. La 2 reste celle par défaut.
- **Shatta, version 2 (à écouter)** : `shatta-2`, au moteur unique. La 1 reste celle par défaut.
- **Dancehall trap, version 4 (à écouter)** : `dancehalltrap-4`, au moteur unique. La 3 reste celle par défaut.
- **Dancehall génération rimshot, versions 2 et 3 (à écouter)** : `dancehallrim-2` et `dancehallrim-3` (avec les glissés de basse), au moteur unique. La 1 reste celle par défaut.
- **Dancehall génération McGregor, versions 4 et 5 (à écouter)** : `dancehallmcgregor-4` et `dancehallmcgregor-5` (avec les glissés de basse), au moteur unique. La 3 reste celle par défaut.
- **Dancehall classique, versions 2 et 3 (à écouter)** : `dancehallclassique-2` et `dancehallclassique-3` (avec les glissés de basse), au moteur unique. La 1 reste celle par défaut.
- **Dancehall, versions 3 et 4 (à écouter)** : `dancehall-3` et `dancehall-4` (avec les glissés de basse), au moteur unique. La 2 reste celle par défaut.
- **Moombahton, version 3 (à écouter)** : `moombahton-3`, au moteur unique. La 2 reste celle par défaut.
- **Dembow dominicain, version 3 (à écouter)** : `dembow-3`, au moteur unique. La 2 reste celle par défaut.
- **Neoperreo, version 2 (à écouter)** : `neoperreo-2`, au moteur unique. La 1 reste celle par défaut.
- **Reggaeton moderne, version 3 (à écouter)** : `reggaetonmoderne-3`, au moteur unique. La 2 reste celle par défaut.
- **Reggaeton old school, version 3 (à écouter)** : `reggaetonoldschool-3`, au moteur unique. La 2 reste celle par défaut.
- **Reggaeton « Rich », version 2 (à écouter)** : `reggaetonrich-2`, au moteur unique. La 1 reste celle par défaut.
- **Reggaeton, version 3 (à écouter)** : `reggaeton-3`, au moteur unique. La 2 reste celle par défaut.
- **Brega funk, version 5 (à écouter)** : `bregafunk-5`, au moteur unique. La 4 reste celle par défaut.
- **Mandelão, version 5 (à écouter)** : `mandelao-5`, au moteur unique. La 4 reste celle par défaut.
- **Funk 150, version 5 (à écouter)** : `funkcent-5`, au moteur unique. La 4 reste celle par défaut.
- **Funk carioca, version 4 (à écouter)** : `funkcarioca-4`, au moteur unique. La 3 reste celle par défaut.
- **Boom bap, version 4 (à écouter)** : `boombap-4`, au moteur unique. La 2 reste celle par défaut.
- **West Coast d'aujourd'hui, versions 4 et 5 (à écouter)** : `westcoast-4` et `westcoast-5` (avec les glissés de basse), au moteur unique. La 3 reste celle par défaut.
- **West Coast bounce, version 4 (à écouter)** : `westbounce-4`, au moteur unique. La 3 reste celle par défaut.
- **2000s swag, versions 7 et 8 (à écouter)** : `swag-7` et `swag-8` (avec les glissés de basse), au moteur unique. La 6 reste celle par défaut.
- **R&B West Coast, version 3 (à écouter)** : `rnbwest-3`, au moteur unique. La 2 reste celle par défaut.
- **Ratchet, version 4 (à écouter)** : `ratchet-4`, au moteur unique. La 3 reste celle par défaut.
- **West Coast trap, version 4 (à écouter)** : `newwest-4`, au moteur unique. La 3 reste celle par défaut.
- **Neptunes, version 7 (à écouter)** : `neptunes-7`, au moteur unique. La 6 reste celle par défaut.
- **Lo-fi, versions 5 et 6 (à écouter)** : `lofi-5` et `lofi-6` (avec les glissés de basse), au moteur unique. La 4 reste celle par défaut.
- **Hyphy, version 5 (à écouter)** : `hyphy-5`, au moteur unique. La 4 reste celle par défaut.
- **G-funk, versions 4 et 5 (à écouter)** : `gfunk-4` et `gfunk-5` (avec les glissés de basse), au moteur unique. La 3 reste celle par défaut.
- **Crunk, version 5 (à écouter)** : `crunk-5`, au moteur unique. La 4 reste celle par défaut.
- **West Coast des années 2000, version 3 (à écouter)** : `compton-3`, au moteur unique. La 2 reste celle par défaut.
- **Moteur unique** : chaque ligne de basse peut avoir sa propre durée de note, au lieu d'une seule pour tout le genre.
- **Moteur unique** : un son peut remplacer le contretemps dans les mesures où il se tait (le rim du lo-fi).
- **R&B drill, version 2 (à écouter)** : `rnbdrill-2`, au moteur unique. La 1 reste celle par défaut.
- **Winners Circle drill, version 2 (à écouter)** : `winnersdrill-2`, au moteur unique. La 1 reste celle par défaut.
- **Drill française, version 2 (à écouter)** : `drillfr-2`, au moteur unique. La 1 reste celle par défaut.
- **Afro-drill, version 3 (à écouter)** : `afrodrill-3`, au moteur unique. La 2 reste celle par défaut.
- **Drill de Chicago, version 3 (à écouter)** : `chicagodrill-3`, au moteur unique. La 2 reste celle par défaut.
- **Sexy drill, version 3 (à écouter)** : `sexydrill-3`, au moteur unique. La 2 reste celle par défaut.
- **Drill de New York, version 3 (à écouter)** : `nydrill-3`, au moteur unique. La 2 reste celle par défaut.
- **UK drill, version 6 (à écouter)** : `drill-6`, au moteur unique. La 4 reste celle par défaut.
- **Super trap, version 5 (à écouter)** : `supertrap-5`, au moteur unique. La 4 reste celle par défaut.
- **Moteur unique** : la charleston peut changer de hauteur d'un coup à l'autre, et glisser dans ses roulements (super trap).
- **Hood trap, version 7 (à écouter)** : `hoodtrap-7`, au moteur unique. La 6 reste celle par défaut.
- **Rage, version 4 (à écouter)** : `rage-4`, au moteur unique. La 2 reste celle par défaut.
- **Moteur unique** : un roulement de fin de phrase peut mener au dernier coup d'une piste posé sur un temps (la caisse claire de la drill), et une fiche peut garder deux pistes toujours ou jamais ensemble.
- **Phonk brésilien, version 6 (à écouter)** : `brphonk-6`, au moteur unique. La 5 reste celle par défaut.
- **Drift funk, version 2 (à écouter)** : `driftfunk-2`, au moteur unique. La 1 reste celle par défaut.
- **Drift phonk, version 7 (à écouter)** : `driftphonk-7`, au moteur unique. La 6 reste celle par défaut.
- **Phonk sombre, version 5 (à écouter)** : `phonk-5`, au moteur unique. La 4 reste celle par défaut.
- **Pluggnb, version 5 (à écouter)** : `pluggnb-5`, au moteur unique. La 4 reste celle par défaut.
- **Jerk, version 5 (à écouter)** : `jerk-5`, au moteur unique. La 4 reste celle par défaut.
- **Rap UK underground, version 5 (à écouter)** : `ukunder-5`, premier genre migré vers le moteur unique. La 4 reste celle par défaut.
- **La basse du moteur unique a ses propres lignes** et garde ses glissés avec du swing, ce que les anciens moteurs perdaient. Une piste
  peut jouer un peu en avance ou en retard.
- **Le moteur unique sort de la trap** : un kick sur tous les temps, des boucles sans grosse caisse ou sans charleston, un contretemps à
  n'importe quelle place et plusieurs percussions. Trap 9 et Memphis 5 gardent leurs boucles, à l'octet près.
- **Le moteur unique joue dans d'autres mesures que 4/4**, 6/8 d'abord : la grille, les appuis, la forme et le fichier MIDI suivent la mesure
  de la fiche. Aucun style ne s'en sert encore.
- **Chaque percussion nommée par une source a sa piste** (claquement, timbal, bongo, triangle, tambourin, crash, stomp, voix, effet) ; `perc` ne
  reste que là où personne ne dit ce que c'est (`docs/rythmes/PERCUSSIONS.md`).
- **La basse porte son vrai nom** dans le moteur unique : une 808, une basse ou un log drum sont trois pistes différentes. Les boucles déjà
  validées ne changent pas.
- **`ukunder-3` est retirée** : elle recopiait onze morceaux note pour note. Ses codes sont refusés ; `ukunder-4`, la version validée, garde son
  numéro et ses boucles, à l'octet près.
- **La carte d'identité des genres** (`docs/cartes/`) : sons obligatoires, possibles et interdits, vraie basse, et la source de chacun.
  Trap et Memphis ont la leur ; les 66 autres genres validés attendent dans une liste qui ne peut que raccourcir. Un test joue 300
  boucles par carte et refuse tout son que la carte ne permet pas. Aucune boucle ne change.
- **Aucun nouveau genre avant la fin de la migration** : la vérification refuse une PR qui en ajoute un tant qu'un style reste
  dans les anciens moteurs.
- **Aucune copie ni fonction inutile de plus** : la vérification refuse une fonction recopiée mot pour mot et une fonction que seuls
  des tests appellent. Les 25 copies et les 18 fonctions d'avant sont dans des listes qui ne peuvent que raccourcir.
- **La page d'état des genres** (`docs/ETAT-DES-GENRES.md`) : validés, en attente, pas commencés, et quel moteur joue chacun.
  Le programme l'écrit (`tresi-ecoute etat`) ; elle remplace le tableau tenu à la main dans `ARCHITECTURE.md` et la commande
  `fiches`. Le turbo-folk, oublié jusqu'ici, y a sa ligne.
- **La liste des styles validés** (`docs/STYLES-VALIDES.txt`) : 68 styles, leur version et le jour de leur validation. Le code
  doit dire la même chose, et la vérification refuse que la liste change sans l'étiquette `oreille-ok` de l'utilisateur.
- **Une seule PR ouverte à la fois** : la vérification refuse une PR tant qu'une plus ancienne est ouverte (`docs/REGLES.md`,
  règle 4).
- **Les glissés de basse après un silence s'entendent** dans les écoutes de batterie seule (shatta et UK garage surtout) : la
  basse y est écrite par le même code que dans les boucles avec mélodie. Les codes et les boucles avec mélodie ne changent pas.
- **La Memphis 5 est validée à l'écoute** le 2027-01-02 et devient la version par défaut : deuxième style joué par le moteur
  unique. Les codes `memphis-1-…` à `memphis-4-…` rejouent toujours leur boucle.
- **Moins de copies dans la mélodie** : chaque fiche prend ses tempos et son ressenti à son style de batterie ; le temps du
  glissé de 808 écrit en MIDI est une seule constante (90 ticks ; la fenêtre d'écoute garde son propre portamento) ; la hood trap, la super trap et la
  rage partagent la base de la trap au lieu de la recopier. Les boucles avec mélodie sont identiques,
  octet pour octet.
- **Les règles du projet** (`docs/REGLES.md`) : quinze règles pour tout travail dans le dépôt, avec ce qui tient chacune. La
  vérification refuse une PR de plus de 400 lignes ajoutées et tout type de fichier inconnu. Les anciens codes de boucles pourront
  disparaître une fois leur style passé au moteur unique.
- **La trap 9 est validée à l'écoute** le 2027-01-02 et devient la version par défaut : la trap est le premier style joué par le
  moteur unique. Les codes `trap-1-…` à `trap-7-…` rejouent toujours leur boucle.
- **Vingt-cinq batteries validées à l'écoute** le 2027-01-02 : les dix recettes en bêta (`kompa-4`, `crunk-4`, `lofi-4`,
  `threestep-3`, `house-4`, `afrohouse-3`, `techhouse-4`, `gqom-4`, `ukgarage-4`, `dnb-4`) et les quinze styles repris avec une
  forme. 62 styles du catalogue sont validés.
- **Plus de Python dans le dépôt** : les scripts de mesure et d'écriture de fiches, dont le moteur ne se servait pas, sont
  retirés, et Git ignore désormais ces fichiers. Le projet est entièrement en Rust.
- **Le moteur unique** (`crates/tresi-rhythm/src/maker/`, `docs/rythmes/MOTEUR-UNIQUE.md`) : un seul moteur compose dans un ordre
  fixe, d'après une fiche où chaque valeur porte sa preuve. Ses deux premiers styles sont `trap-9` et `memphis-5` ; les
  autres ne changent pas.
- **Une note par dimension** pour chaque boucle, calée sur les boucles validées et sur des boucles abîmées exprès.
- **La note reçoit Memphis 4**, validée à l'écoute : 180 boucles sur 200 passent, contre 90 avant. Les boucles des pilotes ne
  changent pas.
- **Écoute à l'aveugle** (`tresi-ecoute <dossier> 6 aveugle:trap:7:9 <corrigé>`) : deux versions mêlées sur les mêmes graines, sous des
  noms neutres, le corrigé dans un fichier à part.
- **Des barrières en CI** : un nouveau style passe par le moteur unique, la liste des anciens ne peut que raccourcir, un son sans
  source ou une forme non tenue est refusé. Le registre des angles morts (`docs/rythmes/ANGLES-MORTS.md`) dit quel test garde quoi.
- **Neuf autres styles validés ont une version avec une forme** (à écouter) : `phonk-4`, `bregafunk-4`, `jerk-4`, `funkcent-4`,
  `hyphy-4`, `brphonk-5`, `mandelao-4`, `neptunes-6`, `gfunk-3`. Leurs versions validées rejouent toujours leurs boucles.
- **Des sons retirés à tort reviennent** (à écouter, `docs/rythmes/INSTRUMENTS.md`) : shaker de fond du kompa (`kompa-4`), cloche
  rare du crunk (`crunk-4`), charleston du gqom (`gqom-4`), petit bois du lo-fi (`lofi-4`), congas de la house, de la tech house
  et du garage (`house-4`, `techhouse-4`, `ukgarage-4`), rim et shaker de la drum and bass (`dnb-4`), percussion du dancehall
  McGregor (`dancehallmcgregor-3`).
- **Un son rare reste rare** : la forme le faisait entrer dans presque toutes les boucles. Corrigé aussi dans `swag-6` et
  `driftphonk-6`.
- **Six styles validés ont une version avec une forme** (à écouter) : `memphis-4`, `pluggnb-4`, `swag-5`, `driftphonk-5`,
  `dancehallmcgregor-2`, `coupedecale-2`. Leurs versions validées rejouent toujours leurs boucles.
- **Chaque son a sa preuve** (`docs/rythmes/INSTRUMENTS.md`) : shaker du kompa, cloche du crunk, charleston du gqom et
  percussions vagues retirés des versions 3. Le kompa prend une vraie ligne de basse lue dans deux tutos.
- **Écoute** : la piste grave s'appelle `808`, `basse` ou `log-drum` selon le genre, et non plus toujours `808`.
- **Les boucles ont une forme** (`world/form.rs`, `docs/rythmes/FORME.md`) : sections A, B, C, reprises retouchées et vraie
  fin de phrase pour les dix styles en bêta, en version 3 (à écouter). Plus aucune boucle plate sur 200 par style. Les
  codes des versions 1 et 2 rejouent toujours leurs boucles.
- **Kompa, version 3** (à écouter) : son vrai tempo, 84 BPM (la version 2 jouait à 112, une erreur de mesure), des congas
  qui répondent et un « kale » à deux forces. Le 3-step corrige ses rims et le gqom gagne une façon de caisse.
- **Dix styles en bêta refaits en recettes** (à écouter) : `crunk-2`, `lofi-2`, `threestep-2`, `house-2`,
  `afrohouse-2`, `techhouse-2`, `gqom-2`, `ukgarage-2`, `dnb-2`, `kompa-2`, écrits d'après des morceaux mesurés et des
  tutos lus. Le crunk passe à son vrai tempo (102 BPM, la version 1 jouait à 76). Les codes des versions 1 rejouent
  toujours leurs boucles.
- **Contrôleur** : une double croche retardée par le swing n'est plus comptée comme un roulement.
- **Catalogue** : la tektonik (148) et le logobi (149, séparé du zouglou) ajoutés ; 149 styles.
- **`docs/PROMPT-DESIGN.md`** : le brief à donner à une IA de design pour toute l'interface (modes simple et expert, ordinateur, tablette, téléphone, coloré et ludique, français et anglais).
- **`docs/FEATURES.md`** : les 45 fonctions que le DAW doit avoir un jour (recording exclu), à faire après les batteries.
- **Jersey club et jersey drill validés** le 2026-12-29 à l'écoute (version 3 : « ça sonne comme ça devrait sonner »).
- **Jersey club et jersey drill, version 3** (à écouter) : un modèle de plus chacun (Lay Bankz « Tell Ur Girlfriend »
  lu dans le son ; le tuto de Jay Cactus pour Sdot Go, kick 0, 3, 6, 8, 12) et des tempos mesurés sur six morceaux :
  jersey club 140 par défaut (125 à 165), jersey drill 145 (124 à 150). Les codes des versions 1 et 2 rejouent
  toujours leurs boucles.
- **Jersey club et jersey drill, version 2** (à écouter) : trois modèles chacun, lus dans quatre tutos de producteurs
  (`ColdF1sh` 740 k, « How to ACTUALLY make Jersey Club » 453 k, deux tutos de Jay Cactus). Le kick du jersey (0, 4,
  8, 11, 14) joue à chaque mesure ; le jersey club garde son clap 10 et 12 et son grincement sur les temps (135 à 165
  BPM, 150 par défaut) ; le jersey drill prend une 808 qui glisse et une partie drill (kick 0, 3, 6, 8, 11, 14), à
  142 BPM comme « Notti Bop ». Les codes de la version 1 rejouent toujours leurs boucles.
- **Mélodies du 2000s swag validées** le 2026-12-29 (« pas nulles, mais pas incroyables ») : on les reprendra avec le
  compositeur. **Le rythme « Black Skinhead » s'appellera « glam stomp »** (code , ligne 147 du
  catalogue). Le compte du catalogue est mis à jour : 37 lignes validées sur 147.
- **West Coast hyphy (Bay Area) version 2, validée** le 2026-12-29 sur les mesures (`hyphy-2`, certitude ~80 %) : six
  modèles, un par morceau (The Federation « Hyphy » 99, « Tell Me When to Go » 105, « Super Hyphy » 103, « U and Dat »
  100, « Vans » 102, « Super Sic wit It » 100), grille lue dans le son ; presque plus de charleston ; rangé avec la
  West Coast (famille rap 2000), affiché « West Coast hyphy (Bay Area) » ; défaut 101 BPM.
- **West Coast club (ratchet) version 2, validée** le 2026-12-29 sur les mesures (`ratchet-2`, certitude ~85 %) : sept
  modèles, un par morceau de DJ Mustard (« Rack City » 99, « Who Do You Love » 96,5, « Toot It and Boot It » 95,
  « My Nigga » 85,5, « I'm Different » 98, « Bitches Ain't Shit » 92,5, « Show Me » 98), grille lue dans le son ;
  plage élargie à 84-104 BPM, 97 par défaut.
- **West Coast trap (new west) version 2, validée** le 2026-12-29 sur les mesures (`newwest-2`, certitude ~80 %) :
  douze modèles, un par morceau, lus dans le son de six morceaux de PayGotti (« Stranger » 98 et « Little Do You
  Know » 93 en plus) et de cinq type beats de 66 à 270 k vues ; mesure refaite par enregistrement exact du son ;
  tempo par défaut 93 (plage 68-100 inchangée).
- **2000s swag (batterie, `swag-3`) et West Coast d'aujourd'hui (`westcoast-2`) validés** le 2026-12-29 par
  l'utilisateur, sur l'avis donné (certitude ~80 % chacun) ; les mélodies du swag restent à écouter.
- Noms affichés de la West Coast, choisis par l'utilisateur : « 2000s West Coast » (`compton`), « West Coast club
  (ratchet) » (`ratchet`), « West Coast bounce » (`westbounce`), « West Coast trap (new west) » ; ce dernier style,
  né le jour même, change aussi de code : `westsample-1` devient `newwest-1` (aucune boucle donnée avant).
- **2000s swag, beat complet** : le swag a sa fiche de mélodie (`StyleId::Swag`, nouvelle famille « Rap 2000 ») :
  accords mineurs en stabs qui suivent le kick (do dièse mineur, fa dièse mineur, ré majeur du tuto Circus ; la quinte
  qui monte de shonci), lead court en pentatonique mineure, contre-mélodie une octave plus haut, rhodes, 808 courte.
  `tresi-ecoute <dossier> <n> swag` écrit désormais des boucles complètes (batterie swag-3 et mélodies).
- **West Coast trap (new west)** (`newwest-1`, nouveau style) : le son de PayGotti (« GTA » 80,5 BPM, « Watch It Burn » 93,
  « Uber Eats » 98, « My Evil Thoughts » 89, le tuto de `IIInfinite`) : batterie clairsemée sans charleston, percussions
  à la place, 808 longue ; cinq modèles lus dans le son des instrumentales.
- **2000s swag, version 3** (`swag-3`) : le « swag » voulu est celui de prodbycircus et des beats à la Lil Tecca
  (90-110 BPM), pas la snap de 2007 ; six modèles, un par tuto (Circus 2000s 105 BPM, futuristic 109, 8-bit 99, 90s 93,
  chinese 106, shonci et Mayze 96), grilles lues dans FL Studio ou dans le son.
- **Neptunes validé** (`neptunes-4`, 2026-12-29), sur la foi des sources : l'utilisateur a laissé trancher.
- **West Coast d'aujourd'hui, version 2** (`westcoast-2`) : quatre modèles (« Bands » de Shoreline Mafia 100 BPM, « Smoothies
  in 1991 » de Larry June 92 BPM, les tutos de `IIInfinite` et de Jay Cactus), d'après le son des morceaux.
- **Swag, version 2** (`swag-2`) : cinq modèles de l'ère swag de 2007-2011 (« Crank That » 70 BPM, « Turn My Swag On » 75,
  « Teach Me How To Dougie » 85, le tuto de blackt0m, la boucle « Dougie »), d'après trois tutos et le son des morceaux.
- Le style `neptunes` s'affiche « Neptunes (boom bap léger et futuriste des années 2000) » : le squelette du boom
  bap, moins dur que celui de New York ; le nom des producteurs, que l'utilisateur préfère garder (2026-12-29).
  Code inchangé.
- **Des modèles dans le moteur commun** (`world/model.rs`) : une version peut tenir plusieurs fiches, chacune calée sur
  un vrai morceau ; chaque boucle en tire une. **Rap des années 2000, version 4** (`neptunes-4`) : sept modèles
  (« Grindin' », « I Just Wanna Love U », trois boucles Joshhh Y2K, deux tutos), au lieu d'une grille moyenne.
- `tresi-ecoute` fait écouter la boucle la plus risquée **de chaque modèle** d'abord : les modèles droits et vides
  (« Grindin' ») ne risquent rien et n'étaient jamais choisis.
- **Rap des années 2000, version 3** (`neptunes-3`) : le kick suit les boucles de batterie audio du kit « Joshhh Y2K
  MultiKit » (0 toujours, 3 et 10 souvent, 6 et 9 parfois). Affiché « rap des années 2000 (« 2000s », « Y2K » ; son
  Neptunes) » : « Neptunes » est un duo de producteurs, pas un genre. Dix kits classés dans `STYLES-DES-KITS.md`.
- **Rap des années 2000, son Neptunes, version 2** (`neptunes-2`) : trois tutos YouTube et la grille lue dans le son
  de « Grindin' », « I Just Wanna Love U » et « Hot in Herre ». Kick 0 et 10, snare sèche 2 et 4, rim sur 7, cloche
  décalée, charleston rare ; 88 à 108 BPM, 98 par défaut. Affiché « rap des années 2000 (son Neptunes : Clipse,
  Nelly, Jay-Z) ». Bêta, en attente d'écoute.
- **West Coast bounce validé à l'écoute** (`westbounce-3`, 2026-12-28).
- **West Coast bounce, version 3** (`westbounce-3`) : la grille est lue dans le son de « FDT », « Still Brazy »
  et « Twist My Fingaz » (repli de l'énergie sur 32 pas). Kick 0, 6, 8 puis 2, 6, 8 ; charleston sur la grille des
  croches (2 et 10, puis paires collées 6-7 et 14-15) ; 92 à 110 BPM, 99 par défaut.
- **West Coast bounce, version 2** (`westbounce-2`) : à l'écoute, la v1 était « trop chargée, ça ne respire pas ».
  La charleston ne joue plus que ses grappes 1, 3, 4 et 9, 11, 12, sans croches tirées ni roulement ; plus de
  shaker ni d'ouverte ; kick 0, 6, 8 avec de rares coups ajoutés.
- **West Coast bounce** (`westbounce-1`), le son de YG sur « Still Brazy » (2016) : kick 0, 6, 8 et le 9 collé ;
  clap 2 et 4 ; charleston en grappes 1, 3, 4 et 9, 11, 12 qui rebondit vers le clap ; shaker, ouverte et
  percussion rares ; 92 à 110 BPM d'après trois instrumentales mesurées. Bêta, en attente d'écoute.
- Le ratchet s'affiche « West Coast club (son DJ Mustard, 2011-2014) » ; son code `ratchet-` ne change pas.
- **Ratchet** (`ratchet-1`), le son de YG et DJ Mustard (2010-2015) : kick 0 toujours, 6 et 10 souvent ; clap 2 et
  4 avec un roulement en fin de phrase ; charleston en croches et roulements en triples croches ; ouverte rare sur
  le « et » du 2 ; le « hey » sur les contretemps (piste perc, une boucle sur deux) ; 86 à 104 BPM d'après quatre
  instrumentales mesurées. Bêta, en attente d'écoute.
- **G-funk des années 90 validé à l'écoute** (`gfunk-2`, 2026-12-27).
- **West Coast des années 2000 validée à l'écoute** (`compton-2`, 2026-12-27) et renommée à l'affichage « West Coast
  des années 2000 (son Dr. Dre, The Game, 50 Cent) » : « Compton » était le nom du dossier du kit, pas un genre. Le
  préfixe de code `compton-` ne change pas, les codes donnés rejouent leur boucle.
- **G-funk des années 90, version 2** (`gfunk-2`) d'après trois tutos YouTube qui s'accordent : kick 0, 6, 8 ;
  gros clap 2 et 4 ; croches de charleston, une sur deux plus douce ; ouvertes et cloche rares ; basse de synthé
  qui glisse. En attente d'écoute.
- **West Coast des années 2000, version 2** (`compton-2-…`) : poids lus pas par pas dans les 20 MIDI du kit
  « COMPTON 2000s » (kick 0, 10, 3 ; clap 2, 4 et le « a » du 2 ; shaker en grappes ; 808 longue) ; croches de
  charleston douces dans 4 boucles sur 10. Les codes `compton-1-…` rejouent leur boucle.
- Les écoles de la théorie dans `tresi-theory::school`, chaque valeur avec sa source : le système turc
  d'Arel-Ezgi-Uzdilek (53 commas, tétracordes, 7 makams pas à pas), la théorie arabe en 24 quarts de ton, les
  tierces neutres médiévales et l'ordre régional de la tierce du rast (Égypte, Syrie, Turquie), les 22 shrutis, et
  pour les 14 ragas les notes interdites, les pakad, les ornements et les variantes de chaque auteur. Ce qu'aucune
  source ne fixe est écrit dans `docs/THEORIE-AUDIT.md`. Aucun moteur ne s'en sert : la sortie des boucles ne change
  pas.
- Les spécialités de la théorie dans `tresi-theory` : basse chiffrée lue et réalisée à quatre voix
  (`grammar::figured`), analyse de Schenker (réduction, ligne fondamentale, arpège de la basse, `grammar::schenker`),
  ragas (thaat, 14 ragas, 72 melakarta, `raga`), 15 maqamat en 9 familles, accordages (Pythagore, mésotonique, juste,
  gamelan, `tuning`), série harmonique et accords spectraux (`spectral`), orchestration (intervalles graves, un
  instrument par voix, `orchestration`). Aucun moteur ne s'en sert encore : la sortie des boucles ne change pas.
- **Super trap 4** (`supertrap-4-…`) : la perc en ornement de fin de phrase et une ouverte au plus par cellule,
  comme la trap 7 (validée à l'écoute le 2026-12-26, code resté sur sa branche, rapatrié le 2026-12-27). Les codes
  `supertrap-1-…` à `supertrap-3-…` rejouent leur boucle.
- La théorie complétée dans `tresi-theory` : contrepoint des espèces de Fux (première à quatrième), fugue (réponse
  réelle et tonale, exposition, strette), harmonie à quatre voix (tessitures, écart, croisements, sensible doublée,
  parallèles), travail du motif (transposition, renversement, rétrogradation, augmentation, diminution,
  fragmentation, marche), ornements (trille, mordant, gruppetto, appoggiature brève), tessitures de 23 instruments et
  voix (`instrument`), jazz moderne (accord et gamme, accords en quartes, So What, structures supérieures, cycle de
  Coltrane), harmonie négative, série de douze sons, maqamat en quarts de ton et pitch bend (`maqam`), lignes du temps
  du monde, rythme euclidien et tala (`rhythm`), quarte et sixte de cadence, pédale. Aucun moteur ne s'en sert
  encore : la sortie des boucles ne change pas.
- Winners Circle drill (`winnersdrill`) et R&B drill (`rnbdrill`) validées à l'écoute le 2026-12-27.
- Correctif : une 808 qui glissait vers un accord dont aucune note n'était à une octave du glissé faisait échouer
  la session (« Note invalide », graine de trap trouvée par la couverture de tests) ; la note se joue maintenant sans
  glisser. Les boucles qui marchaient ne changent pas.
- La théorie du morceau entier dans `tresi-theory` : les mesures autres que 4/4 (`meter` : 3/4, 5/4, 6/8, 7/8,
  12/8, groupements comme 2 + 2 + 3, appuis, place des changements d'accord), les accords rares (napolitain, sixtes
  augmentées italienne, française et allemande, médiantes chromatiques, ♭VII7, tierce picarde), la tonalité d'une
  mélodie (Krumhansl et Kessler), les tonalités voisines, l'accord pivot et la modulation, les formes (rap, pop, AABA,
  binaire, ternaire, rondo, sonate, blues) avec l'énergie et la tonalité de chaque section, la période et la phrase
  classiques, les marches harmoniques, la basse d'Alberti et la valse, les notes étrangères (passage, broderie,
  retard, appoggiature, échappée, anticipation). Aucun moteur ne s'en sert encore : la sortie des boucles ne change
  pas.
- La grammaire de l'harmonie dans `tresi-theory` (module `grammar`) : fonction des accords et chiffrage romain,
  cadences (parfaite, plagale, modale, rompue, demi-cadence), dominantes et sensibles secondaires, ii–V vers un
  accord, substitution tritonique, accords relatifs, échange modal, renversements et basse la plus conjointe,
  accords de passage (I – I/3 – IV, I – ♯I°7 – ii), relance de fin de boucle, tension d'un accord et rôle d'une note,
  courbe de tension d'une phrase, quintes et octaves parallèles, sensible qui monte ; drop 2, drop 3 et accords
  « shell » dans `voicing`. Aucun moteur ne s'en sert encore : la sortie des boucles ne change pas.
- Deux nouveaux styles de batterie (bêta) tirés du son de Sleepy Hallow et Sheff G (Great John). **Winners Circle
  drill** (`winnersdrill`, 138 à 162 BPM) : le tempo de la drill de New York, mesuré sur les instrumentales, mais
  une batterie vide qui respire (caisse claire devant, kick rare, charleston très clairsemée, 808 longue). **R&B
  drill** (`rnbdrill`, 70 à 92 BPM) : le même motif à moitié vitesse, lent et suave, gardé parce que l'utilisateur
  l'a aimé. Ils remplacent `drillmelodique` puis `drillplanante`, publiés le même jour en bêta : les codes de ces
  deux noms ne se lisent plus.
- Drills de New York, sexy, de Chicago et afro-drill validées à l'écoute le 2026-12-27 (version 2). L'oreille
  trouve la New York et la sexy pauvres en éléments, la Chicago proche de la trap, l'afro-drill africaine par ses
  percussions.
- Nouvelles versions des drills hors du Royaume-Uni, d'après des projets de producteurs lus sur YouTube :
  `nydrill` 2 (charleston 3-3-2, contre-snares moins serrées), `sexydrill` 2 (stomp rare à la place du kick, clap
  et son accent, « spins », basse longue, 150 BPM), `chicagodrill` 2 (caisse claire sur le 3 de chaque mesure et
  snare d'appel, charleston en croches qui roule, crash tous les 12 pas, 808 longue, 135 BPM), `afrodrill` 2
  (bongos et congas emboîtés, peu de charleston, sans swing). Les codes en version 1 rejouent leur boucle.
- Validée à l'écoute : la drill française (`drillfr`).
- Nouveau style `drillfr` (bêta) : la drill française, à part de la UK drill à la demande de l'utilisateur ; 808 qui
  suit les accords et glisse peu, seconde caisse claire sur le « et » du 4, charleston 3-3-2 avec petits coups à
  contretemps et roulements en doubles croches, percussions rares (Flem, Quasar, Ysos).
- Drill française : quatre tutos lus (Flem, Quasar, Ysos, fallafel) ; sa batterie est celle de la UK drill, pas de
  style à part. Le catalogue renvoie à `ukdrill` (`docs/rythmes/DRILL.md`).
- Validés à l'écoute : afrobeats 4, afrobeats classique, afro trap 3, afro-pop française 2, coupé-décalé. Le
  zouglou (une seule source) et l'azonto restent en bêta.
- Amapiano 2 : kick doux à chaque temps, percussion grave sur 12, rims 4, 7, 10, roulement de fin de mesure
  (Kooldrink, SC Tuts, un projet lu).
- Zouglou (bêta, source maigre) : kick à chaque temps, rim et caisse claire sur la clave doublée, percussion sur la
  clave, 109 BPM.
- Coupé-décalé (bêta) : kick à chaque temps, rim et caisse claire sur la clave doublée 0, 3, 6, 7, 10, 12, conga et
  claquement en croches pointées, roulade en fin de phrase (SKT KOSMO, Baris Beats).
- Afro-pop française 2 : droite (le swing de 53 retardait les croches), basse à elle au lieu d'une 808 sous chaque
  kick ; kick à chaque temps, clap 3, 6 (11, 14), seconde caisse claire sur 10, shaker serré (beatmakers de « Djadja »).
- Nouveau style `afrobeatsclassique` : l'afrobeats de 2014-2018 (« Fall », « Ojuelegba », « Pana »), clap empilé sur
  la clave 0, 3, 6, 10, 12, kick 0 et 12 (6 et 10 souvent), shaker serré, basse tenue par demi-mesure.
- Badge « bêta » : chaque genre pas encore validé à l'écoute le porte (`Maturity::badge`, `Style::display_name`,
  tableau de `docs/ARCHITECTURE.md`, légende du catalogue).
- Afro trap 3 : refait sur quatre projets (deux remakes de MHD, Seventh' Beats, Kamal) ; shaker toujours présent
  (2, 3, 6, 7…), bambou sur les contretemps, clap sur la clave, kick à chaque temps, basse rare et longue (8 notes par
  boucle au lieu de 36), charleston en croches sans roulements de trap.
- Afroswing 3 validé à l'écoute.
- Afroswing 3, aussi le « bounce » nigérian : refait sur cinq projets (dont « Last Last » par son producteur et
  un tuto J Hus), basse comprise ; kick 0 et 6, rim 3 et 12, charleston rare, droit (le swing du moteur retardait le
  kick du 6) et une basse à elle (la 808 de la version 2 jouait sous chaque kick, toujours la même note) ; 100 BPM.
- Afrobeats 4 : shaker dense dont la croche du milieu part en avance, comme dans cinq projets ; droit (le swing
  retardait cette croche). Une piste du moteur commun peut avancer ou retarder une double croche du temps ; un coup
  seul hors de la grille n'est plus un roulement pour le contrôleur.
- Afrobeats 3 : refait après le refus à l'écoute des versions 2, sur sept projets FL Studio et trois vidéos de basse ;
  808 aérée (14 notes par boucle au lieu de 32), congas présentes à toutes les énergies, plus de caisse claire.
- Shatta : le slap sur 6 et 14 joue au rim, la perc reste un ornement ; dix boucles à l'écoute.
- Un roulement n'efface plus un accent qu'il ne rejoue pas (les triolets du shatta mangeaient le pas 11) ; shatta
  sans kick sur le 2e temps, basse plus courte.

### Ajouté

- **L'afro**, classé par les sources et relevé dans des projets FL Studio sur `YouTube`, lus image par image :
  `afrobeats-2` (kick à chaque temps, rim sur 0, 3, 6, 8, 11, 14, shaker, congas, sans clap ni charleston),
  `afroswing-2` (kick 0 et 6, rim sur 3 et 12, J Hus), `afrotrap-2` (MHD, 122 BPM, clap sur la clave 3, 6, 10, 12)
  et l'afro-pop française (`afropop`, Aya Nakamura, moins sûre). Les anciens codes rejouent leur boucle.
- **Les reggaetons**, classés par les sources et relevés dans des projets sur `YouTube` : reggaeton classique
  (`reggaeton-2`, le dembow « pareo »), `reggaetonrich` (« Rakata »), `reggaetonoldschool` (« Tiburón »),
  `reggaetonmoderne` (Tainy, 82 à 90 BPM) ; dembow dominicain 2 (snare sur 0, 3, 6, 8, 11, 14, Veguzzi « El Alfa ») ;
  moombahton 2 (Veguzzi, Retrohandz). Les anciens codes rejouent leur boucle.
- Bouyon validé à l'écoute (2026-12-26) : premier style du catalogue fini.
- Shatta validé à l'écoute (2026-12-26), au 2e essai.
- Dancehall (moderne) et afro-dancehall (« BADMAN GANGSTA ») validés à l'écoute (2026-12-26) ; trois styles pour les
  dancehalls d'avant : `dancehallclassique`, `dancehallmcgregor`, `dancehallrim`.
- Dancehall trap 2 : kick 0, 6, 10, snare 3 et 12, charleston rare qui rebondit avec le kick et ses roulements, 808 qui
  glisse (Jay Cactus, Skillibeng, `TrackStar`).
- Dancehall trap 3 : la charleston en rafales de trois ou quatre doubles croches (`Fill::Bursts`), d'après le projet
  FL de l'utilisateur.
- Dancehall classique, génération McGregor et génération rimshot validés à l'écoute (2026-12-26).
- Reggaeton old school 2 et moderne 2 validés à l'écoute (2026-12-26) : la famille dembow est finie.
- Reggaeton old school 2 (le tom de Crivas sur 0, 2, 6, 7, 8, 10) et reggaeton moderne 2 (sans la charleston
  qu'aucune source n'avait) ; les anciens codes rejouent, les deux styles repassent à l'écoute.
- Famille dembow validée à l'écoute (2026-12-26) : les quatre reggaetons, le neoperreo, le dembow dominicain et le
  moombahton.
- Dancehall trap 3 validé à l'écoute (2026-12-26) : le dancehall est fini.
- Dancehall : la perc reste un ornement (3 ou 4 coups par boucle) ; dix boucles à l'écoute.
- Dancehall 2 : le dancehall moderne (kick 0 et 10, rim 3 et 12), d'après quatre projets FL Studio ; afro-dancehall 2 :
  la batterie de « BADMAN GANGSTA » (97 BPM). Le test du swing suit la version du code.
- Moteur commun : l'ordre des cellules de deux mesures est tiré par boucle (A B A C, A A B C, A B C D…), et la
  charleston fermée se tait sous l'ouverte. Bouyon : rim rare. Hardstyle : la snare de fin de mesure suit l'énergie.
- **Les fiches du catalogue confrontées aux sources** (toujours PAS FINIES, codes en version 1, jamais écoutés) :
  - le dembow dominicain suit 42 boucles WAV locales (120 BPM ; congas et basse mesurées), le reggaeton est confirmé
    sur 26 boucles puis sur 16 du MegaDembowPack ;
  - le kompa prend son tempo de la boucle locale (113 BPM) ;
  - la drill de New York et l'afro-drill passent la snare sur le 3 puis le 4 (SYFER, Pop Smoke) ;
  - lus image par image dans des tutos YouTube (grille de FL Studio) : le bouyon (3 tutos, 155 BPM, snare sur 3 et
    10, toms 6 et 14), le shatta (2 tutos, 100 BPM, charleston 0, 3, 6, 8, 11, 14), le kompa et le zouk (kick à
    chaque temps), le tamborzão du funk carioca (guide vidéo PMM) ;
  - puis, toujours d'après des tutos vidéo : la kizomba (deux tutos, kick à chaque temps, rim et tom en 3 + 3 + 2),
    l'afrobeats (deux tutos, kick à chaque temps, rim 0, 3, 6, 8, 11, 14), la dancehall trap (kick 0, 6, 10, snare 3
    et 12, 100 BPM) ; le gqom monte à 134 BPM (DJ Lag à 130) ; l'amapiano et le funk 150 sont confirmés ;
  - 68 boucles de plus du MegaDembowPack confirment le reggaeton (95,9 BPM) et le dembow dominicain (124,2 BPM) ;
  - le dancehall, l'amapiano, l'afrobeats, le UK garage et le jersey club suivent les positions données par
    MusicRadar, Roland, Audeobox, Reason et Native Instruments.

- **Le catalogue** (`docs/rythmes/CATALOGUE.md`) : 122 styles de batterie qui font danser, rangés par moteur, et les
  MIDI locaux qui restaient à exploiter.
- **Un moteur commun** (`crates/tresi-rhythm/src/world/`) et **107 styles PAS FINIS** : chaque style est une fiche
  de poids par double croche sur deux mesures (des moyennes de kits mesurés, ou des guides croisés quand aucun MIDI
  n'existe en local), jouée en A B A C avec les règles d'oreille (roulements partis d'une croche, d'une noire au plus,
  deux ou trois par boucle ; jamais deux coups d'une pièce au même instant). Familles : dembow, dancehall, afro,
  Afrique du Sud, house, Royaume-Uni, club, drills hors du Royaume-Uni, cousines de la trap, rap 2000, rap du Sud,
  soca, zouk, funk brésilien, EDM, orient, Asie, divers, breaks, latin, groupe. Une page par famille dans
  `docs/rythmes/`. Deux boucles figées par style (`tests/world_frozen.rs`).
- **Cinq pistes** : rim, shaker, conga, tom, cowbell, avec leurs sons dans le lecteur (packs locaux de FL Studio,
  filtrés par mot dans le nom du fichier).
- **`tresi-ecoute <dossier> 4 catalogue`** : quatre boucles de batterie par style du catalogue, piste par piste ;
  **`tresi-ecoute <dossier> 0 fiches`** écrit les lignes du tableau des genres.

- **Trap 7** (`trap-7-…`) : la charleston ouverte rare (de 0,2 à 0,4 par mesure au lieu de 1,2 à 1,9), à une
  seule place pour la boucle. À l'écoute, elle était « très très récurrente ». La perc devient un ornement : absente
  de 4 boucles sur 10, sinon de 1 à 4 coups en fin de mesure de transition, au lieu d'environ 10 par boucle. Les codes `trap-1-…` à `trap-6-…`
  rejouent leur boucle.
- **Drill 4** (`drill-4-…`) : le roulement de snare de fin de phrase part toujours d'une croche, sans coup doux
  dans son passage. À l'écoute, il sonnait « un peu en retard ou en avance ». Deux roulements de charleston qui se
  suivent durent une croche chacun, avec une croche entre eux, au lieu de s'enchaîner sur huit pas. Les codes `drill-1-…` à `drill-3-…`
  rejouent leur boucle.
- **Rage 2** (`rage-2-…`) : la charleston ouverte garde une seule place pour toute la boucle (le 1, le 2 ou le
  contretemps du 2, jamais sur le clap), répétée à intervalle fixe. À l'écoute, ses places changeantes sonnaient
  « pas dans les temps ». Les codes `rage-1-…` rejouent leur boucle.
- **Super trap 3** (`supertrap-3-…`, PAS FINIE) : deux ou trois roulements de charleston par boucle, répartis
  sur les 8 mesures, au lieu d'un possible par mesure. Les autres pistes sont celles de la super trap 2.
- `tresi-ecoute` met d'abord les boucles que le contrôleur signale, juge la batterie vraiment écrite (celle choisie
  pour la mélodie quand la mélodie part d'abord), et peut ne garder qu'un défaut précis (5ᵉ argument, par exemple
  `"plus d'une noire"`).
- **Trap 6** (`trap-6-…`) : la trap 5 sans deux coups de snare au même instant. C'était le cas d'environ une boucle
  sur quinze, trouvé par le contrôleur. Les codes `trap-1-…` à `trap-5-…` rejouent leur boucle.
- **Super trap 2** (`supertrap-2-…`, PAS FINIE) : des charlestons qui changent de hauteur, des coups graves dans les
  roulements, des croches simples une cellule sur quatre, peu d'ouvertes, une seconde snare. Le lecteur joue la
  hauteur des coups. Les codes `supertrap-1-…` rejouent leur boucle. Au plus un roulement de charleston par mesure,
  long d'une croche ; les roulements de snare et de 808 partent d'une croche et retombent sur la suivante.
- **Le contrôleur** (`tresi_rhythm::critic`) : les erreurs qu'on entend (hors des temps, roulements trop longs ou
  trop nombreux, coups forts isolés sur un contretemps…), vérifiées sur 100 boucles de chaque genre. `tresi-ecoute`
  ne donne plus que les boucles les plus risquées.
- **Hood trap 6** (`hoodtrap-6-…`) : les retouches de l'écoute du hood trap 5 (27 boucles bonnes sur 30) : toujours
  un peu de clap, moins de coups forts, des pages de deux mesures qui diffèrent, des charlestons sans roulement et
  moins d'ouvertes. Les codes `hoodtrap-1-…` à `hoodtrap-5-…` rejouent leur boucle.
- **Hood trap 5** (`hoodtrap-5-…`, PAS FINI) : les variations de trois vidéos de recette : grosse caisse parfois
  allégée, coup fort sur chaque 3, charleston ouverte une boucle sur deux, charlestons en accents, vox repérée sur
  la piste d'effets. Les codes `hoodtrap-1-…` à `hoodtrap-4-…` rejouent leur boucle.
- **Hood trap 4** (`hoodtrap-4-…`, PAS FINI) : le hood trap 3 avec une couche de coups doux tirée parmi les modèles
  des vraies boucles, des charlestons dans une boucle sur trois, de rares roulements de snare en fin de phrase et un
  impact sur le 1. Les codes `hoodtrap-1-…` à `hoodtrap-3-…` rejouent leur boucle.
- **La mélodie du hood trap**, mesurée sur les 9 boucles « Hoodtrapper » : phrygien et son bII, accords i et bII
  qui alternent, nappe presque toujours, boucle sur deux mesures.
- **Hood trap 3** (`hoodtrap-3-…`, PAS FINI) : mesuré sur les 6 boucles audio « Hoodtrapper » de JSewell Beats, la
  batterie ne joue plus que le rebond, le kick, la snare et la 808 ensemble, sans charleston ni roulement, avec un
  coup doux sur le 3 dans une boucle sur trois. Tempo par défaut 165 BPM (171 avant). Les codes `hoodtrap-1-…` et
  `hoodtrap-2-…` rejouent leur boucle.
- **Hood trap 2** (`hoodtrap-2-…`, PAS FINI) : le rebond mesuré chez JSewell Beats (pas 0, 6, 12 dans chaque mesure
  impaire, joué en entier dans 65 % des cellules contre 8 % au moteur 1), des mesures paires qui varient dans les
  ordres du kit, la 808 à l'octave par endroits, et un clap sur le 3 dans quatre boucles sur dix. Les codes
  `hoodtrap-1-…` rejouent leur boucle (`docs/rythmes/HOOD-TRAP.md`).
- **La mélodie entend la batterie** : elle s'appuie un peu sur les kicks (× 1,1, mesuré sur 18 morceaux du kit
  Billboard, `docs/mesures/BILLBOARD.md`) ; la snare ne change rien (`tresi_session::drums`, `Rhythm::drums`). Pas
  finie : l'écart est faible.
- Les 33 archives du 2026-12-25 inventoriées (`docs/mesures/KITS-2026-12-25.md`).
- **Dans les deux sens** (`tresi_melody::duo::pair`, réglage `Request::start`) : la batterie d'abord, puis la mélodie
  qui l'entend ; ou la mélodie d'abord, puis la batterie dont les kicks tombent le plus avec elle, parmi 8 boucles du même groove. Les
  boucles d'écoute alternent les deux.

- Les vraies mélodies mesurées contre celle de Tresi (`docs/mesures/LEADS.md`).

### Changé

- **La mélodie change de note à presque chaque attaque** : 9 à 14 % de notes répétées au lieu de 17 à 25 % (les
  vraies mélodies : 0 à 4 %).
- À mi-vitesse, l'entrée et le souffle d'une phrase se comptent au vrai tempo : moins de silence (rage : 32 % au lieu
  de 42 %).
- La mélodie de trap suit les leads de trap du kit Billboard : 1,76 attaque par seconde au lieu de 1,24. Pas finie.
- **Plus de mesures copiées dans la mélodie** (« ça fait type beat », l'oreille de l'utilisateur, 2026-12-26). Une
  phrase reprise, ou qui recopie le début d'une autre, change une note brève dans chaque mesure : A devient A'. Le
  motif rapide de UK drill change l'ordre de ses notes d'une mesure à l'autre. Les mesures de mélodie rejouées note
  pour note passent de 37,5 à 0 % en trap, et de 62,5 à 12,5 % en UK drill. Les notes tenues ne bougent pas. Une
  même graine donne donc encore une autre mélodie.
- **Des traits dans la mélodie** (`lead::run`) : une phrase enchaîne de 3 à 5 notes liées, une croche l'une de
  l'autre, comme toutes les vraies mélodies mesurées. En trap, 50 % des notes sont dans un trait (Billboard : 50 %,
  avant : 0) et les notes détachées passent de 63 à 50 %. UK drill aussi (PAS FINI). Rage, hood trap, super trap et
  boom bap ne changent pas (`docs/mesures/LEADS.md`).
- **`tresi-ecoute` efface les boucles d'avant** avant d'écrire les nouvelles (chaque sous-dossier qui contient un
  `complet.mid`) : à l'écoute, on ne cherche plus lesquelles sont les nouvelles.
- **La contre-mélodie ne frotte plus** quand sa seconde note n'a pas de pas possible : elle prenait la note d'avant,
  même si l'accord venait de changer. Elle prend maintenant la note de l'accord la plus proche.
- Une mélodie jouée en arrière du temps se tire une fois par boucle, pas pour chacune des 8 versions comparées.
- Une même graine donne donc une autre mélodie qu'en 0.1.0 (la batterie, elle, ne change pas).
- `lead` et `draft` prennent la batterie (`&Drums`) ; `Drums::none()` écrit la mélodie seule, comme avant.

## [0.1.0] — 2026-12-24

Première version : le moteur Rust remplace le moteur JavaScript (moteur 47) pour la boucle de 8 mesures.

### Ajouté

- **Rythme.** Les moteurs de UK drill (versions 1 à 3), boom bap (1 et 2), trap (1 à 5), hood trap, super trap et
  rage, identiques octet par octet au JavaScript pour les anciens codes, puis mesurés sur des kits du commerce pour
  les nouvelles versions (`docs/mesures/`).
- **Théorie et harmonie.** Gammes, accords, conduite des voix ; tonalité, suite d'accords qui tourne comme dans les
  boucles mesurées, accord qui revient rejoué avec les mêmes notes.
- **Session.** Le modèle commun : demande, groove partagé par la batterie et la mélodie, couches et rôles.
- **Mélodie.** La basse partagée et ses glissés de 808 ; la mélodie principale écrite en phrases (accroche, réponse,
  retour, conclusion), écrite 8 fois et notée ; le motif repris au rythme et note pour note, la reprise transposée ;
  la mélodie rapide de UK drill ; le toucher mesuré (forces, appui des temps, jeu en arrière du temps) ; les
  tensions tenues ; les couches du style (contre-mélodie, nappe, arpège, doublure). Bilan face au moteur 47 :
  `docs/MELODIE-ECARTS-47.md`.
- **Styles.** Les fiches de chaque style, rangées en familles.
- **Écoute.** `tresi-ecoute` écrit des boucles complètes en MIDI, un fichier par instrument ; `tresi-lecteur` les
  joue avec de vrais sons.
- **Qualité.** Vérification à chaque envoi (formatage, clippy « pedantic » sans avertissement, tous les tests) ;
  garde des tailles (fonctions de 40 lignes, fichiers de 250) ; tests sur des entrées tirées au hasard (codes de
  rythme et sessions complètes) ; tests de vitesse de chaque étape ; mesure de la couverture des tests ; ce journal
  et les versions publiées ; la branche principale protégée, où tout entre par une demande de fusion vérifiée.

[Non publié]: https://github.com/AurelAyoyide/tresi-daw/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/AurelAyoyide/tresi-daw/releases/tag/v0.1.0
