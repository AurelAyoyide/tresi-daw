//! Boom bap des années 90 : un groove posé qui swingue, des septièmes poussiéreuses de jazz et de soul, une basse qui
//! suit la fondamentale. Les suites, les gammes et la disposition des accords viennent de la fiche du moteur 47
//! (boom bap mélodique) ; le ressenti de la mélodie est celui du moteur 41 (RAPPORT-RESSENTI-MELODIES.md).

use tresi_session::groove::Feel;
use tresi_session::layer::Role;
use tresi_theory::chord::ChordKind::{Dominant7, Major7, Minor7, Minor9};
use tresi_theory::scale::ScaleId;

use super::steps::{borrowed, on, role};
use crate::record::PhraseForm::{AaabClose, AabaClose, Aabc, AbAbClose, Abac};
use crate::record::{
    ChordPace, Family, GrooveSpec, Maturity, MelodyFeel, Phrasing, Progression, Provenance, Pulse, Span, Style, Touch,
    VoicingSpec,
};

use Provenance::{Convention, Measured};

/// La fiche du boom bap.
pub static BOOM_BAP: Style = Style {
    name: "boombap",
    label: "Boom bap",
    family: Family::BoomBap,
    maturity: Maturity::Unfinished,
    // Tempos et swing de la rythmique boom bap 2 (validée à l'écoute) : 51 à 58 % selon la graine.
    groove: GrooveSpec {
        tempo: Span { min: 80, max: 100 },
        default_tempo: 90,
        feel: Feel::Normal,
        swing: Span { min: 51, max: 58 },
    },
    // Chaque gamme pèse autant que ses suites d'accords dans la fiche du moteur 47 (trois en mineur).
    scales: &[(ScaleId::Minor, 3), (ScaleId::Dorian, 1), (ScaleId::Major, 1)],
    progressions: &[
        Progression {
            name: "two_five_one",
            scale: ScaleId::Major,
            chords: &[on(1, Minor7), on(4, Dominant7), on(0, Major7), on(0, Major7)],
            weight: 3,
        },
        Progression {
            name: "minor_turn",
            scale: ScaleId::Minor,
            chords: &[on(0, Minor7), on(3, Minor7), borrowed(4, Dominant7), on(0, Minor7)],
            weight: 3,
        },
        Progression {
            name: "dorian_vamp",
            scale: ScaleId::Dorian,
            chords: &[on(0, Minor7), on(3, Dominant7), on(0, Minor7), on(3, Dominant7)],
            weight: 3,
        },
        Progression {
            name: "minor_loop",
            scale: ScaleId::Minor,
            chords: &[on(0, Minor7), on(5, Major7), on(0, Minor7), on(5, Major7)],
            weight: 3,
        },
        Progression {
            name: "soul_descent",
            scale: ScaleId::Minor,
            chords: &[on(0, Minor9), on(6, Dominant7), on(5, Major7), on(4, Minor7)],
            weight: 2,
        },
    ],
    // « Septièmes poussiéreuses » de la fiche du moteur 47 : 3 ou 4 voix, souvent enrichies, rejouées.
    // Un accord par mesure de mélodie : convention du moteur 47, pas encore mesurée pour ce style.
    chord_pace: &[(ChordPace::MelodyBar, 1)],
    voicing: VoicingSpec {
        voices: Span { min: 3, max: 4 },
        extension_chance: 0.4,
        omit_chance: 0.1,
        dyad_chance: 0.06,
        center: 58,
        max_spread: 23,
        held: false,
        provenance: Convention,
    },
    // Moteur 41, mesuré à 90 BPM : 1,58 attaque par seconde, 0,34 s de durée médiane, 45 % de croches, 2 % de notes longues.
    melody: MelodyFeel {
        attacks_per_second: 1.58,
        median_seconds: 0.34,
        short_percent: 45,
        long_percent: 2,
        // pas de trait ajouté : la mélodie de boom bap est jugée « parfaite » à l'écoute (2026-12-26) et enchaîne
        // déjà des notes rapprochées sur la grille normale
        run_percent: 0,
        half_time_from_bpm: None,
        // pas mesuré : la réponse et la phrase nouvelle tirent leur propre rythme, comme avant
        rhythm_loop_percent: 0,
        kept_rhythm_percent: 0,
        // pas mesuré : une reprise sur d'autres accords recale ses appuis, comme avant
        literal_repeat_percent: 0,
        transposed_repeat_percent: 0,
        held_tension_percent: 0,
        touch: Touch::STEADY,
        provenance: Measured,
    },
    // Moteur 47, famille « en arrière du temps » : formes de boucle et pulsation de la mélodie (convention, à l'écoute).
    phrasing: Phrasing {
        forms: &[(AbAbClose, 2), (Aabc, 2), (Abac, 2), (AabaClose, 2), (AaabClose, 1)],
        pulse: Pulse::Laidback,
        ostinato_percent: 0,
        provenance: Convention,
    },
    play: crate::play::RAP,
    roles: &[
        // Environ 4 attaques par mesure à 90 BPM (mesuré, moteur 41).
        role(Role::Lead, 1.0, (62, 86), (3.0, 5.5), Measured),
        role(Role::Chords, 1.0, (47, 72), (2.0, 4.0), Convention),
        role(Role::Counter, 0.5, (60, 84), (0.5, 2.0), Convention),
        role(Role::Pad, 0.2, (48, 76), (0.25, 1.0), Convention),
        role(Role::Arp, 0.1, (64, 88), (4.0, 8.0), Convention),
        role(Role::Double, 0.2, (74, 98), (3.0, 5.5), Convention),
        role(Role::Bass, 1.0, (28, 55), (2.0, 6.0), Convention),
    ],
    doc: "docs/rythmes/BOOM-BAP.md",
};
