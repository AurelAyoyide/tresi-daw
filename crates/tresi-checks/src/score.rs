//! La note d'une mélodie, de 0 à 1 : ce qui la rend chantable et vivante, au-delà des règles qu'elle respecte déjà.
//!
//! Six dimensions, chacune de 0 à 1, pesées puis moyennées :
//! - le ressenti : proche du ressenti mesuré du style (poids 3) ;
//! - le mouvement : surtout des degrés voisins, et chaque grand saut repart dans l'autre sens (poids 2) ;
//! - la variété : assez de notes différentes, jamais la même note longtemps (poids 2) ;
//! - l'arc : la boucle monte vers un sommet placé ni au tout début ni à la toute fin, puis revient (poids 2) ;
//! - l'ambitus : ni trop serré ni trop large (poids 1) ;
//! - le rythme : des durées entre attaques variées, des attaques hors des temps (poids 1).
//!
//! Les zones idéales viennent du score de musicalité du moteur 47, réécrites ici.

use tresi_core::time::PPQ;
use tresi_session::groove::Groove;
use tresi_session::layer::{Layer, LayerNote};

use crate::curve::Sweet;
use crate::feel::{Feel, feel, real};

/// La note d'une mélodie et le détail de ses dimensions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Score {
    /// La note pesée, de 0 à 1.
    pub total: f64,
    /// Proche du ressenti du style.
    pub feel: f64,
    /// Degrés voisins et sauts résolus.
    pub motion: f64,
    /// Notes différentes, peu de répétitions.
    pub variety: f64,
    /// Montée vers un sommet, puis retour.
    pub arc: f64,
    /// Ambitus.
    pub range: f64,
    /// Durées entre attaques et attaques hors des temps.
    pub rhythm: f64,
}

/// La note de `lead` sur `groove`, face au ressenti `target` du style.
#[must_use]
pub fn score(lead: &Layer, groove: Groove, target: Feel) -> Score {
    let notes = lead.notes();
    let pitches: Vec<i32> = notes.iter().map(|n| i32::from(n.pitch.value())).collect();
    let parts = [
        (3.0, closeness(feel(lead, groove), target)),
        (2.0, motion(&pitches)),
        (2.0, variety(&pitches)),
        (2.0, arc(notes, groove)),
        (1.0, range(&pitches)),
        (1.0, rhythm(notes)),
    ];
    let total = parts.iter().map(|(w, s)| w * s).sum::<f64>() / parts.iter().map(|(w, _)| w).sum::<f64>();
    let [feel, motion, variety, arc, range, rhythm] = parts.map(|(_, s)| s);
    Score {
        total,
        feel,
        motion,
        variety,
        arc,
        range,
        rhythm,
    }
}

/// Proche du ressenti du style : à 30 % près des attaques et de la durée médiane, à 20 points près des notes courtes.
fn closeness(feel: Feel, target: Feel) -> f64 {
    let relative = |value: f64, want: f64| {
        if want > 0.0 {
            1.0 - ((value - want).abs() / want / 0.3).min(1.0)
        } else {
            0.0
        }
    };
    let points = 1.0 - ((feel.short_percent - target.short_percent).abs() / 20.0).min(1.0);
    (relative(feel.attacks_per_second, target.attacks_per_second)
        + relative(feel.median_seconds, target.median_seconds)
        + points)
        / 3.0
}

/// Des degrés voisins (jusqu'à la tierce majeure) entre 55 et 85 % des intervalles, et chaque saut plus grand repart
/// par un degré dans l'autre sens.
fn motion(pitches: &[i32]) -> f64 {
    let intervals: Vec<i32> = pitches.windows(2).map(|w| w[1] - w[0]).collect();
    if intervals.is_empty() {
        return 0.0;
    }
    let steps = real(intervals.iter().filter(|i| (1..=4).contains(&i.abs())).count()) / real(intervals.len());
    let leaps: Vec<(i32, i32)> = intervals
        .windows(2)
        .filter(|w| w[0].abs() > 4)
        .map(|w| (w[0], w[1]))
        .collect();
    let resolved = leaps
        .iter()
        .filter(|(leap, next)| leap.signum() != next.signum() && next.abs() <= 4)
        .count();
    let resolution = if leaps.is_empty() {
        1.0
    } else {
        real(resolved) / real(leaps.len())
    };
    0.6 * Sweet {
        best: (0.55, 0.85),
        bounds: (0.3, 1.0),
    }
    .of(steps)
        + 0.4 * resolution
}

/// De 4 à 7 classes de hauteur différentes, et jamais plus de deux fois de suite la même note.
fn variety(pitches: &[i32]) -> f64 {
    let mut classes: Vec<i32> = pitches.iter().map(|p| p.rem_euclid(12)).collect();
    classes.sort_unstable();
    classes.dedup();
    let longest = pitches.chunk_by(|a, b| a == b).map(<[i32]>::len).max().unwrap_or(0);
    let repeats = 1.0 - ((real(longest) - 2.0) / 3.0).clamp(0.0, 1.0);
    0.6 * Sweet {
        best: (4.0, 7.0),
        bounds: (2.0, 10.0),
    }
    .of(real(classes.len()))
        + 0.4 * repeats
}

/// La hauteur moyenne de chaque mesure : elle bouge de 3 à 12 demi-tons, monte vers un sommet placé entre le quart et
/// les quatre cinquièmes de la boucle, et la dernière mesure revient à une quinte au plus de la première.
fn arc(notes: &[LayerNote], groove: Groove) -> f64 {
    let bar = (groove.loop_ticks() / groove.bars().max(1)).max(1);
    let means: Vec<f64> = (0..groove.bars())
        .filter_map(|b| {
            let inside: Vec<f64> = notes
                .iter()
                .filter(|n| n.start / bar == b)
                .map(|n| f64::from(n.pitch.value()))
                .collect();
            (!inside.is_empty()).then(|| inside.iter().sum::<f64>() / real(inside.len()))
        })
        .collect();
    let (Some(&first), Some(&last)) = (means.first(), means.last()) else {
        return 0.0;
    };
    if means.len() < 2 {
        return 0.5;
    }
    let (low, high) = means
        .iter()
        .fold((f64::MAX, f64::MIN), |(l, h), &m| (l.min(m), h.max(m)));
    let peak = means.iter().position(|&m| (m - high).abs() < f64::EPSILON).unwrap_or(0);
    let place = real(peak) / real(means.len() - 1);
    let movement = Sweet {
        best: (3.0, 12.0),
        bounds: (0.0, 20.0),
    }
    .of(high - low);
    let summit = Sweet {
        best: (0.25, 0.8),
        bounds: (0.0, 1.0),
    }
    .of(place);
    let back = if (last - first).abs() <= 7.0 { 1.0 } else { 0.4 };
    0.4 * movement + 0.4 * summit + 0.2 * back
}

/// De la sixte à la dixième (5 à 14 demi-tons).
fn range(pitches: &[i32]) -> f64 {
    let (Some(low), Some(high)) = (pitches.iter().min(), pitches.iter().max()) else {
        return 0.0;
    };
    Sweet {
        best: (5.0, 14.0),
        bounds: (2.0, 22.0),
    }
    .of(f64::from(high - low))
}

/// De 3 à 6 durées différentes entre deux attaques, et de 30 à 70 % d'attaques hors des temps.
fn rhythm(notes: &[LayerNote]) -> f64 {
    if notes.len() < 2 {
        return 0.0;
    }
    let mut gaps: Vec<u32> = notes.windows(2).map(|w| w[1].start - w[0].start).collect();
    gaps.sort_unstable();
    gaps.dedup();
    let off = real(notes.iter().filter(|n| n.start % PPQ != 0).count()) / real(notes.len());
    0.5 * Sweet {
        best: (3.0, 6.0),
        bounds: (1.0, 9.0),
    }
    .of(real(gaps.len()))
        + 0.5
            * Sweet {
                best: (0.3, 0.7),
                bounds: (0.05, 0.95),
            }
            .of(off)
}
