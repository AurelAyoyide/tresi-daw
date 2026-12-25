//! La mélodie rapide de UK drill (moteur 43) : une cellule de quatre hauteurs, en croches, dans le haut du registre,
//! sur un rythme d'une mesure qui revient à chaque mesure ; la première note suit l'accord, les autres changent
//! d'ordre d'une mesure à l'autre (`ORDERS`).
//!
//! Remesuré le 2026-12-24 sur les 27 mélodies du kit PRODBYLJS (`docs/mesures/MELODIES-REPRISES.md`) : 8 sont
//! rapides ; toutes sur la grille des croches, de 4 à 8 attaques par mesure (médiane 5), un seul rythme de mesure dans
//! 6 sur 8, 4 ou 5 hauteurs par mesure, la moitié des intervalles plus grands que la tierce majeure (un arpège, pas
//! une gamme).

use tresi_core::convert::{byte, int, narrow, tick};
use tresi_core::num::round_half_up;
use tresi_core::rng::Rng;
use tresi_session::layer::LayerNote;
use tresi_session::request::Request;
use tresi_style::Style;
use tresi_theory::pitch::Pitch;

use super::{Context, rng};

const SALT: u32 = 0x4f53_5449;
/// De combien l'Énergie au bout change la part de mélodies rapides (moteur 43 : de 25 à 45 % en drill agressive).
const ENERGY_SHARE: f64 = 0.2;
/// La part de sa croche que sonne une note : toute (les notes du kit tiennent la croche).
const GATE: f64 = 1.0;
/// L'ordre des hauteurs de la cellule dans chaque mesure d'un bloc de quatre : la cellule revient, jamais deux fois
/// pareille ; dans le second bloc, la dernière note de la mesure monte d'un degré. Une cellule rejouée à l'identique
/// à chaque mesure « fait type beat » à l'oreille de l'utilisateur (2026-12-26).
const ORDERS: [[usize; 4]; 4] = [[0, 1, 2, 3], [0, 2, 1, 3], [0, 1, 3, 2], [0, 3, 2, 1]];
/// L'étendue de la cellule sous le haut du registre, en demi-tons (moteur 43 : du haut moins 2 au haut moins 16).
const CELL_SPAN: (u8, u8) = (2, 16);

/// Vrai si la mélodie de cette demande est rapide : à la part de la fiche, déplacée par l'Énergie, tirée à part.
pub(super) fn wanted(style: &Style, request: &Request) -> bool {
    let base = f64::from(style.phrasing.ostinato_percent) / 100.0;
    let lean = (f64::from(request.energy.get()) - 50.0) / 50.0;
    base > 0.0 && rng(request, SALT).next_f64() < (base + ENERGY_SHARE * lean).clamp(0.0, 1.0)
}

/// Les notes de la mélodie rapide sur toute la boucle.
pub(super) fn notes(cx: &Context<'_>) -> Vec<LayerNote> {
    let mut r = rng(cx.request, SALT + 1);
    let slots = slots(&mut r, cx);
    let cell = cell(&mut r, cx);
    let breathe = r.next_f64() < 0.5;
    let meter = cx.groove.meter();
    let bars = cx.groove.loop_steps() / meter.steps_per_bar();
    let mut out = Vec::new();
    for bar in 0..bars {
        let start = bar * meter.steps_per_bar();
        let chord = crate::support::chord_at(cx.harmony, start);
        let first = cx.palette.chord_tone_near(&chord, cell[0], None, 12).unwrap_or(cell[0]);
        let last = bar + 1 == bars && breathe && slots.len() > 4;
        let used = if last { &slots[..slots.len() - 2] } else { &slots[..] };
        let order = ORDERS[narrow::<usize, u32>(bar % 4)];
        for (i, &slot) in used.iter().enumerate() {
            let pitch = if i % 4 == 0 { first } else { cell[order[i % 4]] };
            let pitch = if bar >= 4 && i + 1 == used.len() {
                super::replay::shifted(cx, pitch, 1)
            } else {
                pitch
            };
            out.push(note(
                cx,
                &mut r,
                start + 2 * slot,
                slot,
                cx.palette.borrow(&chord, pitch),
            ));
        }
    }
    out
}

/// Les croches jouées dans la mesure : la première toujours, de 4 à 8 en tout (plus avec l'Énergie), plutôt sur les
/// temps.
fn slots(r: &mut Rng, cx: &Context<'_>) -> Vec<u32> {
    let eighths = cx.groove.meter().steps_per_bar() / 2;
    let lean = (f64::from(cx.request.energy.get()) - 50.0) / 50.0;
    let wanted = round_half_up(5.0 + 1.5 * lean + r.next_f64() * 3.0 - 1.0).clamp(4.0, f64::from(eighths));
    let mut rest: Vec<(f64, u32)> = (1..eighths)
        .map(|slot| (r.next_f64() * if slot.is_multiple_of(2) { 1.6 } else { 1.0 }, slot))
        .collect();
    rest.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut slots: Vec<u32> = std::iter::once(0)
        .chain(rest.into_iter().map(|(_, s)| s))
        .take(narrow::<usize, i32>(int(wanted)))
        .collect();
    slots.sort_unstable();
    slots
}

/// La cellule de quatre hauteurs, dans le haut du registre : une note de l'accord parmi les plus hautes, puis surtout
/// des notes de l'accord (trois fois sur quatre) à une tierce mineure ou une sixte majeure de la précédente, chacune
/// nouvelle dans la cellule quand c'est possible, le tout ramené dans une octave.
fn cell(r: &mut Rng, cx: &Context<'_>) -> Vec<Pitch> {
    let top = cx.palette.pool.last().map_or(0, |p| p.value());
    let inside = |p: &&Pitch| (top.saturating_sub(CELL_SPAN.1)..=top.saturating_sub(CELL_SPAN.0)).contains(&p.value());
    let scale: Vec<Pitch> = cx.palette.pool.iter().filter(inside).copied().collect();
    let scale = if scale.len() >= 4 {
        scale
    } else {
        cx.palette.pool.clone()
    };
    let chord = crate::support::chord_at(cx.harmony, 0);
    let tones: Vec<Pitch> = scale.iter().copied().filter(|p| chord.contains(p.class())).collect();
    let tones = if tones.len() >= 3 { tones } else { scale.clone() };
    let pick = |r: &mut Rng, from: &[Pitch]| from[narrow::<usize, i32>(int((r.next_f64() * real(from.len())).floor()))];
    let mut cell = vec![pick(r, &tones[tones.len().saturating_sub(3)..])];
    while cell.len() < 4 {
        let previous = cell[cell.len() - 1];
        let source = if r.next_f64() < 0.75 { &tones } else { &scale };
        // Un saut vers une note pas encore dans la cellule : le kit en joue 4 ou 5 par mesure.
        let fresh = |p: &Pitch| !cell.iter().any(|c| c.class() == p.class());
        let leaps: Vec<Pitch> = source
            .iter()
            .copied()
            .filter(|p| (3..=9).contains(&p.distance(previous)) && fresh(p))
            .collect();
        let others: Vec<Pitch> = source.iter().copied().filter(|p| *p != previous && fresh(p)).collect();
        let from = if leaps.is_empty() { &others } else { &leaps };
        cell.push(if from.is_empty() { previous } else { pick(r, from) });
    }
    fold(&cell)
}

/// La cellule ramenée dans une octave au-dessus de sa note la plus grave.
fn fold(cell: &[Pitch]) -> Vec<Pitch> {
    let low = cell.iter().map(|p| p.value()).min().unwrap_or(0);
    cell.iter()
        .map(|&p| {
            if p.value() - low > 12 {
                p.transpose(-12).unwrap_or(p)
            } else {
                p
            }
        })
        .collect()
}

/// Une croche de la mélodie rapide au pas `step` (la croche `slot` de sa mesure), accentuée sur le premier temps et
/// les temps.
fn note(cx: &Context<'_>, r: &mut Rng, step: u32, slot: u32, pitch: Pitch) -> LayerNote {
    let (start, end) = (
        cx.groove.tick_of(f64::from(step)),
        cx.groove.tick_of(f64::from(step + 2)),
    );
    let accent = if slot == 0 {
        8.0
    } else if slot.is_multiple_of(2) {
        3.0
    } else {
        0.0
    };
    let base = 74.0 + 0.22 * f64::from(cx.request.energy.get()) + accent;
    LayerNote {
        start: tick(round_half_up(start)),
        length: tick(round_half_up((end - start) * GATE)).max(1),
        pitch,
        velocity: byte(round_half_up((base + (r.next_f64() - 0.5) * 6.0).clamp(1.0, 127.0))),
        glide_from: None,
    }
}

fn real(n: usize) -> f64 {
    f64::from(narrow::<u32, usize>(n))
}
