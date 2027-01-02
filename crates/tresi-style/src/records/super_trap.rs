//! Super trap : la base de la trap d'Atlanta sur la batterie de la super trap 1 (144 BPM). Seule la rythmique est
//! mesurée, sur un seul kit (`docs/rythmes/SUPER-TRAP.md`) ; tout ce qui touche à la mélodie reprend la fiche du hood
//! trap (celle de la trap, en convention), à régler à l'écoute.

use tresi_rhythm::Style as Rhythm;
use tresi_theory::scale::ScaleId;

use super::shared::{
    ARP, BASS, CHORDS, COUNTER, DARK_TURNAROUND, DOUBLE, LEAD, LYDIAN_LIFT, MINOR_CADENCE, PAD, TRAP_VOICING,
    UNMEASURED_FEEL, UNMEASURED_PHRASING,
};
use crate::record::{ChordPace, Family, GrooveSpec, Maturity, Provenance, Span, Style, VoicingSpec};

use Provenance::Convention;

/// La fiche de la super trap.
pub static SUPER_TRAP: Style = Style {
    name: "supertrap",
    label: "Super trap",
    family: Family::Trap,
    maturity: Maturity::Unfinished,
    // Tempos de la rythmique super trap 1 (pas encore écoutée) ; pas de swing.
    groove: GrooveSpec {
        rhythm: Rhythm::SuperTrap,
        swing: Span { min: 50, max: 50 },
    },
    // Les gammes, les suites et la disposition des accords de la trap.
    scales: &[
        (ScaleId::Minor, 2),
        (ScaleId::Phrygian, 1),
        (ScaleId::Harmonic, 1),
        (ScaleId::MinPenta, 1),
        (ScaleId::Major, 1),
    ],
    progressions: &[DARK_TURNAROUND, MINOR_CADENCE, LYDIAN_LIFT],
    // Un accord par mesure de mélodie : convention du moteur 47, pas encore mesurée pour ce style.
    chord_pace: &[(ChordPace::MelodyBar, 1)],
    voicing: VoicingSpec {
        provenance: Convention,
        ..TRAP_VOICING
    },
    melody: UNMEASURED_FEEL,
    // Moteur 47, famille « double croche » : formes de boucle et pulsation de la mélodie (convention, à l'écoute).
    phrasing: UNMEASURED_PHRASING,
    play: crate::play::RAP,
    roles: &[LEAD, CHORDS, COUNTER, PAD, ARP, DOUBLE, BASS],
    doc: "docs/rythmes/SUPER-TRAP.md",
};
