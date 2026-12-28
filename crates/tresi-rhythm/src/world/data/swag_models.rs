//! Les modèles du swag (version 2, 2026-12-29) : l'« ère swag » de 2007 à 2011, la snap music de Soulja Boy et de
//! Cali Swag District, en demi-temps (70 à 85 BPM). Un modèle par morceau ou tuto dont la grille a été lue (voir
//! `docs/rythmes/RAP-2000.md`) :
//!
//! - Dylan Tallchief, « How Soulja Boy made Crank That » (`EXHoAd8tKLo`, 420 k) : sons d'usine de FL Studio, un
//!   claquement de doigts (« snap ») avec réverbération, des stomps, une 808 ;
//! - blackt0m, « Soulja Boy, how to make the beat » (`jP9vgrrJObI`, 296 k) : 73 BPM, kick 0, 6, 9, 10, snap 4, 12 ;
//! - jeanpoint22, « Teach Me How To Dougie, remake + FLP » (`UnW9x-eB988`, 40 k) : kick 0, 6, 10, claps, toms,
//!   shaker ;
//! - le son des morceaux (repli de l'énergie sur 32 pas) : « Crank That » 70 BPM, kick 0, 6, 10, 13, presque pas de
//!   charleston ; « Turn My Swag On » 75, snap 4, 12 et 30, charleston rare ; « Teach Me How To Dougie » 85, clap 4,
//!   12, toms 2, 8, 14.

use crate::note::TrackKey::{self, Bass808, Clap, Hat, Kick, Perc, Shaker, Tom};
use crate::world::data::grid::{BACKBEAT, GHOST, LOUD, MID, SOFT, at, plus};
use crate::world::spec::{Bass, Part, Spec, cell, part, two};

/// Les pistes, les mêmes pour tous les modèles : le claquement de doigts joue sur la piste clap, les stomps sur perc.
const TRACKS: &[TrackKey] = &[Kick, Clap, Hat, Perc, Tom, Shaker, Bass808];

/// Un kick de deux mesures qui varie peu, avec un coup rare et léger sur ses pas vides en fin de temps.
const fn kick(steps: [u8; 32]) -> Part {
    let mut steps = steps;
    let spare = [3, 7, 15, 19, 23, 31];
    let mut i = 0;
    while i < spare.len() {
        if steps[spare[i]] == 0 {
            steps[spare[i]] = 25;
        }
        i += 1;
    }
    Part {
        vary: 40,
        ..cell(Kick, steps, LOUD, MID)
    }
}

/// Le claquement de doigts sur 2 et 4.
const SNAP: Part = part(Clap, BACKBEAT, LOUD, MID);

/// Une piste qui ne joue pas dans ce modèle.
const fn off(key: TrackKey) -> Part {
    Part {
        presence: 0,
        ..part(key, [0; 16], SOFT, GHOST)
    }
}

/// Une piste discrète de deux mesures, présente dans `presence` % des boucles.
const fn light(key: TrackKey, steps: [u8; 32], presence: u8) -> Part {
    Part {
        presence,
        vary: 45,
        ..cell(key, steps, MID, GHOST)
    }
}

/// Un modèle : ses six pistes de batterie et sa 808 longue sur les kicks, droit.
const fn model(parts: &'static [Part]) -> Spec {
    Spec {
        tracks: TRACKS,
        parts,
        bass: Bass::OnKicks { most: 8, glide: 10 },
        swing: 50,
        degrees: &[0, 0, 3, 7, 10],
    }
}

/// « Crank That » (Soulja Boy, 70 BPM, mesuré) : kick 0, 6, 10, 13 ; snap 2 et 4 ; stomps (tuto de Dylan Tallchief,
/// lu à 140 BPM dans FL, ramené en demi-temps) 6, 10, 13 puis 0, 6, 10 ; pas de charleston.
pub const CRANK: Spec = model(&[
    kick(two(
        plus(at(&[0, 6, 10], 100), &[13], 75),
        plus(at(&[0, 6, 10], 100), &[13], 60),
    )),
    SNAP,
    off(Hat),
    light(Perc, two(at(&[6, 10, 13], 80), at(&[0, 6, 10], 80)), 70),
    off(Tom),
    off(Shaker),
]);

/// Le tuto de blackt0m (« Crank That » refait, 73 BPM) : kick 0, 6, 9, 10 ; snap 2 et 4.
const BLACKTOM: Spec = model(&[
    kick(two(at(&[0, 6, 9, 10], 100), plus(at(&[0, 6, 10], 100), &[9], 60))),
    SNAP,
    off(Hat),
    off(Perc),
    off(Tom),
    off(Shaker),
]);

/// « Turn My Swag On » (75 BPM, mesuré) : snap 2 et 4 et juste avant la fin de la seconde mesure ; charleston rare
/// sur 0, 2, 7, 11 ; le kick, noyé dans la 808 tenue, est pris aux tutos (0 et 10, 6 parfois).
const SWAG_ON: Spec = model(&[
    kick(two(
        plus(at(&[0, 10], 100), &[6], 40),
        plus(at(&[0, 10], 100), &[6], 30),
    )),
    Part {
        steps: two(at(&[4, 12], 100), plus(at(&[4, 12], 100), &[14], 85)),
        ..SNAP
    },
    light(Hat, two(at(&[0, 2, 7, 11], 55), at(&[0, 2, 7, 11], 55)), 80),
    off(Perc),
    off(Tom),
    off(Shaker),
]);

/// « Teach Me How To Dougie » (85 BPM, mesuré, et le refait de jeanpoint22) : kick 0, 6, 10 ; clap 2 et 4 ; toms
/// 2, 8, 14 ; shaker doux.
const DOUGIE: Spec = model(&[
    kick(two(at(&[0, 6, 10], 100), at(&[0, 6, 10], 100))),
    SNAP,
    off(Hat),
    off(Perc),
    light(Tom, two(at(&[2, 8, 14], 85), plus(at(&[2, 8, 14], 85), &[5], 50)), 100),
    light(Shaker, two(at(&[2, 6, 10, 14], 40), at(&[2, 6, 10, 14], 40)), 60),
]);

/// La boucle « Dougie » du kit Joshhh Y2K : kick 0, 6-7, 10 ; clap 2 et 4 ; un claquement en plus sur 6 et 9.
const DOUGIE_LOOP: Spec = model(&[
    kick(two(
        plus(at(&[0, 10], 100), &[6, 7], 55),
        plus(at(&[0, 10], 100), &[7], 60),
    )),
    SNAP,
    off(Hat),
    light(Perc, two(at(&[6, 9], 60), at(&[6, 9], 60)), 80),
    off(Tom),
    off(Shaker),
]);

/// Les modèles de la version 2 ; le premier est la fiche de la version.
pub const MODELS: &[&Spec] = &[&CRANK, &BLACKTOM, &SWAG_ON, &DOUGIE, &DOUGIE_LOOP];
