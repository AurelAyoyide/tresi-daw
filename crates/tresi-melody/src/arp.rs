//! L'arpège : les notes de l'accord égrenées en croches (ou en noires au calme) dans l'aigu, en montant, en
//! descendant, ou en montant puis en descendant, sans repartir à zéro à chaque accord.

use tresi_core::convert::{narrow, tick};
use tresi_core::num::round_half_up;
use tresi_session::error::SessionError;
use tresi_session::layer::{Layer, LayerNote, Role};
use tresi_theory::pitch::Pitch;

use crate::support::{Ctx, velocity};

const SALT: u32 = 0x4152_5000;

/// L'arpège de la session.
///
/// # Errors
///
/// [`SessionError::InvalidNote`] si le style n'a pas d'arpège.
pub fn arp(cx: &Ctx<'_>) -> Result<Layer, SessionError> {
    let (range, spec) = (cx.range(Role::Arp)?, cx.spec(Role::Arp)?);
    let mut rng = cx.rng(SALT);
    let rate = spec.attacks_per_bar.min + (spec.attacks_per_bar.max - spec.attacks_per_bar.min) * cx.energy();
    let every = if rate >= 6.0 { 2 } else { 4 };
    let shape = narrow::<usize, i32>(tresi_core::convert::int((rng.next_f64() * 3.0).floor()));
    let mut index = 0_usize;
    let mut notes = Vec::new();
    for event in cx.harmony.chords() {
        let tones: Vec<Pitch> = range
            .pitches()
            .filter(|p| event.chord.contains(p.class()))
            .take(6)
            .collect();
        let order = ordered(&tones, shape);
        for step in (event.start..event.end()).step_by(narrow(every)) {
            let Some(&pitch) = order.get(index % order.len().max(1)) else {
                break;
            };
            index += 1;
            let start = round_half_up(cx.groove.tick_of(f64::from(step)));
            let accent = if step % 4 == 0 { 8.0 } else { 0.0 };
            let length = tick(round_half_up(f64::from(every * 120) * 0.6));
            let velocity = velocity(&mut rng, 60.0 + 14.0 * cx.energy() + accent);
            notes.push(LayerNote {
                start: tick(start),
                length,
                pitch,
                velocity,
                glide_from: None,
            });
        }
    }
    Layer::new(cx.groove, Role::Arp, notes)
}

/// Les notes dans l'ordre du dessin : en montant (0), en descendant (1), en montant puis en descendant (2).
fn ordered(tones: &[Pitch], shape: usize) -> Vec<Pitch> {
    let up = tones.to_vec();
    let down: Vec<Pitch> = tones.iter().rev().copied().collect();
    match shape {
        0 => up,
        1 => down,
        _ => up
            .iter()
            .chain(down.iter().skip(1).take(down.len().saturating_sub(2)))
            .copied()
            .collect(),
    }
}
