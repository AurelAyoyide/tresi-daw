//! Plugg et rage : une base de trap plus brillante et plus électronique, à mi-vitesse, des accords de synthé larges et
//! tenus, une mélodie vive qui tient ses notes, une 808 lourde qui glisse. Les suites, la disposition des accords et le
//! tempo viennent du moteur 47 (profil plugg / rage, tempo jusqu'à 170 BPM au moteur 47) ; le ressenti de la mélodie
//! est celui du moteur 41, mesuré à 150 BPM (RAPPORT-RESSENTI-MELODIES.md du projet web).

use tresi_rhythm::Style as Rhythm;
use tresi_session::layer::Role;
use tresi_theory::chord::ChordKind::{Major, Major7, Minor, Minor7};
use tresi_theory::scale::ScaleId;

use super::shared::{BASS, COUNTER, UNMEASURED_FEEL, UNMEASURED_PHRASING};
use super::steps::{on, role};
use crate::record::{
    ChordPace, Family, GrooveSpec, Maturity, MelodyFeel, Progression, Provenance, Span, Style, VoicingSpec,
};

use Provenance::{Convention, Measured};

/// La fiche du plugg et de la rage.
pub static RAGE: Style = Style {
    name: "rage",
    label: "Plugg / Rage",
    family: Family::Trap,
    maturity: Maturity::Unfinished,
    // Tempos de la rythmique rage 1 (pas finie) ; pas de swing.
    groove: GrooveSpec {
        rhythm: Rhythm::Rage,
        swing: Span { min: 50, max: 50 },
    },
    // Moteur 47 : des suites majeures et mineures à poids égal ; la pentatonique mineure est une convention.
    scales: &[(ScaleId::Major, 2), (ScaleId::Minor, 2), (ScaleId::MinPenta, 1)],
    progressions: &[
        Progression {
            name: "axis",
            scale: ScaleId::Major,
            chords: &[on(0, Major), on(4, Major), on(5, Minor), on(3, Major)],
            weight: 3,
        },
        Progression {
            name: "minor_lift",
            scale: ScaleId::Minor,
            chords: &[on(0, Minor), on(5, Major), on(2, Major), on(6, Major)],
            weight: 3,
        },
        Progression {
            name: "climb",
            scale: ScaleId::Major,
            chords: &[on(0, Major), on(2, Minor), on(3, Major), on(4, Major)],
            weight: 2,
        },
        Progression {
            name: "dream",
            scale: ScaleId::Major,
            chords: &[on(0, Major7), on(5, Minor7), on(3, Major7), on(4, Major)],
            weight: 2,
        },
        Progression {
            name: "sixth_first",
            scale: ScaleId::Major,
            chords: &[on(5, Minor), on(3, Major), on(0, Major), on(4, Major)],
            weight: 3,
        },
    ],
    // Moteur 47, « empilements de synthés larges » : 3 à 4 voix autour du mi bémol 3 sur 26 demi-tons, peu de
    // couleurs ajoutées. Tenus comme des nappes (convention : le moteur 47 les jouait en nappe).
    // Un accord par mesure de mélodie : convention du moteur 47, pas encore mesurée pour ce style.
    chord_pace: &[(ChordPace::MelodyBar, 1)],
    voicing: VoicingSpec {
        voices: Span { min: 3, max: 4 },
        extension_chance: 0.1,
        omit_chance: 0.06,
        dyad_chance: 0.03,
        center: 63,
        max_spread: 26,
        held: true,
        provenance: Measured,
    },
    // Moteur 41, mesuré à 150 BPM : 1,27 attaque par seconde, 0,47 s de durée médiane, 14 % de croches, 20 % de notes
    // longues : une mélodie qui tient ses notes, plus que la trap.
    melody: MelodyFeel {
        attacks_per_second: 1.27,
        median_seconds: 0.47,
        short_percent: 14,
        long_percent: 20,
        provenance: Measured,
        ..UNMEASURED_FEEL
    },
    // Moteur 47, famille « double croche » : comme la trap (convention, à l'écoute).
    phrasing: UNMEASURED_PHRASING,
    // Moteur 47 : le plugg et la rage sont dans le profil de jeu « dry » (mélodie droite), la 808 glisse.
    play: crate::play::RAP,
    roles: &[
        role(Role::Lead, 1.0, (67, 91), (1.0, 2.5), Convention),
        role(Role::Chords, 1.0, (50, 77), (0.5, 1.0), Convention),
        COUNTER,
        role(Role::Pad, 0.6, (52, 81), (0.25, 1.0), Convention),
        role(Role::Arp, 0.4, (64, 88), (4.0, 8.0), Convention),
        role(Role::Double, 0.4, (79, 103), (1.0, 2.5), Convention),
        BASS,
    ],
    doc: "docs/rythmes/RAGE.md",
};
