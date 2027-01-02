//! Le garde-fou des recettes (`docs/rythmes/RECETTES.md`) : la dernière version de `world` d'un style assemble sa
//! batterie (le moteur unique a sa propre porte, `maker/gate.rs`), elle ne recopie pas un modèle entier (jouer des mesures écrites n'existe plus). Le défaut vu le 2027-01-01 : un style qui
//! tirait un seul modèle par boucle redonnait, à peu de chose près, la même boucle que sa source.

use tresi_rhythm::Style;
use tresi_rhythm::world::{World, model};

fn worlds() -> impl Iterator<Item = World> {
    Style::ALL.into_iter().filter_map(|style| match style {
        Style::World(w) => Some(w),
        _ => None,
    })
}

#[test]
fn no_default_version_plays_one_model_whole() {
    let whole: Vec<&str> = worlds()
        .map(World::meta)
        .filter(|meta| !model::of(meta, meta.version()).is_empty())
        .map(|meta| meta.id)
        .collect();
    assert!(
        whole.is_empty(),
        "un modèle entier par boucle : ajouter la version suivante à `mix::MIXED` ou écrire une recette : {whole:?}"
    );
}
