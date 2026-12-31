//! Le phonk brésilien, version 3 : les neuf morceaux de la version 2 (`phonk2`), plus la démo de batterie seule
//! la plus nette trouvée (125,00 BPM, netteté 5). Voir `docs/rythmes/PHONK-BRESILIEN.md`.

use crate::note::TrackKey::{Clap, Perc};
use crate::world::data::brasil2::{kick, light, off, same};
use crate::world::data::grid::{at, plus};
use crate::world::data::phonk2::{
    ALQUIMIA, BAILAO, BOUNCE, COMA, LOUCA, LUA, MYSTERIOUS, TOMADA, XONADA, bell, montagem,
};
use crate::world::spec::{Spec, two};

/// « [FREE] Brazil Phonk Drum Kit » (démo du kit, batterie seule ; `W3R2ZCZjW1E`, 263 k, 125,00 BPM, très net) :
/// grave 0, 5, 7 avec 2 et 8 plus doux, puis 5 et 6 ; clap 2 et 12 ; la cloche 2, 9, 12, des coups 0, 6, 14.
const KIT: Spec = montagem(&[
    kick(two(
        plus(at(&[0, 5, 7], 100), &[2, 8], 60),
        plus(at(&[5], 100), &[0, 6], 60),
    )),
    light(Clap, same(at(&[2, 12], 80)), 90),
    bell(two(
        plus(at(&[2, 9, 12], 100), &[0, 6, 14], 70),
        plus(at(&[2, 9, 12], 100), &[0, 5, 6, 14], 60),
    )),
    off(Perc),
]);

/// Les modèles du phonk brésilien, version 3 ; le premier est la fiche de la version.
pub const BR_MODELS_3: &[&Spec] = &[
    &XONADA,
    &TOMADA,
    &BAILAO,
    &MYSTERIOUS,
    &COMA,
    &LOUCA,
    &BOUNCE,
    &ALQUIMIA,
    &LUA,
    &KIT,
];

#[cfg(test)]
mod tests {
    use super::{BR_MODELS_3, KIT, XONADA};

    #[test]
    fn the_kit_keeps_the_tracks_of_the_version() {
        assert_eq!(KIT.tracks, XONADA.tracks);
        assert_eq!(BR_MODELS_3.len(), 10);
    }
}
