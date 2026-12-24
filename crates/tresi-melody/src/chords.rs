//! Les accords du style : quelles notes de l'accord jouent, comment elles se placent, et quand elles sonnent.
//!
//! - Les notes : l'accord écrit, parfois enrichi d'une septième ou d'une neuvième prise dans la gamme de la mélodie,
//!   parfois allégé (la quinte omise) ou réduit à deux notes, selon la disposition de la fiche.
//! - La place : chaque accord se pose au plus près du précédent (conduite des voix), autour du centre de la fiche et
//!   sans dépasser son étendue.
//! - Le retour : un accord qui revient rejoue les notes et la place de sa première venue, comme dans les vraies
//!   boucles où la couche d'accords se répète à l'identique à chaque tour de la suite
//!   (`docs/mesures/MELODIES-REPRISES.md`).
//! - Le temps : tenu (une attaque par accord, la trap) ou rejoué selon un motif d'une mesure, répété (drill, boom bap).

use tresi_core::convert::narrow;
use tresi_core::num::round_half_up;
use tresi_core::rng::Rng;
use tresi_core::time::STEP_TICKS;
use tresi_core::weights::pick_index;
use tresi_session::error::SessionError;
use tresi_session::harmony::ChordEvent;
use tresi_session::layer::{Layer, LayerNote, Role};
use tresi_theory::chord::Chord;
use tresi_theory::pc_set::PitchClassSet;
use tresi_theory::pitch::Pitch;
use tresi_theory::voicing::{Range, minimum_movement};

use crate::lead::grid;
use crate::support::{Ctx, velocity};

const SALT: u32 = 0x4348_4f52;

/// Les accords de la session.
///
/// # Errors
///
/// [`SessionError::InvalidNote`] si le style n'a pas d'accords, ou si un accord ne tient pas dans son registre.
pub fn chords(cx: &Ctx<'_>) -> Result<Layer, SessionError> {
    let (range, wide) = (voicing_range(cx)?, cx.range(Role::Chords)?);
    let mut rng = cx.rng(SALT);
    let pattern = if cx.style.voicing.held {
        None
    } else {
        Some(comp_pattern(cx, &mut rng)?)
    };
    let mut previous = vec![Pitch::new(cx.style.voicing.center).ok_or(SessionError::InvalidNote)?];
    let mut known: Vec<(&Chord, Vec<Pitch>)> = Vec::new();
    let mut notes = Vec::new();
    for event in cx.harmony.chords() {
        let voices = if let Some((_, voices)) = known.iter().find(|(chord, _)| **chord == event.chord) {
            voices.clone()
        } else {
            let classes = tones(cx, &mut rng, &event.chord);
            let voices = minimum_movement(&previous, classes, range)
                .or_else(|_| minimum_movement(&previous, classes, wide))
                .map_err(|_| SessionError::InvalidNote)?;
            known.push((&event.chord, voices.clone()));
            voices
        };
        notes.extend(play(cx, &mut rng, event, &voices, pattern.as_deref()));
        previous = voices;
    }
    Layer::new(cx.groove, Role::Chords, notes)
}

/// Le registre des accords resserré autour du centre de la fiche, à son étendue la plus large.
fn voicing_range(cx: &Ctx<'_>) -> Result<Range, SessionError> {
    let (spec, role) = (cx.style.voicing, cx.spec(Role::Chords)?.register);
    let half = spec.max_spread / 2;
    let low = role.min.max(spec.center.saturating_sub(half));
    let high = role.max.min(spec.center.saturating_add(spec.max_spread - half));
    let (low, high) = Pitch::new(low).zip(Pitch::new(high)).ok_or(SessionError::InvalidNote)?;
    Range::new(low, high).map_err(|_| SessionError::InvalidNote)
}

/// Les notes jouées de `chord`, en intervalles depuis sa fondamentale, puis en classes de hauteur.
fn tones(cx: &Ctx<'_>, rng: &mut Rng, chord: &Chord) -> PitchClassSet {
    let spec = cx.style.voicing;
    let scale = cx.melody_scale.scale().classes(cx.harmony.tonic());
    let in_scale = |i: u8| scale.contains(chord.root.transpose(i32::from(i)));
    let mut intervals = chord.intervals.clone();
    if intervals.len() == 3
        && rng.next_f64() < spec.extension_chance
        && let Some(extra) = [10, 11, 14].into_iter().find(|&i| in_scale(i))
    {
        intervals.push(extra);
    }
    if intervals.len() >= 4 && rng.next_f64() < spec.omit_chance {
        intervals.retain(|&i| i != 7);
    }
    if rng.next_f64() < spec.dyad_chance {
        let third = intervals.iter().copied().find(|&i| i == 3 || i == 4).unwrap_or(7);
        intervals = vec![0, third];
    }
    let most = narrow::<usize, u32>(spec.voices.max).max(2);
    while intervals.len() > most {
        let drop = intervals.iter().position(|&i| i == 7).unwrap_or(intervals.len() - 1);
        intervals.remove(drop);
    }
    intervals.iter().fold(PitchClassSet::EMPTY, |set, &i| {
        set.with(chord.root.transpose(i32::from(i)))
    })
}

/// Un coup du motif d'accompagnement : son pas dans la mesure et sa durée, en pas.
type Hit = (u32, u32);

/// Le motif d'une mesure de batterie, répété : autant d'attaques que la fiche en demande à cette Énergie, tirées
/// selon la pulsation du style, le premier temps presque toujours joué ; chaque coup tient jusqu'au suivant, une
/// noire au plus.
fn comp_pattern(cx: &Ctx<'_>, rng: &mut Rng) -> Result<Vec<Hit>, SessionError> {
    let span = cx.spec(Role::Chords)?.attacks_per_bar;
    let wanted = round_half_up(span.min + (span.max - span.min) * cx.energy()).max(1.0);
    let bar = cx.groove.meter().steps_per_bar();
    let weights = grid::weights(cx.style.phrasing.pulse, bar);
    let mut steps: Vec<u32> = if rng.next_f64() < 0.8 { vec![0] } else { Vec::new() };
    let mut pool: Vec<u32> = (1..bar).collect();
    while steps.len() < narrow::<usize, i32>(tresi_core::convert::int(wanted)) && !pool.is_empty() {
        let w: Vec<f64> = pool.iter().map(|&s| weights[narrow::<usize, u32>(s)]).collect();
        let Some(i) = pick_index(rng, &w) else { break };
        steps.push(pool.swap_remove(i));
    }
    steps.sort_unstable();
    let next = |i: usize| steps.get(i + 1).copied().unwrap_or(bar + steps[0]);
    Ok(steps
        .iter()
        .enumerate()
        .map(|(i, &s)| (s, (next(i) - s).min(4)))
        .collect())
}

/// Les notes d'un accord : tenu tout du long, ou rejoué selon `pattern` dans chacune de ses mesures.
fn play(cx: &Ctx<'_>, rng: &mut Rng, event: &ChordEvent, voices: &[Pitch], pattern: Option<&[Hit]>) -> Vec<LayerNote> {
    let base = 60.0 + 18.0 * cx.energy();
    let bar = cx.groove.meter().steps_per_bar();
    let hits: Vec<Hit> = match pattern {
        None => vec![(event.start, event.length)],
        Some(cell) => (event.start / bar..event.end().div_ceil(bar))
            .flat_map(|b| cell.iter().map(move |&(s, l)| (b * bar + s, l)))
            .filter(|&(s, _)| s >= event.start && s < event.end())
            .map(|(s, l)| (s, l.min(event.end() - s)))
            .collect(),
    };
    let tick = |step: u32| round_half_up(cx.groove.tick_of(f64::from(step)));
    let mut out = Vec::with_capacity(hits.len() * voices.len());
    for (step, length) in hits {
        let (start, end) = (tick(step), tick(step + length));
        let length = tresi_core::convert::tick(round_half_up((end - start) * 0.92)).max(STEP_TICKS / 2);
        let velocity = velocity(rng, base);
        let start = tresi_core::convert::tick(start);
        out.extend(voices.iter().map(|&pitch| LayerNote {
            start,
            length,
            pitch,
            velocity,
            glide_from: None,
        }));
    }
    out
}
