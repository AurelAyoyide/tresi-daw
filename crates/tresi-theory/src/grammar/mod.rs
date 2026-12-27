//! La grammaire de l'harmonie : ce qu'un musicien sait des accords au-delà de leurs notes.
//!
//! - [`function`] : le rôle d'un accord dans la tonalité (tonique, sous-dominante, dominante) et son chiffrage romain ;
//! - [`cadence`] : les façons de conclure une phrase ;
//! - [`chromatic`] : les accords rares (napolitain, sixtes augmentées, médiantes chromatiques, tierce picarde) ;
//! - [`secondary`] : les dominantes secondaires, les sensibles secondaires et le ii–V vers un accord ;
//! - [`substitution`] : la substitution tritonique, les accords relatifs et l'échange modal ;
//! - [`inversion`] : les renversements, l'accord sur une autre basse, la basse la plus conjointe ;
//! - [`key`] : trouver la tonalité d'une mélodie (Krumhansl et Kessler) ;
//! - [`modulation`] : les tonalités voisines, l'accord pivot, le chemin vers une autre tonalité ;
//! - [`form`] : la forme d'un morceau entier (rap, pop, AABA, rondo, sonate, blues), l'énergie et la tonalité de
//!   chaque section ;
//! - [`phrase`] : la période et la phrase classiques, les marches harmoniques, la basse d'Alberti et la valse ;
//! - [`nonchord`] : les notes étrangères (passage, broderie, retard, appoggiature, échappée, anticipation) ;
//! - [`passing`] : les accords de passage ;
//! - [`turnaround`] : la relance de fin de boucle ;
//! - [`tension`] : la tension d'un accord, le rôle d'une note sur un accord, la courbe d'une phrase ;
//! - [`species`] : le contrepoint des espèces de Fux (première, deuxième, troisième, quatrième) ;
//! - [`fugue`] : réponse réelle et tonale, exposition, strette ;
//! - [`motif`] : transposer, renverser, rétrograder, augmenter, fragmenter un motif, la marche mélodique ;
//! - [`jazz`] : l'accord et sa gamme, les accords en quartes, les structures supérieures, le cycle de Coltrane ;
//! - [`negative`] : l'harmonie négative ;
//! - [`ornament`] : trille, mordant, gruppetto, appoggiature brève ;
//! - [`figured`] : la basse chiffrée, lue et réalisée à quatre voix ;
//! - [`schenker`] : la réduction des ornements, la ligne fondamentale, l'arpège de la basse ;
//! - [`satb`] : l'harmonie à quatre voix (tessitures, écart, croisements, sensible doublée, parallèles) ;
//! - [`serial`] : la série de douze sons, ses formes et son carré ;
//! - [`counterpoint`] : les quintes et octaves parallèles, la sensible qui monte.
//!
//! Ces règles ne tirent rien au hasard et ne connaissent aucun style. Leur usage dans une boucle est décidé par la
//! fiche du style, puis confirmé à l'écoute.

pub mod cadence;
pub mod chromatic;
pub mod counterpoint;
pub mod figured;
pub mod form;
pub mod fugue;
pub mod function;
pub mod inversion;
pub mod jazz;
pub mod key;
pub mod modulation;
pub mod motif;
pub mod negative;
pub mod nonchord;
pub mod ornament;
pub mod passing;
pub mod phrase;
pub mod satb;
pub mod schenker;
pub mod secondary;
pub mod serial;
pub mod species;
pub mod substitution;
pub mod tension;
pub mod turnaround;

use crate::chord::{Chord, ChordKind};
use crate::pitch::{OCTAVE, PitchClass};

/// L'accord de sorte `kind` sur `root`.
#[must_use]
pub fn chord(root: PitchClass, kind: ChordKind) -> Chord {
    Chord {
        root,
        intervals: kind.intervals().to_vec(),
    }
}

/// Vrai si l'accord contient l'intervalle `interval` depuis sa fondamentale, à l'octave près.
pub(crate) fn has(chord: &Chord, interval: u8) -> bool {
    chord.intervals.iter().any(|&i| i % OCTAVE == interval % OCTAVE)
}

/// Vrai pour un accord à tierce mineure sans tierce majeure.
pub(crate) fn is_minor(chord: &Chord) -> bool {
    has(chord, 3) && !has(chord, 4)
}

/// Vrai pour un accord de dominante : tierce majeure et septième mineure.
pub(crate) fn is_dominant(chord: &Chord) -> bool {
    has(chord, 4) && has(chord, 10)
}

/// L'intervalle montant de la fondamentale de `from` à celle de `to`, de 0 à 11.
pub(crate) fn root_motion(from: &Chord, to: &Chord) -> u8 {
    from.root.interval_to(to.root)
}
