//! Les tessitures : ce que chaque instrument et chaque voix peut jouer (l'étendue), et ce qu'il joue bien (le
//! registre aisé), en notes MIDI réelles (le son entendu). Les instruments transpositeurs (clarinette en si♭,
//! trompette, cor en fa, saxophones, guitare, contrebasse) s'écrivent plus haut qu'ils ne sonnent.
//!
//! Valeurs des traités d'orchestration d'usage (Adler, *The Study of Orchestration*) ; le registre aisé laisse de
//! côté les notes extrêmes, que l'arrangeur réserve aux effets.

use crate::pitch::Pitch;

/// Un instrument ou une voix.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[expect(missing_docs, reason = "chaque variante porte le nom de son instrument")]
pub enum Instrument {
    Piano,
    Violin,
    Viola,
    Cello,
    DoubleBass,
    Flute,
    Oboe,
    Clarinet,
    Bassoon,
    Horn,
    Trumpet,
    Trombone,
    Tuba,
    AltoSax,
    TenorSax,
    Guitar,
    BassGuitar,
    Bass808,
    Soprano,
    Alto,
    Tenor,
    Baritone,
    BassVoice,
}

impl Instrument {
    /// Tous les instruments et toutes les voix.
    pub const ALL: [Self; 23] = [
        Self::Piano,
        Self::Violin,
        Self::Viola,
        Self::Cello,
        Self::DoubleBass,
        Self::Flute,
        Self::Oboe,
        Self::Clarinet,
        Self::Bassoon,
        Self::Horn,
        Self::Trumpet,
        Self::Trombone,
        Self::Tuba,
        Self::AltoSax,
        Self::TenorSax,
        Self::Guitar,
        Self::BassGuitar,
        Self::Bass808,
        Self::Soprano,
        Self::Alto,
        Self::Tenor,
        Self::Baritone,
        Self::BassVoice,
    ];
}

/// Ce qu'un instrument joue : l'étendue, le registre aisé, la transposition d'écriture (en demi-tons, l'écrit moins
/// le réel).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Compass {
    /// La note la plus grave et la plus aiguë jouables.
    pub range: (u8, u8),
    /// Le registre où l'instrument sonne bien.
    pub comfortable: (u8, u8),
    /// L'écart entre la note écrite et la note entendue.
    pub transposition: i8,
}

const fn c(low: u8, high: u8, easy_low: u8, easy_high: u8, transposition: i8) -> Compass {
    Compass {
        range: (low, high),
        comfortable: (easy_low, easy_high),
        transposition,
    }
}

/// La tessiture de `instrument`.
#[must_use]
pub const fn compass(instrument: Instrument) -> Compass {
    use Instrument as I;
    match instrument {
        I::Piano => c(21, 108, 36, 96, 0),
        I::Violin => c(55, 103, 55, 88, 0),
        I::Viola => c(48, 91, 48, 81, 0),
        I::Cello => c(36, 76, 36, 69, 0),
        I::DoubleBass => c(28, 67, 28, 55, 12),
        I::Flute => c(60, 96, 62, 91, 0),
        I::Oboe => c(58, 91, 60, 84, 0),
        I::Clarinet => c(50, 94, 52, 86, 2),
        I::Bassoon => c(34, 75, 36, 70, 0),
        I::Horn => c(34, 77, 41, 72, 7),
        I::Trumpet => c(54, 82, 57, 79, 2),
        I::Trombone => c(40, 72, 43, 70, 0),
        I::Tuba => c(28, 58, 31, 55, 0),
        I::AltoSax => c(49, 81, 51, 77, 9),
        I::TenorSax => c(44, 76, 46, 72, 14),
        I::Guitar => c(40, 88, 40, 81, 12),
        I::BassGuitar => c(28, 67, 28, 60, 12),
        I::Bass808 => c(24, 48, 26, 43, 0),
        I::Soprano => c(60, 81, 62, 79, 0),
        I::Alto => c(53, 74, 55, 72, 0),
        I::Tenor => c(48, 69, 50, 67, 0),
        I::Baritone => c(43, 64, 45, 62, 0),
        I::BassVoice => c(40, 62, 41, 60, 0),
    }
}

/// Vrai si toutes les notes `pitches` sont jouables par `instrument`.
#[must_use]
pub fn playable(instrument: Instrument, pitches: &[Pitch]) -> bool {
    let (low, high) = compass(instrument).range;
    pitches.iter().all(|p| (low..=high).contains(&p.value()))
}

/// Vrai si toutes les notes `pitches` sont dans le registre aisé de `instrument`.
#[must_use]
pub fn comfortable(instrument: Instrument, pitches: &[Pitch]) -> bool {
    let (low, high) = compass(instrument).comfortable;
    pitches.iter().all(|p| (low..=high).contains(&p.value()))
}

/// La note écrite sur la partition de `instrument` pour la note entendue `sounding`.
#[must_use]
pub fn written(instrument: Instrument, sounding: Pitch) -> Option<Pitch> {
    sounding.transpose(i32::from(compass(instrument).transposition))
}
