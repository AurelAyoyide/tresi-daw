//! L'écriture de la boucle, phrase après phrase, selon la forme.

use tresi_core::convert::{int, narrow};
use tresi_core::rng::Rng;
use tresi_session::layer::LayerNote;
use tresi_style::record::PhraseForm;
use tresi_theory::chord::Chord;
use tresi_theory::pitch::Pitch;

use super::form::{self, Kind};
use super::pitch::{self, Cadence, Contour, Phrase, Shape};
use super::rhythm::{self, Hit, Spec};
use super::tension::Tension;
use super::{Context, replay, rng};

/// Où commence une phrase : sa première case dans la boucle et la dernière note jouée avant elle.
#[derive(Clone, Copy)]
pub(super) struct At {
    pub(super) offset: u32,
    pub(super) before: Option<Pitch>,
}

/// Une phrase écrite : son rythme, ses hauteurs, son dessin.
#[derive(Clone)]
pub(super) struct Written {
    pub(super) hits: Vec<Hit>,
    pub(super) pitches: Vec<Pitch>,
    pub(super) shape: Shape,
    /// La case de la boucle où elle a été écrite : ses accords sont ceux de cette place.
    pub(super) offset: u32,
}

/// Les notes de la boucle entière.
pub(super) fn loop_notes(cx: &Context<'_>, form: PhraseForm) -> Vec<LayerNote> {
    let mut played: Vec<Written> = Vec::new();
    let mut notes: Vec<LayerNote> = Vec::new();
    for (unit, &kind) in form::plan(form, cx.grid.phrases()).iter().enumerate() {
        let offset = narrow::<u32, usize>(unit) * cx.grid.phrase_cells;
        let mut r = rng(cx.request, narrow::<u32, usize>(unit) + 1);
        let at = At {
            offset,
            before: notes.last().map(|n| n.pitch),
        };
        let written = write(cx, &mut r, &played, at, kind);
        notes.extend(super::notes::to_notes(cx, &mut r, offset, &written));
        played.push(written);
    }
    notes
}

/// Une phrase de la boucle, selon son rôle et les phrases déjà jouées (`played`, la première est l'accroche).
fn write(cx: &Context<'_>, r: &mut Rng, played: &[Written], at: At, kind: Kind) -> Written {
    let Some(hook) = played.first() else {
        return fresh(cx, r, at, kind, None);
    };
    match kind {
        Kind::Hook => replay::repeat(cx, hook, at, hook.pitches.len(), hook.shape),
        Kind::HookClose => {
            let shape = Shape {
                cadence: Cadence::Close,
                ..hook.shape
            };
            replay::repeat(cx, hook, at, hook.pitches.len().saturating_sub(2), shape)
        }
        Kind::Answer | Kind::Close => answer(cx, r, hook, at, kind),
        Kind::Fresh | Kind::FreshOpen => fresh(cx, r, at, kind, Some(hook)),
        Kind::Again(i) => {
            let p = played.get(i).unwrap_or(hook);
            replay::repeat(cx, p, at, p.pitches.len(), p.shape)
        }
        Kind::Varied(i) => varied(cx, r, played.get(i).unwrap_or(hook), at),
    }
}

/// `phrase` reprise avec sa première moitié (rythme et hauteurs) et une fin réécrite, qui conclut si elle finit la
/// boucle ; la fin garde parfois son rythme et ne change que ses notes, à la même part qu'une phrase neuve.
fn varied(cx: &Context<'_>, r: &mut Rng, phrase: &Written, at: At) -> Written {
    let spec = spec(cx, r, at.offset, Kind::Varied(0));
    let hits = replay::kept_rhythm(cx, &spec, at.offset, Some(phrase))
        .unwrap_or_else(|| rhythm::answer(r, &spec, &phrase.hits));
    let half = cells_at(cx, at.offset) / 2;
    let prefix: Vec<Pitch> = phrase
        .hits
        .iter()
        .zip(&phrase.pitches)
        .take_while(|(h, _)| h.cell < half)
        .map(|(_, &p)| p)
        .collect();
    let cadence = if spec.last {
        Cadence::Close
    } else {
        phrase.shape.cadence
    };
    let shape = Shape {
        cadence,
        ..phrase.shape
    };
    let pitches = compose(cx, r, at, &hits, shape, &prefix);
    Written {
        hits,
        pitches,
        shape,
        offset: at.offset,
    }
}

pub(super) fn cells_at(cx: &Context<'_>, offset: u32) -> u32 {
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
    let attacks = rhythm::vary(r, feel.attacks_per_second * seconds * (1.0 + ENERGY_PACE * lean));
    let short = f64::from(feel.short_percent) / 100.0;
    let piqued = if cx.grid.cell > 1 {
        short - SLOW_NEIGHBOUR_SHORT
    } else {
        short * STACCATO_SHARE
    };
    let staccato = (piqued + ENERGY_STACCATO * lean).clamp(0.0, 0.9);
    let attacks = narrow::<usize, i32>(int(attacks).clamp(2, narrow::<i32, u32>(cells / 2).max(2)));
    // le souffle de fin, en doubles croches du vrai tempo (une croche, ou trois doubles croches avant la fin)
    let breath = (if kind.closes() { 3_u32 } else { 2 }).div_ceil(cx.grid.cell);
    Spec {
        cells,
        cell: cx.grid.cell,
        offset,
        weights: &cx.weights,
        attacks,
        breath,
        staccato,
        hold: cx.grid.hold(),
        long: (LONG_REACH * f64::from(feel.long_percent) / 100.0).min(0.9),
        last: offset + cells >= cx.grid.loop_cells,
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

fn fresh(cx: &Context<'_>, r: &mut Rng, at: At, kind: Kind, hook: Option<&Written>) -> Written {
    let offset = at.offset;
    let spec = spec(cx, r, offset, kind);
    let hits = replay::kept_rhythm(cx, &spec, offset, hook).unwrap_or_else(|| rhythm::phrase(r, &spec));
    let contour = Contour::ALL[narrow::<usize, i32>(int((r.next_f64() * 5.0).floor()))];
    let span = 4 + int((r.next_f64() * 4.0).floor());
    let cadence = if kind.closes() { Cadence::Close } else { Cadence::Open };
    let shape = Shape {
        contour,
        span,
        register: kind.lift(),
        cadence,
    };
    let pitches = compose(cx, r, at, &hits, shape, &[]);
    Written {
        hits,
        pitches,
        shape,
        offset: at.offset,
    }
}

fn answer(cx: &Context<'_>, r: &mut Rng, hook: &Written, at: At, kind: Kind) -> Written {
    let offset = at.offset;
    let spec = spec(cx, r, offset, kind);
    let hits =
        replay::kept_rhythm(cx, &spec, offset, Some(hook)).unwrap_or_else(|| rhythm::answer(r, &spec, &hook.hits));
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
        register: kind.lift(),
        cadence,
        ..hook.shape
    };
    let pitches = compose(cx, r, at, &hits, shape, &prefix);
    Written {
        hits,
        pitches,
        shape,
        offset: at.offset,
    }
}

/// `pitch` déplacée de `degrees` degrés dans la gamme de la mélodie.
pub(super) fn shifted(cx: &Context<'_>, pitch: Pitch, degrees: i32) -> Pitch {
    let pool = &cx.palette.pool;
    let index = pool.iter().position(|&p| p == pitch).unwrap_or(pool.len() / 2);
    let moved = narrow::<i32, usize>(index) + degrees;
    pool[narrow::<usize, i32>(moved.clamp(0, narrow::<i32, usize>(pool.len()) - 1))]
}

pub(super) fn compose(
    cx: &Context<'_>,
    r: &mut Rng,
    at: At,
    hits: &[Hit],
    shape: Shape,
    prefix: &[Pitch],
) -> Vec<Pitch> {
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
        tension: Tension {
            share: f64::from(cx.style.melody.held_tension_percent) / 100.0,
            from_cells: (4 / cx.grid.cell).max(1),
        },
    };
    pitch::pitches(r, &cx.palette, &phrase, shape, prefix)
}

/// L'accord qui sonne sur la case `cell` de la boucle.
pub(super) fn chord_at(cx: &Context<'_>, cell: u32) -> Chord {
    crate::support::chord_at(cx.harmony, cell * cx.grid.cell)
}
