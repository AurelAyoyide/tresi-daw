//! Le contretemps, ses coups d'appel et les sons de couleur : ils lisent ce qui est déjà posé et prennent les trous.

use tresi_core::convert::narrow;
use tresi_core::rng::Rng;
use tresi_core::weights::pick_index;

use crate::maker::low::draw;
use crate::maker::pattern::{Hit, Pattern, STEP, on};
use crate::maker::sheet::{Chances, Colour, Link, Sheet};
use crate::maker::story::Idea;
use crate::note::TrackKey::{self, Hat, Kick, OpenHat};
use crate::styles::common::chance;

/// Le contretemps des deux mesures ; rien n'est tiré quand la fiche n'en connaît qu'un. Si elle le sépare de la grosse caisse, il
/// prend d'abord une façon qui n'en touche aucune.
pub fn backbeat(rng: &mut Rng, sheet: &Sheet, cell: &mut Pattern) {
    let beat = &sheet.backbeat.value;
    let apart = |l: &Link| l.of == Kick && l.with == beat.key && l.share.1 <= 0.0;
    let apart = sheet.links.value.iter().any(apart);
    let free = |steps: &[u8]| !apart || steps.iter().all(|&s| !cell.plays(Kick, u32::from(s) * STEP));
    let mut weights: Vec<f64> = beat.ways.iter().map(|w| if free(w.1) { w.0 } else { 0.0 }).collect();
    if weights.iter().all(|w| *w <= 0.0) {
        weights = beat.ways.iter().map(|w| w.0).collect();
    }
    let way = if weights.len() > 1 {
        pick_index(rng, &weights)
    } else {
        Some(0)
    };
    let steps = way.and_then(|i| beat.ways.get(i)).map_or(&[][..], |w| w.1);
    cell.set(beat.key, steps.iter().map(|&s| on(s.into())).collect());
}

/// Les coups d'appel : un groupe mesuré, parmi ceux qui ne tombent sur aucun kick, sauf si la fiche le permet.
pub fn calls(rng: &mut Rng, sheet: &Sheet, cell: &mut Pattern) {
    let beat = &sheet.backbeat.value;
    let Some(key) = beat.calls_on else { return };
    let weights: Vec<f64> = beat
        .calls
        .iter()
        .map(|(w, steps)| {
            let clash = !beat.over_kick && steps.iter().any(|&s| cell.plays(Kick, u32::from(s) * STEP));
            if clash { 0.0 } else { *w }
        })
        .collect();
    let steps = pick_index(rng, &weights).map_or(&[][..], |i| beat.calls[i].1);
    cell.set(key, steps.iter().map(|&s| on(s.into())).collect());
}

/// Les phrases de couleur d'une cellule (une cloche).
pub fn motifs(rng: &mut Rng, sheet: &Sheet, cell: &mut Pattern) {
    for colour in sheet.colours.value {
        if let Colour::Motif { key, ways } = colour {
            let weights: Vec<f64> = ways.iter().map(|w| w.0).collect();
            let steps = pick_index(rng, &weights).map_or(&[][..], |i| ways[i].1);
            cell.set(*key, steps.iter().map(|&s| on(s.into())).collect());
        }
    }
}

/// Les percussions de la fiche, dans l'ordre : leur piste, leur présence et leurs manières.
pub(super) fn grooves_of(sheet: &Sheet) -> impl Iterator<Item = (TrackKey, u8, &'static [(f64, Chances)])> {
    sheet.colours.value.iter().filter_map(|c| match *c {
        Colour::Groove { key, presence, ways } => Some((key, presence, ways)),
        _ => None,
    })
}

/// La manière d'une percussion ; rien si elle se tait.
fn way(rng: &mut Rng, presence: u8, ways: &[(f64, Chances)]) -> Option<usize> {
    let weights: Vec<f64> = ways.iter().map(|w| w.0).collect();
    let way = pick_index(rng, &weights);
    way.filter(|_| chance(rng, f64::from(presence) / 100.0))
}

/// La manière de chaque percussion, pour toute la boucle.
pub fn grooves(rng: &mut Rng, sheet: &Sheet) -> Vec<Option<usize>> {
    grooves_of(sheet)
        .map(|(_, presence, ways)| way(rng, presence, ways))
        .collect()
}

/// Les percussions mobiles de la fiche tirent une nouvelle manière pour la section qui répond.
pub fn move_on(rng: &mut Rng, sheet: &Sheet, idea: &mut Idea) {
    for ((key, presence, ways), chosen) in grooves_of(sheet).zip(&mut idea.grooves) {
        if sheet.answer.value.moving.contains(&key) {
            *chosen = way(rng, presence, ways);
        }
    }
}

/// Écrit les percussions d'une cellule, chacune selon sa manière.
pub fn percussion(rng: &mut Rng, sheet: &Sheet, idea: &Idea, cell: &mut Pattern) {
    write(rng, sheet, idea, |_| true, cell);
}

/// Réécrit le seul relais du contretemps : le contretemps a pu se taire ou revenir.
pub fn relay(rng: &mut Rng, sheet: &Sheet, idea: &Idea, cell: &mut Pattern) {
    if let Some(relay) = sheet.backbeat.value.relay {
        write(rng, sheet, idea, |k| k == relay, cell);
    }
}

/// Écrit les percussions voulues d'une cellule.
fn write(rng: &mut Rng, sheet: &Sheet, idea: &Idea, wanted: impl Fn(TrackKey) -> bool, cell: &mut Pattern) {
    let grooves = grooves_of(sheet).zip(&idea.grooves);
    for ((key, _, ways), way) in grooves.filter(|g| wanted(g.0.0)) {
        if let Some(way) = way {
            let steps = draw(rng, sheet, &ways[*way].1, idea.energy);
            cell.set(key, steps.into_iter().map(on).collect());
        } else if !cell.hits(key).is_empty() {
            cell.set(key, Vec::new());
        }
    }
    choke(sheet, cell);
}

/// Le relais du contretemps s'efface quand il joue, sauf un roulement. Puis les liens entiers de la fiche.
///
/// Deux pistes toujours ensemble : la première du lien, si ce n'est ni le kick ni la basse,
/// prend les places de la seconde. Deux pistes jamais ensemble : la première s'efface, et la basse avec son kick.
pub fn bind(sheet: &Sheet, cell: &mut Pattern) {
    let beat = &sheet.backbeat.value;
    let plain = |h: &Hit| h.force.is_none();
    if let Some(relay) = beat.relay.filter(|_| cell.hits(beat.key).iter().any(plain)) {
        cell.keep(relay, |h| h.force.is_some());
    }
    let tied = |l: &&Link| l.share.0 >= 1.0 && l.of != Kick && !l.of.is_low();
    for link in sheet.links.value.iter().filter(tied) {
        let rolled = cell.hits(link.of).iter().filter(|h| h.force.is_some()).copied();
        let same = cell.hits(link.with).iter().map(|h| on(h.at / STEP));
        let hits = rolled.chain(same).collect();
        cell.set(link.of, hits);
    }
    for link in sheet.links.value.iter().filter(|l| l.share.1 <= 0.0) {
        let busy: Vec<u32> = cell.hits(link.with).iter().map(|h| h.at).collect();
        let gone = |h: &Hit| busy.contains(&h.at);
        if link.of == Kick {
            let lost: Vec<u32> = cell.hits(Kick).iter().filter(|h| gone(h)).map(|h| h.at).collect();
            cell.keep(sheet.low_key(), |h| !lost.contains(&h.at));
        }
        cell.keep(link.of, |h| !gone(h));
    }
}

/// Vrai si une ouverte joue tout au long.
pub fn opens(sheet: &Sheet) -> bool {
    grooves_of(sheet).any(|g| g.0 == OpenHat)
}

/// Une ouverte qui joue tout au long fait taire la fermée au même endroit, mais laisse un roulement entier.
pub fn choke(sheet: &Sheet, cell: &mut Pattern) {
    if opens(sheet) {
        let rolled: Vec<u32> = cell
            .hits(Hat)
            .iter()
            .filter(|h| h.force.is_some())
            .map(|h| h.at)
            .collect();
        cell.keep(OpenHat, |h| !rolled.contains(&h.at));
        let open: Vec<u32> = cell.hits(OpenHat).iter().map(|h| h.at).collect();
        cell.keep(Hat, |h| !open.contains(&h.at));
    }
}

/// Les coups rares de la boucle : une place unique, là où les pistes à éviter se taisent dans toutes ses mesures.
pub fn spots(rng: &mut Rng, sheet: &Sheet, cells: &mut [Pattern; 4]) {
    for colour in sheet.colours.value {
        let Colour::Spot {
            key,
            presence,
            places,
            figures,
            avoid,
        } = colour
        else {
            continue;
        };
        if !chance(rng, f64::from(*presence) / 100.0) {
            continue;
        }
        // La place et la figure se tirent ensemble, parmi celles qui tombent toutes dans un trou.
        let options: Vec<(f64, Vec<u32>)> = figures
            .iter()
            .flat_map(|(fw, bars)| {
                places
                    .iter()
                    .map(move |&(step, pw)| (fw * pw, ticks(sheet, bars, step)))
            })
            .map(|(w, at)| {
                let free = at.iter().all(|&t| is_hole(cells, avoid, place(sheet, t)));
                (if free { w } else { 0.0 }, at)
            })
            .collect();
        let weights: Vec<f64> = options.iter().map(|o| o.0).collect();
        if let Some(chosen) = pick_index(rng, &weights) {
            for &t in &options[chosen].1 {
                put(cells, *key, place(sheet, t));
            }
        }
    }
}

/// Les ticks d'un pas dans ces mesures de la boucle.
fn ticks(sheet: &Sheet, bars: &[u8], step: i32) -> Vec<u32> {
    let step: u32 = narrow(step);
    bars.iter().map(|&b| u32::from(b) * sheet.bar() + step * STEP).collect()
}

/// La cellule d'un tick de la boucle, et sa place dedans.
fn place(sheet: &Sheet, tick: u32) -> (usize, u32) {
    let long = 2 * sheet.bar();
    (narrow(tick / long), tick % long)
}

/// Vrai si aucune de ces pistes ne joue à cette place, ni ne roule dans la croche qui suit.
fn is_hole(cells: &[Pattern; 4], avoid: &[TrackKey], (cell, at): (usize, u32)) -> bool {
    let cell = &cells[cell];
    let rolls = |h: &Hit| h.force.is_some() && (at..at + 2 * STEP).contains(&h.at);
    avoid.iter().all(|&k| !cell.plays(k, at)) && !cell.hits(Hat).iter().any(rolls)
}

/// Pose un coup ; une ouverte fait taire la fermée.
fn put(cells: &mut [Pattern; 4], key: TrackKey, (cell, at): (usize, u32)) {
    let cell = &mut cells[cell];
    if key == OpenHat {
        cell.keep(Hat, |h| h.at != at);
    }
    cell.add(key, on(at / STEP));
}
