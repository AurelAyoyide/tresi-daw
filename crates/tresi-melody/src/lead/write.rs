//! L'écriture de la boucle, phrase après phrase, selon la forme.

use tresi_core::convert::{byte, int, narrow, tick};
use tresi_core::num::round_half_up;
use tresi_core::rng::Rng;
use tresi_core::time::STEP_TICKS;
use tresi_session::layer::LayerNote;
use tresi_style::record::PhraseForm;
use tresi_theory::chord::Chord;
use tresi_theory::pitch::Pitch;

use super::form::{self, Kind};
use super::pitch::{self, Cadence, Contour, Phrase, Shape};
use super::rhythm::{self, Hit, Spec};
use super::{Context, rng};

/// Où commence une phrase : sa première case dans la boucle et la dernière note jouée avant elle.
#[derive(Clone, Copy)]
struct At {
    offset: u32,
    before: Option<Pitch>,
}

/// Une phrase écrite : son rythme, ses hauteurs, son dessin.
#[derive(Clone)]
struct Written {
    hits: Vec<Hit>,
    pitches: Vec<Pitch>,
    shape: Shape,
}

/// Les notes de la boucle entière.
pub(super) fn loop_notes(cx: &Context<'_>, form: PhraseForm) -> Vec<LayerNote> {
    let mut hook: Option<Written> = None;
    let mut notes: Vec<LayerNote> = Vec::new();
    for (unit, &kind) in form::plan(form, cx.grid.phrases()).iter().enumerate() {
        let offset = narrow::<u32, usize>(unit) * cx.grid.phrase_cells;
        let mut r = rng(cx.request, narrow::<u32, usize>(unit) + 1);
        let at = At {
            offset,
            before: notes.last().map(|n| n.pitch),
        };
        let written = match (&hook, kind) {
            (Some(h), Kind::Hook) => repeat(cx, h, at, h.pitches.len(), h.shape),
            (Some(h), Kind::HookClose) => {
                let shape = Shape {
                    cadence: Cadence::Close,
                    ..h.shape
                };
                repeat(cx, h, at, h.pitches.len().saturating_sub(2), shape)
            }
            (Some(h), Kind::Answer | Kind::Close) => answer(cx, &mut r, h, at, kind),
            _ => fresh(cx, &mut r, at, kind),
        };
        notes.extend(to_notes(cx, &mut r, offset, &written));
        hook.get_or_insert(written);
    }
    notes
}

fn cells_at(cx: &Context<'_>, offset: u32) -> u32 {
    cx.grid.phrase_cells.min(cx.grid.loop_cells - offset)
}

/// Le rythme visé d'une phrase : attaques et notes piquées selon le ressenti du style et l'Énergie. Le nombre
/// d'attaques varie d'une phrase à l'autre (arrondi au hasard, une de plus ou de moins une fois sur quatre), autour de
/// la vitesse mesurée.
fn spec<'a>(cx: &'a Context<'_>, r: &mut Rng, offset: u32, kind: Kind) -> Spec<'a> {
    let cells = cells_at(cx, offset);
    let feel = &cx.style.melody;
    let lean = (f64::from(cx.request.energy.get()) - 50.0) / 50.0;
    let seconds = f64::from(cells) * cx.grid.cell_seconds(cx.groove.tempo().bpm());
    let attacks = vary(r, feel.attacks_per_second * seconds * (1.0 + ENERGY_PACE * lean));
    let short = f64::from(feel.short_percent) / 100.0;
    let piqued = if cx.grid.cell > 1 {
        short - SLOW_NEIGHBOUR_SHORT
    } else {
        short * STACCATO_SHARE
    };
    let staccato = (piqued + ENERGY_STACCATO * lean).clamp(0.0, 0.9);
    let attacks = narrow::<usize, i32>(int(attacks).clamp(2, narrow::<i32, u32>(cells / 2).max(2)));
    let breath = if kind.closes() { 3 } else { 2 };
    Spec {
        cells,
        bar_cells: cx.grid.bar_cells,
        weights: &cx.weights,
        attacks,
        breath,
        staccato,
        hold: cx.grid.hold(),
        long: (LONG_REACH * f64::from(feel.long_percent) / 100.0).min(0.9),
        last: offset + cells >= cx.grid.loop_cells,
    }
}

/// `exact` arrondi au hasard selon sa partie décimale, puis une de plus ou de moins une fois sur quatre chacune.
fn vary(r: &mut Rng, exact: f64) -> f64 {
    let base = exact.floor() + if r.next_f64() < exact - exact.floor() { 1.0 } else { 0.0 };
    let roll = r.next_f64();
    base + if roll < 0.25 {
        -1.0
    } else if roll >= 0.75 {
        1.0
    } else {
        0.0
    }
}

/// De combien l'Énergie au bout presse ou retient la mélodie (moteur 41 : drill de 1,2 à 1,6 attaque par seconde).
pub(super) const ENERGY_PACE: f64 = 0.25;
/// La part des notes courtes mesurées qui vient d'une note piquée ; les autres viennent d'attaques rapprochées.
const STACCATO_SHARE: f64 = 0.3;
/// En mi-vitesse, une case dure déjà une croche : une note est courte si elle est piquée, ou si la suivante tombe sur
/// la case d'après. Ces attaques voisines font environ 10 % des notes (mesuré sur la drill, la trap et la rage) ; les
/// notes piquées font le reste de la part de notes courtes du style.
const SLOW_NEIGHBOUR_SHORT: f64 = 0.1;
/// De combien l'Énergie au bout pique les notes (moteur 41 : un tiers de notes courtes au calme, la moitié à fond).
pub(super) const ENERGY_STACCATO: f64 = 0.15;
/// Une note sur quelques-unes seulement a la place de tenir deux temps : la chance qu'elle le fasse est la part de
/// notes longues du style multipliée d'autant (réglée sur la mesure du ressenti).
const LONG_REACH: f64 = 4.0;

fn lift(kind: Kind) -> i32 {
    match kind {
        Kind::Hook => 0,
        Kind::Answer => -1,
        Kind::Close | Kind::HookClose => 1,
        Kind::Fresh => 2,
    }
}

fn fresh(cx: &Context<'_>, r: &mut Rng, at: At, kind: Kind) -> Written {
    let offset = at.offset;
    let spec = spec(cx, r, offset, kind);
    let hits = rhythm::phrase(r, &spec);
    let contour = Contour::ALL[narrow::<usize, i32>(int((r.next_f64() * 5.0).floor()))];
    let span = 4 + int((r.next_f64() * 4.0).floor());
    let cadence = if kind.closes() { Cadence::Close } else { Cadence::Open };
    let shape = Shape {
        contour,
        span,
        register: lift(kind),
        cadence,
    };
    let pitches = compose(cx, r, at, &hits, shape, &[]);
    Written { hits, pitches, shape }
}

fn answer(cx: &Context<'_>, r: &mut Rng, hook: &Written, at: At, kind: Kind) -> Written {
    let offset = at.offset;
    let spec = spec(cx, r, offset, kind);
    let hits = rhythm::answer(r, &spec, &hook.hits);
    let rhyme = cells_at(cx, offset) / 2;
    let shift = [-1, 1, -2, 2, 0][narrow::<usize, i32>(int((r.next_f64() * 5.0).floor()))];
    let kept = hook.hits.iter().zip(&hook.pitches).take_while(|(h, _)| h.cell < rhyme);
    let prefix: Vec<Pitch> = kept.map(|(_, &p)| shifted(cx, p, shift)).collect();
    let contour = if hook.shape.contour == Contour::Ascending {
        Contour::Arch
    } else {
        Contour::Descending
    };
    let cadence = if kind.closes() { Cadence::Close } else { Cadence::Open };
    let shape = Shape {
        contour,
        register: lift(kind),
        cadence,
        ..hook.shape
    };
    let pitches = compose(cx, r, at, &hits, shape, &prefix);
    Written { hits, pitches, shape }
}

fn repeat(cx: &Context<'_>, hook: &Written, at: At, keep: usize, shape: Shape) -> Written {
    let offset = at.offset;
    let hits: Vec<Hit> = hook
        .hits
        .iter()
        .copied()
        .filter(|h| h.cell < cells_at(cx, offset))
        .collect();
    let prefix = &hook.pitches[..keep.min(hits.len())];
    let mut r = rng(cx.request, 0x5245_5045 ^ offset);
    let pitches = compose(cx, &mut r, at, &hits, shape, prefix);
    Written { hits, pitches, shape }
}

/// `pitch` déplacée de `degrees` degrés dans la gamme de la mélodie.
fn shifted(cx: &Context<'_>, pitch: Pitch, degrees: i32) -> Pitch {
    let pool = &cx.palette.pool;
    let index = pool.iter().position(|&p| p == pitch).unwrap_or(pool.len() / 2);
    let moved = narrow::<i32, usize>(index) + degrees;
    pool[narrow::<usize, i32>(moved.clamp(0, narrow::<i32, usize>(pool.len()) - 1))]
}

fn compose(cx: &Context<'_>, r: &mut Rng, at: At, hits: &[Hit], shape: Shape, prefix: &[Pitch]) -> Vec<Pitch> {
    let chords: Vec<Chord> = hits.iter().map(|h| chord_at(cx, at.offset + h.cell)).collect();
    let last = hits.len().saturating_sub(1);
    let anchors: Vec<bool> = hits
        .iter()
        .enumerate()
        .map(|(i, h)| i == last || cx.grid.is_anchor(h.cell) || h.length >= 3)
        .collect();
    let phrase = Phrase {
        hits,
        chords: &chords,
        anchors: &anchors,
        before: at.before,
    };
    pitch::pitches(r, &cx.palette, &phrase, shape, prefix)
}

/// L'accord qui sonne sur la case `cell` de la boucle.
fn chord_at(cx: &Context<'_>, cell: u32) -> Chord {
    crate::support::chord_at(cx.harmony, cell * cx.grid.cell)
}

/// Une note se relâche un peu avant la suivante, comme sous les doigts : elle sonne cette part de sa place (réglé sur
/// la durée médiane mesurée au moteur 41). La dernière note d'une phrase et une note longue résonnent jusqu'au bout.
const GATE: f64 = 0.75;

/// Les notes d'une phrase posées sur le vrai tempo (avec le swing du groove), avec leur force.
fn to_notes(cx: &Context<'_>, r: &mut Rng, offset: u32, written: &Written) -> Vec<LayerNote> {
    let energy = f64::from(cx.request.energy.get());
    let at = |cell: u32| cx.groove.tick_of(f64::from(cell * cx.grid.cell));
    let last = written.hits.len().saturating_sub(1);
    let mut out = Vec::with_capacity(written.hits.len());
    for (i, (hit, &pitch)) in written.hits.iter().zip(&written.pitches).enumerate() {
        let (start, end) = (at(offset + hit.cell), at(offset + hit.cell + hit.length));
        let gate = if i == last || hit.length > cx.grid.hold() {
            1.0
        } else {
            GATE
        };
        let accent = if cx.grid.is_anchor(hit.cell) { 6.0 } else { 0.0 };
        let velocity = (74.0 + 0.22 * energy + accent + (r.next_f64() - 0.5) * 10.0).clamp(1.0, 127.0);
        let length = tick(round_half_up((end - start) * gate)).max(STEP_TICKS / 2);
        let start = tick(round_half_up(start));
        out.push(LayerNote {
            start,
            length,
            pitch,
            velocity: byte(round_half_up(velocity)),
            glide_from: None,
        });
    }
    out
}
