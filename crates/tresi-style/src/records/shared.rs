//! Ce que plusieurs fiches partagent : des suites d'accords, et la base de la trap. Une fiche ne réécrit que ce qui la
//! distingue.

use tresi_session::layer::Role;
use tresi_theory::chord::ChordKind::{Dominant7, Major, Minor};
use tresi_theory::scale::ScaleId;

use super::steps::{borrowed, on, role};
use crate::record::PhraseForm::{AaabClose, AabaClose, Aabc, AbAbClose, Abac};
use crate::record::Provenance::Convention;
use crate::record::{MelodyFeel, Phrasing, Progression, Pulse, RoleSpec, Span, Touch, VoicingSpec};

/// i, VI, III, VII.
pub const DARK_TURNAROUND: Progression = Progression {
    name: "dark_turnaround",
    scale: ScaleId::Minor,
    chords: &[on(0, Minor), on(5, Major), on(2, Major), on(6, Major)],
    weight: 1,
};

/// i, VII, VI, puis la dominante empruntée.
pub const MINOR_CADENCE: Progression = Progression {
    name: "minor_cadence",
    scale: ScaleId::Minor,
    chords: &[on(0, Minor), on(6, Major), on(5, Major), borrowed(4, Dominant7)],
    weight: 1,
};

/// Le II majeur emprunté au lydien.
pub const LYDIAN_LIFT: Progression = Progression {
    name: "lydian_lift",
    scale: ScaleId::Major,
    chords: &[on(0, Major), borrowed(1, Major), on(3, Major), on(0, Major)],
    weight: 1,
};

/// La disposition des accords mesurée pour la trap (moteur 44, voir `trap.rs`), en convention pour ses cousines.
pub const TRAP_VOICING: VoicingSpec = VoicingSpec {
    voices: Span { min: 3, max: 5 },
    extension_chance: 0.62,
    omit_chance: 0.08,
    dyad_chance: 0.03,
    center: 57,
    max_spread: 28,
    held: true,
    provenance: Convention,
};

/// Le ressenti d'une cousine de la trap dont la mélodie n'est pas mesurée : celui de la trap au moteur 41 (145 BPM).
pub const UNMEASURED_FEEL: MelodyFeel = MelodyFeel {
    attacks_per_second: 1.24,
    median_seconds: 0.3,
    short_percent: 40,
    long_percent: 6,
    // PAS FINI : pas de trait, ses phrases ont trop peu de notes (un trait en laisse au moins deux libres) ;
    // toutes les vraies mélodies mesurées en enchaînent, à revoir avec une source sûre de ce style
    run_percent: 0,
    half_time_from_bpm: Some(115),
    // pas mesuré : la réponse et la phrase nouvelle tirent leur propre rythme
    rhythm_loop_percent: 0,
    kept_rhythm_percent: 0,
    // pas mesuré : une reprise sur d'autres accords recale ses appuis
    literal_repeat_percent: 0,
    transposed_repeat_percent: 0,
    held_tension_percent: 0,
    touch: Touch::STEADY,
    provenance: Convention,
};

/// Moteur 47, famille « double croche » : formes et pulsation d'une cousine de la trap pas mesurée.
pub const UNMEASURED_PHRASING: Phrasing = Phrasing {
    forms: &[(AaabClose, 3), (AabaClose, 2), (AbAbClose, 2), (Aabc, 1), (Abac, 1)],
    pulse: Pulse::Sixteenth,
    ostinato_percent: 0,
    provenance: Convention,
};

/// La mélodie principale de la trap.
pub const LEAD: RoleSpec = role(Role::Lead, 1.0, (67, 91), (1.5, 3.0), Convention);
/// Ses accords.
pub const CHORDS: RoleSpec = role(Role::Chords, 1.0, (43, 71), (0.5, 1.0), Convention);
/// Sa contre-mélodie.
pub const COUNTER: RoleSpec = role(Role::Counter, 0.5, (60, 84), (0.5, 2.0), Convention);
/// Sa nappe.
pub const PAD: RoleSpec = role(Role::Pad, 0.4, (48, 79), (0.25, 1.0), Convention);
/// Son arpège.
pub const ARP: RoleSpec = role(Role::Arp, 0.3, (64, 88), (4.0, 8.0), Convention);
/// La doublure de sa mélodie.
pub const DOUBLE: RoleSpec = role(Role::Double, 0.5, (79, 103), (1.5, 3.0), Convention);
/// Sa 808.
pub const BASS: RoleSpec = role(Role::Bass, 1.0, (24, 52), (1.0, 6.0), Convention);
