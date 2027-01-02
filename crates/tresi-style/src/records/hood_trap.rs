//! Hood trap : la batterie du hood trap 4 (165 BPM, 82,5 ressentis). Les gammes, les suites d'accords, la nappe et
//! la boucle de la mélodie sont mesurées sur les 9 boucles de mélodie « Hoodtrapper » d'ELYSIUM (`JSewell` Beats,
//! audio, 140 à 161 BPM, `docs/rythmes/HOOD-TRAP.md`) ; le reste reprend la fiche de la trap, à régler à l'écoute.

use tresi_rhythm::Style as Rhythm;
use tresi_session::layer::Role;
use tresi_theory::chord::ChordKind::{Major, Minor};
use tresi_theory::scale::ScaleId;

use super::shared::{
    BASS, CHORDS, COUNTER, DARK_TURNAROUND, DOUBLE, LEAD, MINOR_CADENCE, TRAP_VOICING, UNMEASURED_FEEL,
};
use super::steps::{on, role};
use crate::record::PhraseForm::{AaabClose, AabaClose, AbAbClose, Abac};
use crate::record::{
    ChordPace, Family, GrooveSpec, Maturity, Phrasing, Progression, Provenance, Pulse, Span, Style, VoicingSpec,
};

use Provenance::{Convention, Measured};

/// La fiche du hood trap.
pub static HOOD_TRAP: Style = Style {
    name: "hoodtrap",
    label: "Hood trap",
    family: Family::Trap,
    maturity: Maturity::Unfinished,
    // Tempos de la rythmique hood trap (les boucles audio de JSewell de 158 à 167 BPM) ; pas de swing.
    groove: GrooveSpec {
        rhythm: Rhythm::HoodTrap,
        swing: Span { min: 50, max: 50 },
    },
    // Mesuré : les 9 boucles jouent la seconde mineure (le bII du phrygien), 7 sur 9 le triton aussi ; aucune
    // n'est en majeur.
    scales: &[(ScaleId::Phrygian, 3), (ScaleId::Harmonic, 1), (ScaleId::Minor, 1)],
    progressions: &[
        // Le i et le bII qui alternent : les 9 boucles reviennent toutes sur un motif d'une ou deux mesures.
        Progression {
            name: "phrygian_sway",
            scale: ScaleId::Phrygian,
            chords: &[on(0, Minor), on(1, Major), on(0, Minor), on(1, Major)],
            weight: 2,
        },
        Progression {
            name: "phrygian_fall",
            scale: ScaleId::Phrygian,
            chords: &[on(0, Minor), on(1, Major), on(6, Minor), on(1, Major)],
            weight: 1,
        },
        DARK_TURNAROUND,
        MINOR_CADENCE,
    ],
    // Un accord par mesure de mélodie : convention du moteur 47, pas encore mesurée pour ce style.
    chord_pace: &[(ChordPace::MelodyBar, 1)],
    voicing: VoicingSpec {
        provenance: Convention,
        ..TRAP_VOICING
    },
    melody: UNMEASURED_FEEL,
    // Moteur 47, famille « double croche » : formes de boucle et pulsation de la mélodie (convention, à l'écoute).
    phrasing: Phrasing {
        // Mesuré : 7 boucles sur 9 répètent un motif d'une ou deux mesures (ressemblance d'une mesure à l'autre de
        // 0,94 à 1) : la boucle sur deux mesures (A B A B') d'abord. Pas d'ostinato : celui du moteur est
        // l'arpège rapide de la UK drill, alors que ces boucles sont des sons tenus.
        forms: &[(AbAbClose, 3), (AaabClose, 2), (AabaClose, 1), (Abac, 1)],
        pulse: Pulse::Sixteenth,
        ostinato_percent: 0,
        provenance: Convention,
    },
    play: crate::play::RAP,
    roles: &[
        LEAD,
        CHORDS,
        COUNTER,
        // Mesuré : 7 boucles sur 9 sont un son tenu (nappe, cordes, chœur) plus qu'une suite de notes piquées.
        role(Role::Pad, 0.8, (48, 79), (0.25, 1.0), Measured),
        role(Role::Arp, 0.15, (64, 88), (4.0, 8.0), Convention),
        DOUBLE,
        BASS,
    ],
    doc: "docs/rythmes/HOOD-TRAP.md",
};
