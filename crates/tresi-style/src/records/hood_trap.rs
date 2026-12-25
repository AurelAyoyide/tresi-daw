//! Hood trap : la base de la trap d'Atlanta sur la batterie du hood trap 3 (165 BPM, 82,5 ressentis). Seule la
//! rythmique est mesurée (`docs/rythmes/HOOD-TRAP.md`) ; tout ce qui touche à la mélodie reprend la fiche de la trap,
//! et devient donc une convention pour ce style, à régler à l'écoute.

use tresi_session::groove::Feel;
use tresi_session::layer::Role;
use tresi_theory::chord::ChordKind::{Dominant7, Major, Minor};
use tresi_theory::scale::ScaleId;

use super::steps::{borrowed, on, role};
use crate::record::PhraseForm::{AaabClose, AabaClose, Aabc, AbAbClose, Abac};
use crate::record::{
    ChordPace, Family, GrooveSpec, Maturity, MelodyFeel, Phrasing, Progression, Provenance, Pulse, Span, Style, Touch,
    VoicingSpec,
};

use Provenance::Convention;

/// La fiche du hood trap.
pub static HOOD_TRAP: Style = Style {
    name: "hoodtrap",
    label: "Hood trap",
    family: Family::Trap,
    maturity: Maturity::Unfinished,
    // Tempos de la rythmique hood trap (les boucles audio de JSewell de 158 à 167 BPM) ; pas de swing.
    groove: GrooveSpec {
        tempo: Span { min: 140, max: 180 },
        default_tempo: 165,
        feel: Feel::HalfTime,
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
    progressions: &[
        Progression {
            name: "dark_turnaround",
            scale: ScaleId::Minor,
            chords: &[on(0, Minor), on(5, Major), on(2, Major), on(6, Major)],
            weight: 1,
        },
        Progression {
            name: "minor_cadence",
            scale: ScaleId::Minor,
            chords: &[on(0, Minor), on(6, Major), on(5, Major), borrowed(4, Dominant7)],
            weight: 1,
        },
        // Le II majeur emprunté au lydien.
        Progression {
            name: "lydian_lift",
            scale: ScaleId::Major,
            chords: &[on(0, Major), borrowed(1, Major), on(3, Major), on(0, Major)],
            weight: 1,
        },
    ],
    // Un accord par mesure de mélodie : convention du moteur 47, pas encore mesurée pour ce style.
    chord_pace: &[(ChordPace::MelodyBar, 1)],
    voicing: VoicingSpec {
        voices: Span { min: 3, max: 5 },
        extension_chance: 0.62,
        omit_chance: 0.08,
        dyad_chance: 0.03,
        center: 57,
        max_spread: 28,
        held: true,
        provenance: Convention,
    },
    // Le ressenti de la mélodie de la trap (moteur 41, mesuré à 145 BPM), pas mesuré pour le hood trap.
    melody: MelodyFeel {
        attacks_per_second: 1.24,
        median_seconds: 0.3,
        short_percent: 40,
        long_percent: 6,
        // PAS FINI : pas de trait, ses phrases ont trop peu de notes (un trait en laisse au moins deux libres) ;
        // toutes les vraies mélodies mesurées en enchaînent, à revoir avec une source sûre de ce style
        run_percent: 0,
        half_time_from_bpm: Some(115),
        // pas mesuré : la réponse et la phrase nouvelle tirent leur propre rythme, comme avant
        rhythm_loop_percent: 0,
        kept_rhythm_percent: 0,
        // pas mesuré : une reprise sur d'autres accords recale ses appuis, comme avant
        literal_repeat_percent: 0,
        transposed_repeat_percent: 0,
        held_tension_percent: 0,
        touch: Touch::STEADY,
        provenance: Convention,
    },
    // Moteur 47, famille « double croche » : formes de boucle et pulsation de la mélodie (convention, à l'écoute).
    phrasing: Phrasing {
        forms: &[(AaabClose, 3), (AabaClose, 2), (AbAbClose, 2), (Aabc, 1), (Abac, 1)],
        pulse: Pulse::Sixteenth,
        ostinato_percent: 0,
        provenance: Convention,
    },
    play: crate::play::RAP,
    roles: &[
        role(Role::Lead, 1.0, (67, 91), (1.5, 3.0), Convention),
        role(Role::Chords, 1.0, (43, 71), (0.5, 1.0), Convention),
        role(Role::Counter, 0.5, (60, 84), (0.5, 2.0), Convention),
        role(Role::Pad, 0.4, (48, 79), (0.25, 1.0), Convention),
        role(Role::Arp, 0.3, (64, 88), (4.0, 8.0), Convention),
        role(Role::Double, 0.5, (79, 103), (1.5, 3.0), Convention),
        role(Role::Bass, 1.0, (24, 52), (1.0, 6.0), Convention),
    ],
    doc: "docs/rythmes/HOOD-TRAP.md",
};
