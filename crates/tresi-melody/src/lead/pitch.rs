//! Les hauteurs d'une phrase.
//!
//! Les notes d'appui (temps forts, notes tenues, fin de phrase) prennent une note de l'accord près du contour ; les
//! autres avancent par degrés dans la gamme de la mélodie. Une note tenue ne frotte jamais à un demi-ton d'une note
//! de l'accord, et la fin de phrase s'ouvre ou se pose sur la tonique (moteur 47).

use tresi_core::convert::{int, position, small};
use tresi_core::num::round_half_up;
use tresi_core::rng::Rng;
use tresi_theory::chord::Chord;
use tresi_theory::pc_set::PitchClassSet;
use tresi_theory::pitch::{Pitch, PitchClass};

use super::rhythm::Hit;
use super::tension::{self, Tension};

/// Le plus grand saut entre deux notes d'appui, en demi-tons (une quinte).
pub const MAX_LEAP: u8 = 7;

/// Les notes que la mélodie peut jouer, de la plus grave à la plus aiguë, et sa tonique.
#[derive(Clone, Debug)]
pub struct Palette {
    /// Les notes de la gamme de la mélodie dans son registre.
    pub pool: Vec<Pitch>,
    /// La tonique.
    pub tonic: PitchClass,
}

/// Le dessin d'une phrase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Contour {
    /// Monte puis redescend.
    Arch,
    /// Monte.
    Ascending,
    /// Descend.
    Descending,
    /// Descend puis remonte.
    Valley,
    /// Ondule.
    Wave,
}

impl Contour {
    /// Tous les dessins.
    pub const ALL: [Self; 5] = [Self::Arch, Self::Ascending, Self::Descending, Self::Valley, Self::Wave];

    /// La hauteur visée à la position `t` (de 0 à 1) de la phrase, de −1 à 1.
    #[must_use]
    pub fn at(self, t: f64) -> f64 {
        use std::f64::consts::PI;
        match self {
            Self::Ascending => -0.8 + 1.6 * t,
            Self::Descending => 0.8 - 1.6 * t,
            Self::Valley => 0.6 - 1.4 * (PI * t).sin(),
            Self::Wave => 0.75 * (2.0 * PI * t).sin(),
            Self::Arch => -0.6 + 1.4 * (PI * t).sin(),
        }
    }
}

/// Comment une phrase se termine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cadence {
    /// Sur une note de l'accord autre que la tonique et la fondamentale : la phrase appelle une suite.
    Open,
    /// Sur la tonique, ou la fondamentale si l'accord n'a pas la tonique : la phrase se pose.
    Close,
}

/// Ce qui guide les hauteurs d'une phrase.
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    /// Le dessin.
    pub contour: Contour,
    /// L'étendue du dessin, en degrés de la gamme.
    pub span: i32,
    /// Le décalage du centre, en degrés.
    pub register: i32,
    /// La fin.
    pub cadence: Cadence,
}

impl Palette {
    fn index_near(&self, pitch: Pitch) -> usize {
        let distance = |i: &usize| self.pool[*i].distance(pitch);
        (0..self.pool.len()).min_by_key(distance).unwrap_or(0)
    }

    fn at(&self, index: i32) -> Pitch {
        self.pool[position(index.clamp(0, small(self.pool.len()) - 1))]
    }

    /// La note de l'accord la plus proche de `target`, à un saut `cap` au plus de `previous` si possible.
    #[must_use]
    pub fn chord_tone_near(&self, chord: &Chord, target: Pitch, previous: Option<Pitch>, cap: u8) -> Option<Pitch> {
        let tones: Vec<Pitch> = self
            .pool
            .iter()
            .copied()
            .filter(|p| chord.contains(p.class()))
            .collect();
        let near: Vec<Pitch> = tones
            .iter()
            .copied()
            .filter(|p| previous.is_none_or(|q| q.distance(*p) <= cap))
            .collect();
        let list = if near.is_empty() { tones } else { near };
        let cost =
            |p: &Pitch| 5 * u32::from(p.distance(target)) + previous.map_or(0, |q| 3 * u32::from(q.distance(*p)));
        list.into_iter().min_by_key(cost)
    }

    /// La dernière note d'une phrase.
    fn cadence_note(&self, chord: &Chord, cadence: Cadence, previous: Option<Pitch>, target: Pitch) -> Option<Pitch> {
        let rest = if chord.contains(self.tonic) {
            self.tonic
        } else {
            chord.root
        };
        let tones = self.pool.iter().copied().filter(|p| chord.contains(p.class()));
        let reachable: Vec<Pitch> = tones
            .filter(|p| previous.is_none_or(|q| q.distance(*p) <= MAX_LEAP))
            .collect();
        let wanted = |p: &&Pitch| match cadence {
            Cadence::Close => p.class() == rest,
            Cadence::Open => p.class() != chord.root && p.class() != self.tonic,
        };
        let preferred: Vec<Pitch> = reachable.iter().filter(wanted).copied().collect();
        let list = if preferred.is_empty() { reachable } else { preferred };
        let goal = previous.unwrap_or(target);
        list.into_iter().min_by_key(|p| p.distance(goal))
    }

    /// `pitch`, ou, sur un accord emprunté, la note altérée de l'accord qu'elle contredirait d'un demi-ton.
    #[must_use]
    pub fn borrow(&self, chord: &Chord, pitch: Pitch) -> Pitch {
        let scale = self
            .pool
            .iter()
            .fold(PitchClassSet::EMPTY, |set, p| set.with(p.class()));
        crate::support::borrowed_twin(chord, scale, pitch).unwrap_or(pitch)
    }

    /// `pitch`, ou sa voisine de la gamme qui ne frotte pas si elle est tenue (deux cases ou plus).
    #[must_use]
    pub fn settle(&self, chord: &Chord, pitch: Pitch, length: u32, previous: Option<Pitch>) -> Pitch {
        if length < 2 || !crate::support::rubs(chord, pitch) {
            return pitch;
        }
        let index = small(self.index_near(pitch));
        let neighbour = [self.at(index - 1), self.at(index + 1)]
            .into_iter()
            .filter(|&p| !crate::support::rubs(chord, p) && previous.is_none_or(|q| q.distance(p) <= MAX_LEAP))
            .min_by_key(|p| (p.distance(pitch), *p));
        neighbour
            .or_else(|| self.chord_tone_near(chord, pitch, previous, MAX_LEAP))
            .unwrap_or(pitch)
    }
}

/// Une phrase : ses notes, leur accord, et la façon de choisir les hauteurs.
pub struct Phrase<'a> {
    /// Le rythme.
    pub hits: &'a [Hit],
    /// L'accord qui sonne sous chaque note.
    pub chords: &'a [Chord],
    /// Vrai pour chaque note d'appui.
    pub anchors: &'a [bool],
    /// La dernière note de la phrase d'avant : la phrase repart sans grand saut.
    pub before: Option<Pitch>,
    /// Quand une note d'appui tenue prend une tension au lieu d'une note de l'accord.
    pub tension: Tension,
}

/// Les hauteurs de `phrase` ; les premières notes reprennent `prefix` (recalées sur l'accord aux appuis).
pub fn pitches(rng: &mut Rng, palette: &Palette, phrase: &Phrase<'_>, shape: Shape, prefix: &[Pitch]) -> Vec<Pitch> {
    let center = small(palette.pool.len()) / 2 + shape.register;
    let (first, last) = (
        phrase.hits.first().map_or(0, |h| h.cell),
        phrase.hits.last().map_or(1, |h| h.cell),
    );
    let mut out: Vec<Pitch> = Vec::with_capacity(phrase.hits.len());
    for (i, hit) in phrase.hits.iter().enumerate() {
        let (chord, previous) = (&phrase.chords[i], out.last().copied().or(phrase.before));
        let t = if last > first {
            f64::from(hit.cell - first) / f64::from(last - first)
        } else {
            0.0
        };
        let target = palette.at(center + int(round_half_up(shape.contour.at(t) * f64::from(shape.span) / 2.0)));
        let pitch = if let Some(&kept) = prefix.get(i) {
            refit(palette, chord, kept, phrase.anchors[i], previous)
        } else if i + 1 == phrase.hits.len() {
            palette
                .cadence_note(chord, shape.cadence, previous, target)
                .unwrap_or(target)
        } else if phrase.anchors[i] && phrase.tension.wanted(rng, hit.length) {
            tension::held(palette, chord, target, previous, MAX_LEAP)
        } else if phrase.anchors[i] || out.is_empty() {
            palette
                .chord_tone_near(chord, target, previous, MAX_LEAP)
                .unwrap_or(target)
        } else {
            step(rng, palette, &out, target)
        };
        out.push(palette.borrow(chord, palette.settle(chord, pitch, hit.length, previous)));
    }
    out
}

/// Une note reprise : gardée telle quelle, sauf sur un appui où elle prend la note de l'accord la plus proche.
fn refit(palette: &Palette, chord: &Chord, kept: Pitch, anchor: bool, previous: Option<Pitch>) -> Pitch {
    // Une note empruntée à l'accord où la phrase a été écrite revient dans la gamme si l'accord du moment ne l'a pas.
    let kept = if palette.pool.contains(&kept) || chord.contains(kept.class()) {
        kept
    } else {
        palette.at(small(palette.index_near(kept)))
    };
    if anchor && !chord.contains(kept.class()) {
        palette.chord_tone_near(chord, kept, previous, MAX_LEAP).unwrap_or(kept)
    } else {
        kept
    }
}

/// Un pas dans la gamme vers `target` : la même note (rarement, jamais trois fois), un degré, deux degrés, ou un degré
/// à rebours.
fn step(rng: &mut Rng, palette: &Palette, before: &[Pitch], target: Pitch) -> Pitch {
    let previous = before[before.len() - 1];
    let from = small(palette.index_near(previous));
    let toward = small(palette.index_near(target)) - from;
    let direction = if toward == 0 {
        if rng.next_f64() < 0.5 { 1 } else { -1 }
    } else {
        toward.signum()
    };
    let repeated = before.len() >= 2 && before[before.len() - 2] == previous;
    let roll = rng.next_f64();
    let moved = if roll < 0.12 && !repeated {
        0
    } else if roll < 0.82 {
        direction
    } else if roll < 0.94 {
        2 * direction
    } else {
        -direction
    };
    palette.at(from + moved)
}
