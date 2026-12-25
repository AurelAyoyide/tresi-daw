//! Les notes d'une phrase écrite, posées sur le vrai tempo avec leur force.

use tresi_core::convert::{byte, tick};
use tresi_core::num::round_half_up;
use tresi_core::rng::Rng;
use tresi_core::time::STEP_TICKS;
use tresi_session::layer::LayerNote;
use tresi_theory::pitch::Pitch;

use super::Context;
use super::write::Written;

/// Une note se relâche un peu avant la suivante, comme sous les doigts : elle sonne cette part de sa place (réglé sur
/// la durée médiane mesurée au moteur 41). La dernière note d'une phrase et une note longue résonnent jusqu'au bout.
const GATE: f64 = 0.75;

/// Le sel des tirages du toucher de chaque note.
const TOUCH_SALT: u32 = 0x544f_5543;
/// Le sel du tirage qui dit si la mélodie est jouée en arrière du temps.
const LAID_BACK_SALT: u32 = 0x4c41_5445;
/// Un retard se tire vers les petites valeurs (au cube) : la médiane mesurée est bien sous le milieu de l'étendue.
const LATE_CURVE: i32 = 3;
/// Le plus petit retard, en millièmes de temps.
const LATE_LEAST: f64 = 10.0;

/// Les notes d'une phrase posées sur le vrai tempo (avec le swing du groove), avec leur force et leur placement
/// (`Touch` de la fiche). Le toucher de chaque note se tire de sa place dans la phrase (et de sa hauteur pour la
/// force) : une phrase rejouée telle quelle garde ses forces, comme 108 reprises sur 111 du kit de trap, et une note à
/// la même place garde son retard.
/// `r` avance d'un tirage par note, comme avant le toucher, pour que les phrases suivantes restent les mêmes.
pub(super) fn to_notes(cx: &Context<'_>, r: &mut Rng, offset: u32, written: &Written) -> Vec<LayerNote> {
    let touch = cx.style.melody.touch;
    let energy = f64::from(cx.request.energy.get());
    let at = |cell: u32| cx.groove.tick_of(f64::from(cell * cx.grid.cell));
    let late_share = if cx.laid_back {
        f64::from(touch.late_note_percent) / 100.0
    } else {
        0.0
    };
    let last = written.hits.len().saturating_sub(1);
    let mut out = Vec::with_capacity(written.hits.len());
    for (i, (hit, &pitch)) in written.hits.iter().zip(&written.pitches).enumerate() {
        r.next_f64();
        let (start, end) = (at(offset + hit.cell), at(offset + hit.cell + hit.length));
        let gate = if i == last || hit.length > cx.grid.hold() {
            1.0
        } else {
            GATE
        };
        let on_beat = ((offset + hit.cell) * cx.grid.cell * STEP_TICKS).is_multiple_of(4 * STEP_TICKS);
        let accent = if on_beat { touch.beat_accent } else { 0.0 };
        let (mut force, mut place) = (touch_rng(cx, hit.cell, Some(pitch)), touch_rng(cx, hit.cell, None));
        let noise = (force.next_f64() - 0.5) * touch.velocity_spread * 12f64.sqrt();
        let velocity = (74.0 + 0.22 * energy + accent + noise).clamp(1.0, 127.0);
        let late = if place.next_f64() < late_share {
            delay(&mut place, touch.late_most)
        } else {
            0.0
        };
        let length = tick(round_half_up((end - start) * gate - late)).max(STEP_TICKS / 2);
        out.push(LayerNote {
            start: tick(round_half_up(start + late)),
            length,
            pitch,
            velocity: byte(round_half_up(velocity)),
            glide_from: None,
        });
    }
    out
}

/// Vrai si la mélodie de `request` est jouée en arrière du temps, à la part de la fiche.
pub(super) fn laid_back(style: &tresi_style::Style, request: &tresi_session::request::Request) -> bool {
    let share = f64::from(style.melody.touch.laid_back_percent) / 100.0;
    super::rng(request, LAID_BACK_SALT).next_f64() < share
}

/// Un retard, en ticks : de 10 millièmes de temps à `most`, tiré vers les petites valeurs.
fn delay(r: &mut Rng, most: f64) -> f64 {
    let thousandths = LATE_LEAST + (most - LATE_LEAST).max(0.0) * r.next_f64().powi(LATE_CURVE);
    thousandths / 1000.0 * f64::from(4 * STEP_TICKS)
}

/// Le tirage du toucher d'une note, pris de sa case dans la phrase : avec sa hauteur pour la force, seule pour le
/// placement.
fn touch_rng(cx: &Context<'_>, cell: u32, pitch: Option<Pitch>) -> Rng {
    let key = pitch.map_or(0x5000, |p| u32::from(p.value()));
    super::rng(
        cx.request,
        TOUCH_SALT ^ cell.wrapping_mul(0x9e37_79b9) ^ key.wrapping_mul(0x85eb_ca6b),
    )
}
