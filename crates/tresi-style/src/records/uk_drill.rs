//! UK drill (famille drill) : sombre, à mi-vitesse, des accords courts et froids, une 808 qui glisse. Les suites et les gammes
//! viennent du moteur 47 (profil drill) ; le ressenti de la mélodie est celui du moteur 41, mesuré
//! (docs du projet web : RAPPORT-RESSENTI-MELODIES.md).

use tresi_session::groove::Feel;
use tresi_session::layer::Role;
use tresi_theory::chord::ChordKind::{Dominant7, Major, Minor};
use tresi_theory::scale::ScaleId;

use super::steps::{borrowed, on, role};
use crate::record::PhraseForm::{Aaaa, Aabc, AbAbVaried, Abab, Abac, Abcb, Abcd};
use crate::record::{
    ChordPace, Family, GrooveSpec, Maturity, MelodyFeel, Phrasing, Progression, Provenance, Pulse, Span, Style, Touch,
    VoicingSpec,
};

use Provenance::{Convention, Measured};

/// La fiche de la UK drill.
pub static UK_DRILL: Style = Style {
    name: "ukdrill",
    label: "UK drill",
    family: Family::Drill,
    maturity: Maturity::Unfinished,
    // Tempos de la rythmique drill 2 (validée à l'écoute) ; pas de swing.
    groove: GrooveSpec {
        tempo: Span { min: 130, max: 155 },
        default_tempo: 140,
        feel: Feel::HalfTime,
        swing: Span { min: 50, max: 50 },
    },
    // Le phrygien est la gamme par défaut du style dans le moteur 47 ; lui donner un poids double est une convention.
    scales: &[
        (ScaleId::Phrygian, 2),
        (ScaleId::Minor, 1),
        (ScaleId::Harmonic, 1),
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
            name: "cinematic_tension",
            scale: ScaleId::Major,
            chords: &[
                on(5, Minor),
                on(3, Major),
                on(0, Major),
                on(4, Major),
                on(3, Major),
                on(5, Minor),
                on(4, Major),
            ],
            weight: 1,
        },
        Progression {
            name: "dark_minor_cadence",
            scale: ScaleId::Minor,
            chords: &[on(0, Minor), on(6, Major), on(5, Major), borrowed(4, Dominant7)],
            weight: 1,
        },
    ],
    // « Cold minor shells » du moteur 47 : 2 ou 3 voix, rarement enrichies, souvent à deux notes.
    // Mesuré le 2026-12-24 sur les 27 mélodies du kit PRODBYLJS (docs/mesures/MELODIES-REPRISES.md) : la suite revient
    // toutes les 2 ou 4 mesures dans 63 % des boucles, un seul accord dans 37 %, jamais toutes les 8 mesures.
    chord_pace: &[(ChordPace::DrumBar, 63), (ChordPace::Held, 37)],
    voicing: VoicingSpec {
        voices: Span { min: 2, max: 3 },
        extension_chance: 0.08,
        omit_chance: 0.24,
        dyad_chance: 0.22,
        center: 56,
        max_spread: 22,
        held: false,
        provenance: Convention,
    },
    // Moteur 41, mesuré à 145 BPM : 1,24 attaque par seconde, 0,31 s de durée médiane, 37 % de croches, 3 % de notes longues.
    melody: MelodyFeel {
        attacks_per_second: 1.24,
        median_seconds: 0.31,
        short_percent: 37,
        long_percent: 3,
        // PAS FINI : aucune mélodie sûre de ce style ; toutes les vraies mélodies mesurées enchaînent des traits (de 36
        // à 67 % de leurs notes, `docs/mesures/LEADS.md`), on prend la part de la trap
        run_percent: 80,
        half_time_from_bpm: Some(115),
        // mesuré sur les 27 mélodies de PRODBYLJS (`docs/mesures/MELODIES-REPRISES.md`) : toutes les
        // phrases neuves gardent le rythme dans 35 % des boucles, certaines dans 20 %. Réglé plus bas (25 et 10) : la
        // mélodie rapide garde déjà son rythme, et les tensions font des phrases neuves au rythme de l'accroche qui
        // retombaient sur elle ; le moteur mesure ainsi 40 % de phrases neuves au rythme gardé (kit 38 %), 82 % de
        // boucles à deux rythmes au plus (kit 82 %), 32 % de boucles entières (kit 35 %), le 2026-12-24
        rhythm_loop_percent: 25,
        kept_rhythm_percent: 10,
        // les formes sont mesurées sur la reprise note pour note de la ligne du dessus : une reprise garde ses notes,
        // même sur d'autres accords, sauf une par mesure (`lead::replay::ornament`, l'oreille de l'utilisateur)
        literal_repeat_percent: 100,
        // mesuré le 2026-12-24 : 27 % des notes tenues du kit sont une 9e, 11e ou 13e, aucune ne frotte ; le moteur
        // en écrivait 7 %. Les reprises et les fins de phrase ne tirent pas : 80 % des appuis tenus en donnent 28 %.
        // La trap en écrit déjà presque autant que son kit (16 % contre 17 %).
        // mesuré le 2026-12-24 : 2 des 27 mélodies du kit rejouent une phrase transposée (le moteur : aucune) ; 5 %
        // des reprises sur d'autres accords en donnent 7 %
        transposed_repeat_percent: 5,
        held_tension_percent: 80,
        // mesuré le 2026-12-24 sur les 27 mélodies de PRODBYLJS : écart type des forces 5,2, les temps plus forts de
        // 11 (87 contre 76) ; 5 mélodies jouées en arrière, 29 % de leurs notes en retard, de 10 à 73 millièmes
        touch: Touch {
            velocity_spread: 5.2,
            beat_accent: 11.0,
            laid_back_percent: 19,
            late_note_percent: 29,
            late_most: 73.0,
        },
        provenance: Measured,
    },
    // Formes de boucle mesurées le 2026-12-24 sur la ligne du dessus des 27 mélodies du kit PRODBYLJS (le kit de UK
    // drill du moteur 43), par phrases de deux mesures (docs/mesures/MELODIES-REPRISES.md). La pulsation reste celle
    // du moteur 47 (famille « double croche »).
    phrasing: Phrasing {
        forms: &[
            (Abab, 9),
            (Aaaa, 7),
            (Abac, 4),
            (Abcb, 3),
            (AbAbVaried, 2),
            (Abcd, 1),
            (Aabc, 1),
        ],
        pulse: Pulse::Sixteenth,
        // mesuré le 2026-12-24 : 8 des 27 mélodies de PRODBYLJS sont rapides (le moteur 43 en comptait 6)
        ostinato_percent: 30,
        provenance: Measured,
    },
    play: crate::play::RAP,
    roles: &[
        // La mélodie principale : environ 2 attaques par mesure à 145 BPM (mesuré, moteur 41).
        role(Role::Lead, 1.0, (67, 91), (1.5, 3.0), Measured),
        role(Role::Chords, 1.0, (45, 72), (1.0, 4.0), Convention),
        // Pas d'arpège : le motif rapide de cloche ou d'arpège du moteur 43 est la mélodie rapide (`ostinato_percent`),
        // mesurée sur le kit ; l'arpège de convention qui le remplaçait jouait par-dessus la mélodie.
        role(Role::Counter, 0.4, (60, 84), (0.5, 2.0), Convention),
        role(Role::Pad, 0.5, (48, 76), (0.25, 1.0), Convention),
        role(Role::Double, 0.3, (79, 103), (1.5, 3.0), Convention),
        // La 808 : ses coups viennent de la batterie, ses notes de l'harmonie.
        role(Role::Bass, 1.0, (24, 52), (2.0, 8.0), Convention),
    ],
    doc: "docs/rythmes/DRILL.md",
};
