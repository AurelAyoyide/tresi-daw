//! Le rap UK underground, version 3 : chaque modèle rejoue la batterie d'un morceau de « Rebel » (`EsDeeKid`) sur ses
//! huit mesures, percussions, voix rythmiques et roulements de fin compris. Fiches écrites par
//! `scripts/gen_ukunder.py` depuis les MIDI du kit de retranscription. Voir `docs/rythmes/UK-UNDERGROUND.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Cowbell, Hat, Kick, OpenHat, Perc, Rim, Snare, Tom};
use crate::world::data::brasil2::off;
use crate::world::data::grid::{LOUD, MID};
use crate::world::data::ukunder3b::{FIVE, PANIC, PRAGUE, ROTTWEILER, TARTAN};
use crate::world::spec::{Bass, Fill, Part, Spec, cell};

/// La force des coups qui mènent.
pub(super) const LOUDLY: (u8, u8) = LOUD;
/// La force des charlestons et des petites percussions.
pub(super) const SOFTLY: (u8, u8) = MID;

/// Les pistes de la version 3.
const TRACKS: &[TrackKey] = &[Kick, Clap, Snare, Hat, OpenHat, Tom, Perc, Rim, Cowbell, Bass808];

/// Une piste écrite : ses places sur les huit mesures, en sixièmes de double croche ; `presence` en dessous de 100 pour les ornements.
pub(super) const fn written(key: TrackKey, hits: &'static [u16], force: (u8, u8), presence: u8) -> Part {
    Part {
        fill: Fill::Written(hits),
        presence,
        ..cell(key, [0; 32], force, force)
    }
}

/// Un modèle : la ligne de 808 du morceau (place, longueur, demi-tons), droit.
pub(super) const fn model(parts: &'static [Part], low: &'static [(u16, u16, i8)]) -> Spec {
    Spec {
        tracks: TRACKS,
        parts,
        bass: Bass::Written { notes: low },
        swing: 50,
        degrees: &[0],
    }
}

/// « Cali Man » (195 BPM).
#[rustfmt::skip]
pub const CALI: Spec = model(
    &[
        off(Kick),
        written(Clap, &[48, 144, 240, 336, 432, 528, 624, 720], LOUDLY, 100),
        written(Snare, &[0, 36, 72, 108, 120, 156, 192, 228, 264, 300, 312, 348, 384, 420, 456, 492, 504, 540, 576, 612, 648,
            684, 696, 732], LOUDLY, 100),
        off(Hat),
        off(OpenHat),
        off(Tom),
        written(Perc, &[24, 72, 120, 168, 216, 264, 312, 360, 408, 456, 504, 552, 600, 648, 696, 744], SOFTLY, 80),
        off(Rim),
        off(Cowbell),
    ],
    &[(0, 192, 0), (192, 192, 0), (384, 192, 0), (576, 192, 0)],
);

/// « LV Sandals » (190 BPM).
#[rustfmt::skip]
pub const LV: Spec = model(
    &[
        off(Kick),
        written(Clap, &[48, 144, 240, 336, 432, 528, 624, 720], LOUDLY, 100),
        written(Snare, &[0, 36, 72, 108, 120, 156, 192, 228, 264, 300, 312, 348, 384, 420, 456, 492, 504, 540, 576, 612, 648,
            684, 696, 732], LOUDLY, 100),
        off(Hat),
        off(OpenHat),
        written(Tom, &[0, 96, 192, 288, 384, 480, 576, 672], LOUDLY, 80),
        written(Perc, &[168, 360, 552, 744], SOFTLY, 80),
        off(Rim),
        off(Cowbell),
    ],
    &[(0, 120, 0), (192, 120, 0), (384, 120, 0), (576, 120, 0)],
);

/// « Mist » (195 BPM).
#[rustfmt::skip]
pub const MIST: Spec = model(
    &[
        off(Kick),
        written(Clap, &[48, 144, 240, 336, 432, 528, 624, 720], LOUDLY, 100),
        written(Snare, &[0, 36, 72, 108, 120, 156, 192, 228, 264, 300, 312, 348, 384, 420, 456, 492, 504, 540, 576, 612, 648,
            684, 696, 732], LOUDLY, 100),
        off(Hat),
        off(OpenHat),
        written(Tom, &[720, 723, 726, 732, 744, 756], LOUDLY, 80),
        written(Perc, &[168, 360, 552, 744], SOFTLY, 80),
        written(Rim, &[0, 384], SOFTLY, 80),
        off(Cowbell),
    ],
    &[(0, 100, 0), (120, 52, 0), (192, 100, 0), (312, 52, 0), (384, 100, 0), (504, 52, 0), (576, 100, 0),
            (696, 52, 0)],
);

/// « Phantom » (140 BPM).
#[rustfmt::skip]
pub const PHANTOM: Spec = model(
    &[
        off(Kick),
        written(Clap, &[48, 144, 240, 336, 432, 528, 624, 720], LOUDLY, 100),
        written(Snare, &[0, 36, 72, 120, 144, 156, 192, 228, 264, 312, 336, 348, 384, 420, 456, 504, 528, 540, 576, 612, 648,
            696, 720, 732], LOUDLY, 100),
        written(Hat, &[240, 248, 256, 264, 272, 280, 624, 632, 640, 648, 656, 664], SOFTLY, 100),
        written(OpenHat, &[120, 312, 504, 696], LOUDLY, 80),
        off(Tom),
        written(Perc, &[108, 168, 288, 300, 360, 492, 552, 672, 684, 744], SOFTLY, 80),
        off(Rim),
        off(Cowbell),
    ],
    &[(0, 96, 0), (120, 40, -1), (192, 96, 0), (312, 40, -1), (384, 96, 0), (504, 40, -1), (576, 96, 0),
            (696, 40, -1)],
);

/// « 4 Raws » (144 BPM).
#[rustfmt::skip]
pub const RAWS: Spec = model(
    &[
        off(Kick),
        off(Clap),
        written(Snare, &[48, 144, 240, 288, 292, 296, 304, 320, 336, 344, 352, 360, 368, 376, 432, 528, 624, 672, 676, 680,
            688, 704, 720, 728, 736, 744, 752, 760], LOUDLY, 100),
        off(Hat),
        off(OpenHat),
        off(Tom),
        written(Perc, &[360, 744], SOFTLY, 80),
        off(Rim),
        off(Cowbell),
    ],
    &[(0, 36, 0), (36, 36, -2), (72, 48, 1), (120, 72, 1), (192, 36, 0), (228, 36, -2), (264, 24, 1),
            (288, 2, 12), (292, 2, 12), (296, 2, 12), (304, 16, 12), (320, 16, 12), (336, 8, 0), (344, 8, 0),
            (352, 8, 0), (360, 8, 0), (368, 8, 0), (376, 8, 0), (384, 36, 0), (420, 36, -2), (456, 48, 1),
            (504, 72, 1), (576, 36, 0), (612, 36, -2), (648, 24, 1), (672, 2, 12), (676, 2, 12), (680, 2, 12),
            (688, 16, 12), (704, 16, 12), (720, 8, 0), (728, 8, 0), (736, 8, 0), (744, 8, 0), (752, 8, 0),
            (760, 8, 0)],
);

/// « Dirty » (145 BPM).
#[rustfmt::skip]
pub const DIRTY: Spec = model(
    &[
        off(Kick),
        off(Clap),
        written(Snare, &[48, 168, 240, 360, 432, 552, 624, 744], LOUDLY, 100),
        written(Hat, &[0, 12, 24, 36, 48, 60, 72, 84, 96, 108, 120, 132, 144, 156, 168, 180, 192, 204, 216, 228, 240, 252,
            264, 276, 288, 300, 312, 324, 336, 348, 360, 372, 384, 396, 408, 420, 432, 444, 456, 468, 480, 492,
            504, 516, 528, 540, 552, 564, 576, 588, 600, 612, 624, 636, 648, 660, 672, 684, 696, 708, 720, 732,
            744, 756], SOFTLY, 100),
        off(OpenHat),
        off(Tom),
        written(Perc, &[216, 312, 600, 696], SOFTLY, 80),
        off(Rim),
        off(Cowbell),
    ],
    &[(0, 60, 0), (60, 24, 0), (84, 36, 0), (120, 48, 0), (252, 24, 0), (276, 36, 0), (312, 48, 0),
            (372, 4, 0), (376, 4, 0), (380, 4, 0), (384, 60, 0), (444, 24, 0), (468, 36, 0), (504, 48, 0),
            (636, 24, 0), (660, 36, 0), (696, 48, 0), (756, 4, 0), (760, 4, 0), (764, 4, 0)],
);

/// Les modèles de la version 3 ; le premier est la fiche de la version.
pub const UKUNDER_MODELS_3: &[&Spec] = &[
    &CALI,
    &LV,
    &MIST,
    &PHANTOM,
    &RAWS,
    &DIRTY,
    &ROTTWEILER,
    &TARTAN,
    &PRAGUE,
    &PANIC,
    &FIVE,
];

#[cfg(test)]
mod tests {
    use super::{LOUD, TRACKS, UKUNDER_MODELS_3, model, written};
    use crate::note::TrackKey::Clap;
    use crate::world::spec::Fill;

    #[test]
    fn every_model_writes_eight_bars_in_order() {
        let parts = Box::leak(Box::new([written(Clap, &[48], LOUD, 100)]));
        assert_eq!(model(parts, &[]).tracks, TRACKS);
        for spec in UKUNDER_MODELS_3 {
            assert_eq!(spec.tracks, TRACKS);
            for part in spec.parts.iter().filter(|p| p.presence > 0) {
                let Fill::Written(hits) = part.fill else {
                    panic!("piste non écrite")
                };
                assert!(hits.is_sorted() && hits.iter().all(|&h| h < 768));
            }
        }
    }
}
