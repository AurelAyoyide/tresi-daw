//! Les accordages : la musique n'a pas toujours été jouée en tempérament égal. Bach jouait en tempérament
//! inégal, la Renaissance en mésotonique, le chœur et les cordes chantent juste (rapports simples), un gamelan de
//! Java a son propre accordage.
//!
//! Chaque accordage donne, pour les douze notes depuis do, l'écart en cents avec le tempérament égal ; un pitch
//! bend ([`crate::maqam::pitch_bend`]) le joue en MIDI, sur une ligne à une voix ou un canal par note.

/// Un accordage à douze notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Temperament {
    /// Le tempérament égal : douze demi-tons de 100 cents.
    Equal,
    /// Pythagore : des quintes pures (3/2), de mi♭ à sol♯.
    Pythagorean,
    /// Le mésotonique au quart de comma : des tierces majeures pures, des quintes un peu courtes, de mi♭ à sol♯.
    Meantone,
    /// L'intonation juste à cinq limites : des rapports simples (5/4, 3/2, 5/3…) depuis do.
    Just,
}

/// La taille en cents du rapport `num`/`den` (une quinte pure, 3/2, fait 701,96 cents).
#[must_use]
pub fn cents(num: u32, den: u32) -> f64 {
    1200.0 * (f64::from(num) / f64::from(den)).log2()
}

/// La quinte pure, en cents.
const PURE_FIFTH: f64 = 701.955;
/// La quinte du mésotonique au quart de comma : quatre quintes font une tierce majeure pure (5/4) plus deux octaves.
const MEANTONE_FIFTH: f64 = 696.578;

/// Les rapports de l'intonation juste, de do à si.
const JUST: [(u32, u32); 12] = [
    (1, 1),
    (16, 15),
    (9, 8),
    (6, 5),
    (5, 4),
    (4, 3),
    (45, 32),
    (3, 2),
    (8, 5),
    (5, 3),
    (9, 5),
    (15, 8),
];

/// L'écart en cents avec le tempérament égal de chacune des douze notes depuis do, dans l'accordage `t`.
#[must_use]
pub fn offsets(t: Temperament) -> [f64; 12] {
    match t {
        Temperament::Equal => [0.0; 12],
        Temperament::Pythagorean => chain(PURE_FIFTH),
        Temperament::Meantone => chain(MEANTONE_FIFTH),
        Temperament::Just => {
            let mut out = [0.0; 12];
            for (i, &(n, d)) in JUST.iter().enumerate() {
                out[i] = cents(n, d) - 100.0 * f64::from(u8::try_from(i).unwrap_or(0));
            }
            out
        }
    }
}

/// Les écarts d'une chaîne de onze quintes de taille `fifth`, de mi♭ (trois quintes sous do) à sol♯.
fn chain(fifth: f64) -> [f64; 12] {
    let mut out = [0.0; 12];
    for k in -3_i32..=8 {
        let class = usize::try_from((7 * k).rem_euclid(12)).unwrap_or(0);
        let size = (fifth * f64::from(k)).rem_euclid(1200.0);
        out[class] = size - 100.0 * f64::from(u8::try_from(class).unwrap_or(0));
    }
    out
}

/// Le slendro de Java : cinq notes à peu près égales dans l'octave (environ 240 cents), en cents depuis la première.
pub const SLENDRO: [u16; 5] = [0, 240, 480, 720, 960];

/// Le pelog de Java : sept notes inégales, en cents depuis la première ; valeurs d'un gamelan, chaque gamelan a son
/// propre accordage.
pub const PELOG: [u16; 7] = [0, 120, 270, 540, 670, 785, 950];
