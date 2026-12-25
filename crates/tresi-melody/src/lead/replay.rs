//! Ce qu'une phrase reprend d'une phrase d'avant (`docs/mesures/MELODIES-REPRISES.md`).
//!
//! - Ses notes : une phrase reprise se rejoue note pour note sur les mêmes accords qu'à sa première venue ; sur
//!   d'autres accords, telle quelle à la part de la fiche (toujours en trap et en UK drill, dont les formes sont
//!   mesurées sur la reprise note pour note), sinon ses appuis se recalent sur l'accord du moment. Sur d'autres
//!   accords, elle se rejoue parfois transposée, toutes ses notes décalées d'un même nombre de degrés vers l'accord du
//!   moment (6 mélodies de trap sur 100, 2 de UK drill sur 27).
//! - Son rythme : une phrase aux notes neuves garde parfois celui de l'accroche, le motif de la boucle.
//! - Jamais une copie : une reprise change une note dans chaque mesure de batterie (A devient A'). Rejouées note pour
//!   note, les mesures « font type beat » à l'oreille de l'utilisateur (2026-12-26), même si les kits de trap et de
//!   UK drill le font.

use tresi_core::convert::{int, narrow};
use tresi_core::rng::Rng;
use tresi_theory::chord::Chord;
use tresi_theory::pitch::Pitch;

use super::pitch::Shape;
use super::rhythm::{self, Hit, Spec};
use super::write::{At, Written, cells_at, chord_at, compose};
use super::{Context, rng};

/// `source` reprise à la place `at`, avec ses `keep` premières hauteurs et le dessin `shape` ; reprise entière
/// (`keep` vaut toutes ses notes), elle se rejoue telle quelle si les accords le permettent.
pub(super) fn repeat(cx: &Context<'_>, source: &Written, at: At, keep: usize, shape: Shape) -> Written {
    let offset = at.offset;
    let hits: Vec<Hit> = source
        .hits
        .iter()
        .copied()
        .filter(|h| h.cell < cells_at(cx, offset))
        .collect();
    let pitches = if keep >= source.pitches.len() && literal(cx, source, offset, &hits) {
        let shift = transposition(cx, source, offset, &hits);
        let notes = hits.iter().zip(&source.pitches);
        let copy = notes
            .map(|(h, &p)| {
                let chord = chord_at(cx, offset + h.cell);
                cx.palette.borrow(&chord, in_scale(cx, &chord, shifted(cx, p, shift)))
            })
            .collect();
        // transposée, elle n'est déjà plus une copie
        if shift == 0 {
            ornament(cx, offset, &hits, copy)
        } else {
            copy
        }
    } else {
        let mut r = rng(cx.request, 0x5245_5045 ^ offset);
        compose(cx, &mut r, at, &hits, shape, &source.pitches[..keep.min(hits.len())])
    };
    Written {
        hits,
        pitches,
        shape,
        offset,
    }
}

/// `pitches` avec une note changée dans chaque mesure de batterie de la phrase : une note brève (une seule case),
/// ni la première de la phrase ni la dernière (sa cadence), un ou deux degrés de gamme plus haut ou plus bas, jamais la
/// note d'à côté ni à plus d'une quinte d'elle ; un appui reste sur l'accord du moment. Les notes tenues ne bougent
/// pas : leurs frottements et leurs tensions restent ceux de la phrase reprise. Une mesure sans note brève reste
/// telle quelle.
pub(super) fn ornament(cx: &Context<'_>, offset: u32, hits: &[Hit], mut pitches: Vec<Pitch>) -> Vec<Pitch> {
    let bar = (cx.grid.bar_cells / cx.grid.cell).max(1);
    let last = pitches.len().saturating_sub(1);
    let bars = hits.last().map_or(0, |h| h.cell / bar + 1);
    for b in 0..bars {
        let free: Vec<usize> = (1..last)
            .filter(|&i| hits[i].cell / bar == b && hits[i].length == 1)
            .collect();
        let mut r = rng(cx.request, 0x4F52_4E41 ^ (offset + b * bar));
        let Some(&i) = free.get(pick(&mut r, free.len())) else {
            continue;
        };
        let way = if r.next_f64() < 0.5 { 1 } else { -1 };
        let chord = chord_at(cx, offset + hits[i].cell);
        let anchor = cx.grid.is_anchor(hits[i].cell);
        let (before, after) = (pitches[i - 1], pitches[i + 1]);
        let fits = |p: Pitch| {
            p != pitches[i]
                && p != before
                && p != after
                && p.distance(before) <= 7
                && p.distance(after) <= 7
                && (!anchor || chord.contains(p.class()))
        };
        if let Some(p) = [way, -way, 2 * way, -2 * way]
            .into_iter()
            .map(|d| cx.palette.borrow(&chord, shifted(cx, pitches[i], d)))
            .find(|&p| fits(p))
        {
            pitches[i] = p;
        }
    }
    pitches
}

/// Un rang tiré parmi `len`.
fn pick(r: &mut Rng, len: usize) -> usize {
    narrow::<usize, i32>(int((r.next_f64() * f64::from(narrow::<u32, usize>(len))).floor()))
}

/// Vrai si la reprise se rejoue note pour note : toujours sur les mêmes accords, à la part de la fiche sur d'autres.
fn literal(cx: &Context<'_>, source: &Written, offset: u32, hits: &[Hit]) -> bool {
    let same = hits
        .iter()
        .all(|h| chord_at(cx, offset + h.cell) == chord_at(cx, source.offset + h.cell));
    let share = f64::from(cx.style.melody.literal_repeat_percent) / 100.0;
    same || rng(cx.request, 0x4C49_5445 ^ offset).next_f64() < share
}

/// De combien de degrés une reprise note pour note se décale : aucun sur les mêmes accords ; sur d'autres, à la part
/// de la fiche, le décalage d'un ou deux degrés qui pose le plus de ses appuis sur l'accord du moment.
fn transposition(cx: &Context<'_>, source: &Written, offset: u32, hits: &[Hit]) -> i32 {
    let moved = hits
        .iter()
        .any(|h| chord_at(cx, offset + h.cell) != chord_at(cx, source.offset + h.cell));
    let share = f64::from(cx.style.melody.transposed_repeat_percent) / 100.0;
    if !moved || share <= 0.0 || rng(cx.request, 0x5452_414E ^ offset).next_f64() >= share {
        return 0;
    }
    let off_chord = |shift: i32| {
        let anchors = hits
            .iter()
            .zip(&source.pitches)
            .filter(|(h, _)| cx.grid.is_anchor(h.cell));
        anchors
            .filter(|(h, p)| !chord_at(cx, offset + h.cell).contains(shifted(cx, **p, shift).class()))
            .count()
    };
    [1, -1, 2, -2].into_iter().min_by_key(|&s| off_chord(s)).unwrap_or(0)
}

/// Une note rejouée telle quelle, sauf une note empruntée hors de la gamme que l'accord du moment n'a pas : elle
/// revient à la note de la gamme la plus proche. Un appui hors de l'accord du moment, ou une note tenue qui frotte
/// contre lui, reste : les kits en ont davantage (environ la moitié de leurs appuis hors de l'accord, 15 % de leurs
/// notes tenues de trap qui frottent, 8 % de UK drill). Une note à un demi-ton d'une note empruntée de l'accord la
/// prend (`Palette::borrow`) : ce heurt-là ne se garde jamais.
fn in_scale(cx: &Context<'_>, chord: &Chord, pitch: Pitch) -> Pitch {
    let pool = &cx.palette.pool;
    if pool.contains(&pitch) || chord.contains(pitch.class()) {
        return pitch;
    }
    pool.iter()
        .copied()
        .min_by_key(|p| (p.distance(pitch), *p))
        .unwrap_or(pitch)
}

/// Le rythme de `hook` (l'accroche, ou la phrase variée), si cette phrase aux notes neuves le garde : toute la boucle
/// le garde à la part de la fiche, sinon la phrase seule à la sienne. Tiré à part, pour que le reste de la phrase ne
/// change pas d'un style qui ne le garde jamais à l'autre.
pub(super) fn kept_rhythm(cx: &Context<'_>, spec: &Spec<'_>, offset: u32, hook: Option<&Written>) -> Option<Vec<Hit>> {
    let feel = &cx.style.melody;
    let whole = rng(cx.request, 0x524C_4F4F).next_f64() < f64::from(feel.rhythm_loop_percent) / 100.0;
    let alone = rng(cx.request, 0x5259_544D ^ offset).next_f64() < f64::from(feel.kept_rhythm_percent) / 100.0;
    (whole || alone).then(|| rhythm::kept(spec, &hook?.hits)).flatten()
}

/// `pitch` déplacée de `degrees` degrés dans la gamme de la mélodie.
pub(super) fn shifted(cx: &Context<'_>, pitch: Pitch, degrees: i32) -> Pitch {
    let pool = &cx.palette.pool;
    let index = pool.iter().position(|&p| p == pitch).unwrap_or(pool.len() / 2);
    let moved = narrow::<i32, usize>(index) + degrees;
    pool[narrow::<usize, i32>(moved.clamp(0, narrow::<i32, usize>(pool.len()) - 1))]
}
