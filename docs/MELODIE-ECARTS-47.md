# Ce que le moteur 47 savait faire, et où il en est en Rust

Inventaire du 2026-12-24, avant le chantier « finir le moteur de mélodie » ; bilan le même jour, à la fin du chantier.
Le moteur 47 est le moteur JavaScript du projet web (`melodymind/src`, gelé) ; il fait environ 10 000 lignes pour la
mélodie, l'harmonie et le jeu. La décision (`docs/MELODIE-DECISION.md`) reprend son savoir, pas son code : aucune
parité octet par octet. Chaque savoir est remesuré sur les kits avant d'être repris : un savoir que les kits ne
montrent pas n'est pas ajouté, il est noté plus bas avec sa mesure.

**Bilan.** Pour la boucle (mélodie, accords, couches, jeu), tout le savoir du moteur 47 est repris, ou mesuré absent
des genres actuels. Ce qui reste du moteur 47 est hors de la boucle (le morceau entier, l'import, les propositions),
listé à la fin.

## Déjà repris

| Savoir du moteur 47 | Où, en Rust |
| --- | --- |
| Accroche, réponse, retour, conclusion (`hook-melody.js`) | `tresi-melody::lead::form` (cinq formes de phrase) |
| Mélodie à mi-vitesse en drill et en trap (`half-time-melody.js`, moteur 41) | grille mi-vitesse de `lead` |
| Entrées décalées, respiration avant la phrase suivante | `lead::rhythm` |
| Appuis sur les notes de l'accord | `lead::pitch` |
| Accords mesurés : voix, étendue, septième ou neuvième (`chords.js`, moteurs 44 et 47) | fiches de `tresi-style`, `tresi-melody::chords` |
| Contre-mélodie qui répond dans les silences (`counter-response.js`) | `tresi-melody::counter` |
| Glissés et vibrato, profil « dry » | `tresi-melody::play` |
| Tri de candidats | `tresi-checks`, la mélodie écrite 8 fois |
| Le motif repris (A, A', B…) — en partie : les formes mesurées reprennent une phrase telle quelle ou avec sa fin changée (2026-12-24) | `lead::form`, `docs/mesures/MELODIES-REPRISES.md` |
| Le motif (`phrase-plan.js`, `melody.js`), sous la forme que mesurent les kits : un rythme gardé d'une phrase à l'autre, les notes qui suivent les accords, la reprise note pour note (2026-12-24) | `lead::replay`, `docs/mesures/MELODIES-REPRISES.md` |
| L'ostinato de drill (`drill-ostinato.js`, moteur 43), remesuré sur le kit : 30 % des boucles, cellule de quatre hauteurs en croches dans l'aigu (2026-12-24) | `lead::ostinato`, `docs/mesures/MELODIES-REPRISES.md` |
| L'humanisation (`humanize.js`), remesurée : l'écart des forces, l'appui des temps, des mélodies entières jouées en arrière du temps (2026-12-24) | `Touch` des fiches, `lead::notes` |
| Les tensions tenues (`melodic-tensions.js`), remesurées : en UK drill, 27 % des notes tenues sont une 9e, 11e ou 13e qui ne frotte pas ; la trap en avait déjà autant que son kit (2026-12-24) | `lead::tension` |
| Les transformations du motif (`phrase-plan.js`, `melody.js`), remesurées : la reprise transposée, à la part des kits (6 % des mélodies de trap, 7 % de UK drill) ; la réponse reprend le début de l'accroche décalé d'un ou deux degrés (2026-12-24) | `lead::replay`, `lead::write` |

## Mesurés et absents des genres actuels

Remesurés le 2026-12-24 sur les kits de trap et de UK drill (`docs/mesures/MELODIES-REPRISES.md`) : on ne les ajoute
pas tant qu'un kit d'un autre genre ne les montre pas.

| Savoir du moteur 47 | Fichier JS | Ce que mesurent les kits |
| --- | --- | --- |
| Appoggiatures et retards : la note au-dessus sur le temps fort, résolue en descendant | `melodic-appoggiaturas.js` (moteur 32) | 1,4 % des notes d'un temps en trap, 1,9 % en UK drill ; nos boucles : 1,0 % et 0 % |
| Notes de passage chromatiques, brèves, sur un temps faible | `chromatic-passing.js` (moteur 34) | aucune sur 240 occasions |
| Ornements bornés dans la gamme | `ornaments.js` | 9 notes sur 4 478 en trap, aucune en UK drill |
| Le motif renversé (B, l'accroche à l'envers) | `phrase-plan.js` | 1 mélodie de UK drill sur 27, aucune de trap |

## Ce qui est nouveau en Rust et n'existait pas en 47

- Les mesures des vrais kits : les 100 mélodies de trap de JRHITMAKER (`docs/mesures/JRHITMAKER.md`) n'ont servi
  qu'aux gammes ; elles serviront de référence pour la densité, les sauts, l'étendue et la manière de varier.
- La fenêtre d'écoute (`tresi-lecteur`) pour juger chaque essai.
- **La mélodie entend la batterie** (2026-12-25, **pas finie**). Le moteur 47 écrivait la mélodie sur le groove seul,
  sans savoir où tombaient le kick et la snare. Maintenant la batterie lui donne ses coups (`tresi_session::drums`) :
  chaque case de la boucle pèse un peu plus là où frappe un kick (× 1,1), mesuré sur les 18 morceaux du kit
  Billboard qui ont mélodie et batterie d'un même titre (`docs/mesures/BILLBOARD.md`) ; la snare ne change rien,
  ces morceaux ne l'évitent pas. Sur 12 boucles de chaque style, la mélodie attaque 7 % plus souvent avec un kick
  (`crates/tresi-melody/tests/with_drums.rs`). L'écart mesuré est faible : à confirmer sur d'autres titres.
- **Dans les deux sens** (`tresi_melody::duo`, réglage `Request::start`). La batterie d'abord : la boucle du code,
  puis la mélodie qui l'entend. La mélodie d'abord : la mélodie s'écrit seule, puis la batterie est choisie parmi 8
  boucles du même style, tempo et groove, celle dont les kicks tombent le plus avec ses attaques (`duo::fit` ; la
  snare ne compte pas, comme dans le kit Billboard). Le moteur de rythme ne change pas : la batterie choisie est celle d'un vrai code
  (`tests/duo.rs`). Les boucles d'écoute alternent les deux sens (`batterie-d-abord`, `melodie-d-abord`).
- **Une mélodie moins « basique »** (2026-12-26, **pas finie**), mesurée contre 5 sources de vraies mélodies
  (`docs/mesures/LEADS.md`). Le moteur 47 rejouait la même note dans 17 à 25 % des attaques (les vraies : 0 à 4 %) ;
  il n'en rejoue plus que 9 à 14 %. À mi-vitesse, ses silences d'entrée et de fin de phrase doublaient ; ils se
  comptent au vrai tempo. La trap suit les 34 leads de trap du kit Billboard (1,76 attaque par seconde au lieu de
  1,24). Reste le plus gros écart : les vraies mélodies jouent lié, en traits rapides ; Tresi laisse un silence
  derrière deux notes sur trois.

Chaque point repris sera vérifié par un test et jugé à l'écoute ; le tableau est mis à jour à chaque reprise.

## Hors de la boucle : pas encore commencé

Le moteur 47 savait aussi faire un morceau entier et travailler sur la musique de l'utilisateur. La décision le range
après la boucle, dans un module à part (`tresi-arrange`, `docs/MELODIE-DECISION.md`). Rien n'en est repris.

| Savoir du moteur 47 | Fichier JS |
| --- | --- |
| La structure d'un morceau : intro, couplet, refrain, pont, et l'arrangement de chaque section | `song/structure.js`, `song/arrangement.js`, `song/orchestrator.js` |
| La modulation entre sections, par un accord pivot | `song/modulation.js` |
| L'import d'une mélodie MIDI et la proposition d'accords dessous (tonalité par profils de Krumhansl et Kessler) | `midi/analyze-import.js`, `midi/suggest-chords.js` |
| Plusieurs propositions classées selon les préférences de l'utilisateur | `composition/proposals.js`, `projects/preference-ranking.js` |
| Le guide vocal : une ligne chantable bornée par l'instrument | `composition/topline-guide.js` |
| L'enrichissement des accords par un musicien de séance, les micro-intervalles de certains styles | `theory/harmonic-enrichment.js`, `theory/microtones.js` |

