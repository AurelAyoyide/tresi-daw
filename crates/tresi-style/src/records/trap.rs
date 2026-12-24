//! Trap d'Atlanta : à mi-vitesse, des accords tenus et ouverts, une mélodie espacée qui laisse la place à la voix, une
//! 808 tenue jusqu'à la note suivante. Les suites et les gammes viennent du moteur 47 (profil trap) ; la disposition
//! des accords a été mesurée au moteur 44 sur 8 boucles de trap (RAPPORT-MIDI-ACCORDS.md du projet web) ; le ressenti
//! de la mélodie est celui du moteur 41 (RAPPORT-RESSENTI-MELODIES.md).

use tresi_session::groove::Feel;
use tresi_session::layer::Role;
use tresi_theory::chord::ChordKind::{Dominant7, Major, Minor};
use tresi_theory::scale::ScaleId;

use super::steps::{borrowed, on, role};
use crate::record::PhraseForm::{Aaaa, AaabClose, Aabb, Aabc, AbAbClose, AbAbVaried, Abab, Abcb};
use crate::record::{
    ChordPace, Family, GrooveSpec, Maturity, MelodyFeel, Phrasing, Progression, Provenance, Pulse, Span, Style,
    VoicingSpec,
};

use Provenance::{Convention, Measured};

/// La fiche de la trap.
pub static TRAP: Style = Style {
    name: "trap",
    label: "Trap",
    family: Family::Trap,
    maturity: Maturity::Unfinished,
    // Tempos de la rythmique trap 4 (validée à l'écoute) ; pas de swing.
    groove: GrooveSpec {
        tempo: Span { min: 130, max: 160 },
        default_tempo: 140,
        feel: Feel::HalfTime,
        swing: Span { min: 50, max: 50 },
    },
    // Mesuré le 2026-12-24 sur les 100 mélodies du kit Infrared de JRHITMAKER (trap d'Atlanta, 140 BPM,
    // `docs/mesures/JRHITMAKER.md`) : mineur 47 %, phrygien 26 %, majeur 14 %, mineur harmonique 13 %. La pentatonique
    // mineure tient dans le mineur et ne se sépare pas à la mesure : son petit poids est une convention.
    scales: &[
        (ScaleId::Minor, 9),
        (ScaleId::Phrygian, 5),
        (ScaleId::Harmonic, 3),
        (ScaleId::MinPenta, 1),
        (ScaleId::Major, 3),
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
    // Mesuré au moteur 44 : 3 à 5 voix sur une vingtaine de demi-tons, une septième ou une neuvième dans environ deux
    // accords sur trois, tenus (une attaque par accord).
    // Mesuré le 2026-12-24 sur les 100 mélodies de JRHITMAKER (docs/mesures/MELODIES-REPRISES.md) : la suite revient
    // toutes les 1, 2 ou 4 mesures dans 66 % des boucles (hors accord unique), toutes les 8 dans 24 %, un seul accord
    // dans 10 %.
    chord_pace: &[
        (ChordPace::DrumBar, 66),
        (ChordPace::MelodyBar, 24),
        (ChordPace::Held, 10),
    ],
    voicing: VoicingSpec {
        voices: Span { min: 3, max: 5 },
        extension_chance: 0.62,
        omit_chance: 0.08,
        dyad_chance: 0.03,
        center: 57,
        max_spread: 28,
        held: true,
        provenance: Measured,
    },
    // Moteur 41, mesuré à 145 BPM : 1,24 attaque par seconde, 0,3 s de durée médiane, 40 % de croches, 6 % de notes longues.
    melody: MelodyFeel {
        attacks_per_second: 1.24,
        median_seconds: 0.3,
        short_percent: 40,
        long_percent: 6,
        half_time_from_bpm: Some(115),
        provenance: Measured,
    },
    // Formes de boucle mesurées le 2026-12-24 sur les 100 mélodies de JRHITMAKER, par phrases de deux mesures
    // (docs/mesures/MELODIES-REPRISES.md) : A B A' B' 40, A B A B 24, A A B B 19, A B C B 6, A A A A 4, A A B C 3,
    // A B A C 1, A A A B 1. La pulsation reste celle du moteur 47 (famille « double croche »).
    phrasing: Phrasing {
        forms: &[
            (AbAbVaried, 40),
            (Abab, 24),
            (Aabb, 19),
            (Abcb, 6),
            (Aaaa, 4),
            (Aabc, 3),
            (AbAbClose, 1),
            (AaabClose, 1),
        ],
        pulse: Pulse::Sixteenth,
        provenance: Measured,
    },
    play: crate::play::RAP,
    roles: &[
        role(Role::Lead, 1.0, (67, 91), (1.5, 3.0), Measured),
        role(Role::Chords, 1.0, (43, 71), (0.5, 1.0), Measured),
        role(Role::Counter, 0.5, (60, 84), (0.5, 2.0), Convention),
        role(Role::Pad, 0.4, (48, 79), (0.25, 1.0), Convention),
        role(Role::Arp, 0.3, (64, 88), (4.0, 8.0), Convention),
        role(Role::Double, 0.5, (79, 103), (1.5, 3.0), Convention),
        role(Role::Bass, 1.0, (24, 52), (1.0, 6.0), Convention),
    ],
    doc: "docs/rythmes/TRAP.md",
};
