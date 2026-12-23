# Tresi DAW

Le moteur musical de Tresi, en Rust : des boucles et des fichiers MIDI reproductibles à partir d'un simple code, et
à terme la base d'une station de travail audio (DAW).

Un code de rythme comme `trap-4-118743-140-50-0` (style, version, graine, tempo, énergie, tonalité) donne toujours la
même boucle de 8 mesures et le même fichier MIDI, octet par octet.

## État

| Partie | État |
| --- | --- |
| Rythme : drill, boom bap, trap | fini (boucles validées à l'écoute) |
| Rythme : rage | pas fini, voir `docs/rythmes/RAGE.md` |
| Mélodie | pas encore portée |
| Liaison navigateur (WASM) | compile, pas encore utilisée par une page |

## Crates

- `tresi-core` : hasard reproductible des graines, arrondi, conversions vérifiées, temps, écriture MIDI. Aucune
  dépendance.
- `tresi-rhythm` : les styles de rythme, leurs codes, l'export MIDI.
- `tresi-wasm` : la liaison navigateur (`wasm-bindgen`), mince.
- `tresi-guard` : les règles de taille du code, vérifiées par `cargo test` (jamais embarqué).

## Commandes

```
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --all --check
cargo build -p tresi-wasm --target wasm32-unknown-unknown --release
```

Rust 1.100.1 est épinglé dans `rust-toolchain.toml`.

## Règles du code

- Une fonction fait au plus 40 lignes, un fichier au plus 250 : `tresi-guard` fait échouer les tests sinon.
- Clippy en mode strict (`pedantic`), avertissements bloquants, aucun `unsafe`.
- Aucune conversion `as` entre nombres hors de `tresi_core::convert`.
- Erreurs typées, messages en français.
- Les sorties de référence (`fixtures/golden-rhythm.jsonl`, 2 318 codes) doivent rester identiques : une boucle qui
  change est un bogue, ou une nouvelle version du moteur.

## Sorties de référence

Elles viennent de l'ancien moteur JavaScript, gelé, du projet web Tresi. Ce dépôt ne lit que les données ; le script
qui les produit vit dans le projet web (`tools/rust-golden/dump-rhythm.mjs`). Voir `docs/ARCHITECTURE.md`.
