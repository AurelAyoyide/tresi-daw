//! La West Coast trap (new west) : le son de `PayGotti` (Los Angeles, 2024-2026 : « GTA », « Watch It Burn »,
//! « Uber Eats », « My Evil Thoughts »), un sample de soul ou de chœur haché sur une batterie clairsemée, en demi-temps (80 à 98
//! BPM). À part de la West Coast d'aujourd'hui (`westcoast`, Shoreline Mafia, que l'utilisateur garde) : ici pas de
//! charleston régulière (`IIInfinite` : « in these new `PayGotti` styled beats, there isn't really high hats in
//! there, it's just usually filled with other percussions »), des percussions et des effets à sa place, un clap
//! avec réverbération, une 808 qui suit la basse du sample. Voir `docs/rythmes/RAP-2000.md`.
//!
//! Un modèle par morceau ou tuto lu :
//!
//! - le son des morceaux (repli de l'énergie sur 32 pas, 3 bandes, instrumentales) : « GTA » 80,5 BPM, « Watch It
//!   Burn » 93, « Uber Eats » 98, « My Evil Thoughts » 89 ;
//! - `IIInfinite`, « I cracked the code to making viral `PayGotti` type beats » (`qHaXJMxr6AE`, 6 k ; le seul tuto
//!   sur ce son, aucun ne passe 30 k) : 81 puis 93 BPM, boucle finale mesurée.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{self, Bass808, Clap, Hat, Kick, OpenHat, Perc, Rim};
use crate::world::data::grid::{BACKBEAT, GHOST, LOUD, MID, SOFT, at, plus};
use crate::world::data::newwest2;
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, part, two};

/// Les pistes, les mêmes pour tous les modèles : les stomps et les effets jouent sur la piste perc.
const TRACKS: &[TrackKey] = &[Kick, Clap, Perc, Rim, Hat, OpenHat, Bass808];

/// Un kick de deux mesures, rare, qui varie peu.
pub(super) const fn kick(steps: [u8; 32]) -> Part {
    Part {
        vary: 35,
        ..cell(Kick, steps, LOUD, MID)
    }
}

/// Le clap sur 2 et 4.
pub(super) const CLAP: Part = part(Clap, BACKBEAT, LOUD, MID);

/// Une piste qui ne joue pas dans ce modèle.
pub(super) const fn off(key: TrackKey) -> Part {
    Part {
        presence: 0,
        ..part(key, [0; 16], SOFT, GHOST)
    }
}

/// Une piste de deux mesures, présente dans `presence` % des boucles.
pub(super) const fn light(key: TrackKey, steps: [u8; 32], presence: u8) -> Part {
    Part {
        presence,
        vary: 50,
        ..cell(key, steps, MID, GHOST)
    }
}

/// Le roulement de charleston rare d'`IIInfinite` (« we need a high hat roll ») : un coup en fin de seconde mesure,
/// qui roule parfois.
const ROLL: Part = Part {
    presence: 35,
    fill: Fill::Rolls { most: 2, triplet: true },
    ..light(Hat, two([0; 16], at(&[14], 70)), 35)
};

/// Un modèle : ses six pistes de batterie et sa 808 longue qui glisse, droit.
pub(super) const fn model(parts: &'static [Part]) -> Spec {
    Spec {
        tracks: TRACKS,
        parts,
        bass: Bass::OnKicks { most: 8, glide: 30 },
        swing: 50,
        degrees: &[0, 0, 3, 7, 10, 5],
    }
}

/// « GTA » (80,5 BPM, mesuré sur quatre mesures) : presque vide ; kick sur le 1 sous la 808 tenue ; clap 2 et 4 ;
/// un groupe de coups 12, 13, 14 une mesure sur deux ; de petits coups sur 1 et 8 ; aucune charleston.
pub const GTA: Spec = model(&[
    kick(two(at(&[0], 100), plus(at(&[0], 100), &[10], 50))),
    CLAP,
    light(Perc, two([0; 16], at(&[12, 13, 14], 100)), 100),
    light(Rim, two(at(&[1, 8], 45), at(&[1, 8], 45)), 60),
    off(Hat),
    off(OpenHat),
]);

/// « Watch It Burn » (93 BPM, mesuré) : la première mesure presque vide (clap seul), la seconde chargée de
/// percussions (2, 3, 6, 8, 11, 14) ; la 808 entre en seconde mesure.
pub(super) const BURN: Spec = model(&[
    kick(two(at(&[0], 100), plus(at(&[2, 8], 100), &[11], 60))),
    CLAP,
    light(Perc, two([0; 16], plus(at(&[2, 6, 8, 14], 100), &[3, 11], 60)), 100),
    off(Rim),
    off(Hat),
    light(OpenHat, two([0; 16], at(&[14], 50)), 40),
]);

/// « Uber Eats » (98 BPM, mesuré) : kick 0, 6 puis 10, 14 ; clap 2 et 4 ; percussions 0, 3, 6 puis 8, 10, 14 ; pas
/// de charleston.
pub(super) const UBER: Spec = model(&[
    kick(two(at(&[0, 6], 100), at(&[10, 14], 100))),
    CLAP,
    light(
        Perc,
        two(plus(at(&[6], 100), &[0, 3], 60), plus(at(&[10], 100), &[8, 14], 60)),
        100,
    ),
    off(Rim),
    off(Hat),
    off(OpenHat),
]);

/// « My Evil Thoughts » (89 BPM, mesuré) : clap 2 et 4 ; kick sur le 1, puis la 808 qui reprend sur le 7 et tient ;
/// percussions 3 et 11.
pub(super) const EVIL: Spec = model(&[
    kick(two(plus(at(&[0, 7], 100), &[10], 60), at(&[0], 100))),
    CLAP,
    light(Perc, two(at(&[3, 11], 100), plus(at(&[3], 100), &[13], 50)), 100),
    light(Rim, two(at(&[10], 40), at(&[10], 40)), 40),
    off(Hat),
    off(OpenHat),
]);

/// Le tuto d'`IIInfinite` (93 BPM, boucle finale mesurée) : kick 0, 10 sous une 808 longue (triolets et glissés) ;
/// clap avec réverbération 2 et 4 ; stomps et percussions 0, 3, 6, 7 en première mesure ; un roulement rare.
pub(super) const IIINFINITE: Spec = model(&[
    kick(two(at(&[0, 10], 100), at(&[0, 10], 100))),
    CLAP,
    light(Perc, two(at(&[0, 3, 6, 7], 100), at(&[3], 50)), 100),
    light(Rim, two([0; 16], at(&[7], 50)), 50),
    ROLL,
    off(OpenHat),
]);

/// Les modèles de la version 1 ; le premier est la fiche de la version.
pub const MODELS: &[&Spec] = &[&GTA, &BURN, &UBER, &EVIL, &IIINFINITE];

/// La West Coast trap (new west), le son de `PayGotti`.
pub const NEWWEST_META: Meta = Meta {
    id: "newwest",
    label: "West Coast trap (new west)",
    family: "rap 2000",
    tempo: bpm(68, 93, 100),
    feel: Feel::Normal,
    specs: &[&GTA, &newwest2::GTA2, &newwest2::GTA2],
    missing: "version 2 : douze modèles (six morceaux de `PayGotti`, cinq type beats, le tuto `IIInfinite`) ; « DnD » illisible sous la voix",
    doc: "docs/rythmes/RAP-2000.md",
    bass_name: "808",
    validated_on: Some("2027-01-02"),
};
