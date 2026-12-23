//! Le catalogue des 52 gammes et modes, en demi-tons depuis la tonique.
//!
//! La signature est le décalage d'armure en quintes par rapport au majeur de la même tonique, et dit si la gamme se
//! note comme un mineur. Les notes caractéristiques sont des repères d'étude : ce qui fait entendre ce mode-là.

use super::{ReferenceChord as R, Scale, ScaleId as Id};

const fn s(
    id: Id,
    name: &'static str,
    intervals: &'static [u8],
    fifths: i8,
    minor: bool,
    characteristic: &'static [u8],
    reference: R,
) -> Scale {
    Scale {
        id,
        name,
        intervals,
        fifths_offset: fifths,
        minor,
        characteristic,
        reference,
    }
}

/// Toutes les gammes, rangées comme [`Id::ALL`].
// Un tableau : une ligne par gamme, alignée à la main plutôt que par rustfmt.
#[rustfmt::skip]
pub static SCALES: [Scale; 52] = [
    s(Id::Major, "Major", &[0, 2, 4, 5, 7, 9, 11], 0, false, &[4, 11], R::Major),
    s(Id::Minor, "Minor", &[0, 2, 3, 5, 7, 8, 10], -3, true, &[3, 8, 10], R::Minor),
    s(Id::Dorian, "Dorian", &[0, 2, 3, 5, 7, 9, 10], -2, false, &[3, 9], R::Minor),
    s(Id::Phrygian, "Phrygian", &[0, 1, 3, 5, 7, 8, 10], -4, false, &[1, 3], R::Minor),
    s(Id::Mixolydian, "Mixolydian", &[0, 2, 4, 5, 7, 9, 10], -1, false, &[4, 10], R::Dominant7),
    s(Id::Lydian, "Lydian", &[0, 2, 4, 6, 7, 9, 11], 1, false, &[4, 6], R::Major7),
    s(Id::Pentatonic, "Pentatonic", &[0, 2, 4, 7, 9], 0, false, &[2, 4, 9], R::Major),
    s(Id::MinPenta, "Min. Pentatonic", &[0, 3, 5, 7, 10], -3, true, &[3, 10], R::Minor),
    s(Id::Blues, "Blues", &[0, 3, 5, 6, 7, 10], -3, true, &[3, 6, 10], R::Minor),
    s(Id::Harmonic, "Harmonic Minor", &[0, 2, 3, 5, 7, 8, 11], -3, true, &[3, 8, 11], R::MinorMajor7),
    s(Id::MelodicMin, "Melodic Minor", &[0, 2, 3, 5, 7, 9, 11], -3, true, &[3, 9, 11], R::MinorMajor7),
    s(Id::Locrian, "Locrian", &[0, 1, 3, 5, 6, 8, 10], -5, false, &[1, 6], R::HalfDiminished7),
    s(Id::HarmonicMajor, "Harmonic Major", &[0, 2, 4, 5, 7, 8, 11], 0, false, &[8, 11], R::Major7),
    s(Id::PhrygianDominant, "Phrygian Dominant", &[0, 1, 4, 5, 7, 8, 10], 0, false, &[1, 4, 10], R::Dominant7),
    s(Id::Hijaz, "Hijaz · 12-TET study", &[0, 1, 4, 5, 7, 8, 10], 0, false, &[1, 4, 5], R::Dominant7),
    s(Id::DoubleHarmonic, "Double Harmonic Major", &[0, 1, 4, 5, 7, 8, 11], 0, false, &[1, 8, 11], R::Major7),
    s(Id::DorianSharp4, "Dorian #4", &[0, 2, 3, 6, 7, 9, 10], -2, false, &[3, 6, 9], R::Minor),
    s(Id::LydianDominant, "Lydian Dominant", &[0, 2, 4, 6, 7, 9, 10], -1, false, &[6, 10], R::Dominant7),
    s(Id::Altered, "Altered", &[0, 1, 3, 4, 6, 8, 10], 0, false, &[1, 3, 6, 8, 10], R::Dominant7Flat5),
    s(Id::WholeTone, "Whole Tone", &[0, 2, 4, 6, 8, 10], 0, false, &[2, 6, 8, 10], R::Augmented),
    s(Id::DiminishedWH, "Diminished · whole-half", &[0, 2, 3, 5, 6, 8, 9, 11], 0, false, &[3, 6, 9], R::Diminished7),
    s(Id::DiminishedHW, "Diminished · half-whole", &[0, 1, 3, 4, 6, 7, 9, 10], 0, false, &[1, 4, 6, 10], R::Dominant7),
    s(Id::BebopDominant, "Bebop Dominant", &[0, 2, 4, 5, 7, 9, 10, 11], -1, false, &[10, 11], R::Dominant7),
    s(Id::BebopMajor, "Bebop Major", &[0, 2, 4, 5, 7, 8, 9, 11], 0, false, &[8, 9], R::Major7),
    s(Id::Hirajoshi, "Hirajoshi", &[0, 2, 3, 7, 8], -3, true, &[2, 3, 7, 8], R::Minor),
    s(Id::EgyptianPentatonic, "Egyptian Pentatonic", &[0, 2, 5, 7, 10], -1, false, &[2, 5, 10], R::Sus2),
    s(Id::HungarianMinor, "Hungarian Minor", &[0, 2, 3, 6, 7, 8, 11], -3, true, &[3, 6, 11], R::MinorMajor7),
    s(Id::InSen, "In-sen", &[0, 1, 5, 7, 10], -1, false, &[1, 5, 10], R::Sus4),
    s(Id::DorianFlat2, "Dorian ♭2", &[0, 1, 3, 5, 7, 9, 10], -2, false, &[1], R::Minor),
    s(Id::LydianAugmented, "Lydian Augmented", &[0, 2, 4, 6, 8, 9, 11], 1, false, &[8], R::Augmented),
    s(Id::MixolydianFlat6, "Mixolydian ♭6", &[0, 2, 4, 5, 7, 8, 10], -1, false, &[8], R::Dominant7),
    s(Id::LocrianNatural2, "Locrian ♮2", &[0, 2, 3, 5, 6, 8, 10], -3, true, &[6], R::HalfDiminished7),
    s(Id::LocrianNatural6, "Locrian ♮6", &[0, 1, 3, 5, 6, 9, 10], -5, false, &[9], R::HalfDiminished7),
    s(Id::IonianSharp5, "Ionian ♯5", &[0, 2, 4, 5, 8, 9, 11], 0, false, &[8], R::Augmented),
    s(Id::LydianSharp2, "Lydian ♯2", &[0, 3, 4, 6, 7, 9, 11], 1, false, &[3], R::Major7),
    s(Id::Ultralocrian, "Ultralocrian", &[0, 1, 3, 4, 6, 8, 9], -5, false, &[4, 9], R::Diminished7),
    s(Id::DorianFlat5, "Dorian ♭5", &[0, 2, 3, 5, 6, 9, 10], -2, false, &[6], R::HalfDiminished7),
    s(Id::PhrygianFlat4, "Phrygian ♭4", &[0, 1, 3, 4, 7, 8, 10], -4, false, &[4], R::Dominant7),
    s(Id::LydianFlat3, "Lydian ♭3", &[0, 2, 3, 6, 7, 9, 11], 1, false, &[3], R::MinorMajor7),
    s(Id::MixolydianFlat2, "Mixolydian ♭2", &[0, 1, 4, 5, 7, 9, 10], -1, false, &[1], R::Dominant7),
    s(Id::LydianAugmentedSharp2, "Lydian Augmented ♯2", &[0, 3, 4, 6, 8, 9, 11], 1, false, &[3, 8], R::Diminished7),
    s(Id::LocrianDoubleFlat7, "Locrian 𝄫7", &[0, 1, 3, 5, 6, 8, 9], -5, false, &[9], R::Diminished7),
    s(Id::LydianSharp2Sharp6, "Lydian ♯2 ♯6", &[0, 3, 4, 6, 7, 10, 11], 1, false, &[3, 10], R::Major7),
    s(Id::Ultraphrygian, "Ultraphrygian", &[0, 1, 3, 4, 7, 8, 9], -4, false, &[4, 9], R::Augmented),
    s(Id::Oriental, "Oriental", &[0, 1, 4, 5, 6, 9, 10], -1, false, &[1, 6], R::Dominant7Flat5),
    s(Id::IonianSharp2Sharp5, "Ionian ♯2 ♯5", &[0, 3, 4, 5, 8, 9, 11], 0, false, &[3, 8], R::Augmented),
    s(Id::MajorBlues, "Major Blues", &[0, 2, 3, 4, 7, 9], 0, false, &[3], R::Major),
    s(Id::Yo, "Yo", &[0, 2, 5, 7, 9], 0, false, &[2, 5], R::Sus2),
    s(Id::Kumoi, "Kumoi", &[0, 2, 3, 7, 9], -2, false, &[2, 3], R::Minor),
    s(Id::Prometheus, "Prometheus", &[0, 2, 4, 6, 9, 10], 1, false, &[10], R::Dominant7Flat5),
    s(Id::AugmentedHexatonic, "Augmented (hexatonic)", &[0, 3, 4, 7, 8, 11], 0, false, &[3, 8], R::Major7),
    s(Id::TritoneScale, "Tritone scale", &[0, 1, 4, 6, 7, 10], -4, false, &[4, 6], R::Dominant7),
];
