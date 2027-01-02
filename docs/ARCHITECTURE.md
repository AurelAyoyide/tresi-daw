# Moteur Tresi en Rust : plan d'architecture

Statut : **plan validé par l'utilisateur le 2026-12-23 ; rythme porté** (voir « État du portage » ci-dessous).

## État du portage (2026-12-23)

- **Indépendance.** Le Rust ne lit aucun fichier JavaScript et n'en parle pas : il ne connaît que ses sorties de
  référence (`fixtures/golden-rhythm.jsonl`), de simples données. Depuis le 2026-12-23, il vit dans son propre dépôt
  (`tresi-daw`). Le seul pont est `tools/rust-golden/` dans le projet web Tresi (`melodymind`) : il écrit ces données
  ici, refuse d'écrire si le JavaScript a changé depuis le gel (sauf `--refreeze`, décision humaine), et le `npm test`
  du projet web vérifie le gel à chaque passage.
- **Propreté, vérifiée par un test.** Le crate `tresi-guard` fait échouer `cargo test` si une fonction dépasse 40 lignes
  ou un fichier 250 lignes, dans tout le workspace (sources et tests). Le plus long fichier fait 206 lignes.
  Les conversions entre nombres ne vivent que dans `tresi_core::convert` (fonctions nommées et vérifiées) ;
  clippy refuse toute conversion `as` ailleurs. 11 tests de règles musicales disent quelle règle est cassée.

- Fait : `tresi-core`, `tresi-rhythm` (UK drill 1 à 3, la 3 avec une 808 mesurée, boom bap 1 et 2, trap 1 à 5 et ses 7 pistes, la 5 avec une 808 mesurée, hood trap 1 à 6, mesurés sur les kits JayStacksBeats et JSewell Beats, rage 1, super trap 1 mesurée sur le kit DEMON DRUMS) ; la liaison
  navigateur `tresi-wasm` a existé puis a été retirée le 2026-12-23 (voir « Plateformes »).
- Parité : **2 318 codes** comparés au JavaScript gelé, aucun écart (2 262 codes acceptés : la boucle, le MIDI complet
  et chaque piste seule, octet par octet, les noms de fichiers ; 56 codes refusés avec le même message). Le test a été
  vérifié en le cassant exprès : un poids de kick changé de 0,1 à 0,11 donne 73 écarts, un glissé de 808 de 91 ticks
  au lieu de 90 en donne 3 741.
- Écart avec le plan : les références versionnées sont des empreintes SHA-256 (2,5 Mo) ; les références en clair
  pèsent 44 Mo, elles restent hors de git et se régénèrent depuis le projet web avec `node tools/rust-golden/dump-rhythm.mjs --full`.

Commandes, à la racine du dépôt : `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --all --check`,
Rust 1.100.1 est épinglé dans
`rust-toolchain.toml` (chaîne `x86_64-pc-windows-gnu` sur la machine de développement).

Le moteur JavaScript est gelé (mélodie moteur 47 ; rythmes drill 2, boom bap 2, trap 4, rage 1). Le portage en Rust
commence par le rythme (`src/rhythm/`, 2 200 lignes), puis la mélodie (29 500 lignes). Le JavaScript reste la
référence : tant que la parité n'est pas prouvée, c'est lui que l'application utilise.

## 1. Objectifs

1. **Parité exacte.** Pour chaque code de rythme `style-version-graine-tempo-énergie-tonalité`, le Rust sort les mêmes
   notes et le même fichier MIDI, octet par octet, que le JavaScript. Les anciens codes (drill 1, boom bap 1,
   trap 1 à 3) rejouent aussi leur boucle, jusqu'à la migration de leur style (`REGLES.md`).
2. **Code de niveau production.** Petits fichiers (cible 150 lignes, plafond 250), fonctions courtes (cible 40 lignes),
   un module par idée, aucun `unsafe`, erreurs typées, aucune panique sur une entrée utilisateur.
3. **Un seul cœur, toutes les plateformes natives.** Le même code tourne sous Windows, Linux, macOS, Android et iOS :
   le moteur ne fait que des calculs (ni fichiers, ni réseau, ni appels au système). Pas de web dans ce dépôt.

Ce qui n'est pas visé maintenant : changer un son, une règle ou un poids. Le portage est une traduction fidèle ;
toute amélioration musicale viendra après, avec une nouvelle version de moteur.

## 2. Arborescence

```
tresi-daw/                (ce dépôt ; à l'origine melodymind/rust/)
  Cargo.toml              workspace (resolver 2), lints communs, profil release
  rust-toolchain.toml     version de Rust épinglée
  crates/
    tresi-core/           sans dépendance : hasard, arrondi, conversions vérifiées, temps, MIDI
    tresi-rhythm/         les 4 styles de rythme, les codes, l'export MIDI
                          `src/maker/` : le moteur unique, appelé à remplacer les autres (docs/rythmes/MOTEUR-UNIQUE.md)
    tresi-harmony/        l'harmonie : tonalité, suite d'accords placée, gamme de la mélodie
    tresi-melody/         les compositeurs de rôle : la basse partagée, la mélodie principale, puis les couches
    tresi-checks/         les mesures musicales et la note d'une mélodie (tests, tri de candidats)
    tresi-ecoute/         l'outil d'écoute : des boucles complètes en fichiers MIDI
    tresi-lecteur/        la fenêtre d'écoute : joue ces boucles avec les sons de FL Studio, recueille les avis
    tresi-session/        le modèle commun : groove, harmonie, couches et rôles
    tresi-style/          les fiches de style et leurs familles : UK drill, boom bap, trap, hood trap, rage, super trap,
                          2000s swag
    tresi-theory/         la théorie musicale : gammes, accords, mesures, instruments, maqamat, ragas, accordages, série
                          harmonique, orchestration, grammaire de l'harmonie, du contrepoint, de la basse chiffrée, de
                          Schenker et du morceau, les écoles sourcées (makams turcs en 53 commas, quarts de ton
                          arabes et écarts régionaux, 22 shrutis, règles des ragas) ; sans hasard
    tresi-guard/          règles de taille du code, vérifiées par cargo test
  docs/ARCHITECTURE.md    ce plan
  fixtures/
    golden-rhythm.jsonl   sorties de référence (données seules, voir section 6)

melodymind/tools/rust-golden/   dans le projet web : le seul pont avec le JavaScript
  dump-rhythm.mjs         lit le JS gelé, écrit tresi-daw/fixtures/golden-rhythm.jsonl
  codes.mjs               la liste des codes testés (déterministe)
  frozen-js.json          empreintes du JS gelé ; `npm test` lance `--check`
```

Dépendances entre crates : `tresi-rhythm` dépend de `tresi-core` ; `tresi-style` dépend de
`tresi-rhythm`, qui lui donne les tempos et le ressenti de chaque style, écrits nulle part ailleurs ; `tresi-guard` ne dépend de
rien du moteur et rien ne dépend de lui. `tresi-core` n'a aucune dépendance externe. Dépendances externes : `serde_json` et `sha2` pour les tests seulement
(lecture des références), `syn` et `proc-macro2` dans `tresi-guard` seulement ; `eframe` (fenêtre), `cpal` (son),
`hound` (WAV), `lewton` (Ogg Vorbis, et son `ogg`) et `midly` (MIDI) dans `tresi-lecteur` seulement, sous licences
MIT ou Apache-2.0 (BSD-3-Clause pour `ogg`) ; rien du moteur n'en dépend. Pas de `thiserror` : les erreurs sont des
`enum` écrites à la main, `Display` en français, comme les messages du JS.

## 3. `tresi-core`

| Module | Contenu | Équivalent JS |
| --- | --- | --- |
| `rng/fmix.rs` | `fmix32` (murmur3) | `fmix32` |
| `rng/seed.rs` | `Seed` (entier de 0 à 2^53 − 1), `seed_words`, `mix_seed` | `seedWords`, `mixSeed` |
| `rng/sfc32.rs` | `Rng` (sfc32, 12 tirages de chauffe), `next_f64` | `mkrng` |
| `js/round.rs` | `js_round` : arrondi au plus proche, égalité vers +∞ (`Math.round`) | `Math.round` |
| `js/num.rs` | `clamp`, `or_one` (le `x \|\| 1` du JS), comparaison de pas | opérateurs JS |
| `weights.rs` | `Weights` : table ordonnée `&[(i32, f64)]`, `pick` pondéré | `pick(rng, weights)` |
| `time.rs` | `PPQ = 480`, `STEP_TICKS = 120`, `Step` (f64), `Tick` (u32) | `RHYTHM_PPQ`, `STEP_TICKS` |
| `midi/varlen.rs` | longueur variable | `varLen` |
| `midi/event.rs` | `TimedEvent { tick, order, bytes }`, tri stable | `timed` |
| `midi/track.rs` | `MTrk`, méta-textes, fin de piste | `wrap`, `text` |
| `midi/file.rs` | en-tête `MThd` type 1, assemblage | `buildRhythmMidi` (partie fichier) |
| `error.rs` | `CoreError` | `RangeError` |

### Pièges de parité, réglés une fois dans le cœur

- **Nombres.** Le JS calcule tout en `f64`. Les pas fractionnaires (triolets `i / 3`, roulements `i * every`) restent
  des `f64` calculés dans le même ordre d'opérations ; la conversion en ticks passe par `js_round`.
  `f64::round` de Rust arrondit les égalités loin de zéro : il est interdit dans les crates (lint `disallowed_methods`).
- **Ordre des tables de poids.** `Object.entries` rend d'abord les clés entières positives en ordre croissant, puis les
  autres (les négatives comme `-2`) dans l'ordre d'écriture. Chaque table Rust est écrite dans cet ordre-là, un
  commentaire le rappelle, et la parité le vérifie.
- **Ensembles.** `Set` et `Map` du JS gardent l'ordre d'insertion : le Rust utilise des `Vec` avec test d'appartenance
  (petites tailles, au plus une trentaine d'éléments), jamais un `HashSet`.
- **Tri.** `Array.prototype.sort` est stable, `slice::sort_by` aussi ; le comparateur `a.step - b.step` devient
  `total_cmp`.
- **Opérations 32 bits.** `Math.imul`, `>>>`, `<<` deviennent `wrapping_mul`, `>>`, `<<` sur `u32`.
- **Codes.** `\d` du JS sans drapeau `u` ne prend que les chiffres ASCII ; `String.trim` enlève aussi l'U+FEFF, que
  `str::trim` de Rust garde : la lecture du code a sa propre fonction `js_trim`.

## 4. `tresi-rhythm`

```
src/
  lib.rs              API publique : generate(code), midi(rhythm, tracks), file_name
  error.rs            RhythmError (code invalide, version inconnue, tempo hors plage…)
  code.rs             RhythmCode : lecture et écriture des codes, js_trim
  settings.rs         Settings { seed, tempo, energy, key, version }, validation par style
  style.rs            enum Style { UkDrill, BoomBap, Trap, Rage } : préfixe, plage de tempo, versions, pistes, noms
  note.rs             Note { start_tick, duration_ticks, midi, velocity, open, glide_from }, Track, Rhythm
  draft.rs            DraftNote { step, v, len, midi, open, glide_from } (la note avant les ticks)
  ticks.rs            les trois façons de passer en ticks (drill, droites, swing du boom bap)
  extras.rs           champs propres à un style (snareSkip, swing, bassVoice, hatMode)
  midi.rs             piste de tempo, pistes de notes, pitch bend de la 808
  json.rs             JSON canonique, identique à JSON.stringify du JS (pour la parité)
  styles/
    drill/            mod.rs, snare.rs, kick.rs, hat.rs, perc.rs, bass.rs, weights.rs
    boombap/          mod.rs, kick.rs, snare.rs, hat.rs, shaker.rs, bass.rs, swing.rs, weights.rs
    trap/             mod.rs (aiguillage des versions), split.rs (7 pistes),
      v1/             mod.rs, kick.rs, snare.rs, hat.rs, perc.rs, bass.rs
      v2/             mod.rs, kick.rs, snare.rs, hat.rs, perc.rs, bass.rs
      v3/             mod.rs, cell.rs (808 et kick), snare.rs, hat.rs, rolls.rs, perc.rs (v3 et v4)
      weights.rs
    rage/             mod.rs, bass.rs, clap.rs, snare.rs, hat.rs, open.rs, perc.rs, weights.rs
tests/
  codes.rs            lecture et écriture des codes, refus
  determinism.rs      même code, même sortie ; graines voisines, sorties différentes
  golden.rs           comparaison avec les sorties de référence
  rules.rs            règles musicales de chaque style
  maturity.rs         l'état des genres, le même dans le code et dans ce plan
```

Chaque fichier de style suit la même forme : une fonction publique par piste, qui reçoit son `Rng`, l'énergie et ce
dont elle dépend (les pas de la snare pour le kick, les kicks pour la 808), et rend des `DraftNote`. Le `mod.rs` du
style ne fait que l'ordre des appels, comme le corps de `generateDrillRhythm` aujourd'hui, en moins de 60 lignes.

Les versions anciennes (trap 1 à 3, drill 1, boom bap 1) sont portées et rejouent pareil. Depuis le 2027-01-02, elles
partiront quand leur style sera passé au moteur unique (`REGLES.md`).
Un style s'ajoute sans toucher aux autres : un dossier dans `styles/`, une variante dans `Style`.

Les kits de sons (`rhythm-kits.js`, synthèse audio) ne font pas partie de cette étape : leur sortie est un son en
`f32` calculé avec `sin`, `exp` et `pow`, dont les derniers bits peuvent différer entre V8 et Rust. Ils viendront
après le rythme, dans un crate `tresi-kits`, avec une parité à tolérance près (écart maximal par échantillon) au lieu
d'une parité octet par octet.

### État de chaque genre : fini ou pas fini

« Fini » veut dire une chose précise : **la boucle de rythme du genre** (8 mesures, ses pistes, ses règles) est
validée à l'écoute par l'utilisateur, et aucun défaut connu n'y reste. Ça ne veut pas dire que tout ce qui touche au
genre est fait : ce qui viendra plus tard est noté à côté, pour ne pas le perdre.

Chaque style porte cet état dans le code, pas seulement dans la doc :

```rust
pub enum Maturity {
    /// Boucle validée à l'écoute ; `later` : ce qui reste à faire plus tard, hors de la boucle.
    Finished { validated_on: &'static str, later: &'static [&'static str] },
    /// Pas fini : ce qui manque, et la doc qui le détaille.
    Unfinished { missing: &'static str, doc: &'static str },
}
```

`Style::maturity()` le rend (une application peut afficher « pas fini »), et un test vérifie que
le tableau ci-dessous et le code disent la même chose. Un genre ne passe à `Finished` que sur une validation de
l'utilisateur à l'écoute, notée avec sa date.

| Style | Boucle | Plus tard (hors de la boucle) | Doc |
| --- | --- | --- | --- |
| UK drill | **finie** : drill 2 validée à l'écoute sur beaucoup de boucles (confirmé le 2026-12-23), drill 3 (808 mesurée) validée le 2026-12-24, drill 4 (roulements de snare et de charleston) validée le 2026-12-26 | arrangement (intro, refrain, crash, toms) ; sons intégrés pas encore validés à l'écoute (8 one-shots de référence seulement) | `docs/rythmes/DRILL.md` |
| Boom bap | **finie** : boom bap 2 validé à l'écoute sur beaucoup de boucles (confirmé le 2026-12-23) | arrangement ; sons intégrés réglés à l'oreille, pas mesurés | `docs/rythmes/BOOM-BAP.md` |
| Trap d'Atlanta | **finie** : trap 4 validée à l'écoute sur beaucoup de boucles (confirmé le 2026-12-23), trap 7 (808 mesurée, ouverte rare, perc en ornement) validée le 2026-12-26, trap 9 (moteur unique) validée le 2027-01-02 | arrangement ; sons intégrés | `docs/rythmes/TRAP.md` |
| Hood trap | **finie** : hood trap 6 validé à l'écoute le 2026-12-26 | arrangement ; deux kits (JayStacksBeats, JSewell Beats), sans morceau titré | `docs/rythmes/HOOD-TRAP.md` |
| Rage | **finie** : rage 1 validée à l'écoute le 2026-12-24, rage 2 (l'ouverte à une seule place) le 2026-12-26, comparée à des type beats de rage (« la rythmique, je pense qu'on l'a ») ; deux kits mesurés (GoSipGreen, puis le morceau « POSE FOR THE PIC » de che) | arrangement ; kick supposé (aucun kit n'a de MIDI de kick), accepté à l'écoute ; le lead de synthé, seul écart avec les type beats, relève de la mélodie | `docs/rythmes/RAGE.md` |
| Super trap | **finie** : super trap 4 validée à l'écoute le 2026-12-26 | arrangement ; un seul kit (DEMON DRUMS de YUNGVLONESMOK), sans morceau titré ni kick : le kick est supposé, accepté à l'écoute | `docs/rythmes/SUPER-TRAP.md` |
| drill de New York | **finie** le 2026-12-27 : moteur commun, famille drill, `nydrill-2-…`, 138 à 152 BPM (144 par défaut) ; validée à l'écoute ; l'oreille la trouve pauvre en éléments, à enrichir par la mélodie et les couches | arrangement ; sons | `docs/rythmes/DRILL.md` |
| sexy drill | **finie** le 2026-12-27 : moteur commun, famille drill, `sexydrill-2-…`, 138 à 160 BPM (150 par défaut) ; validée à l'écoute ; proche de la New York avec moins d'éléments, c'est le style ; tempo 150 à 158 | arrangement ; sons | `docs/rythmes/DRILL.md` |
| drill de Chicago | **finie** le 2026-12-27 : moteur commun, famille drill, `chicagodrill-2-…`, 120 à 160 BPM (135 par défaut) ; validée à l'écoute ; proche de la trap à l'oreille, ce que disent aussi les sources ; 808 lue dans un seul projet | arrangement ; sons | `docs/rythmes/DRILL.md` |
| afro-drill (Asakaa) | **finie** le 2026-12-27 : moteur commun, famille drill, `afrodrill-2-…`, 138 à 150 BPM (144 par défaut) ; validée à l'écoute ; deux projets lus (Jay Cactus), aucun tuto ghanéen assez vu | arrangement ; sons | `docs/rythmes/DRILL.md` |
| drill française | **finie** le 2026-12-27 : moteur commun, famille drill, `drillfr-1-…`, 136 à 148 BPM (142 par défaut) ; quatre projets lus, deux seulement pour la 808 ; la seconde caisse claire (28 ou 30) partage les sources | arrangement ; sons | `docs/rythmes/DRILL.md` |
| Winners Circle drill (Brooklyn aérée) | **finie** le 2026-12-27 : moteur commun, famille drill, `winnersdrill-1-…`, 138 à 162 BPM (150 par défaut) ; validée à l'écoute ; tempo et caisse claire mesurés sur deux instrumentales, kick et charleston moins sûrs | arrangement ; sons | `docs/rythmes/DRILL.md` |
| R&B drill (drill lente et suave) | **finie** le 2026-12-27 : moteur commun, famille drill, `rnbdrill-1-…`, 70 à 92 BPM (80 par défaut) ; validée à l'écoute ; aucune source propre : le motif de la drill de Brooklyn à moitié vitesse | arrangement ; sons | `docs/rythmes/DRILL.md` |
| jerk | **finie** le 2027-01-02 : version avec une forme `jerk-4-…` validée à l'écoute (`docs/rythmes/FORME.md`) ; avant, version 3 validée le 2027-01-01, toujours rejouable : recette `jerk-3-…` validée à l'écoute (`docs/rythmes/RECETTES.md`) ; avant : moteur commun, famille trap, `jerk-2-…`, 130 à 155 BPM (150 par défaut) ; 7 modèles lus pas par pas, ma note 85 ; validée à l'écoute | arrangement ; sons | `docs/rythmes/JERK.md` |
| R&B West Coast | **finie** le 2027-01-02 : recette `rnbwest-2-…` validée à l'écoute (`docs/rythmes/RECETTES.md`) ; avant : moteur commun, famille rap 2000, `rnbwest-1-…`, 88 à 100 BPM (95 par défaut) ; 4 modèles lus pas par pas et 2 mesurés sur chansons | arrangement ; sons | `docs/rythmes/RNB-WESTCOAST.md` |
| pluggnb | **finie** le 2027-01-02 : version avec une forme `pluggnb-4-…` validée à l'écoute (`docs/rythmes/FORME.md`) ; avant, version 3 validée le 2027-01-02, toujours rejouable : recette `pluggnb-3-…` validée à l'écoute (`docs/rythmes/RECETTES.md`) ; avant : moteur commun, famille trap, `pluggnb-2-…`, 127 à 160 BPM (140 par défaut) ; 6 modèles lus pas par pas, ma note 85 ; validée à l'écoute | arrangement ; sons | `docs/rythmes/PLUGGNB.md` |
| plugg | **BÊTA** (**PAS FINIE**) : moteur commun, famille trap, `plugg-1-…`, 140 à 165 BPM (150 par défaut) ; écoute de l'utilisateur ; aucune batterie MIDI en local, guides croisés | arrangement ; sons | `docs/rythmes/TRAP-COUSINES.md` |
| phonk sombre | **finie** le 2027-01-02 : version avec une forme `phonk-4-…` validée à l'écoute (`docs/rythmes/FORME.md`) ; avant, version 3 validée le 2027-01-01, toujours rejouable : recette `phonk-3-…` validée à l'écoute (`docs/rythmes/RECETTES.md`) ; avant : version 2 (`MEMPHIS.md`), `phonk-2-…`, 104 à 140 BPM (112 par défaut), cinq modèles (trois MIDI, deux tutos) ; la version 1 reste rejouable | sons ; arrangement | `docs/rythmes/MEMPHIS.md` |
| Memphis rap (années 90) | **finie** le 2027-01-02 : version du moteur unique `memphis-5-…` validée à l'écoute (`docs/rythmes/MOTEUR-UNIQUE.md`) ; avant, version avec une forme `memphis-4-…` validée le même jour (`docs/rythmes/FORME.md`) ; version 3 validée le 2027-01-01, toujours rejouable : recette `memphis-3-…` validée à l'écoute (`docs/rythmes/RECETTES.md`) ; avant : version 2 `memphis-2-…`, 130 à 160 BPM (144 par défaut), quatre modèles, cloche et pas de rafales ; la version 1 reste rejouable | sons ; arrangement | `docs/rythmes/MEMPHIS.md` |
| drift phonk | **finie** le 2027-01-02 : version avec une forme `driftphonk-6-…` validée à l'écoute (`docs/rythmes/FORME.md`) ; avant, version 4 validée le 2027-01-02, toujours rejouable : moteur commun, famille trap, recette écrite `driftphonk-4-…`, 105 à 140 BPM (124 par défaut), treize morceaux mesurés et deux projets lus ; les versions 1 à 3 restent rejouables (la 3, écoutée le 2027-01-02, n'était pas bonne) ; ma note 88 | arrangement ; sons | `docs/rythmes/DRIFT-PHONK.md` |
| drift funk | **finie** le 2027-01-02, validée à l'écoute : moteur commun, famille trap, recette écrite `driftfunk-1-…`, 120 à 140 BPM (130 par défaut), huit morceaux mesurés et trois projets lus ; ma note 88 | arrangement ; sons | `docs/rythmes/DRIFT-PHONK.md` |
| phonk brésilien | **finie** le 2027-01-02 : version avec une forme `brphonk-5-…` validée à l'écoute (`docs/rythmes/FORME.md`) ; avant, version 4 validée le 2027-01-02, toujours rejouable : recette `brphonk-4-…` validée à l'écoute (`docs/rythmes/RECETTES.md`) ; avant : moteur commun, famille trap, `brphonk-3-…`, 110 à 142 BPM (130 par défaut) ; version 3 : neuf montagens et une batterie seule mesurées, ma note 85 ; validée sur les mesures (l'utilisateur a écouté et suivi mon avis) | arrangement ; sons | `docs/rythmes/PHONK-BRESILIEN.md` |
| rap UK underground | **finie** (validée à l'écoute le 2027-01-01) : moteur commun, famille trap, `ukunder-4-…`, 135 à 195 BPM (140 par défaut) ; version 4 : une recette (`world/recipe.rs`) qui assemble des ingrédients ; la version 3 (onze morceaux rejoués) et les versions 1 et 2 restent rejouables | arrangement ; sons | `docs/rythmes/UK-UNDERGROUND.md` |
| Neptunes (boom bap léger et futuriste des années 2000 : Clipse, Nelly, Jay-Z) | **finie** le 2027-01-02 : version avec une forme `neptunes-6-…` validée à l'écoute (`docs/rythmes/FORME.md`) ; avant, version 5 validée le 2027-01-02, toujours rejouable : recette `neptunes-5-…` validée à l'écoute (`docs/rythmes/RECETTES.md`) ; avant : moteur commun, famille rap 2000, `neptunes-4-…`, 88 à 108 BPM (98 par défaut) ; validée le 2026-12-29 (version 4, sept modèles d'après les morceaux) ; l'utilisateur a laissé trancher, sur la foi des sources ; sons à faire | arrangement ; sons | `docs/rythmes/RAP-2000.md` |
| 2000s swag (son prodbycircus, Lil Tecca : stabs, shakers qui rebondissent, 90-110 BPM) | **finie** le 2027-01-02 : version avec une forme `swag-6-…` validée à l'écoute (`docs/rythmes/FORME.md`) ; avant, version 4 validée le 2027-01-02, toujours rejouable : recette `swag-4-…` validée à l'écoute (`docs/rythmes/RECETTES.md`) ; avant : moteur commun, famille rap 2000, `swag-3-…`, 68 à 112 BPM (104 par défaut) ; batterie validée le 2026-12-29 (version 3, six modèles d'après les tutos prodbycircus), sur la foi des sources ; mélodies validées le 2026-12-29 (à reprendre avec le compositeur) ; sons à faire | arrangement ; sons | `docs/rythmes/RAP-2000.md` |
| 2000s West Coast | **finie** le 2026-12-27 : moteur commun, famille rap 2000, `compton-2-…`, 90 à 104 BPM (97 par défaut) ; validée à l'écoute le 2026-12-27 sur la foi des sources (un seul kit) ; charleston en croches à trancher | arrangement ; sons | `docs/rythmes/RAP-2000.md` |
| West Coast d'aujourd'hui (Shoreline Mafia, Fenix Flexin, Larry June) | **finie** le 2027-01-02 : recette `westcoast-3-…` validée à l'écoute (`docs/rythmes/RECETTES.md`) ; avant : moteur commun, famille rap 2000, `westcoast-2-…`, 88 à 120 BPM (98 par défaut) ; validée le 2026-12-29 (version 2, quatre modèles d'après les morceaux et les tutos) ; aimée à l'écoute ; sons à faire | arrangement ; sons | `docs/rythmes/RAP-2000.md` |
| G-funk des années 90 | **finie** le 2027-01-02 : version avec une forme `gfunk-3-…` validée à l'écoute (`docs/rythmes/FORME.md`) ; avant, version 2 validée le 2026-12-27, toujours rejouable : moteur commun, famille rap 2000, `gfunk-2-…`, 85 à 100 BPM (92 par défaut) ; validée à l'écoute le 2026-12-27 (version 2, trois tutos) ; variantes = basse et claviers | arrangement ; sons | `docs/rythmes/RAP-2000.md` |
| West Coast club (ratchet) | **finie** le 2027-01-02 : recette `ratchet-3-…` validée à l'écoute (`docs/rythmes/RECETTES.md`) ; avant : moteur commun, famille rap 2000, `ratchet-2-…`, 84 à 104 BPM (97 par défaut) ; version 2 : sept modèles, un par morceau de DJ Mustard, grille lue dans le son | arrangement ; sons | `docs/rythmes/RAP-2000.md` |
| West Coast bounce | **finie** le 2026-12-28 : moteur commun, famille rap 2000, `westbounce-3-…`, 92 à 110 BPM (99 par défaut) ; validée à l'écoute le 2026-12-28 (version 3, grille lue dans le son des morceaux) ; sons et basse funk à faire | arrangement ; sons | `docs/rythmes/RAP-2000.md` |
| West Coast trap (new west) | **finie** le 2027-01-02 : recette `newwest-3-…` validée à l'écoute (`docs/rythmes/RECETTES.md`) ; avant : moteur commun, famille rap 2000, `newwest-2-…`, 68 à 100 BPM (93 par défaut) ; version 2 : douze modèles (six morceaux de `PayGotti`, cinq type beats, le tuto `IIInfinite`) ; « DnD » illisible sous la voix | arrangement ; sons | `docs/rythmes/RAP-2000.md` |
| reggaeton classique | **finie** le 2026-12-26 : moteur commun, famille dembow, `reggaeton-2-…`, 85 à 105 BPM (95 par défaut) ; positions de deux projets `YouTube` (Crivas, CarlitosWayz12), voir `reggaeton.rs` | arrangement ; sons | `docs/rythmes/DEMBOW.md` |
| reggaeton rich | **finie** le 2026-12-26 : moteur commun, famille dembow, `reggaetonrich-1-…`, 88 à 102 BPM (95 par défaut) ; positions de deux projets `YouTube` (Crivas, CarlitosWayz12) | arrangement ; sons | `docs/rythmes/DEMBOW.md` |
| reggaeton old school | **finie** le 2026-12-26 : moteur commun, famille dembow, `reggaetonoldschool-2-…`, 85 à 100 BPM (92 par défaut) ; positions de deux projets `YouTube` (Crivas, CarlitosWayz12) | arrangement ; sons | `docs/rythmes/DEMBOW.md` |
| reggaeton moderne | **finie** le 2026-12-26 : moteur commun, famille dembow, `reggaetonmoderne-2-…`, 80 à 100 BPM (90 par défaut) ; Tainy (Pitchfork), Servida Music et Crivas, voir `reggaeton2.rs` | arrangement ; sons | `docs/rythmes/DEMBOW.md` |
| neoperreo | **finie** le 2026-12-26 : moteur commun, famille dembow, `neoperreo-1-…`, 88 à 110 BPM (98 par défaut) ; aucune position relevée : les tutos (Pr0d.4DF) jouent des boucles ; dembow, charlestons de la trap, 90 BPM | arrangement ; sons | `docs/rythmes/DEMBOW.md` |
| dembow dominicain | **finie** le 2026-12-26 : moteur commun, famille dembow, `dembow-2-…`, 110 à 135 BPM (120 par défaut) ; deux projets `YouTube` (Veguzzi, Las2k) et les boucles WAV de deux packs, voir `dembow2.rs` | arrangement ; sons | `docs/rythmes/DEMBOW.md` |
| moombahton | **finie** le 2026-12-26 : moteur commun, famille dembow, `moombahton-2-…`, 96 à 118 BPM (105 par défaut) ; deux projets `YouTube` (Veguzzi, Retrohandz), voir `dembow2.rs` | arrangement ; sons | `docs/rythmes/DEMBOW.md` |
| dancehall | **finie** le 2026-12-26 : moteur commun, famille dancehall, `dancehall-2-…`, 88 à 112 BPM (102 par défaut) ; positions relevées dans quatre projets `YouTube` (voir `dancehall2.rs`) | arrangement ; sons | `docs/rythmes/DANCEHALL.md` |
| dancehall classique | **finie** le 2026-12-26 : moteur commun, famille dancehall, `dancehallclassique-1-…`, 88 à 108 BPM (96 par défaut) ; positions de `MusicRadar`, Missy Melon et `DancehallMag` | arrangement ; sons | `docs/rythmes/DANCEHALL.md` |
| dancehall génération McGregor | **finie** le 2027-01-02 : version avec une forme `dancehallmcgregor-3-…` validée à l'écoute (`docs/rythmes/FORME.md`) ; avant, version 1 validée le 2026-12-26, toujours rejouable : moteur commun, famille dancehall, `dancehallmcgregor-1-…`, 90 à 110 BPM (100 par défaut) ; positions d'un seul projet (`TrackStar`) | arrangement ; sons | `docs/rythmes/DANCEHALL.md` |
| dancehall génération rimshot | **finie** le 2026-12-26 : moteur commun, famille dancehall, `dancehallrim-1-…`, 90 à 110 BPM (100 par défaut) ; positions d'un seul projet (`TrackStar`) | arrangement ; sons | `docs/rythmes/DANCEHALL.md` |
| dancehall trap | **finie** le 2026-12-26 : moteur commun, famille dancehall, `dancehalltrap-3-…`, 88 à 110 BPM (100 par défaut) ; trois projets `YouTube` et le projet FL de l'utilisateur (voir `dancehalltrap.rs`) | arrangement ; sons | `docs/rythmes/DANCEHALL.md` |
| shatta | **finie** le 2026-12-26 : moteur commun, famille dancehall, `shatta-1-…`, 92 à 110 BPM (100 par défaut) ; positions relevées dans deux tutos (SKT KOSMO, SHATTA BLAIZ FAYAH), aucun MIDI | arrangement ; sons | `docs/rythmes/DANCEHALL.md` |
| afro-dancehall | **finie** le 2026-12-26 : moteur commun, famille dancehall, `afrodancehall-2-…`, 92 à 112 BPM (97 par défaut) ; positions de « BADMAN GANGSTA » relevées dans un seul projet (DJ Toka) | arrangement ; sons | `docs/rythmes/DANCEHALL.md` |
| gengetone | **BÊTA** (**PAS FINIE**) : moteur commun, famille dancehall, `gengetone-1-…`, 95 à 115 BPM (104 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/DANCEHALL.md` |
| reggae one drop | **BÊTA** (**PAS FINIE**) : moteur commun, famille dancehall, `reggae-1-…`, 66 à 90 BPM (76 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/DANCEHALL.md` |
| afrobeats | **finie** le 2026-12-27 : moteur commun, famille afro, `afrobeats-4-…`, 95 à 118 BPM (100 par défaut) ; shaker dense et croche avancée relevés dans cinq projets (version 4) | arrangement ; sons | `docs/rythmes/AFRO.md` |
| afrobeats classique | **finie** le 2026-12-27 : moteur commun, famille afro, `afrobeatsclassique-1-…`, 95 à 112 BPM (102 par défaut) ; trois remakes lus (« Fall », « Ojuelegba », « Pana »), la basse d'un seul | arrangement ; sons | `docs/rythmes/AFRO.md` |
| coupé-décalé | **finie** le 2027-01-02 : version avec une forme `coupedecale-2-…` validée à l'écoute (`docs/rythmes/FORME.md`) ; avant, version 1 validée le 2026-12-27, toujours rejouable : moteur commun, famille afro, `coupedecale-1-…`, 128 à 150 BPM (135 par défaut) ; deux projets lus (SKT KOSMO, Baris Beats), la basse supposée, les roulades approchées par des doubles croches de fin de phrase | arrangement ; sons | `docs/rythmes/AFRO.md` |
| zouglou | **BÊTA** (**PAS FINIE**) : moteur commun, famille afro, `zouglou-1-…`, 100 à 118 BPM (109 par défaut) ; écoute de l'utilisateur ; un seul projet lu (Mister Janoh, 610 vues), la basse supposée | arrangement ; sons | `docs/rythmes/AFRO.md` |
| afroswing | **finie** le 2026-12-27 : moteur commun, famille afro, `afroswing-3-…`, 88 à 112 BPM (100 par défaut) ; le « bounce », cinq projets lus, basse comprise (version 3) | arrangement ; sons | `docs/rythmes/AFRO.md` |
| azonto | **BÊTA** (**PAS FINIE**) : moteur commun, famille afro, `azonto-1-…`, 110 à 128 BPM (120 par défaut) ; écoute de l'utilisateur ; aucune source MIDI (le kit « Afrobeat Drumkit » n'a que des sons) | arrangement ; sons | `docs/rythmes/AFRO.md` |
| afro trap | **finie** le 2026-12-27 : moteur commun, famille afro, `afrotrap-3-…`, 95 à 130 BPM (122 par défaut) ; quatre projets lus, basse comprise (version 3) | arrangement ; sons | `docs/rythmes/AFRO.md` |
| afro-pop française | **finie** le 2026-12-27 : moteur commun, famille afro, `afropop-2-…`, 85 à 105 BPM (95 par défaut) ; les beatmakers de « Djadja » et trois projets ; la basse supposée (version 2) | arrangement ; sons | `docs/rythmes/AFRO.md` |
| bongo flava | **BÊTA** (**PAS FINIE**) : moteur commun, famille afro, `bongoflava-1-…`, 90 à 108 BPM (98 par défaut) ; écoute de l'utilisateur ; aucune source MIDI (le kit « Afrobeat Drumkit » n'a que des sons) | arrangement ; sons | `docs/rythmes/AFRO.md` |
| champeta | **BÊTA** (**PAS FINIE**) : moteur commun, famille afro, `champeta-1-…`, 105 à 125 BPM (115 par défaut) ; écoute de l'utilisateur ; aucune source MIDI (le kit « Afrobeat Drumkit » n'a que des sons) | arrangement ; sons | `docs/rythmes/AFRO.md` |
| amapiano | **BÊTA** (**PAS FINIE**) : moteur commun, famille afrique du sud, `amapiano-2-…`, 108 à 118 BPM (113 par défaut) ; écoute de l'utilisateur ; version 2 : deux projets lus et Kooldrink ; le log drum n'est pas lu | arrangement ; sons | `docs/rythmes/AFRIQUE-DU-SUD.md` |
| private school | **BÊTA** (**PAS FINIE**) : moteur commun, famille afrique du sud, `privateschool-1-…`, 106 à 116 BPM (112 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/AFRIQUE-DU-SUD.md` |
| bacardi | **BÊTA** (**PAS FINIE**) : moteur commun, famille afrique du sud, `bacardi-1-…`, 112 à 124 BPM (118 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/AFRIQUE-DU-SUD.md` |
| 3-step | **finie** le 2027-01-02, validée à l'écoute : moteur commun, famille afrique du sud, recette écrite `threestep-3-…`, 110 à 122 BPM (118 par défaut) ; huit morceaux mesurés et un tuto lu ; ma note 88 | arrangement ; sons | `docs/rythmes/AFRIQUE-DU-SUD.md` |
| gqom | **finie** le 2027-01-02, validée à l'écoute : moteur commun, famille afrique du sud, recette écrite `gqom-4-…`, 118 à 134 BPM (126 par défaut) ; six morceaux mesurés et deux tutos lus ; ma note 88 | arrangement ; sons | `docs/rythmes/AFRIQUE-DU-SUD.md` |
| kwaito | **BÊTA** (**PAS FINIE**) : moteur commun, famille afrique du sud, `kwaito-1-…`, 98 à 116 BPM (108 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/AFRIQUE-DU-SUD.md` |
| house | **finie** le 2027-01-02, validée à l'écoute : moteur commun, famille house, recette écrite `house-4-…`, 118 à 130 BPM (121 par défaut) ; sept morceaux mesurés et un projet lu ; ma note 93 | arrangement ; sons | `docs/rythmes/HOUSE.md` |
| deep house | **BÊTA** (**PAS FINIE**) : moteur commun, famille house, `deephouse-1-…`, 115 à 125 BPM (121 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/HOUSE.md` |
| afro house | **finie** le 2027-01-02, validée à l'écoute : moteur commun, famille house, recette écrite `afrohouse-3-…`, 118 à 126 BPM (120 par défaut) ; sept morceaux mesurés et un tuto lu ; ma note 93 | arrangement ; sons | `docs/rythmes/HOUSE.md` |
| tech house | **finie** le 2027-01-02, validée à l'écoute : moteur commun, famille house, recette écrite `techhouse-4-…`, 122 à 130 BPM (125 par défaut) ; quatre morceaux mesurés et un tuto lu ; ma note 92 | arrangement ; sons | `docs/rythmes/HOUSE.md` |
| techno | **BÊTA** (**PAS FINIE**) : moteur commun, famille house, `techno-1-…`, 125 à 140 BPM (132 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/HOUSE.md` |
| disco | **BÊTA** (**PAS FINIE**) : moteur commun, famille house, `disco-1-…`, 110 à 126 BPM (118 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/HOUSE.md` |
| UK garage (2-step) | **finie** le 2027-01-02, validée à l'écoute : moteur commun, famille royaume-uni, recette écrite `ukgarage-4-…`, 130 à 138 BPM (132 par défaut) ; sept morceaux mesurés et un tuto lu ; ma note 92 | arrangement ; sons | `docs/rythmes/ROYAUME-UNI.md` |
| grime | **BÊTA** (**PAS FINIE**) : moteur commun, famille royaume-uni, `grime-1-…`, 136 à 144 BPM (140 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/ROYAUME-UNI.md` |
| dubstep | **BÊTA** (**PAS FINIE**) : moteur commun, famille royaume-uni, `dubstep-1-…`, 138 à 142 BPM (140 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/ROYAUME-UNI.md` |
| drum and bass | **finie** le 2027-01-02, validée à l'écoute : moteur commun, famille royaume-uni, recette écrite `dnb-4-…`, 165 à 178 BPM (174 par défaut) ; six morceaux mesurés et un tuto lu ; ma note 91 | arrangement ; sons | `docs/rythmes/ROYAUME-UNI.md` |
| jungle | **BÊTA** (**PAS FINIE**) : moteur commun, famille royaume-uni, `jungle-1-…`, 155 à 175 BPM (165 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/ROYAUME-UNI.md` |
| UK funky | **BÊTA** (**PAS FINIE**) : moteur commun, famille royaume-uni, `ukfunky-1-…`, 126 à 134 BPM (130 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/ROYAUME-UNI.md` |
| jersey club | **finie** le 2027-01-02 : recette `jerseyclub-4-…` validée à l'écoute (`docs/rythmes/RECETTES.md`) ; avant : moteur commun, famille club, `jerseyclub-3-…`, 125 à 165 BPM (140 par défaut) ; version 3 : quatre modèles (tutos et Lay Bankz), kick du jersey à chaque mesure ; écoute de l'utilisateur | arrangement ; sons | `docs/rythmes/CLUB.md` |
| jersey drill | **finie** le 2027-01-02 : recette `jerseydrill-4-…` validée à l'écoute (`docs/rythmes/RECETTES.md`) ; avant : moteur commun, famille club, `jerseydrill-3-…`, 124 à 150 BPM (145 par défaut) ; version 3 : quatre modèles des tutos de Jay Cactus (dont Sdot), 808 qui glisse ; écoute de l'utilisateur | arrangement ; sons | `docs/rythmes/CLUB.md` |
| Baltimore club | **BÊTA** (**PAS FINIE**) : moteur commun, famille club, `baltimore-1-…`, 125 à 136 BPM (130 par défaut) ; écoute de l'utilisateur ; le jersey vient d'un kit mesuré, les autres de guides croisés | arrangement ; sons | `docs/rythmes/CLUB.md` |
| footwork | **BÊTA** (**PAS FINIE**) : moteur commun, famille club, `footwork-1-…`, 155 à 165 BPM (160 par défaut) ; écoute de l'utilisateur ; le jersey vient d'un kit mesuré, les autres de guides croisés | arrangement ; sons | `docs/rythmes/CLUB.md` |
| bounce (Nouvelle-Orléans) | **BÊTA** (**PAS FINIE**) : moteur commun, famille club, `bounce-1-…`, 95 à 106 BPM (100 par défaut) ; écoute de l'utilisateur ; le jersey vient d'un kit mesuré, les autres de guides croisés | arrangement ; sons | `docs/rythmes/CLUB.md` |
| bouyon | **finie** le 2026-12-26 : moteur commun, famille soca, `bouyon-1-…`, 145 à 170 BPM (160 par défaut) ; positions mesurées dans dix MIDI fournis et trois tutos | arrangement ; sons | `docs/rythmes/SOCA.md` |
| soca | **BÊTA** (**PAS FINIE**) : moteur commun, famille soca, `soca-1-…`, 150 à 168 BPM (158 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/SOCA.md` |
| groovy soca | **BÊTA** (**PAS FINIE**) : moteur commun, famille soca, `groovysoca-1-…`, 110 à 135 BPM (120 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/SOCA.md` |
| kuduro | **BÊTA** (**PAS FINIE**) : moteur commun, famille soca, `kuduro-1-…`, 128 à 140 BPM (134 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/SOCA.md` |
| kompa | **finie** le 2027-01-02, validée à l'écoute : moteur commun, famille zouk, recette écrite `kompa-4-…`, 76 à 120 BPM (84 par défaut) ; seize morceaux, trois batteries seules et quatre tutos lus ; ma note 88 | arrangement ; sons | `docs/rythmes/ZOUK.md` |
| zouk | **BÊTA** (**PAS FINIE**) : moteur commun, famille zouk, `zouk-1-…`, 82 à 108 BPM (96 par défaut) ; écoute de l'utilisateur ; positions d'un tuto (Guto Keys, zouk-kompa à 85 BPM) et de Wikipedia | arrangement ; sons | `docs/rythmes/ZOUK.md` |
| kizomba, ghetto zouk | **BÊTA** (**PAS FINIE**) : moteur commun, famille zouk, `kizomba-1-…`, 80 à 98 BPM (90 par défaut) ; écoute de l'utilisateur ; positions de deux tutos (Guto Keys à 92 BPM, Malcom Beatz) | arrangement ; sons | `docs/rythmes/ZOUK.md` |
| kadans | **BÊTA** (**PAS FINIE**) : moteur commun, famille zouk, `kadans-1-…`, 108 à 126 BPM (116 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/ZOUK.md` |
| funk carioca (tamborzão) | **finie** le 2027-01-02 : recette `funkcarioca-3-…` validée à l'écoute (`docs/rythmes/RECETTES.md`) ; avant : moteur commun, famille funk brésilien, `funkcarioca-2-…`, 125 à 136 BPM (130 par défaut) ; version 2 : cinq modèles mesurés (« Tá OK », bases tamborzão) ; écoute de l'utilisateur | arrangement ; sons | `docs/rythmes/FUNK-BRESILIEN.md` |
| funk 150 | **finie** le 2027-01-02 : version avec une forme `funkcent-4-…` validée à l'écoute (`docs/rythmes/FORME.md`) ; avant, version 3 validée le 2027-01-02, toujours rejouable : recette `funkcent-3-…` validée à l'écoute (`docs/rythmes/RECETTES.md`) ; avant : moteur commun, famille funk brésilien, `funkcent-2-…`, 145 à 155 BPM (150 par défaut) ; version 2 : trois modèles mesurés (« Medley da Gaiola », bases 150) ; écoute de l'utilisateur | arrangement ; sons | `docs/rythmes/FUNK-BRESILIEN.md` |
| mandelão, automotivo | **finie** le 2027-01-02 : version avec une forme `mandelao-4-…` validée à l'écoute (`docs/rythmes/FORME.md`) ; avant, version 3 validée le 2027-01-02, toujours rejouable : recette `mandelao-3-…` validée à l'écoute (`docs/rythmes/RECETTES.md`) ; avant : moteur commun, famille funk brésilien, `mandelao-2-…`, 125 à 140 BPM (130 par défaut) ; version 2 : cinq modèles mesurés (« Bibi Fogosa », « Baile de Favela », DJ Miltim) ; écoute de l'utilisateur | arrangement ; sons | `docs/rythmes/FUNK-BRESILIEN.md` |
| brega funk | **finie** le 2027-01-02 : version avec une forme `bregafunk-4-…` validée à l'écoute (`docs/rythmes/FORME.md`) ; avant, version 3 validée le 2027-01-02, toujours rejouable : recette `bregafunk-3-…` validée à l'écoute (`docs/rythmes/RECETTES.md`) ; avant : moteur commun, famille funk brésilien, `bregafunk-2-…`, 160 à 188 BPM (170 par défaut) ; version 2 : neuf modèles mesurés (« Envolvimento », « Tome na Pepeka », tuto MaxPlay) ; écoute de l'utilisateur | arrangement ; sons | `docs/rythmes/FUNK-BRESILIEN.md` |
| EDM, big room | **BÊTA** (**PAS FINIE**) : moteur commun, famille edm, `bigroom-1-…`, 126 à 132 BPM (128 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/EDM.md` |
| eurodance | **BÊTA** (**PAS FINIE**) : moteur commun, famille edm, `eurodance-1-…`, 132 à 145 BPM (138 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/EDM.md` |
| trance | **BÊTA** (**PAS FINIE**) : moteur commun, famille edm, `trance-1-…`, 134 à 142 BPM (138 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/EDM.md` |
| hardstyle | **BÊTA** (**PAS FINIE**) : moteur commun, famille edm, `hardstyle-1-…`, 148 à 160 BPM (152 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/EDM.md` |
| guaracha, aleteo | **BÊTA** (**PAS FINIE**) : moteur commun, famille edm, `guaracha-1-…`, 126 à 134 BPM (130 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/EDM.md` |
| funkot | **BÊTA** (**PAS FINIE**) : moteur commun, famille edm, `funkot-1-…`, 160 à 190 BPM (175 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/EDM.md` |
| raï | **BÊTA** (**PAS FINIE**) : moteur commun, famille orient, `rai-1-…`, 95 à 118 BPM (105 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/ORIENT.md` |
| chaabi | **BÊTA** (**PAS FINIE**) : moteur commun, famille orient, `chaabi-1-…`, 100 à 125 BPM (112 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/ORIENT.md` |
| mahraganat | **BÊTA** (**PAS FINIE**) : moteur commun, famille orient, `mahraganat-1-…`, 120 à 140 BPM (128 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/ORIENT.md` |
| khaleeji, pop arabe | **BÊTA** (**PAS FINIE**) : moteur commun, famille orient, `khaleeji-1-…`, 90 à 112 BPM (100 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/ORIENT.md` |
| pop turque | **BÊTA** (**PAS FINIE**) : moteur commun, famille orient, `popturque-1-…`, 100 à 128 BPM (112 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/ORIENT.md` |
| bhangra | **BÊTA** (**PAS FINIE**) : moteur commun, famille asie, `bhangra-1-…`, 90 à 110 BPM (98 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/ASIE.md` |
| pop pendjabie | **BÊTA** (**PAS FINIE**) : moteur commun, famille asie, `punjabi-1-…`, 88 à 106 BPM (96 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/ASIE.md` |
| Bollywood dansant | **BÊTA** (**PAS FINIE**) : moteur commun, famille asie, `bollywood-1-…`, 100 à 130 BPM (115 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/ASIE.md` |
| dangdut, koplo | **BÊTA** (**PAS FINIE**) : moteur commun, famille asie, `dangdut-1-…`, 120 à 150 BPM (135 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/ASIE.md` |
| budots | **BÊTA** (**PAS FINIE**) : moteur commun, famille asie, `budots-1-…`, 100 à 120 BPM (110 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/ASIE.md` |
| cumbia | **BÊTA** (**PAS FINIE**) : moteur commun, famille divers, `cumbia-1-…`, 90 à 110 BPM (98 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/DIVERS.md` |
| cumbia villera, sonidera | **BÊTA** (**PAS FINIE**) : moteur commun, famille divers, `villera-1-…`, 85 à 108 BPM (96 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/DIVERS.md` |
| singeli | **BÊTA** (**PAS FINIE**) : moteur commun, famille divers, `singeli-1-…`, 160 à 200 BPM (180 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/DIVERS.md` |
| pop | **BÊTA** (**PAS FINIE**) : moteur commun, famille divers, `pop-1-…`, 96 à 128 BPM (112 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/DIVERS.md` |
| K-pop dansante | **BÊTA** (**PAS FINIE**) : moteur commun, famille divers, `kpop-1-…`, 100 à 135 BPM (120 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/DIVERS.md` |
| Miami bass | **BÊTA** (**PAS FINIE**) : moteur commun, famille divers, `miamibass-1-…`, 125 à 140 BPM (132 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/DIVERS.md` |
| breakbeat, big beat | **BÊTA** (**PAS FINIE**) : moteur commun, famille breaks, `breakbeat-1-…`, 125 à 140 BPM (132 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/BREAKS.md` |
| breakcore | **BÊTA** (**PAS FINIE**) : moteur commun, famille breaks, `breakcore-1-…`, 160 à 200 BPM (180 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/BREAKS.md` |
| speed garage, bassline | **BÊTA** (**PAS FINIE**) : moteur commun, famille breaks, `speedgarage-1-…`, 130 à 142 BPM (136 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/BREAKS.md` |
| Philly club | **BÊTA** (**PAS FINIE**) : moteur commun, famille breaks, `phillyclub-1-…`, 128 à 140 BPM (134 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/BREAKS.md` |
| crunk | **finie** le 2027-01-02, validée à l'écoute : moteur commun, famille rap, recette écrite `crunk-4-…`, 70 à 110 BPM (102 par défaut) ; huit instrumentales officielles mesurées ; ma note 88 | arrangement ; sons | `docs/rythmes/RAP-SUD.md` |
| West Coast hyphy (Bay Area) | **finie** le 2027-01-02 : version avec une forme `hyphy-4-…` validée à l'écoute (`docs/rythmes/FORME.md`) ; avant, version 3 validée le 2027-01-02, toujours rejouable : recette `hyphy-3-…` validée à l'écoute (`docs/rythmes/RECETTES.md`) ; avant : moteur commun, famille rap 2000, `hyphy-2-…`, 95 à 108 BPM (101 par défaut) ; version 2 : six modèles, un par morceau (The Federation, E-40, Keak da Sneak, The Pack, Mistah F.A.B.), grille lue dans le son | arrangement ; sons | `docs/rythmes/RAP-2000.md` |
| Detroit, Flint | **BÊTA** (**PAS FINIE**) : moteur commun, famille rap, `detroit-1-…`, 140 à 165 BPM (150 par défaut) ; écoute de l'utilisateur ; deux MIDI « Flint Type » en local, trop peu pour une mesure | arrangement ; sons | `docs/rythmes/RAP-SUD.md` |
| lo-fi | **finie** le 2027-01-02, validée à l'écoute : moteur commun, famille rap, recette écrite `lofi-4-…`, 66 à 92 BPM (80 par défaut) ; sept morceaux mesurés et un tuto lu ; ma note 88 | arrangement ; sons | `docs/rythmes/RAP-SUD.md` |
| R&B des années 2000 | **BÊTA** (**PAS FINIE**) : moteur commun, famille rap, `rnb-1-…`, 80 à 104 BPM (92 par défaut) ; écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés | arrangement ; sons | `docs/rythmes/RAP-SUD.md` |
| salsa, son | **BÊTA** (**PAS FINIE**) : moteur commun, famille latin, `salsa-1-…`, 85 à 110 BPM (95 par défaut) ; écoute de l'utilisateur ; musique de groupe imitée par une batterie ; guides croisés | arrangement ; sons | `docs/rythmes/LATIN.md` |
| bachata | **BÊTA** (**PAS FINIE**) : moteur commun, famille latin, `bachata-1-…`, 120 à 140 BPM (130 par défaut) ; écoute de l'utilisateur ; musique de groupe imitée par une batterie ; guides croisés | arrangement ; sons | `docs/rythmes/LATIN.md` |
| merengue | **BÊTA** (**PAS FINIE**) : moteur commun, famille latin, `merengue-1-…`, 120 à 160 BPM (140 par défaut) ; écoute de l'utilisateur ; musique de groupe imitée par une batterie ; guides croisés | arrangement ; sons | `docs/rythmes/LATIN.md` |
| corridos tumbados | **BÊTA** (**PAS FINIE**) : moteur commun, famille latin, `corridos-1-…`, 90 à 120 BPM (105 par défaut) ; écoute de l'utilisateur ; musique de groupe imitée par une batterie ; guides croisés | arrangement ; sons | `docs/rythmes/LATIN.md` |
| samba, pagode | **BÊTA** (**PAS FINIE**) : moteur commun, famille groupe, `samba-1-…`, 90 à 110 BPM (100 par défaut) ; écoute de l'utilisateur ; musique de groupe imitée par une batterie ; guides croisés | arrangement ; sons | `docs/rythmes/GROUPE.md` |
| forró, piseiro | **BÊTA** (**PAS FINIE**) : moteur commun, famille groupe, `forro-1-…`, 110 à 160 BPM (130 par défaut) ; écoute de l'utilisateur ; musique de groupe imitée par une batterie ; guides croisés | arrangement ; sons | `docs/rythmes/GROUPE.md` |
| sertanejo | **BÊTA** (**PAS FINIE**) : moteur commun, famille groupe, `sertanejo-1-…`, 85 à 115 BPM (98 par défaut) ; écoute de l'utilisateur ; musique de groupe imitée par une batterie ; guides croisés | arrangement ; sons | `docs/rythmes/GROUPE.md` |
| mbalax | **BÊTA** (**PAS FINIE**) : moteur commun, famille groupe, `mbalax-1-…`, 110 à 135 BPM (120 par défaut) ; écoute de l'utilisateur ; musique de groupe imitée par une batterie ; guides croisés | arrangement ; sons | `docs/rythmes/GROUPE.md` |
| gwoka, bèlè | **BÊTA** (**PAS FINIE**) : moteur commun, famille groupe, `gwoka-1-…`, 100 à 130 BPM (115 par défaut) ; écoute de l'utilisateur ; musique de groupe imitée par une batterie ; guides croisés | arrangement ; sons | `docs/rythmes/GROUPE.md` |

Les sous-genres sont des styles à part, rangés dans une famille (`tresi_style::Family`), pas un manque de ceux-ci.
La drill validée est la **UK drill** : elle a été mesurée sur un kit de UK drill. Son code de rythme garde le préfixe
`drill-` pour que les codes déjà donnés restent valides. Les autres : drill de Chicago, de New York,
française, trap mélodique, plugg, trap de Detroit, reggaeton, lo-fi… Ils ne sont pas commencés en rythmique (liste
tenue dans `docs/RYTHMIQUE-FEUILLE-DE-ROUTE.md` du projet web). Le portage de la rage reprend la version 1 telle quelle : la parité
prouve la traduction, pas que le genre est fini.

## 5. Plateformes

Ce dépôt vise les applications natives : Windows, Linux, macOS, Android, iOS. Pas de web : l'application web de Tresi
reste en JavaScript dans son propre projet.

- **Ordinateurs** : le futur DAW est une application Rust qui utilise directement les crates du moteur, sans liaison.
- **Android et iOS** : une liaison vers Kotlin et Swift (par exemple UniFFI), dans un petit crate à part (`tresi-ffi`),
  créé le jour où l'application mobile commence.
- Une liaison navigateur (`tresi-wasm`) a existé au début ; elle a été retirée le 2026-12-23 (elle reste dans
  l'historique git).

## 6. Tests

1. **Unitaires**, dans chaque module (`#[cfg(test)]`) : `fmix32` et `mix_seed` sur des valeurs connues, `js_round`
   sur les égalités (`2.5`, `-2.5`, `0.49999999999999994`), `varlen` sur les bornes, `pick` sur une table connue.
2. **Parité avec le JavaScript.** `tools/rust-golden/dump-rhythm.mjs` importe `src/rhythm/*.js` (lecture seule) et écrit,
   pour chaque code, une ligne JSON : le code, `JSON.stringify` de la boucle, le MIDI complet en hexadécimal, le MIDI
   de chaque piste seule, le nom de fichier. Le test `golden.rs` régénère tout en Rust et compare chaîne à chaîne ;
   au premier écart, il affiche la piste, la note et l'octet qui diffèrent.
3. **Les codes testés** (liste déterministe, `codes.mjs`) : les 9 moteurs (drill 1 et 2, boom bap 1 et 2, trap 1 à 4,
   rage 1), 250 codes chacun, soit **2 250 codes** ; graines 0, 1, 2^32 − 1, 2^32, 2^53 − 1 et des graines tirées ;
   énergies 0, 1, 50, 99, 100 et tirées ; les 12 tonalités ; tempos minimum, maximum et par défaut. Plus une
   centaine de **codes refusés** (version inconnue, graine trop grande, tempo hors plage, espaces, chiffres non ASCII)
   que les deux moteurs doivent refuser tous les deux.
4. **Références dans git.** Le fichier de références est versionné (estimation : quelques Mo pour 2 250 codes ; si
   c'est trop lourd, on garde dans git une empreinte SHA-256 par code et le détail se régénère avec Node). `cargo test`
   n'a donc pas besoin de Node ; Node ne sert qu'à régénérer les références, ce qui n'arrive plus puisque le JS est gelé.
5. **Qualité.** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` (groupes `all` et `pedantic`, avec
   quelques exceptions justifiées dans `Cargo.toml`, par exemple les conversions `f64` vers entier voulues),
   `cargo test`. Lints communs : `unsafe_code = "forbid"`, `missing_docs` sur les API publiques, `disallowed_methods`
   pour `f64::round`.

## 7. Étapes et critère de fin

1. Valider ce plan.
2. Installer Rust (voir section 8), créer le workspace et `tresi-core` avec ses tests unitaires.
3. Script de références Node, puis les styles un par un, chacun fini quand sa parité passe : drill, boom bap, rage,
   trap (4 versions).
4. Export MIDI et noms de fichiers, parité des fichiers entiers et des pistes seules.

**Fini quand** : la parité passe sur les 4 styles et toutes leurs versions, `cargo test` et `cargo clippy` sont propres,
commits locaux seulement. Le moteur JavaScript n'est pas modifié (un test vérifie que `src/rhythm/` est identique au
commit du gel).

## 8. Installation de Rust sur cette machine

Rust n'est pas installé, et les outils de compilation de Visual Studio non plus. Deux chemins :

- **Proposé : `rustup` avec la chaîne `x86_64-pc-windows-gnu`**, qui apporte son propre éditeur de liens ; aucun
  autre logiciel à installer (environ 1 Go). Commande : `winget install Rustlang.Rustup`, puis
  `rustup-init -y --default-host x86_64-pc-windows-gnu`.
- Autre choix : la chaîne `msvc`, la plus courante sous Windows, mais qui demande Visual Studio Build Tools
  (plusieurs Go).

Le code ne dépend pas de ce choix : la CI pourra utiliser une autre chaîne.

## 9. Ensuite : la mélodie

La mélodie ne suit pas la méthode du rythme : pas de parité octet par octet, mais une architecture neuve qui reprend le
savoir du moteur 47 (fiches de style, règles, mesures). Le moteur produit une session (groove commun, harmonie,
batterie, basse partagée, couches avec un rôle). Tout est décrit dans `docs/MELODIE-DECISION.md`, validé par
l'utilisateur le 2026-12-23.

## 10. Plus tard : le DAW complet

Tout ce que le DAW doit savoir faire (théorie, production, sound design, mixage, mastering ; 45 éléments, le recording
excepté) est listé dans `docs/FEATURES.md`. À ne pas oublier : on y passe après les batteries. Le brief de l'interface,
à donner à une IA de design, est dans `docs/PROMPT-DESIGN.md`.
