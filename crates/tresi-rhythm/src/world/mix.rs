//! Les recettes tirées des modèles : pour ces versions, chaque rôle de la batterie (le socle, la charleston, le kick,
//! chaque petit son) vient d'un des modèles de la version d'avant, tiré à part. Les ingrédients restent ceux des
//! sources du style ; ce sont leurs combinaisons qui changent d'une boucle à l'autre.

use tresi_core::rng::Rng;

use crate::note::TrackKey;
use crate::settings::Settings;
use crate::styles::common::{index, stream};
use crate::world::meta::Meta;
use crate::world::model;
use crate::world::spec::{Part, Spec};

/// Les versions mélangées : (style, version). Leurs ingrédients sont les modèles de la version d'avant.
pub const MIXED: &[(&str, u32)] = &[
    ("jerk", 3),
    ("pluggnb", 3),
    ("phonk", 3),
    ("memphis", 3),
    ("brphonk", 4),
    ("neptunes", 5),
    ("swag", 4),
    ("westcoast", 3),
    ("ratchet", 3),
    ("newwest", 3),
    ("rnbwest", 2),
    ("jerseyclub", 4),
    ("jerseydrill", 4),
    ("funkcarioca", 3),
    ("funkcent", 3),
    ("mandelao", 3),
    ("bregafunk", 3),
    ("hyphy", 3),
    ("driftphonk", 3),
];

/// Les pistes qui viennent de la même source : elles se répondent (clap et caisse claire) ou s'étouffent (les deux
/// charlestons).
const TOGETHER: [&[TrackKey]; 2] = [&[TrackKey::Clap, TrackKey::Snare], &[TrackKey::Hat, TrackKey::OpenHat]];

/// Les modèles dont une version mélangée tire ses ingrédients ; vide pour les autres versions.
#[must_use]
pub fn sources(meta: &Meta, version: u32) -> &'static [&'static Spec] {
    let version = version.clamp(1, meta.version());
    if MIXED.iter().any(|&(id, v)| id == meta.id && v == version) {
        model::of(meta, version - 1)
    } else {
        &[]
    }
}

/// Le rôle d'une piste : la première piste de son groupe, ou elle-même.
fn role(key: TrackKey) -> TrackKey {
    TOGETHER
        .iter()
        .find(|group| group.contains(&key))
        .and_then(|group| group.first().copied())
        .unwrap_or(key)
}

/// Combien de tirages on tente avant de garder une combinaison sans rien de variable.
const TRIES: u32 = 16;

/// Un tirage : la source de chaque piste, et celle du kick (la première source sans piste de kick).
fn draw(rng: &mut Rng, models: &[&Spec], tracks: &[Part]) -> (Vec<usize>, usize) {
    let mut drawn: Vec<(TrackKey, usize)> = Vec::new();
    let from = tracks
        .iter()
        .map(|part| {
            let role = role(part.key);
            if let Some(&(_, from)) = drawn.iter().find(|(r, _)| *r == role) {
                return from;
            }
            let from = index(rng, models.len());
            drawn.push((role, from));
            from
        })
        .collect();
    let kick = drawn
        .iter()
        .find(|(r, _)| *r == TrackKey::Kick)
        .map_or(0, |&(_, from)| from);
    (from, kick)
}

/// Vrai si une piste toujours présente a un coup facultatif : sans cela les quatre cellules de deux mesures seraient
/// identiques.
fn can_vary(parts: &[Part]) -> bool {
    parts
        .iter()
        .any(|p| p.presence >= 100 && p.steps.iter().any(|w| (1..99).contains(w)))
}

/// Les pistes d'une boucle et la fiche dont viennent sa basse, son swing et ses notes : celle du kick, pour que la
/// 808 garde le grave qu'elle accompagnait. Le micro-placement de chaque piste (`push`) vient de la même fiche : un
/// retard pensé pour une fiche qui swingue sortirait de la grille d'une fiche droite. `None` sans modèles.
#[must_use]
pub fn mix(models: &'static [&'static Spec], settings: &Settings) -> Option<(Vec<Part>, &'static Spec)> {
    let first = models.first()?;
    let mut rng = stream(settings, 0x57e1);
    let mut best = None;
    for _ in 0..TRIES {
        let (from, kick) = draw(&mut rng, models, first.parts);
        let source: &'static Spec = models.get(kick)?;
        let parts: Vec<Part> = from
            .iter()
            .enumerate()
            .map(|(i, &m)| {
                let mut part = *models.get(m)?.parts.get(i)?;
                part.push = source.parts.get(i)?.push;
                Some(part)
            })
            .collect::<Option<_>>()?;
        let varies = can_vary(&parts);
        best = Some((parts, source));
        if varies {
            break;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::{MIXED, role, sources};
    use crate::note::TrackKey;
    use crate::world::World;

    #[test]
    fn every_mixed_version_is_the_newest_and_has_sources() {
        for &(id, version) in MIXED {
            let world = (0..World::COUNT).map(World::nth).find(|w| w.meta().id == id);
            let meta = world.expect("style des mélanges dans la table").meta();
            assert_eq!(version, meta.version(), "{id}");
            let models = sources(meta, version);
            assert!(models.len() >= 2, "{id} : il faut au moins deux sources");
            let spec = meta.spec(version);
            assert!(models.iter().all(|m| m.tracks == spec.tracks), "{id} : mêmes pistes");
            assert!(sources(meta, 1).is_empty() || version == 2, "{id}");
        }
    }

    #[test]
    fn clap_and_snare_come_from_the_same_source() {
        assert_eq!(role(TrackKey::Snare), TrackKey::Clap);
        assert_eq!(role(TrackKey::OpenHat), TrackKey::Hat);
        assert_eq!(role(TrackKey::Kick), TrackKey::Kick);
    }
}
