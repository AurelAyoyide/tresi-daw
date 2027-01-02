//! Les versions qui ont une forme (`form.rs`) et les pistes qui peuvent y changer.

use crate::note::TrackKey::{self, Clap, Conga, Cowbell, Hat, Kick, OpenHat, Perc, Rim, Shaker, Snare, Tom};
use crate::world::meta::Meta;

/// Les versions qui ont une forme : (style, version, pistes dont l'ingrédient peut changer de façon en B et en C).
/// Le reste est le squelette, qui fait reconnaître le style, ou un son rare : une piste mobile entre presque toujours en B
/// ou en C, donc un son qui doit rester rare n'est pas mobile (sa part des boucles est alors celle de ses poids).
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
    ("kompa", 4, &[Hat, Cowbell, Conga, Tom]),
    ("crunk", 4, &[Kick, Snare, Hat, Perc]),
    ("lofi", 4, &[Kick, Hat, Shaker]),
    ("house", 4, &[Snare, Hat, Shaker, Conga]),
    ("techhouse", 4, &[Rim, Hat, Shaker, Conga]),
    ("gqom", 4, &[Snare, Shaker, Perc, Tom]),
    ("ukgarage", 4, &[Kick, Hat, Rim, Shaker]),
    ("dnb", 4, &[Kick, Snare, Hat, OpenHat]),
    ("dancehallmcgregor", 3, &[Kick, Snare, Hat]),
    ("phonk", 4, &[Kick, Hat]),
    ("brphonk", 5, &[Kick, Cowbell]),
    ("funkcent", 4, &[Kick, Clap, Snare]),
    ("mandelao", 4, &[Kick, Clap, Perc]),
    ("bregafunk", 4, &[Kick, Snare, Clap]),
    ("jerk", 4, &[Kick, Clap, Snare]),
    ("hyphy", 4, &[Kick, Perc]),
    ("gfunk", 3, &[Kick, Hat, OpenHat]),
    ("neptunes", 6, &[Kick, Rim, Perc, Shaker]),
    ("swag", 6, &[Hat, Shaker, Perc]),
    ("driftphonk", 6, &[Hat, Perc, Cowbell]),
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
