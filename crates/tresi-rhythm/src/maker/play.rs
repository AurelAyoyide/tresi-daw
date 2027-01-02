//! Le jeu : les cellules mises bout à bout, les forces tirées dans les bornes de la fiche, la basse tenue jusqu'à la note
//! suivante et ses glissés.

use tresi_core::convert::{narrow, tick};
use tresi_core::num::clamp;
use tresi_core::rng::Rng;
use tresi_core::time::ONE_SHOT_NOTE;

use crate::maker::pattern::{CELL, Hit, Pattern, STEP};
use crate::maker::sheet::Sheet;
use crate::note::{Note, TrackKey};
use crate::settings::Settings;
use crate::styles::common::{chance, stream, vel};

/// Ticks de la boucle.
const LOOP: u32 = 4 * CELL;

/// Le niveau d'un coup d'après sa place : 0 sur un appui, 1 sur une croche, 2 sur une double croche. La grosse caisse et
/// la basse s'appuient sur le 1 ; les autres pistes sur chaque temps.
pub fn level(key: TrackKey, at: u32) -> usize {
    let step = at / STEP;
    let beat = if matches!(key, TrackKey::Kick | TrackKey::Bass808) {
        16
    } else {
        4
    };
    if step.is_multiple_of(beat) {
        0
    } else {
        1 + usize::from(step % 2 == 1)
    }
}

/// La force d'un coup : la sienne, ou celle de sa place.
fn force(rng: &mut Rng, sheet: &Sheet, key: TrackKey, hit: &Hit) -> u8 {
    if let Some(force) = hit.force {
        return force;
    }
    let plan = sheet.forces.value.iter().find(|f| f.key == key);
    let plan = plan.expect("chaque piste a ses forces (`faults`)");
    let (low, high) = plan.levels[level(key, hit.at)];
    narrow(vel(rng, low, high))
}

/// Une piste de batterie ou de basse, sur toute la boucle.
fn track(sheet: &Sheet, settings: &Settings, cells: &[Pattern; 4], key: TrackKey, salt: u32) -> Vec<Note> {
    let mut rng = stream(settings, salt);
    let bass = key == TrackKey::Bass808;
    let hits: Vec<(u32, Hit)> = (0_u32..)
        .zip(cells)
        .flat_map(|(c, cell)| cell.hits(key).iter().map(move |h| (c * CELL + h.at, *h)))
        .collect();
    let mut out: Vec<Note> = Vec::with_capacity(hits.len());
    for (i, (at, hit)) in hits.iter().enumerate() {
        let next = hits.get(i + 1).map_or(LOOP, |n| n.0);
        let longest = if bass { sheet.low.value.longest * STEP } else { STEP };
        let midi = if bass {
            settings.root() + hit.degree
        } else {
            ONE_SHOT_NOTE
        };
        let before = out.last().map(|n| n.midi);
        out.push(Note {
            start_tick: *at,
            duration_ticks: (next - at).min(longest),
            midi,
            velocity: force(&mut rng, sheet, key, hit),
            open: key == TrackKey::OpenHat,
            glide_from: before
                .filter(|_| bass)
                .filter(|&b| glides(&mut rng, sheet, settings, b, midi)),
        });
    }
    out
}

/// Vrai si la basse glisse de `from` à `to` : rare, à une octave au plus.
fn glides(rng: &mut Rng, sheet: &Sheet, settings: &Settings, from: i32, to: i32) -> bool {
    let (base, more) = sheet.pitch.value.glide;
    from != to && (from - to).abs() <= 12 && chance(rng, base + more * settings.e())
}

/// Les pistes de la boucle, dans l'ordre de la fiche.
pub fn tracks(sheet: &Sheet, settings: &Settings, cells: &[Pattern; 4], salt: u32) -> Vec<(TrackKey, Vec<Note>)> {
    (0_u32..)
        .zip(sheet.tracks)
        .map(|(i, &key)| (key, track(sheet, settings, cells, key, salt + 1 + i)))
        .map(|(key, notes)| (key, swing(sheet, notes)))
        .collect()
}

/// Retarde les croches entre les temps, et les doubles croches de moitié, selon le swing de la fiche.
fn swing(sheet: &Sheet, mut notes: Vec<Note>) -> Vec<Note> {
    const BEAT: u32 = 480;
    let late = f64::from(sheet.swing.value.saturating_sub(50)) / 100.0 * f64::from(BEAT);
    if late > 0.0 {
        for n in &mut notes {
            let inside = f64::from(n.start_tick % BEAT) / 240.0;
            let share = if inside <= 1.0 { inside } else { 2.0 - inside };
            n.start_tick += tick(clamp(late * share, 0.0, 119.0));
        }
    }
    notes
}
