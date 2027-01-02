//! Le jeu : les cellules mises bout à bout, les forces tirées dans les bornes de la fiche, la basse tenue jusqu'à la note
//! suivante et ses glissés.

use tresi_core::convert::{narrow, tick};
use tresi_core::num::{clamp, round_half_up};
use tresi_core::rng::Rng;
use tresi_core::time::ONE_SHOT_NOTE;
use tresi_core::weights::pick;

use crate::maker::pattern::{Hit, Pattern, STEP};
use crate::maker::sheet::Sheet;
use crate::note::{Note, TrackKey};
use crate::settings::Settings;
use crate::styles::common::{chance, stream, vel};

/// Le niveau d'un coup d'après sa place : 0 sur un appui, 1 sur une croche, 2 sur une double croche. La grosse caisse et
/// la basse s'appuient sur le 1 ; les autres pistes sur chaque temps.
pub fn level(sheet: &Sheet, key: TrackKey, at: u32) -> usize {
    let strong = if key == TrackKey::Kick || key.is_low() {
        sheet.bar()
    } else {
        sheet.beat()
    };
    if (at / STEP).is_multiple_of(strong / STEP) {
        0
    } else {
        1 + usize::from(at / STEP % 2 == 1)
    }
}

/// La force d'un coup : la sienne, ou celle de sa place.
fn force(rng: &mut Rng, sheet: &Sheet, key: TrackKey, hit: &Hit) -> u8 {
    if let Some(force) = hit.force {
        return force;
    }
    let plan = sheet.forces.value.iter().find(|f| f.key == key);
    let plan = plan.expect("chaque piste a ses forces (`faults`)");
    let (low, high) = plan.levels[level(sheet, key, hit.at)];
    narrow(vel(rng, low, high))
}

/// La plus longue durée d'un coup, en ticks : pour la basse, celle de la ligne de sa mesure, sinon celle de la fiche.
fn held(sheet: &Sheet, key: TrackKey, cell: &Pattern, at: u32) -> u32 {
    if !key.is_low() {
        return STEP;
    }
    let low = &sheet.low.value;
    let line = low
        .lines
        .get(cell.lines[usize::from(at >= sheet.bar())])
        .and_then(|l| l.longest);
    line.unwrap_or(low.longest) * STEP
}

/// Une piste de batterie ou de basse, sur toute la boucle.
fn track(sheet: &Sheet, settings: &Settings, cells: &[Pattern; 4], key: TrackKey, salt: u32) -> Vec<Note> {
    let mut rng = stream(settings, salt);
    let bass = key.is_low();
    let hits: Vec<(u32, Hit, u32)> = (0_u32..)
        .zip(cells)
        .map(|(c, cell)| (c * 2 * sheet.bar(), cell))
        .flat_map(|(from, cell)| {
            let hits = cell.hits(key).iter();
            hits.map(move |h| (from + h.at, *h, held(sheet, key, cell, h.at)))
        })
        .collect();
    let mut out: Vec<Note> = Vec::with_capacity(hits.len());
    for (i, (at, hit, longest)) in hits.iter().enumerate() {
        let next = hits.get(i + 1).map_or(8 * sheet.bar(), |n| n.0);
        let midi = if bass {
            settings.root() + hit.degree
        } else {
            ONE_SHOT_NOTE
        };
        let before = out.last().map(|n| n.midi);
        out.push(Note {
            start_tick: *at,
            duration_ticks: (next - at).min(*longest),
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
        .map(|(key, notes)| (key, tuned(sheet, settings, key, notes)))
        .map(|(key, notes)| (key, place(sheet, key, notes)))
        .collect()
}

/// La charleston qui change de hauteur : une hauteur pour la boucle, un coup sur quatre retire la sienne, et un roulement glisse
/// d'un demi-ton par coup, à une octave au plus.
fn tuned(sheet: &Sheet, settings: &Settings, key: TrackKey, mut notes: Vec<Note>) -> Vec<Note> {
    let heights = sheet.pitch.value.hats;
    if key != TrackKey::Hat || heights.is_empty() {
        return notes;
    }
    let mut rng = stream(settings, 0x006e_0000);
    let base = pick(&mut rng, heights);
    let slide = pick(&mut rng, &[(0, 1.0), (1, 1.0), (-1, 1.0)]);
    let mut run = 0;
    for i in 0..notes.len() {
        let rolled = i > 0 && notes[i].start_tick - notes[i - 1].start_tick < STEP;
        run = if rolled { run + 1 } else { 0 };
        let moved = if rolled {
            slide * run
        } else if chance(&mut rng, 0.25) {
            pick(&mut rng, heights)
        } else {
            0
        };
        notes[i].midi = ONE_SHOT_NOTE + (base + moved).clamp(-12, 12);
    }
    notes
}

/// Où sonne un coup écrit à ce tick : le swing retarde les croches entre les temps, et les doubles croches de moitié ; puis
/// vient le décalage de la piste.
pub fn placed(sheet: &Sheet, key: TrackKey, at: u32) -> u32 {
    const BEAT: u32 = 480;
    let late = f64::from(sheet.swing.value.saturating_sub(50)) / 100.0 * f64::from(BEAT);
    let inside = f64::from(at % BEAT) / 240.0;
    let share = if inside <= 1.0 { inside } else { 2.0 - inside };
    let swung = at + tick(round_half_up(clamp(late * share, 0.0, 119.0)));
    let step: usize = narrow(at % sheet.beat() / STEP);
    let push = sheet.push.value.iter().find(|p| p.key == key);
    let moved = push.filter(|_| at.is_multiple_of(STEP)).and_then(|p| p.ticks.get(step));
    swung.saturating_add_signed(moved.map_or(0, |t| i32::from(*t)))
}

/// Met les coups à leur place, et raccourcit ceux qui déborderaient.
fn place(sheet: &Sheet, key: TrackKey, mut notes: Vec<Note>) -> Vec<Note> {
    for n in &mut notes {
        n.start_tick = placed(sheet, key, n.start_tick);
    }
    // Une note retardée ne déborde jamais sur la suivante : deux notes de basse ne sonnent pas ensemble.
    for i in 1..notes.len() {
        let (before, now) = (notes[i - 1].start_tick, notes[i].start_tick);
        notes[i - 1].duration_ticks = notes[i - 1].duration_ticks.min(now - before);
    }
    if let Some(last) = notes.last_mut() {
        last.duration_ticks = last.duration_ticks.min(8 * sheet.bar() - last.start_tick);
    }
    notes
}
