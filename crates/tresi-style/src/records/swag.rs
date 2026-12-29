//! 2000s swag, le son des tutos de prodbycircus (Lil Tecca) : des accords mineurs en stabs courts qui suivent le
//! kick, un lead court en pentatonique mineure entre les stabs, une contre-mélodie qui reprend un bout du lead une
//! octave plus haut, un rhodes qui rejoue les accords, une 808 courte. Les gammes et les accords sont lus dans le
//! tuto Circus « 2000s swag » (`TQVS2ktgKqM`) et le beat de shonci et Mayze (`docs/rythmes/RAP-2000.md`) ; les
//! nombres du ressenti de la mélodie sont des conventions, à régler à l'écoute.

use tresi_session::groove::Feel;
use tresi_session::layer::Role;
use tresi_theory::chord::ChordKind::{Major, Minor};
use tresi_theory::scale::ScaleId;

use super::steps::{on, role};
use crate::record::PhraseForm::{Aaaa, AabaClose, Aabb, AbAbVaried, Abab};
use crate::record::{
    ChordPace, Family, GrooveSpec, Maturity, MelodyFeel, Phrasing, Progression, Provenance, Pulse, Span, Style, Touch,
    VoicingSpec,
};

use Provenance::{Convention, Measured};

/// La fiche du 2000s swag.
pub static SWAG: Style = Style {
    name: "swag",
    label: "2000s swag",
    family: Family::Rap2000,
    maturity: Maturity::Unfinished,
    // Tempos de la rythmique swag 3 (six modèles, de 93 à 109 BPM mesurés) ; le swing va de droit (Circus) à 62 %
    // (« 90s swag », swing poussé).
    groove: GrooveSpec {
        tempo: Span { min: 68, max: 112 },
        default_tempo: 104,
        feel: Feel::Normal,
        swing: Span { min: 50, max: 62 },
    },
    // Lu dans le tuto Circus : do dièse mineur naturel, le lead en pentatonique mineure ; shonci : do mineur.
    scales: &[(ScaleId::Minor, 5), (ScaleId::MinPenta, 2), (ScaleId::Phrygian, 2)],
    progressions: &[
        // Tuto Circus : do dièse mineur, fa dièse mineur, ré majeur (le II bémol, qui est dans le phrygien).
        Progression {
            name: "circus_stabs",
            scale: ScaleId::Phrygian,
            chords: &[on(0, Minor), on(3, Minor), on(1, Major), on(0, Minor)],
            weight: 3,
        },
        // shonci et Mayze : stabs mineurs, la suite monte d'une quinte.
        Progression {
            name: "fifth_up",
            scale: ScaleId::Minor,
            chords: &[on(0, Minor), on(0, Minor), on(4, Minor), on(4, Minor)],
            weight: 2,
        },
        // Convention : la boucle mineure des beats de l'époque (i, iv, VI, v).
        Progression {
            name: "minor_loop",
            scale: ScaleId::Minor,
            chords: &[on(0, Minor), on(3, Minor), on(5, Major), on(4, Minor)],
            weight: 2,
        },
    ],
    // Un accord par mesure de batterie, rejoué en stabs sur le kick.
    chord_pace: &[(ChordPace::DrumBar, 1)],
    // Des accords de trois notes, sans extension, courts (stabs) : convention d'après le tuto Circus.
    voicing: VoicingSpec {
        voices: Span { min: 3, max: 4 },
        extension_chance: 0.1,
        omit_chance: 0.05,
        dyad_chance: 0.0,
        center: 60,
        max_spread: 19,
        held: false,
        provenance: Convention,
    },
    melody: MelodyFeel {
        attacks_per_second: 1.8,
        median_seconds: 0.24,
        short_percent: 60,
        long_percent: 0,
        run_percent: 20,
        half_time_from_bpm: None,
        rhythm_loop_percent: 25,
        kept_rhythm_percent: 10,
        literal_repeat_percent: 0,
        transposed_repeat_percent: 0,
        held_tension_percent: 0,
        touch: Touch::STEADY,
        provenance: Convention,
    },
    // Les shakers qui rebondissent sont en doubles croches : la mélodie suit cette pulsation.
    phrasing: Phrasing {
        forms: &[(Abab, 3), (Aabb, 2), (AbAbVaried, 2), (Aaaa, 1), (AabaClose, 1)],
        pulse: Pulse::Sixteenth,
        ostinato_percent: 0,
        provenance: Convention,
    },
    play: crate::play::RAP,
    roles: &[
        role(Role::Lead, 1.0, (67, 91), (2.0, 4.0), Convention),
        // Les stabs suivent le kick : deux ou trois par mesure (0, 10 puis 0, 6 dans le tuto Circus).
        role(Role::Chords, 1.0, (48, 72), (2.0, 3.0), Measured),
        // Un bout du lead décalé, une octave plus haut (tuto Circus).
        role(Role::Counter, 0.6, (72, 96), (1.0, 3.0), Measured),
        // Le rhodes qui rejoue les accords, décalés et arpégés.
        role(Role::Pad, 0.4, (48, 76), (0.5, 2.0), Convention),
        role(Role::Arp, 0.3, (64, 88), (4.0, 8.0), Convention),
        role(Role::Double, 0.3, (79, 103), (2.0, 4.0), Convention),
        // La 808 courte, qui recopie le kick (tuto Circus).
        role(Role::Bass, 1.0, (24, 50), (2.0, 4.0), Measured),
    ],
    doc: "docs/rythmes/RAP-2000.md",
};
