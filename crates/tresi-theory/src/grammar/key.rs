//! La tonalité : la trouver à l'écoute d'une mélodie, comme un musicien qui entend une ligne et dit « c'est en la
//! mineur ».
//!
//! La méthode est celle de Krumhansl et Kessler (1982) : on compte combien de temps chaque note sonne, puis on compare
//! ce profil au profil de chacune des 24 tonalités (12 majeures, 12 mineures), mesuré auprès d'auditeurs. La
//! tonalité dont le profil ressemble le plus (corrélation la plus haute) l'emporte. Une ligne courte ou ambiguë donne
//! des corrélations proches : la deuxième proposition est alors aussi plausible que la première.

use crate::pitch::{OCTAVE, Pitch, PitchClass};
use crate::scale::{Scale, ScaleId};

/// Une tonalité : une tonique, majeure ou mineure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Key {
    /// La tonique.
    pub tonic: PitchClass,
    /// Vrai pour une tonalité mineure.
    pub minor: bool,
}

impl Key {
    /// La tonalité majeure de `tonic`.
    #[must_use]
    pub const fn major(tonic: PitchClass) -> Self {
        Self { tonic, minor: false }
    }

    /// La tonalité mineure de `tonic`.
    #[must_use]
    pub const fn minor(tonic: PitchClass) -> Self {
        Self { tonic, minor: true }
    }

    /// Sa gamme : majeure, ou mineure naturelle.
    #[must_use]
    pub fn scale(self) -> &'static Scale {
        if self.minor {
            ScaleId::Minor.scale()
        } else {
            ScaleId::Major.scale()
        }
    }

    /// Son nom : « C », « Am ».
    #[must_use]
    pub fn name(self) -> String {
        format!("{}{}", self.tonic.name(), if self.minor { "m" } else { "" })
    }
}

/// Le profil de la tonalité majeure de do (Krumhansl et Kessler).
const MAJOR_PROFILE: [f64; 12] = [6.35, 2.23, 3.48, 2.33, 4.38, 4.09, 2.52, 5.19, 2.39, 3.66, 2.29, 2.88];
/// Le profil de la tonalité mineure de do (Krumhansl et Kessler).
const MINOR_PROFILE: [f64; 12] = [6.33, 2.68, 3.52, 5.38, 2.60, 3.53, 2.54, 4.75, 3.98, 2.69, 3.34, 3.17];

/// Une tonalité proposée et sa ressemblance avec la ligne, de −1 à 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyEstimate {
    /// La tonalité.
    pub key: Key,
    /// La corrélation entre son profil et la durée des notes.
    pub correlation: f64,
}

/// La corrélation de Pearson entre deux profils ; 0 si l'un est plat.
fn correlation(a: &[f64; 12], b: &[f64; 12]) -> f64 {
    let mean = |v: &[f64; 12]| v.iter().sum::<f64>() / 12.0;
    let (ma, mb) = (mean(a), mean(b));
    let (mut num, mut da, mut db) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        num += (x - ma) * (y - mb);
        da += (x - ma).powi(2);
        db += (y - mb).powi(2);
    }
    if da == 0.0 || db == 0.0 {
        0.0
    } else {
        num / (da * db).sqrt()
    }
}

/// Les 24 tonalités, de la plus probable à la moins probable, pour `durations` : la durée totale de chaque classe de
/// hauteur (do à si).
#[must_use]
pub fn rank(durations: &[f64; 12]) -> Vec<KeyEstimate> {
    let mut all: Vec<KeyEstimate> = (0..OCTAVE)
        .flat_map(|t| {
            let tonic = PitchClass::wrap(i32::from(t));
            let rotate = |profile: &[f64; 12]| -> [f64; 12] {
                std::array::from_fn(|i| {
                    profile[usize::from(tonic.interval_to(PitchClass::wrap(i32::try_from(i).unwrap_or(0))))]
                })
            };
            [
                KeyEstimate {
                    key: Key::major(tonic),
                    correlation: correlation(durations, &rotate(&MAJOR_PROFILE)),
                },
                KeyEstimate {
                    key: Key::minor(tonic),
                    correlation: correlation(durations, &rotate(&MINOR_PROFILE)),
                },
            ]
        })
        .collect();
    all.sort_by(|a, b| b.correlation.total_cmp(&a.correlation));
    all
}

/// La tonalité la plus probable d'une ligne de notes, chacune avec sa durée (en temps ou en pas, peu importe l'unité).
/// Rien si la ligne est vide ou ne dure rien.
#[must_use]
pub fn key_of(notes: &[(Pitch, f64)]) -> Option<KeyEstimate> {
    let mut durations = [0.0; 12];
    for &(pitch, length) in notes {
        durations[usize::from(pitch.class().value())] += length.max(0.0);
    }
    if durations.iter().sum::<f64>() <= 0.0 {
        return None;
    }
    rank(&durations).into_iter().next()
}
