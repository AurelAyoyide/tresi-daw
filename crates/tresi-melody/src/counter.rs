//! La contre-mélodie : elle répond à la mélodie principale dans ses silences, plus bas qu'elle, sur les notes de
//! l'accord, et va à l'inverse de la phrase qui vient de finir.

use tresi_core::num::round_half_up;
use tresi_core::time::STEP_TICKS;
use tresi_session::error::SessionError;
use tresi_session::layer::{Layer, LayerNote, Role};
use tresi_theory::pitch::Pitch;
use tresi_theory::voicing::Range;

use crate::support::{Ctx, rubs, velocity};

const SALT: u32 = 0x434f_554e;

/// Le plus court silence où la contre-mélodie répond : une noire.
const MIN_GAP: u32 = 480;

/// Un silence de la mélodie : de la fin d'une note au début de la suivante, en ticks, après la note `before`.
#[derive(Clone, Copy)]
struct Gap {
    start: u32,
    end: u32,
    before: Pitch,
    rising: bool,
}

/// La contre-mélodie de `lead`.
///
/// # Errors
///
/// [`SessionError::InvalidNote`] si le style n'a pas de contre-mélodie.
pub fn counter(cx: &Ctx<'_>, lead: &Layer) -> Result<Layer, SessionError> {
    let (range, spec) = (cx.range(Role::Counter)?, cx.spec(Role::Counter)?);
    let mut rng = cx.rng(SALT);
    let rate = spec.attacks_per_bar.min + (spec.attacks_per_bar.max - spec.attacks_per_bar.min) * cx.energy();
    let mut budget = round_half_up(rate * f64::from(cx.groove.bars()));
    let mut gaps = gaps(cx, lead);
    gaps.sort_by_key(|g| std::cmp::Reverse(g.end - g.start));
    let mut notes = Vec::new();
    for gap in gaps {
        if budget < 1.0 {
            break;
        }
        let two = gap.end - gap.start >= 2 * MIN_GAP && budget >= 2.0;
        let velocity = velocity(&mut rng, 56.0 + 14.0 * cx.energy());
        let answer = answer(cx, range, gap, two, velocity);
        budget -= f64::from(u32::try_from(answer.len()).unwrap_or(0));
        notes.extend(answer);
    }
    Layer::new(cx.groove, Role::Counter, notes)
}

/// La réponse dans un silence : une note de l'accord une sixte environ sous la dernière note de la mélodie, puis,
/// dans un silence d'une blanche ou plus, un degré à l'inverse de la mélodie.
fn answer(cx: &Ctx<'_>, range: Range, gap: Gap, two: bool, velocity: u8) -> Vec<LayerNote> {
    let at = round_up(gap.start + STEP_TICKS);
    let pool: Vec<Pitch> = range.pitches().filter(|p| *p < gap.before).collect();
    let chord = cx.chord_at(at / STEP_TICKS);
    let goal = i32::from(gap.before.value()) - 8;
    let tones = pool.iter().copied().filter(|p| chord.contains(p.class()));
    let Some(first) = tones.min_by_key(|p| (i32::from(p.value()) - goal).abs()) else {
        return Vec::new();
    };
    let length = if two {
        (gap.end - at) / 2
    } else {
        gap.end - at - STEP_TICKS
    };
    let note = |start, length, pitch| LayerNote {
        start,
        length,
        pitch,
        velocity,
        glide_from: None,
    };
    let mut out = vec![note(at, length.max(STEP_TICKS), first)];
    if two {
        let second = step_away(cx, &pool, first, gap.rising, at + length);
        out.push(note(
            at + length,
            (gap.end - at - length).saturating_sub(STEP_TICKS).max(STEP_TICKS),
            second,
        ));
    }
    out
}

/// Les silences d'au moins une noire entre deux notes de la mélodie, avec le sens où elle repart.
fn gaps(cx: &Ctx<'_>, lead: &Layer) -> Vec<Gap> {
    let notes = lead.notes();
    let loop_end = cx.groove.loop_ticks();
    (0..notes.len())
        .filter_map(|i| {
            let (note, next) = (notes[i], notes.get(i + 1));
            let (start, end) = (note.start + note.length, next.map_or(loop_end, |n| n.start));
            let rising = next.is_some_and(|n| n.pitch > note.pitch);
            (end > start && end - start >= MIN_GAP).then_some(Gap {
                start,
                end,
                before: note.pitch,
                rising,
            })
        })
        .collect()
}

/// Le pas suivant `tick` arrondi vers le haut, pour que la réponse tombe sur la grille.
fn round_up(tick: u32) -> u32 {
    tick.div_ceil(STEP_TICKS) * STEP_TICKS
}

/// Un degré de la gamme de la mélodie à l'inverse de la mélodie : vers le bas si elle remonte, sinon vers le haut ;
/// une note de l'accord si elle tombe sur un appui, jamais une note qui frotte contre l'accord ; sans un tel pas, la
/// note de l'accord la plus proche.
fn step_away(cx: &Ctx<'_>, pool: &[Pitch], from: Pitch, rising: bool, at: u32) -> Pitch {
    let scale = cx.melody_scale.scale().classes(cx.harmony.tonic());
    let chord = cx.chord_at(at / STEP_TICKS);
    let strong = (at / STEP_TICKS).is_multiple_of(8);
    let fits = |p: &Pitch| chord.contains(p.class()) || !strong && scale.contains(p.class()) && !rubs(&chord, *p);
    let toward: Vec<Pitch> = if rising {
        pool.iter()
            .rev()
            .copied()
            .filter(|p| *p < from)
            .filter(fits)
            .take(1)
            .collect()
    } else {
        pool.iter()
            .copied()
            .filter(|p| *p > from)
            .filter(fits)
            .take(1)
            .collect()
    };
    // sans pas possible, la note de l'accord la plus proche : `from` peut frotter contre un accord qui vient de changer
    toward.first().copied().unwrap_or_else(|| {
        let tones = pool.iter().copied().filter(|p| chord.contains(p.class()));
        tones.min_by_key(|p| (p.distance(from), *p)).unwrap_or(from)
    })
}

#[cfg(test)]
mod tests {
    use super::round_up;

    #[test]
    fn answers_land_on_the_grid() {
        assert_eq!(
            (round_up(0), round_up(1), round_up(120), round_up(239)),
            (0, 120, 120, 240)
        );
    }
}
