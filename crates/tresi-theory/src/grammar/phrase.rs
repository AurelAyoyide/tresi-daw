//! La phrase classique, la marche harmonique et l'accompagnement de piano.
//!
//! - la période : un antécédent qui s'arrête sur une demi-cadence (une question), un conséquent qui commence pareil et
//!   conclut sur une cadence parfaite (la réponse) ; la phrase de Mozart par excellence ;
//! - la phrase-phrase (sentence) : une idée de deux mesures, sa reprise, une continuation qui accélère, la cadence ;
//!   Beethoven l'aime ;
//! - la marche (séquence) : un motif d'accords répété à un autre degré (le cycle des quintes vi – ii – V – I,
//!   la descente par tierces) ;
//! - la basse d'Alberti : l'accord brisé grave, aigu, milieu, aigu, sous la mélodie de la main droite ; la valse :
//!   la basse, puis l'accord deux fois.

use super::cadence::Cadence;
use super::chord;
use super::inversion::SlashChord;
use crate::chord::{Chord, ChordKind, on_degree};
use crate::pitch::{Pitch, PitchClass};
use crate::scale::Scale;

/// Une forme de phrase.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PhraseForm {
    /// Antécédent et conséquent.
    Period,
    /// Idée, reprise, continuation, cadence.
    Sentence,
}

/// Une partie de phrase : son nom, ses mesures, la cadence qui la conclut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhrasePart {
    /// Son nom.
    pub name: &'static str,
    /// Ses mesures.
    pub bars: u8,
    /// La cadence qui la conclut, s'il y en a une.
    pub cadence: Option<Cadence>,
}

const fn part(name: &'static str, bars: u8, cadence: Option<Cadence>) -> PhrasePart {
    PhrasePart { name, bars, cadence }
}

const PERIOD: [PhrasePart; 2] = [
    part("antécédent", 4, Some(Cadence::Half)),
    part("conséquent", 4, Some(Cadence::Authentic)),
];

const SENTENCE: [PhrasePart; 4] = [
    part("idée", 2, None),
    part("reprise de l'idée", 2, None),
    part("continuation", 2, None),
    part("cadence", 2, Some(Cadence::Authentic)),
];

/// Les parties d'une phrase de huit mesures de forme `form`.
#[must_use]
pub const fn parts(form: PhraseForm) -> &'static [PhrasePart] {
    match form {
        PhraseForm::Period => &PERIOD,
        PhraseForm::Sentence => &SENTENCE,
    }
}

/// Une marche harmonique.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sequence {
    /// Les fondamentales descendent de quinte : I – IV – vii – iii – vi – ii – V – I.
    DescendingFifths,
    /// Les fondamentales descendent de tierce : I – vi – IV – ii.
    DescendingThirds,
    /// Les fondamentales montent par degré : I – ii – iii – IV.
    AscendingSteps,
}

/// `len` accords de trois sons de `scale` sur `tonic`, en marche `sequence` depuis le degré `start`.
#[must_use]
pub fn sequence(scale: &Scale, tonic: PitchClass, sequence: Sequence, start: usize, len: usize) -> Vec<Chord> {
    let step = match sequence {
        Sequence::DescendingFifths => 3,
        Sequence::DescendingThirds => 5,
        Sequence::AscendingSteps => 1,
    };
    (0..len)
        .map(|i| on_degree(scale, tonic, (start + i * step) % scale.len().max(1), 3))
        .collect()
}

/// La basse d'Alberti d'un accord de trois notes : grave, aigu, milieu, aigu.
#[must_use]
pub fn alberti(low: Pitch, middle: Pitch, high: Pitch) -> [Pitch; 4] {
    [low, high, middle, high]
}

/// La valse sur trois temps : la basse seule, puis les notes de l'accord deux fois.
#[must_use]
pub fn waltz(bass: Pitch, chord: &[Pitch]) -> [Vec<Pitch>; 3] {
    [vec![bass], chord.to_vec(), chord.to_vec()]
}

/// La quarte et sixte de cadence : l'accord de tonique sur sa quinte (I64), juste avant la dominante ; elle retarde la
/// cadence et la rend solennelle (le soliste du concerto y place sa cadence).
#[must_use]
pub fn cadential_six_four(tonic: PitchClass, minor: bool) -> SlashChord {
    let kind = if minor { ChordKind::Minor } else { ChordKind::Major };
    SlashChord {
        chord: chord(tonic, kind),
        bass: tonic.transpose(7),
    }
}

/// La pédale : chaque accord de `chords` posé sur la même basse `bass`, tenue sous eux (pédale de tonique ou de
/// dominante, l'attente avant la fin d'une fugue, la nappe grave de la musique de film).
#[must_use]
pub fn pedal(bass: PitchClass, chords: &[Chord]) -> Vec<SlashChord> {
    chords.iter().map(|c| SlashChord { chord: c.clone(), bass }).collect()
}
