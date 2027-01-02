//! Les fiches du moteur unique, une par style et par version.

pub mod afrobeats5;
pub mod afrobeatsclassique2;
pub mod afrodancehall3;
pub mod afrodrill3;
pub mod afrohouse4;
pub mod afropop3;
pub mod afroswing4;
pub mod afrotrap4;
pub mod boombap4;
mod boombap4_drums;
pub mod bouyon2;
pub mod bregafunk5;
pub mod brphonk6;
pub mod chicagodrill3;
pub mod compton3;
pub mod coupedecale3;
pub mod crunk5;
pub mod dancehall3;
pub mod dancehallclassique2;
pub mod dancehallmcgregor4;
pub mod dancehallrim2;
pub mod dancehalltrap4;
mod dancehalltrap4_drums;
pub mod dembow3;
pub mod dnb5;
pub mod driftfunk2;
pub mod driftphonk7;
mod driftphonk7_drums;
pub mod drill6;
mod drill6_drums;
pub mod drillfr2;
pub mod funkcarioca4;
pub mod funkcent5;
pub mod gfunk4;
pub mod gqom5;
pub mod hoodtrap7;
mod hoodtrap7_drums;
pub mod house5;
pub mod hyphy5;
pub mod jerk5;
pub mod jerseyclub5;
pub mod jerseydrill5;
pub mod kompa5;
mod kompa5_drums;
pub mod lofi5;
pub mod mandelao5;
pub mod memphis5;
pub mod moombahton3;
pub mod neoperreo2;
pub mod neptunes7;
pub mod newwest4;
pub mod nydrill3;
pub mod phonk5;
pub mod pluggnb5;
pub mod rage4;
mod rage4_drums;
pub mod ratchet4;
pub mod reggaeton3;
pub mod reggaetonmoderne3;
pub mod reggaetonoldschool3;
pub mod reggaetonrich2;
pub mod rnbdrill2;
pub mod rnbwest3;
mod rnbwest3_drums;
pub mod sexydrill3;
pub mod shatta2;
pub mod supertrap5;
mod supertrap5_drums;
pub mod swag7;
pub mod techhouse5;
pub mod threestep4;
mod tools;
pub mod trap9;
mod trap9_drums;
pub mod ukgarage5;
pub mod ukunder5;
mod ukunder5_drums;
mod usual;
pub mod westbounce4;
pub mod westcoast4;
pub mod winnersdrill2;

use crate::maker::data::tools::{ALL, ON_KICKS, SILENT, bars, each, groove, held, line, manner, often, own_line};
use crate::maker::sheet::{Band, Chances, Family, Forces, Proof, Sound};
use crate::note::TrackKey;

/// Les chances écrites par couples (pas, %), 0 ailleurs.
#[must_use]
pub const fn steps(listed: &[(usize, u8)]) -> Chances {
    let mut out = [0; 32];
    let mut i = 0;
    while i < listed.len() {
        out[listed[i].0] = listed[i].1;
        i += 1;
    }
    out
}

/// Une grille lue : toutes ses places sont sûres.
const fn sure(places: &[usize]) -> Chances {
    let mut out: Chances = [0; 32];
    let mut i = 0;
    while i < places.len() {
        out[places[i]] = 100;
        i += 1;
    }
    out
}

/// Toutes les doubles croches à `odd` %, toutes les croches à 100 %.
#[must_use]
pub const fn eighths(odd: u8) -> Chances {
    let mut out = [100; 32];
    let mut i = 1;
    while i < 32 {
        out[i] = odd;
        i += 2;
    }
    out
}

/// Une grosse caisse de même poids que les autres, avec la première ligne de basse.
const fn family(kick: Chances) -> Family {
    Family {
        weight: 1.0,
        kick,
        line: 0,
    }
}

/// Chaque grosse caisse avec chaque ligne de basse, tirées à part : les poids se multiplient.
const fn cross<const N: usize>(kicks: &[(f64, Chances)], lines: &[f64]) -> [Family; N] {
    assert!(N == kicks.len() * lines.len(), "une famille par couple");
    let mut out = [family([0; 32]); N];
    let mut i = 0;
    while i < N {
        let (weight, kick) = kicks[i / lines.len()];
        let line = i % lines.len();
        out[i] = Family {
            weight: weight * lines[line],
            kick,
            line,
        };
        i += 1;
    }
    out
}

/// Un son et sa preuve.
const fn sound(key: TrackKey, proof: Proof) -> Sound {
    Sound { key, proof }
}

/// La densité d'une piste, en coups par mesure.
const fn band(key: TrackKey, least: f64, most: f64) -> Band {
    Band {
        key,
        hits: (least, most),
    }
}

/// Les forces d'une piste : sur les appuis, les croches, les doubles croches.
const fn forces(key: TrackKey, levels: [(i32, i32); 3]) -> Forces {
    Forces { key, levels }
}
