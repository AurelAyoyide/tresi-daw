//! Le jeu d'une boucle qui a une forme (`form.rs`) : ses sections posées bout à bout, les retouches d'une section qui
//! revient et la fin de la phrase.

use tresi_core::convert::small;
use tresi_core::rng::Rng;

use crate::draft::Draft;
use crate::note::TrackKey::{self, Bass808, Clap, Conga, Cowbell, Hat, Kick, OpenHat, Perc, Rim, Shaker, Snare, Tom};
use crate::settings::Settings;
use crate::styles::common::{chance, index, stream};
use crate::world::choke;
use crate::world::form::{self, End, Plan};
use crate::world::play::{self, CELL, Order};
use crate::world::recipe::Recipe;
use crate::world::spec::{Bass, Part};

/// Les charlestons et le shaker.
pub(super) const SOFT: [TrackKey; 3] = [Hat, OpenHat, Shaker];

/// Les pas d'une cellule où une retouche peut tomber : tout sauf la dernière moitié de mesure.
pub(super) const FREE: usize = 24;

/// La cellule retouchée : un coup de moins (deux dans une piste serrée) ou un coup doux juste avant un autre. Le
/// premier pas d'une mesure ne part jamais, et la fin de la cellule reste libre pour la fin de la phrase, qui
/// effacerait la retouche.
fn touch(rng: &mut Rng, cell: [bool; CELL]) -> [bool; CELL] {
    let mut out = cell;
    let mut hits: Vec<usize> = (0..FREE).filter(|&i| cell[i] && i % 16 != 0).collect();
    let pickups: Vec<usize> = (3..FREE)
        .filter(|&i| cell[i] && !cell[i - 1] && !cell[i - 2])
        .map(|i| i - 1)
        .collect();
    if !pickups.is_empty() && (hits.len() < 4 || chance(rng, 0.5)) {
        out[pickups[index(rng, pickups.len())]] = true;
        return out;
    }
    let most = if hits.len() >= 16 { 2 } else { 1 };
    for _ in 0..most.min(hits.len()) {
        out[hits.remove(index(rng, hits.len()))] = false;
    }
    out
}

/// Une piste sur 8 mesures : sa partie dans chaque section, retouchée quand la section revient.
fn track(rng: &mut Rng, plan: &Plan, i: usize, e: f64) -> Vec<Draft> {
    let parts: [&Part; 3] = [&plan.sections[0][i], &plan.sections[1][i], &plan.sections[2][i]];
    let a = play::draw(rng, &parts[0].steps, e);
    let mut cells = [a; 3];
    for s in 1..3 {
        cells[s] = if parts[s].steps == parts[0].steps {
            play::vary(rng, parts[s], a, e)
        } else {
            play::draw(rng, &parts[s].steps, e)
        };
    }
    let mut out = Vec::new();
    for (at, &s) in plan.order.iter().enumerate() {
        let mut cell = cells[s];
        if plan.order[..at].contains(&s) {
            cell = play::vary(rng, parts[s], cell, e);
        }
        if plan.touched.contains(&(at, parts[s].key)) {
            cell = touch(rng, cell);
        }
        out.extend(play::hits(rng, parts[s], &cell, at * CELL));
    }
    out
}

/// Retire les coups de `[from, to)` des pistes `keys`.
fn silence(tracks: &mut [(TrackKey, Vec<Draft>)], keys: &[TrackKey], from: f64, to: f64) {
    for (_, notes) in tracks.iter_mut().filter(|(k, _)| keys.contains(k)) {
        // Un coup joué un peu en retard (le swing d'une piste) appartient au pas d'où il part.
        notes.retain(|n| n.step < from - 0.3 || n.step >= to - 0.3);
    }
}

/// Les remplissages de fin de phrase, en pas de la dernière mesure : une noire au plus, sans roulement plus serré que
/// la double croche.
const FILLS: [&[usize]; 5] = [
    &[12, 14, 15],
    &[13, 14, 15],
    &[12, 13, 14, 15],
    &[14, 15],
    &[12, 13, 15],
];

/// Deux cellules du milieu sorties égales : tout sauf le kick, la caisse claire et le clap respire à la fin de la
/// seconde. Puis la fin de la phrase ; si la dernière cellule en copie encore une autre, la batterie s'arrête un temps entier.
fn finish(rng: &mut Rng, tracks: &mut [(TrackKey, Vec<Draft>)], plan: &Plan) {
    /// Le premier pas de la dernière mesure.
    const LAST: f64 = 112.0;
    /// Toute la batterie.
    const DRUMS: [TrackKey; 11] = [Kick, Clap, Snare, Hat, OpenHat, Perc, Rim, Shaker, Conga, Tom, Cowbell];
    for at in 1..3 {
        if (0..at).any(|c| cell_steps(tracks, c) == cell_steps(tracks, at)) {
            let (from, to) = (at * CELL + CELL - 4 - 2 * at, (at + 1) * CELL);
            silence(tracks, &DRUMS[3..], f64::from(small(from)), f64::from(small(to)));
        }
    }
    if plan.breath {
        silence(tracks, &SOFT, 60.0, 64.0);
    }
    match plan.end {
        End::HatsOut => silence(tracks, &SOFT, LAST + 8.0, LAST + 16.0),
        End::KickOut => silence(tracks, &[Kick], LAST + 8.0, LAST + 16.0),
        End::Stop => silence(tracks, &DRUMS, LAST + 13.0, LAST + 16.0),
        End::Fill(key) => {
            let steps = FILLS[index(rng, FILLS.len())];
            silence(tracks, &[key], LAST + 12.0, LAST + 16.0);
            if let Some((_, notes)) = tracks.iter_mut().find(|(k, _)| *k == key) {
                let first = 118 - 12 * small(steps.len() - 1);
                for (n, &step) in steps.iter().enumerate() {
                    let force = first + 12 * small(n);
                    notes.push(Draft::hit(LAST + f64::from(small(step)), force));
                }
            }
        }
    }
    if (0..3).any(|c| cell_steps(tracks, c) == cell_steps(tracks, 3)) {
        silence(tracks, &DRUMS, LAST + 12.0, LAST + 16.0);
    }
}

/// Les pas joués par chaque piste dans la cellule `c`.
fn cell_steps(tracks: &[(TrackKey, Vec<Draft>)], c: usize) -> Vec<Vec<f64>> {
    let from = f64::from(small(c * CELL));
    let inside = |step: f64| (0.0..32.0).contains(&step);
    tracks
        .iter()
        .map(|(_, notes)| notes.iter().map(|n| n.step - from).filter(|&s| inside(s)).collect())
        .collect()
}

/// Les pistes de batterie de la boucle, sa fin comprise.
fn drums(plan: &Plan, settings: &Settings, salt: u32) -> Vec<(TrackKey, Vec<Draft>)> {
    let e = settings.e();
    let mut tracks: Vec<(TrackKey, Vec<Draft>)> = plan.sections[0]
        .iter()
        .enumerate()
        .filter(|(_, part)| part.key != Bass808)
        .map(|(i, part)| {
            let mut rng = stream(settings, salt + 0x5800 + u32::try_from(i).unwrap_or_default());
            (part.key, track(&mut rng, plan, i, e))
        })
        .collect();
    // Les charlestons s'étouffent avant la fin : deux cellules ne se comparent que sur ce qui s'entend.
    choke(&mut tracks);
    finish(&mut stream(settings, salt + 0x57f1), &mut tracks, plan);
    choke(&mut tracks);
    tracks
}

/// Vrai si la boucle vit : aucune cellule n'en répète une autre, et une section change au moins deux pistes.
fn alive(tracks: &[(TrackKey, Vec<Draft>)]) -> bool {
    let cells: Vec<_> = (0..4).map(|c| cell_steps(tracks, c)).collect();
    let apart = (1..4).all(|b| (0..b).all(|a| cells[a] != cells[b]));
    let moved = |c: &Vec<Vec<f64>>| c.iter().zip(&cells[0]).filter(|(x, y)| x != y).count();
    apart && cells[1..].iter().any(|c| moved(c) >= 2)
}

/// Une boucle composée : sa batterie, l'ordre de ses sections et sa basse.
#[derive(Debug)]
pub struct Shaped {
    /// Les pistes de batterie.
    pub tracks: Vec<(TrackKey, Vec<Draft>)>,
    /// L'ordre des sections.
    pub order: Order,
    /// La basse.
    pub low: Bass,
}

/// La boucle d'une recette qui a une forme. Une boucle sortie plate (une fois sur quelques milliers) se retire.
#[must_use]
pub fn compose(recipe: &Recipe, moving: &[TrackKey], settings: &Settings) -> Shaped {
    /// Combien de tirages au plus.
    const TRIES: u32 = 8;
    let draw = |salt: u32| {
        let (plan, low) = form::plan(recipe, moving, settings, salt);
        let tracks = drums(&plan, settings, salt);
        Shaped {
            tracks,
            order: plan.order,
            low,
        }
    };
    let mut best = draw(0);
    for n in 1..TRIES {
        if alive(&best.tracks) {
            break;
        }
        best = draw(n << 16);
    }
    best
}

#[cfg(test)]
mod tests {
    use super::{CELL, FILLS, touch};
    use tresi_core::rng::{Rng, Seed};

    #[test]
    fn a_fill_stays_inside_the_last_beat() {
        assert!(FILLS.iter().all(|f| f.iter().all(|s| (12..16).contains(s))));
    }

    #[test]
    fn a_touched_cell_always_changes_and_keeps_its_downbeats() {
        for seed in 1..200 {
            let mut rng = Rng::new(Seed::new(seed).expect("graine"));
            for every in [1, 2, 3, 6] {
                let cell: [bool; CELL] = std::array::from_fn(|i| i % every == 0 || i == 16);
                let out = touch(&mut rng, cell);
                assert!(out != cell && out[0] && out[16], "graine {seed}, un coup sur {every}");
            }
        }
    }
}
