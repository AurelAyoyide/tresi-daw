//! Ce qui distingue la 808 d'une version de la trap : ses départs, ses hauteurs et son nombre de notes par cellule.
//! Les versions 3 et 4 suivent les stems `AngelicVibes` ; la version 5 suit les MIDI de 808 du kit de `ProofOnTheTrack`
//! (`docs/mesures/PROOF-SINISTER.md`), deux fois plus fournis.

use tresi_core::convert::count;
use tresi_core::num::{clamp, round_half_up as round};
use tresi_core::rng::Rng;
use tresi_core::weights::Weights;

use super::super::weights::{BASS_CELL_V3, BASS_INTERVALS_V3};

/// La 808 d'une version.
pub struct Bass808 {
    /// Les départs hors du 1 de la cellule.
    pub steps: &'static Weights,
    /// Les hauteurs, depuis la fondamentale.
    pub intervals: &'static Weights,
    /// Le nombre de départs en plus du 1 : `base + per_energy × Énergie + spread × tirage`, arrondi, de 0 à `max`.
    base: f64,
    per_energy: f64,
    spread: f64,
    max: f64,
    /// La base du nombre de kicks seuls, sans 808 (`kick_base + 2,6 × Énergie + 0,8 × tirage`).
    pub kick_base: f64,
}

impl Bass808 {
    /// Le nombre de départs à tirer en plus du 1 de la cellule.
    pub fn extra_starts(&self, rng: &mut Rng, e: f64) -> usize {
        let r = rng.next_f64();
        count(clamp(
            round(self.base + self.per_energy * e + self.spread * r),
            0.0,
            self.max,
        ))
    }
}

/// Versions 3 et 4 : 2,2 notes par cellule dans les stems, 2,7 dans le moteur à l'Énergie 50.
pub const STEMS: Bass808 = Bass808 {
    steps: BASS_CELL_V3,
    intervals: BASS_INTERVALS_V3,
    base: 0.3,
    per_energy: 1.6,
    spread: 0.9,
    max: 4.0,
    kick_base: 0.9,
};

/// Version 5 : départs du kit (hors du 1), en % des départs ; les places de moins de 1 % sont laissées.
const PROOF_STEPS: &Weights = &[
    (6, 13.0),
    (12, 6.5),
    (14, 6.5),
    (18, 1.5),
    (20, 17.1),
    (22, 2.2),
    (24, 3.0),
    (26, 8.0),
    (27, 1.3),
    (28, 6.3),
    (29, 4.6),
    (30, 6.9),
];

/// Version 5 : hauteurs du kit depuis la note la plus jouée, en % (les moins de 1 % sont laissées).
const PROOF_INTERVALS: &Weights = &[
    (0, 62.6),
    (1, 1.2),
    (2, 5.6),
    (3, 6.6),
    (5, 4.6),
    (6, 2.8),
    (7, 11.1),
    (8, 1.0),
    (-4, 2.6),
    (-2, 1.4),
];

/// Version 5 : 5,2 notes par cellule dans le kit (médiane 5, quartiles 3 et 6,75).
pub const PROOF: Bass808 = Bass808 {
    steps: PROOF_STEPS,
    intervals: PROOF_INTERVALS,
    base: 0.8,
    per_energy: 5.0,
    spread: 2.0,
    max: 7.0,
    // Une 808 plus fournie porte déjà plus de kicks : moins de kicks seuls, pour rester près des 4,5 kicks par
    // cellule du kit de KC Supreme de 125 à 170 BPM (`docs/mesures/KC-SUPREME.md`) ; le moteur en joue 4,8.
    kick_base: 0.4,
};

/// La 808 d'une version de la trap 3 et suivantes.
pub const fn of(version: u32) -> &'static Bass808 {
    if version >= 5 { &PROOF } else { &STEMS }
}
