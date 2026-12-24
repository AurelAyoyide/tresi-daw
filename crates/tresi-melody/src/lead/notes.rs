//! Les notes d'une phrase écrite, posées sur le vrai tempo avec leur force.

use tresi_core::convert::{byte, tick};
use tresi_core::num::round_half_up;
use tresi_core::rng::Rng;
use tresi_core::time::STEP_TICKS;
use tresi_session::layer::LayerNote;

use super::Context;
use super::write::Written;

/// Une note se relâche un peu avant la suivante, comme sous les doigts : elle sonne cette part de sa place (réglé sur
/// la durée médiane mesurée au moteur 41). La dernière note d'une phrase et une note longue résonnent jusqu'au bout.
const GATE: f64 = 0.75;

/// Les notes d'une phrase posées sur le vrai tempo (avec le swing du groove), avec leur force.
pub(super) fn to_notes(cx: &Context<'_>, r: &mut Rng, offset: u32, written: &Written) -> Vec<LayerNote> {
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
