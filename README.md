# Tresi DAW

[![vérification](https://github.com/AurelAyoyide/tresi-daw/actions/workflows/verification.yml/badge.svg)](https://github.com/AurelAyoyide/tresi-daw/actions/workflows/verification.yml)

Le moteur musical de Tresi, en Rust : des boucles et des fichiers MIDI reproductibles à partir d'un simple code, et
à terme la base d'une station de travail audio (DAW), native sur ordinateur et sur mobile.

Un code de rythme comme `trap-4-118743-140-50-0` (style, version, graine, tempo, énergie, tonalité) donne toujours la
même boucle de 8 mesures et le même fichier MIDI, octet par octet.

## État

| Partie | État |
| --- | --- |
| Rythme : UK drill, boom bap, trap, rage, hood trap, super trap | fini (boucles validées à l'écoute ; la rage le 2026-12-24 puis sa version 2 le 2026-12-26, la drill 4 le 2026-12-26, le hood trap le 2026-12-26) |
| Rythme : trap 9 (moteur unique : kick et 808 écrits ensemble, boucle qui répond et finit sa phrase) | fini : validée à l'écoute le 2027-01-02, version par défaut, voir `docs/rythmes/MOTEUR-UNIQUE.md` |
| Rythme : Memphis 5 (moteur unique) | fini : validée à l'écoute le 2027-01-02, version par défaut, voir `docs/rythmes/MEMPHIS.md` |
| Rythme : trap 7 (808 mesurée sur des MIDI de 808, jamais deux snares au même instant, l'ouverte rare, la perc en ornement de fin de phrase) | fini : validée à l'écoute le 2026-12-26 (« c'est carré »), voir `docs/rythmes/TRAP.md` |
| Rythme : le catalogue (126 autres styles du monde, du reggaeton au gwoka) | l'état de chaque genre est dans [`docs/ETAT-DES-GENRES.md`](docs/ETAT-DES-GENRES.md) : un moteur commun (`crates/tresi-rhythm/src/world/`) compose chaque boucle (sauf la Memphis 5), d'après une recette ou une fiche de poids ; les bêtas viennent surtout de guides écrits et restent à mesurer ; la liste dans `docs/rythmes/CATALOGUE.md`, les recettes dans `docs/rythmes/RECETTES.md` |
| Mélodie | étapes 2 à 9 sur 10 écrites (théorie, session et groove, fiches de style, harmonie, basse partagée, mélodie principale, couches, tri de candidats et jeu de l'instrument)  ; étape 10 commencée par la rage (fiche écrite, pas écoutée) ; écoutée deux fois (« bien mais basique », puis « mid, lambda »), pas encore validée ; elle entend la batterie, ou la batterie est choisie pour elle (les deux sens, pas fini, 2026-12-25) ; moins de notes répétées et une trap plus dense, mesurées sur de vraies mélodies (pas fini, 2026-12-26) ; architecture validée dans `docs/MELODIE-DECISION.md` |
| Arrangement, sons, mixage, interface | pas commencé : le moteur écrit des boucles de 8 mesures en MIDI ; la liste des 45 fonctions du DAW dans `docs/FEATURES.md` |
| Plateformes | moteur natif portable (Windows, Linux, macOS, Android, iOS) ; pas de web |

## Crates

- `tresi-core` : hasard reproductible des graines, arrondi, conversions vérifiées, temps, écriture MIDI. Aucune
  dépendance.
- `tresi-rhythm` : les styles de rythme, leurs codes, l'export MIDI.
- `tresi-harmony` : l'harmonie d'une session : tonalité, suite d'accords tirée dans la fiche (l'ambiance penche vers
  le sombre ou le lumineux), accords placés sur la boucle, gamme de la mélodie ; des accords écrits sont joués tels quels.
- `tresi-melody` : les compositeurs de rôle : la basse partagée (la 808 garde le rythme, la force et les glissés de la
  rythmique, et prend ses notes dans l'accord qui sonne) et la mélodie principale, écrite en phrases (accroche,
  réponse, retour, conclusion) au ressenti mesuré du style, puis les couches : accords du style, contre-mélodie dans
  les silences, nappe, arpège, doublure, qui jouent selon la fiche et l'Énergie.
- `tresi-checks` : les mesures musicales, sans hasard : le ressenti d'une mélodie et sa note sur six dimensions
  (ressenti, mouvement, variété, arc, ambitus, rythme), pour les tests et le tri de candidats.
- `tresi-ecoute` : écrit des boucles complètes en MIDI pour juger la mélodie à l'écoute :
  `cargo run --release -p tresi-ecoute -- ecoute 6` (dossier `ecoute/`, ignoré par git) : un dossier par boucle,
  avec `complet.mid` et un fichier par instrument à glisser sur un canal d'échantillon (FL Studio…). Les boucles
  d'avant sont effacées d'abord : il ne reste que les nouvelles (les autres fichiers, comme `AVIS.md`, restent).
- `tresi-lecteur` : la fenêtre d'écoute, `cargo run -p tresi-lecteur`. Elle liste les boucles de `ecoute/`
  (celles qui ont un `complet.mid`) et les joue en boucle : batterie et 808 avec de vrais sons du dossier `Packs` de
  FL Studio (ou du dossier donné dans `TRESI_PACKS`) : `Aurel kits` (KICKS, SNARES, CLAPS, HI HATS, OPEN HATS, PERCS,
  808s), et le kit boom bap de Clark Audio pour le boom bap. Les sons sont choisis d'office, toujours les mêmes pour
  une même boucle ; la 808 est accordée sur sa note mesurée (les 117 808 de `Aurel kits` sont en do) et glisse comme
  avec le Porta de FL quand deux notes se chevauchent. Mélodie et couches jouent sur les instruments de FL Studio
  (`Packs/Instruments` : pianos, cordes, cuivres, bois, guitares, basses ; le piano `Grand` d'office), chaque note sur
  l'échantillon le plus proche, accordé à sa hauteur mesurée ; les flèches passent d'un instrument à l'autre, puis au
  petit synthé intégré. Ces WAV sont compressés en Ogg Vorbis, que le lecteur décode. Chaque piste a son volume, muet, solo et ses flèches pour changer de son ; barre d'espace pour
  lancer ou arrêter. « C'est bon » ou « Pas bon », avec une note, écrit l'avis et les sons entendus dans
  `ecoute/AVIS.md`.
- `tresi-session` : le modèle commun d'une session (groove, harmonie, couches et rôles) ; la batterie lit déjà son
  groove.
- `tresi-style` : les fiches de style (UK drill, boom bap, trap, hood trap, rage, super trap), rangées en familles (drill, boom bap,
  trap) : groove, gammes, suites d'accords, disposition des
  accords, ressenti de la mélodie, rôles des couches ; chaque valeur dit si elle est mesurée ou une convention.
- `tresi-theory` : la théorie musicale (52 gammes, 139 qualités d'accord, conduite des voix), sans hasard.
- `tresi-guard` : les tailles, les copies et les fonctions inutilisées, vérifiées par `cargo test` (jamais embarqué).

## Commandes

```
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --all --check
cargo bench -p tresi-melody
cargo llvm-cov --workspace
```

Rust 1.100.1 est épinglé dans `rust-toolchain.toml`. La vérification (`.github/workflows/verification.yml`, sur
Windows) tourne sur chaque demande de fusion et chaque envoi sur `main` : les trois premières commandes, la
couverture des tests (refusée sous le seuil `COUVERTURE_MIN`) et les tests de vitesse, dont les temps vont dans son
résumé.

## Comment un changement entre

- `main` est protégée : rien n'y entre sans une demande de fusion dont la vérification est verte, ni envoi forcé ni
  suppression.
- Chaque version publiée a son étiquette `vX.Y.Z`, sa page de publication sur GitHub et sa section dans
  `CHANGELOG.md` ; un test vérifie que la version de `Cargo.toml` y figure.

## Règles du code

Les règles de travail, les décisions prises et l'ordre de la migration sont dans [`docs/REGLES.md`](docs/REGLES.md) : à lire
avant tout changement.

- Une fonction fait au plus 40 lignes, un fichier au plus 250 : `tresi-guard` fait échouer les tests sinon.
- Clippy en mode strict (`pedantic`), avertissements bloquants, aucun `unsafe`.
- Aucune conversion `as` entre nombres hors de `tresi_core::convert`.
- Erreurs typées, messages en français.
- Les entrées tirées au hasard (`tests/random_*.rs`, avec `proptest`) : n'importe quel code de rythme est lu sans
  planter, n'importe quelle demande donne une session complète, dans la boucle, toujours la même.
- Les sorties de référence (`fixtures/golden-rhythm.jsonl`, 2 318 codes) doivent rester identiques : une boucle qui
  change est un bogue, ou une nouvelle version du moteur.

## Sorties de référence

Elles viennent de l'ancien moteur JavaScript, gelé, du projet web Tresi. Ce dépôt ne lit que les données ; le script
qui les produit vit dans le projet web (`tools/rust-golden/dump-rhythm.mjs`). Voir `docs/ARCHITECTURE.md`.
