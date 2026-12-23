//! Le jeu d'une couche mélodique : les courbes de hauteur (en cents) que l'instrument ajoute aux notes écrites, le
//! glissé, le scoop et le vibrato de la fiche du style. Une couche jouée ainsi est monophonique : la courbe vaut pour
//! tout son canal.

use std::f64::consts::TAU;

use tresi_core::convert::{int, tick};
use tresi_core::num::round_half_up;
use tresi_core::time::{PPQ, STEP_TICKS};
use tresi_session::groove::Groove;
use tresi_session::layer::{Layer, LayerNote};
use tresi_style::play::{Expression, Glide, Vibrato};
use tresi_theory::pitch::Pitch;

/// Un point de la courbe : à partir de `tick`, la hauteur jouée est la note écrite décalée de `cents`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bend {
    /// Le moment, en ticks depuis le début de la boucle.
    pub tick: u32,
    /// Le décalage, en cents (100 cents font un demi-ton).
    pub cents: i32,
}

/// Les points d'un glissé ou d'un scoop : du décalage de départ à la note écrite.
const RAMP_POINTS: u32 = 6;
/// Les points d'une oscillation de vibrato.
const VIBRATO_POINTS: u32 = 8;

/// La courbe de `layer` jouée avec `expression` sur `groove`, triée par moment ; vide pour un jeu droit. Chaque note
/// courbée revient à sa hauteur écrite à sa fin.
#[must_use]
pub fn bends(layer: &Layer, expression: Expression, groove: Groove) -> Vec<Bend> {
    let notes = layer.notes();
    let mut out: Vec<Bend> = Vec::new();
    for (i, n) in notes.iter().enumerate() {
        let after_rest = i == 0 || notes[i - 1].start + notes[i - 1].length + STEP_TICKS <= n.start;
        let mut curve = attack(n, expression, after_rest);
        let settled = curve.last().map_or(n.start, |b| b.tick);
        if let Some(v) = expression.vibrato.filter(|v| n.length >= v.min_ticks) {
            curve.extend(vibrato(n, v, groove, settled));
        }
        if !curve.is_empty() {
            curve.push(Bend {
                tick: n.start + n.length,
                cents: 0,
            });
            out.extend(curve);
        }
    }
    out.sort_by_key(|b| b.tick);
    out.reverse();
    out.dedup_by_key(|b| b.tick);
    out.reverse();
    out
}

/// Les amplitudes de pitch bend d'usage, en demi-tons : 2 (le réglage par défaut des instruments), 12 (une 808 qui
/// glisse d'une octave au plus), 24.
const RANGES: [u8; 3] = [2, 12, 24];

/// L'amplitude de pitch bend qu'il faut à `bends`, en demi-tons : la plus petite amplitude d'usage qui couvre la
/// courbe, pour qu'un instrument réglé une fois joue juste toutes les boucles.
#[must_use]
pub fn range(bends: &[Bend]) -> u8 {
    let widest = bends.iter().map(|b| b.cents.unsigned_abs()).max().unwrap_or(0);
    RANGES.into_iter().find(|&r| u32::from(r) * 100 >= widest).unwrap_or(24)
}

/// L'attaque d'une note : le glissé depuis la note d'où elle glisse, sinon le scoop si elle est longue et suit un
/// silence.
fn attack(n: &LayerNote, e: Expression, after_rest: bool) -> Vec<Bend> {
    if let (Some(glide), Some(from)) = (e.glide, n.glide_from) {
        let cents = 100 * (i32::from(from.value()) - i32::from(n.pitch.value()));
        return if cents == 0 {
            Vec::new()
        } else {
            ramp(n, glide.ticks, cents)
        };
    }
    match e.scoop {
        Some(s) if after_rest && n.length >= s.min_ticks => ramp(n, s.ticks, -i32::try_from(s.cents).unwrap_or(0)),
        _ => Vec::new(),
    }
}

/// De `cents` à la note écrite en `ticks` (moins que la note), par pas réguliers.
fn ramp(n: &LayerNote, ticks: u32, cents: i32) -> Vec<Bend> {
    let span = ticks.min(n.length.saturating_sub(1)).max(RAMP_POINTS);
    (0..=RAMP_POINTS)
        .map(|i| {
            let left = f64::from(RAMP_POINTS - i) / f64::from(RAMP_POINTS);
            Bend {
                tick: n.start + span * i / RAMP_POINTS,
                cents: int(round_half_up(f64::from(cents) * left)),
            }
        })
        .collect()
}

/// Le vibrato d'une note : une sinusoïde qui commence après `delay` de la note (et après son attaque), jusqu'à sa fin.
fn vibrato(n: &LayerNote, v: Vibrato, groove: Groove, settled: u32) -> Vec<Bend> {
    let ticks_per_second = f64::from(PPQ) * f64::from(groove.tempo().bpm()) / 60.0;
    let period = ticks_per_second / v.rate_hz;
    let begin = settled.max(n.start + tick(round_half_up(f64::from(n.length) * v.delay)));
    let every = tick(round_half_up(period / f64::from(VIBRATO_POINTS))).max(1);
    (begin..n.start + n.length)
        .step_by(usize::try_from(every).unwrap_or(1))
        .map(|t| {
            let phase = TAU * f64::from(t - begin) / period;
            Bend {
                tick: t,
                cents: int(round_half_up(f64::from(v.cents) * phase.sin())),
            }
        })
        .collect()
}

/// L'écart entre une note d'appui et la note qui glisse depuis elle : une quadruple croche, assez pour qu'un
/// séquenceur qui lit le MIDI à 96 par noire les voie l'une après l'autre.
pub const GRACE_TICKS: u32 = 30;

/// Les notes de `layer` avec leurs glissés écrits en notes liées. C'est l'écriture d'usage d'une 808 dans un
/// séquenceur : un canal en mono avec portamento glisse d'une note à l'autre quand elles se chevauchent, sans pitch
/// bend.
/// - Si la note d'où elle glisse sonne encore juste avant, celle-ci se prolonge sous elle de `glide.ticks` (sans
///   dépasser la note qui glisse).
/// - Sinon (un glissé depuis sa propre note, après un silence ou depuis une autre hauteur), une note d'appui à la
///   hauteur de départ ouvre la note, qui part [`GRACE_TICKS`] plus tard, par-dessus elle.
#[must_use]
pub fn legato(layer: &Layer, glide: Glide) -> Vec<LayerNote> {
    let mut out: Vec<LayerNote> = Vec::with_capacity(layer.notes().len());
    for &n in layer.notes() {
        let Some(from) = n.glide_from.filter(|&from| from != n.pitch) else {
            out.push(n);
            continue;
        };
        match out.last_mut() {
            Some(previous) if previous.pitch == from && previous.start + previous.length >= n.start => {
                let reach = n.start - previous.start + glide.ticks.min(n.length);
                previous.length = previous.length.max(reach);
                out.push(n);
            }
            _ if n.length > GRACE_TICKS => out.extend(graced(n, from, glide)),
            _ => out.push(n),
        }
    }
    out
}

/// La note `n` qui glisse depuis `from`, précédée de sa note d'appui.
fn graced(n: LayerNote, from: Pitch, glide: Glide) -> [LayerNote; 2] {
    let grace = LayerNote {
        length: glide.ticks.clamp(GRACE_TICKS + 1, n.length),
        pitch: from,
        glide_from: None,
        ..n
    };
    let late = LayerNote {
        start: n.start + GRACE_TICKS,
        length: n.length - GRACE_TICKS,
        ..n
    };
    [grace, late]
}
