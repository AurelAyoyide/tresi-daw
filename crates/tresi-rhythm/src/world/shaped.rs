//! Les versions qui ont une forme (`form.rs`) et les pistes qui peuvent y changer.

use crate::note::TrackKey::{self, Conga, Cowbell, Hat, Kick, OpenHat, Perc, Rim, Shaker, Snare, Tom};
use crate::world::meta::Meta;

/// Les versions qui ont une forme : (style, version, pistes dont l'ingrédient peut changer de façon en B et en C).
/// Le reste est le squelette, qui fait reconnaître le style.
pub const SHAPED: &[(&str, u32, &[TrackKey])] = &[
    ("kompa", 3, &[Hat, Cowbell, Conga, Tom]),
    ("crunk", 3, &[Kick, Snare, Hat, Perc]),
    ("lofi", 3, &[Kick, Hat, OpenHat, Shaker]),
    ("threestep", 3, &[Rim, Conga, Hat, Shaker]),
    ("house", 3, &[Snare, Hat, Shaker]),
    ("afrohouse", 3, &[Conga, Rim, Hat, Tom]),
    ("techhouse", 3, &[Rim, Hat, Shaker]),
    ("gqom", 3, &[Snare, Shaker, Perc, Tom]),
    ("ukgarage", 3, &[Kick, Hat, Rim, Shaker]),
    ("dnb", 3, &[Kick, Snare, Hat, OpenHat]),
    ("memphis", 4, &[Kick, Hat, OpenHat, Cowbell]),
    ("pluggnb", 4, &[Kick, Snare, Hat, Perc]),
    ("swag", 5, &[Hat, Shaker, Perc, Cowbell]),
    ("driftphonk", 5, &[Snare, Hat, Perc, Cowbell]),
    ("dancehallmcgregor", 2, &[Kick, Snare, Hat]),
    ("coupedecale", 2, &[Snare, Conga, Perc, Shaker]),
];

/// Les pistes mobiles d'une version qui a une forme.
#[must_use]
pub fn of(meta: &Meta, version: u32) -> Option<&'static [TrackKey]> {
    let version = version.clamp(1, meta.version());
    SHAPED
        .iter()
        .find(|(id, v, _)| *id == meta.id && *v == version)
        .map(|(_, _, moving)| *moving)
}
