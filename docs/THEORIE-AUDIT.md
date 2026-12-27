# Audit de la théorie musicale : le moteur 47 (JavaScript) et Tresi (Rust)

Audit du 2026-12-27, demandé par l'utilisateur avant le moteur de mélodie général : « le moteur musical doit
connaître la théorie musicale de fond en comble ». On compare, fichier par fichier, `melodymind/src/theory` (16
fichiers, 2 147 lignes) à `tresi-theory`, `tresi-harmony`, `tresi-melody` et `tresi-style`. Le suivi plus large de la
mélodie reste `docs/MELODIE-ECARTS-47.md`.

## Fait le 2026-12-27 : la grammaire de l'harmonie

Demande de l'utilisateur : tout ce qui manquait en théorie, sauf les fiches de style (plus tard). Le module
`tresi-theory::grammar` (et `voicing::drop`) sait maintenant, règle par règle, chacune testée
(`crates/tresi-theory/tests/grammar.rs`) :

| Savoir | Où |
| --- | --- |
| Fonction des accords (tonique, sous-dominante, dominante), chiffrage romain (ii7, V7, ♭VII) | `grammar::function` |
| Cadences : parfaite, plagale, modale (v → i, ♭VII → i), rompue, demi-cadence | `grammar::cadence` |
| Dominante secondaire (V7/x), sensible secondaire (vii°7/x), ii–V vers un accord (iiø7 vers un mineur) | `grammar::secondary` |
| Substitution tritonique, accords relatifs (I ↔ vi, I ↔ iii, IV ↔ ii), échange modal, accords prêtés par la gamme parallèle | `grammar::substitution` |
| Renversements, accord sur une autre basse, basse la plus conjointe | `grammar::inversion` |
| Accords de passage : I – I/3 – IV, I – ♯I°7 – ii | `grammar::passing` |
| Relance de fin de boucle : V7, ii–V, ♭II7 du premier accord | `grammar::turnaround` |
| Tension d'un accord, rôle d'une note (de l'accord, tension, à éviter, hors gamme), courbe d'une phrase | `grammar::tension` |
| Quintes et octaves parallèles, sensible qui monte | `grammar::counterpoint` |
| Drop 2, drop 3, accord « shell » | `voicing::drop` |

**Aucun moteur ne s'en sert encore** : la sortie des boucles ne change pas. Brancher ces règles dans l'harmonie et la
mélodie se fera style par style, réglé dans la fiche et jugé à l'écoute.

**Ce qui manque encore** : les 130 fiches de style (plus tard, à la demande de l'utilisateur) ; le morceau entier
(sections, modulation par accord pivot) ; trouver la tonalité d'une mélodie importée ; la mélodie hors 4/4 ; les
quarts de ton ; et des savoirs plus fins (contrepoint à plusieurs voix, harmonie négative, accords de couleur des
styles comme le ♭II napolitain ou la sixte augmentée).

## Fait le 2026-12-27, deuxième partie : le morceau, les mesures, les couleurs

| Savoir | Où |
| --- | --- |
| Mesures 3/4, 5/4, 7/4, 6/8, 9/8, 12/8, 5/8, 7/8, 11/8 ; groupements d'usage ou donnés (7/8 en 3 + 2 + 2) ; appuis ; changement d'accord au début d'un groupe | `meter` |
| Napolitain (♭II6), sixtes augmentées (italienne, française, allemande), médiantes chromatiques, ♭VII7, tierce picarde | `grammar::chromatic` |
| La tonalité d'une mélodie : la durée de chaque note comparée aux profils de Krumhansl et Kessler, les 24 tonalités classées | `grammar::key` |
| Tonalités voisines, accords pivots, modulation (pivot, V7, nouvelle tonique) | `grammar::modulation` |
| Formes : rap, pop, AABA, binaire, ternaire, rondo, sonate, blues de 12 mesures ; énergie et tonalité de chaque section | `grammar::form` |
| Période (question, réponse) et phrase classique, marches (quintes, tierces, degrés), basse d'Alberti, valse | `grammar::phrase` |
| Notes étrangères : passage, broderie, retard, appoggiature, échappée, anticipation | `grammar::nonchord` |

Tests : `crates/tresi-theory/tests/meter.rs`, `grammar_classical.rs`, `grammar_song.rs`. Toujours aucun moteur ne s'en
sert : la prochaine étape est un compositeur qui les utilise (voir plus bas).

**Ce qui manque encore à la théorie** : le contrepoint à plusieurs voix selon les espèces (Fux), la fugue, les
modes de jeu de l'orchestre (tessitures des instruments), l'harmonie négative, le jazz moderne (accords
quartaux, réharmonisation), les gammes et mesures non occidentales au-delà du catalogue (maqam en quarts de ton,
tala), et le rythme de la mélodie lui-même (motifs rythmiques classiques).

## Fait le 2026-12-27, troisième partie : la théorie complétée

| Savoir | Où |
| --- | --- |
| Contrepoint des espèces de Fux : première (note contre note), deuxième et troisième (notes de passage, broderies), quatrième (retards) | `grammar::species` |
| Fugue : réponse réelle, réponse tonale, exposition, strette | `grammar::fugue` |
| Harmonie à quatre voix : tessitures, écart, croisements, sensible doublée, parallèles | `grammar::satb` |
| Motif : transposition chromatique et diatonique, renversement, rétrogradation, augmentation, diminution, fragmentation, marche | `grammar::motif` |
| Ornements : trille, mordant, gruppetto, appoggiature brève | `grammar::ornament` |
| Tessitures de 23 instruments et voix, registre aisé, transposition d'écriture | `instrument` |
| Jazz moderne : accord et gamme, accords en quartes, So What, structures supérieures, cycle de Coltrane | `grammar::jazz` |
| Harmonie négative | `grammar::negative` |
| Série de douze sons : formes et carré | `grammar::serial` |
| Maqamat (rast, bayati, saba, hijaz, nahawand, kurd, ajam) en quarts de ton, pitch bend MIDI | `maqam` |
| Lignes du temps (claves, tresillo, cinquillo, habanera, cloche bembé), rythme euclidien, tala | `rhythm` |
| Quarte et sixte de cadence, pédale | `grammar::phrase` |

Tests : `crates/tresi-theory/tests/species.rs`, `motif.rs`, `colour.rs`.

**Où en est la théorie.** Tout ce que cet audit listait est fait. La théorie musicale n'a pas de fin (chaque
tradition a ses traités), mais ce qui reste n'est plus de la base : l'analyse schenkérienne, la basse chiffrée
réalisée note à note, la musique spectrale, les ragas complets (leurs mouvements obligés), les autres familles de
maqam, l'orchestration fine (doublures, timbres mêlés). Chacun s'ajoutera quand un style ou le compositeur en aura
besoin. **La prochaine étape est le compositeur**, qui se sert de tout cela pour écrire un morceau.

## Fait le 2026-12-27, quatrième partie : les spécialités

| Savoir | Où |
| --- | --- |
| Basse chiffrée : lecture des chiffres et de leurs abréviations (6, 6/4, 7, 6/5, 4/3, 4/2, altérations), notes dans la tonalité, réalisation à quatre voix sans faute (règles de `satb`), la plus conjointe | `grammar::figured` |
| Analyse de Schenker : réduction des notes de passage et des broderies légères, ligne fondamentale ^3, ^5 ou ^8 vers ^1, arpège de la basse I–V–I | `grammar::schenker` |
| Ragas : les dix thaat de Bhatkhande, 14 ragas (aroha, avaroha, vadi, samvadi, heure), une ligne qui suit son raga, les 72 melakarta de l'Inde du Sud par leur règle | `raga` |
| Maqamat : 15, en 9 familles (rast, bayati, saba, hijaz, nahawand, kurd, ajam, sikah, nikriz) | `maqam` |
| Accordages : Pythagore, mésotonique au quart de comma, intonation juste, slendro et pelog du gamelan | `tuning` |
| Série harmonique : partiels et leur écart au tempéré, accords spectraux | `spectral` |
| Orchestration : limites des intervalles graves, instruments d'une ligne, un instrument par voix | `orchestration` |

Tests : `crates/tresi-theory/tests/specialties.rs`, `traditions.rs`.

**Où en est la théorie, pour de bon.** Les spécialités notées plus bas comme « au-delà de la base » sont faites. Les
valeurs « d'usage » des traditions orales (ragas, maqamat, pelog) restent dans `raga` et `maqam` ; leurs écoles
sont maintenant modélisées à part, chacune sourcée (`school`, section suivante). Aucun moteur ne s'en sert encore. **Le compositeur reste la prochaine grande étape de la mélodie**, mis de côté par
l'utilisateur le 2026-12-27 pour finir d'abord la batterie.

## Fait le 2026-12-27, cinquième partie : les écoles (`school`)

L'utilisateur a refusé « les écoles varient » comme fin de la théorie. Chaque école devient une donnée nommée, avec
sa source ; ce qu'aucune source lue ne fixe reste vide et le dit. Les valeurs d'usage de `raga` et `maqam` ne
changent pas, aucun moteur ne bouge. Tests : `crates/tresi-theory/tests/schools.rs`.

| Savoir | Où | Source lue |
| --- | --- | --- |
| Système turc d'Arel-Ezgi-Uzdilek : comma de Holder (1200/53 = 22,64 cents), intervalles nommés (koma 1, eksik bakiye 3, bakiye 4, küçük mücenneb 5, büyük mücenneb 8, tanini 9, artık ikili 12), altérations de 1, 4, 5 et 8 commas | `school::turkish` | Wikipédia (en), « Turkish makam » ; « 53 equal temperament » |
| Six tétracordes (Çârgâh 9-9-4, Bûselik 9-4-9, Kürdî 4-9-9, Uşşak 8-5-9, Hicaz 5-12-5, Rast 9-8-5) et leurs pentacordes (+ un ton) | `school::turkish` | Wikipédia (en), pages « … pitch class set » (Uşşak, Hicaz, Kürdî, Buselik, Çârgâh) |
| Sept makams pas à pas : Rast (eviç en montant, acem en descendant), Uşşak, Hüseynî, Kürdî, Hicaz, Uzzal, Bûselik ; leur güçlü quand la page le donne | `school::turkish` | Wikipédia (en), « Rast (Turkish makam) », « Uşşak (Turkish makam) » et les pages des çeşni |
| Théorie arabe à 24 quarts de ton : les 15 maqamat de `maqam` lus en quarts | `school::arabic` | Wikipédia (en), « Cairo Congress of Arab Music » (proposition présentée en 1932 ; la page ne dit pas qu'elle fut adoptée), « Arabic maqam » (convention de notation) |
| Tierces neutres médiévales : Zalzal selon al-Farabi 27:22 (354,5 cents), Avicenne 39:32 (342,5 cents) | `school::arabic` | Wikipédia (en), « Neutral third », d'après Manik 1969 |
| Tierce du rast par région, de la plus basse à la plus haute : Égypte, Syrie, Turquie (AEU : 17 commas, 384,9 cents) ; les douze « mi » du jeu égyptien rangés ; la tierce égyptienne descendue au vingtième siècle | `school::arabic` | Sami Abu Shumays, « The Fuzzy Boundaries of Intonation in Maqam », Society for Ethnomusicology, 2009 |
| 22 shrutis : répartition de Bharata (4-3-2-4-4-3-2), places de la vina (sa 4, re 7, ga 9, ma 13, pa 17, dha 20, ni 22), rapports de la lecture moderne (poorna 256/243, nyuna 25/24, pramana 81/80, refaits jusqu'à l'octave exacte), noms de la table de Konar | `school::shruti` | Wikipédia (en), « Swara », « Shruti (music) » (Ramanathan 1992) ; S. Konar, arXiv 1910.06375 (2019) |
| Règles des 14 ragas : notes interdites, notes faibles, pakad, ornements (andolan, meend, kan, oscillation, notes effleurées), montées et descentes de chaque source avec leur auteur (Bhatkhande, Patwardhan, Bor, Kaufmann, Tembe…) | `school::raga_rules` | Wikipédia (en), la page de chaque raga (champ `source`) |

**Ce qu'aucune source lue ne fixe (pas deviné, pas dans le code) :**

- **Les écarts régionaux en cents.** Abu Shumays (2009) donne l'ordre, pas l'écart. Les chiffres trouvés ailleurs
  (tierce du rast : Égypte 342, Syrie 356 cents, page tonalics.com) ne citent aucune mesure. L'article de Scott
  Marcus (« The Interface between Theory and Practice: Intonation in Arab Music », *Asian Music* 24-2, 1993) n'a pas
  pu être lu (accès payant) ; ses chiffres ne sont connus que de seconde main. La phrase de Wikipédia « le quart de
  ton du beyati turc est un peu moins bas que celui de l'uşşak » n'a pas de source.
- **Le jeu turc réel.** L'AEU est une codification ; une page dit que Signell a mesuré des joueurs turcs plus bas que
  la théorie sur la seconde de l'uşşak, sans chiffre ni référence complète.
- **Les variantes par gharana.** Aucune source lue n'attribue une montée ou une descente à une gharana ; les pages
  nomment des auteurs. Arun Kashalkar (Agra gharana, entretien Yale-NUS) : l'identité d'un raga est dans son
  *chalan*. Les variantes sont rangées par auteur ; une gharana ne sera ajoutée qu'avec une source qui la nomme.
- **Les rapports des shrutis comme vérité du jeu.** Ils sont disputés (Wikipédia, « Controversy » ; Krishnaswamy
  2003 ; une page de Stanford CCRMA les dit « absurdes ») : ils restent un repère de théorie.
- **Les ornements absents des pages** : Bhairav, Yaman, Khamaj, Kafi, Bageshri n'ont aucun ornement donné ; le pakad de
  Darbari n'est pas donné. Les écarts de justesse décrits sans chiffre (Todi : re, ga, dha un peu bas) restent en
  remarque.
- **Les désaccords entre sources** sont gardés, pas tranchés : samvadi de Kafi (Sa dans `raga`, Re chez Wikipédia),
  vadi de Marwa (Patwardhan : Dha), Pa de la Todi en montant.

## Le bilan en une phrase (avant la grammaire)

Le vocabulaire est repris (gammes, accords, tensions, conduite des voix). Ce qui manque, c'est **la grammaire de
l'harmonie** : les accords qu'un musicien ajoute (dominantes secondaires, accords de passage, relance de boucle),
les renversements, et les **fiches de style** : 6 en Rust contre 136 en JavaScript.

## Fichier par fichier

| Fichier JS | Lignes | Ce qu'il sait | En Rust | État |
| --- | --- | --- | --- | --- |
| `scales.js` | 107 | 52 gammes et modes, noms, degrés, ramener une note dans la gamme | `tresi-theory::scale` (catalogue, degrés, classes) | ✅ repris |
| `chords.js` | 579 | dictionnaire d'accords, suites par genre, voicings, conduite des voix | `tresi-theory::chord` (dictionnaire, sortes), suites dans `tresi-style` | 🟡 le dictionnaire oui ; les suites seulement pour 6 styles |
| `scale-harmony.js` | 42 | les accords diatoniques d'une gamme | `tresi-theory::chord::diatonic` | ✅ repris |
| `tensions.js` | 65 | 9e, 11e, 13e permises, notes à éviter, altérations de la dominante | `tresi-theory::chord::tensions`, `lead::tension` | ✅ repris |
| `voice-leading.js` | 90 | mouvement minimal, résolution de la septième, registre entre basse et mélodie | `tresi-theory::voicing` (`leading`, `seventh`, `register`) | ✅ repris |
| `harmonic-colour.js` | 63 | couleur d'accord par genre, refus d'un accord qui frotte (seconde tenue, triton) | couleur 7e/9e des fiches (`tresi-melody::chords`) ; le contrôle de frottement : en partie (`scale/mod.rs`) | 🟡 partiel |
| `progression-scale.js` | 84 | la gamme « parente » d'une suite, les gammes de mélodie compatibles, emprunts marqués | `tresi-harmony::choose::melody_scale`, `borrowed` | ✅ repris (sous une autre forme) |
| `harmony-policy.js` | 54 | mode strict (que la gamme) ou emprunts déclarés | les emprunts sont permis, pas de mode strict | 🟡 partiel |
| `harmonic-enrichment.js` | 219 | dominante secondaire avant l'accord suivant, iv mineur emprunté, accord de passage renversé (I – I/3 – IV), relance de boucle par V7, voicings drop 2 et « shell » par genre | rien | ❌ manque |
| `chord-performance.js` | 90 | formes d'accord (shell, drop), arpèges bornés | `tresi-melody::arp`, `chords` | 🟡 arpèges et accords à 2 ou 3 voix (les « shells » de UK drill) ; le drop 2 non |
| `harmonic-timeline.js` | 186 | la frise d'accords d'un morceau, sections, accord pivot, accords hors 4/4 | `tresi-session::harmony` (la boucle seule) | 🟡 la boucle oui ; sections et pivot non |
| `rhythm.js` | 387 | rythmes d'accompagnement et de basse par genre et par mesure | motifs des fiches (`tresi-style`), basse partagée avec la batterie | 🟡 pour les 6 styles seulement |
| `meter.js` | 26 | 3/4, 6/8, 7/8, groupes de temps | `tresi-session::groove::Meter` existe ; la mélodie pense en 4/4 | 🟡 partiel |
| `note-time.js` | 93 | ticks, durées | `tresi-session` (pas, ticks) | ✅ repris |
| `key-signature.js` | 12 | dièses ou bémols pour nommer les notes | `tresi-theory::scale::catalog` | ✅ repris |
| `microtones.js` | 50 | quarts de ton par pitch bend (styles orientaux) | rien | ❌ manque (aucun style actuel n'en a besoin) |

Hors de `theory/`, déjà noté dans `docs/MELODIE-ECARTS-47.md` : la structure d'un morceau, la modulation, l'import
d'une mélodie avec la tonalité trouvée (Krumhansl et Kessler), le guide vocal.

## Ce que ni le moteur 47 ni Tresi ne savent (pour aller « de fond en comble »)

- **La fonction des accords** : tonique, sous-dominante, dominante, et les **cadences** (parfaite, plagale, rompue,
  demi-cadence). Le moteur tire des suites écrites ; il ne sait pas pourquoi elles marchent.
- **Les substitutions** : le triton (sous-V), l'accord relatif, l'échange modal au-delà du iv mineur.
- **Les règles de conduite des voix classiques** : quintes et octaves parallèles, sensible qui monte.
- **La courbe de tension d'une phrase** et d'un morceau (monter, se poser).
- **La mélodie hors 4/4** (6/8, 12/8 des musiques africaines et latines).

## Ordre proposé

1. **Les fiches de style** (130 manquent) : c'est le plus gros écart et le savoir le plus cher ; à remesurer sur les
   kits, genre par genre, comme pour la batterie.
2. **La grammaire de l'harmonie** : reprendre `harmonic-enrichment.js` (dominantes secondaires, accords de passage,
   relance de boucle, renversements, drop 2 et shells), puis la fonction des accords et les cadences. Chaque règle
   gardée seulement si un kit la montre (règle de `docs/MELODIE-DECISION.md`).
3. **Le morceau** : sections, frise d'accords, pivot et modulation.
4. **Les mesures impaires et les quarts de ton**, quand un genre les demande.

Rien de cette liste n'est encore commencé.
