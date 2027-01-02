//! Ce qu'on lit dans une boucle finie : ses quatre cellules, sur la grille droite.

use std::borrow::Cow;

use tresi_core::convert::{narrow, tick};
use tresi_core::num::round_half_up;

use crate::maker::pattern::{Hit, Pattern, STEP};
use crate::maker::play::placed;
use crate::maker::sheet::{Colour, Sheet};
use crate::note::TrackKey::{self, Hat, OpenHat};
use crate::note::{Note, Rhythm};

/// Un roulement : la cellule, le tick de départ et le nombre de coups, l'écart entre eux.
#[derive(Clone, Copy)]
pub struct Roll {
    pub start: u32,
    pub last: u32,
    pub every: u32,
}

/// Les faits d'une boucle.
pub struct Facts<'a> {
    pub sheet: &'a Sheet,
    pub rhythm: &'a Rhythm,
    /// La même boucle sans swing ni décalage, pour lire ses places.
    pub flat: Cow<'a, Rhythm>,
    /// Les cellules, toutes pistes.
    pub cells: [Pattern; 4],
    /// Les cellules sans les coups rares, pour lire la forme.
    pub story: [Pattern; 4],
}

/// Le tick d'une note, son swing enlevé.
fn straight(at: u32, percent: u32) -> u32 {
    const BEAT: u32 = 480;
    let middle = f64::from(BEAT) * f64::from(percent.clamp(50, 75)) / 100.0;
    let inside = f64::from(at % BEAT);
    let moved = if inside <= middle {
        inside * 240.0 / middle
    } else {
        240.0 + (inside - middle) * 240.0 / (f64::from(BEAT) - middle)
    };
    at - at % BEAT + tick(round_half_up(moved))
}

/// La boucle telle qu'elle était écrite : sans son swing ni ses décalages.
#[must_use]
pub fn flat<'a>(sheet: &Sheet, rhythm: &'a Rhythm) -> Cow<'a, Rhythm> {
    if sheet.swing.value == 50 && sheet.push.value.is_empty() {
        return Cow::Borrowed(rhythm);
    }
    let mut out = rhythm.clone();
    for (key, notes) in &mut out.tracks {
        for n in notes {
            n.start_tick = written(sheet, *key, n.start_tick);
        }
    }
    Cow::Owned(out)
}

/// Le tick où une note était écrite : sa double croche si la piste a des décalages, sinon le swing enlevé.
fn written(sheet: &Sheet, key: TrackKey, at: u32) -> u32 {
    let near = (at / STEP).saturating_sub(1)..=at / STEP + 1;
    let pushed = sheet.push.value.iter().any(|p| p.key == key);
    let found = near.map(|s| s * STEP).find(|&t| pushed && placed(sheet, key, t) == at);
    found.unwrap_or_else(|| straight(at, sheet.swing.value))
}

impl<'a> Facts<'a> {
    pub fn read(sheet: &'a Sheet, rhythm: &'a Rhythm) -> Self {
        let (root, long) = (root(rhythm), 2 * sheet.bar());
        let flat = flat(sheet, rhythm);
        let mut cells: [Pattern; 4] = Default::default();
        for (key, notes) in &flat.tracks {
            for n in notes {
                let at = n.start_tick;
                let cell = narrow::<usize, _>((at / long).min(3));
                let hit = Hit {
                    at: at % long,
                    force: Some(n.velocity),
                    degree: n.midi - root,
                };
                cells[cell].add(*key, hit);
            }
        }
        let story = cells.clone().map(|c| without_spots(sheet, c));
        Self {
            sheet,
            rhythm,
            flat,
            cells,
            story,
        }
    }

    /// Les notes d'une piste, là où elles étaient écrites.
    pub fn notes(&self, key: TrackKey) -> &[Note] {
        self.flat.track(key).unwrap_or_default()
    }

    /// Les roulements d'une piste, dans toute la boucle.
    pub fn rolls(&self, key: TrackKey) -> Vec<Roll> {
        let mut out: Vec<Roll> = Vec::new();
        for w in self.notes(key).windows(2) {
            let every = w[1].start_tick - w[0].start_tick;
            if every == 0 || every * 4 >= STEP * 3 {
                continue;
            }
            match out.last_mut() {
                Some(r) if r.last == w[0].start_tick => r.last = w[1].start_tick,
                _ => out.push(Roll {
                    start: w[0].start_tick,
                    last: w[1].start_tick,
                    every,
                }),
            }
        }
        out
    }
}

/// La fondamentale, comme `Settings::root`.
fn root(r: &Rhythm) -> i32 {
    let key: i32 = narrow(r.key);
    tresi_core::time::ONE_SHOT_NOTE + if key <= 5 { key } else { key - 12 }
}

/// Une cellule sans ses coups rares ; une ouverte compte comme la fermée qu'elle remplace.
fn without_spots(sheet: &Sheet, mut cell: Pattern) -> Pattern {
    for colour in sheet.colours.value {
        if let Colour::Spot { key, .. } = colour {
            if *key == OpenHat {
                for h in cell.hits(OpenHat).to_vec() {
                    cell.add(Hat, h);
                }
            }
            cell.set(*key, Vec::new());
        }
    }
    cell
}
