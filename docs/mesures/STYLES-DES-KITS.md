# De quel style est chaque kit ?

Établi le 2026-12-24 pour chaque archive mesurée. Un kit ne donne des règles à un style que si son style est sûr
(fichiers nommés, morceau titré, ou l'oreille de l'utilisateur) ; un kit de style incertain sert au plus de
contrôle ; un kit qui ressemble à un autre sous-genre est gardé à part pour lui.

**Comment on le détermine, dans cet ordre :**

1. Lire **tous** les noms de fichiers et de dossiers, et les textes (`.txt`, `.nfo`) : noms de style (« Type »,
   « DRILL », « SUPERTRAP », « Flint »), d'artistes, de producteurs, de morceaux, de villes.
2. Regarder les tempos : un kit de 56 à 179 BPM mélange des styles.
3. Comparer les mesures aux styles connus (808, charleston, place du clap) : un écart net signale un autre style.
4. Demander l'oreille de l'utilisateur, qui connaît la musique, et la noter ici.
5. Chercher le terme (un style que rien ne définit reste à confirmer).

| Kit | Style | Preuves | Ce qu'on en fait |
| --- | --- | --- | --- |
| Sinister (ProofOnTheTrack) | **trap d'Atlanta** | fichiers « Wheezy Type », « 4Pf Type », « 4Pf, Lil Baby Type » (producteur et artistes d'Atlanta) ; deux « Flint Type » à 189 BPM | règles de la 808 de la **trap 5** (fichiers de 125 à 170 BPM, sans le Flint) ; les Flint en contrôle du hood trap |
| Infrared (JRHITMAKER) | **trap d'Atlanta** | titres « Mr Zone 6 », « Metro », « Luger », « Thugger », « Two Phones » ; 140 BPM | gammes de la fiche trap |
| POSE FOR THE PIC (che) | **rage** | morceau titré d'un artiste de rage | kit 2 de la rage, en contrôle |
| DEMON DRUMS (YUNGVLONESMOK) | **super trap** (oreille de l'utilisateur) | un fichier « SUPERTRAP », des noms d'espace (« SPACE », « NEW PLANET », « ALIEN ») ; 808 courte, charleston très dense, sextolets | règles de la **super trap 1** ; jamais un contrôle de la trap |
| The New 808 (macshooter49) | **incertain**, trap probable | « Pyrex Whippa » (producteur d'Atlanta) sur 7 808 et 18 charlestons ; mais 44 fichiers sur 50 à 110 BPM, sans snare pour situer le contretemps | rien : ni règle ni contrôle |
| Reflect (KC Supreme) | **incertain**, plusieurs styles | aucun nom de style ; fichiers de 56 à 179 BPM | contrôle seulement, et seulement les fichiers de 125 à 170 BPM |
| MIDI DRUM KIT (sans auteur) | **incertain**, styles mélangés | une 808 « DRILL », une charleston « 2 STEP », des « COUNTER » ; pas d'auteur | contrôle seulement, sans le fichier « DRILL » |

| Billboard Drum Kit | **par morceau** : trap surtout, drill de Brooklyn (Pop Smoke), rage (« Miss The Rage », « Vamp Anthem ») | 32 morceaux titrés et connus | le lien mélodie ↔ batterie, mesuré tous styles confondus (`BILLBOARD.md`) ; chaque titre peut servir au style de son artiste, après l'oreille de l'utilisateur |
| mist (Misraith et pxnk0r) | **trap**, d'une scène plus jeune que celle d'Atlanta | la page du kit (l'utilisateur, 2026-12-26) : « trap », « in the style of » nofriends, zaan, southsidesilhouette, rollin thrax, sk8star, venexxi, p9rich, levieux, tefflon, ayeshark, zukenee, pz ; 25 mélodies et contre-mélodies, une charleston en bonus ; « zenology » est le synthé, pas un genre | gardé à part : ses mélodies sont plus denses que celles des trap titrées de Billboard (5 attaques par mesure contre 3,5) ; un sous-genre de trap à part, plus tard |
| collection vol. 2 (pxnk0r) | **trap probable**, même famille que mist | même producteur que mist ; rien d'écrit dans l'archive | contrôle seulement, avec mist |
| Smash29k (officiel et '22) | **inconnu** | l'utilisateur ne le sait pas, rien d'écrit ; titres seulement (« Sweet Love », « Ease The Pain ») | rien |
| West Coast (Fxel) | **West Coast G-funk** | nom du kit ; l'utilisateur (2026-12-26) : dans le style de Larry June, Payso, Fenix Flexin ; un fichier « Shoreline Máfia 2k26 » (le groupe de Fenix Flexin) ; 87 à 122 BPM | un nouveau genre, plus tard |
| 2000s (Fxel) | **rap des années 2000**, à la Pharrell (l'utilisateur, 2026-12-26) | nom du kit ; 88 à 105 BPM | un nouveau genre, plus tard |
| 90s Pluggnb (Fxel) | **pluggnb** | nom du kit et d'un fichier (« Asian Pluggnb ») ; 129 à 145 BPM | la pluggnb, plus tard |
| Les autres kits du 2026-12-25 | **à confirmer** | noms de fichiers seulement (`KITS-2026-12-25.md`) | rien avant l'oreille de l'utilisateur |

Les kits d'avant (`docs/mesures/FALCONE.md`, `docs/mesures/JAYSTACKS.md`) ont leur style dans leur page : la drill
et le hood trap.

## Ce que la trap a reçu de ces kits

- La 808 de la trap 5 : du kit de ProofOnTheTrack seul, au style sûr.
- Les gammes de la fiche trap : du kit de JRHITMAKER seul, au style sûr.
- Le ressenti de la mélodie de trap (attaques par seconde, durées) : des 34 leads à une note des morceaux de trap
  titrés du kit Billboard (2026-12-26, `LEADS.md`). Les leads de Misraith et pxnk0r (une trap plus jeune, gardée à
  part) et de Smash29k (genre inconnu) ne règlent rien : ils montrent seulement ce que toutes les vraies mélodies
  font.
- Rien du kit DEMON DRUMS (vérifié dans le code le 2026-12-24) ; le kit de KC Supreme ne règle plus rien, il est
  devenu un contrôle (le nombre de kicks de la trap 5 suit les stems de la trap 4).
