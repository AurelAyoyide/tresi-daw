# Moteur Tresi en Rust : plan d'architecture

Statut : **plan validé par l'utilisateur le 2026-12-23 ; rythme porté** (voir « État du portage » ci-dessous).

## État du portage (2026-12-23)

- **Indépendance.** Le Rust ne lit aucun fichier JavaScript et n'en parle pas : il ne connaît que ses sorties de
  référence (`fixtures/golden-rhythm.jsonl`), de simples données. Depuis le 2026-12-23, il vit dans son propre dépôt
  (`tresi-daw`). Le seul pont est `tools/rust-golden/` dans le projet web Tresi (`melodymind`) : il écrit ces données
  ici, refuse d'écrire si le JavaScript a changé depuis le gel (sauf `--refreeze`, décision humaine), et le `npm test`
  du projet web vérifie le gel à chaque passage.
- **Propreté, vérifiée par des tests.** Le crate `tresi-guard` refuse une copie ou une fonction inutilisée de plus, une fonction de plus de 40 lignes
  et un fichier de plus de 250 lignes, dans tout le workspace (les tailles valent aussi pour les tests).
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
    tresi-guard/          tailles, copies et fonctions inutilisées, vérifiées par cargo test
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
(lecture des références), `syn`, `quote` et `proc-macro2` dans `tresi-guard` seulement ; `eframe` (fenêtre), `cpal` (son),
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
  maturity.rs         le badge « bêta » et le document de chaque genre en attente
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

`Style::maturity()` le rend (une application peut afficher « pas fini »). Un genre ne passe à `Finished` que sur une validation de
l'utilisateur à l'écoute, notée avec sa date dans `STYLES-VALIDES.txt`. L'état de chaque genre est dans `ETAT-DES-GENRES.md`, une page
écrite par le programme (`cargo run -p tresi-ecoute -- etat`) ; un test la refuse quand elle n'est plus à jour.

Les sous-genres sont des styles à part, rangés dans une famille (`tresi_style::Family`), pas un manque de ceux-ci.
La drill validée est la **UK drill** : elle a été mesurée sur un kit de UK drill. Son code de rythme garde le préfixe
`drill-` pour que les codes déjà donnés restent valides. Le portage de la rage reprend la version 1 telle quelle : la parité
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
