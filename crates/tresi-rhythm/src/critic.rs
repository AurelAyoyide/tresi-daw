//! Le contrôleur : les erreurs qu'une oreille entend dans une boucle de batterie, cherchées avant toute écoute.
//!
//! Chaque règle vient d'une remarque de l'utilisateur à l'écoute (`ecoute/AVIS.md`) : « pas dans les temps »,
//! « trop de roulements », « des roulements trop longs », « trop répétitif ». Une boucle d'un moteur actuel ne doit
//! en avoir aucune (`tests/critic.rs`) ; `risk` dit quelles boucles méritent quand même d'être écoutées d'abord.

use crate::note::{Note, Rhythm, TrackKey};
use crate::style::Style;

/// Ticks d'un pas (une double croche à 480 par noire).
const STEP: u32 = 120;
/// Une note forte : au-dessus, un coup de snare ou de clap s'entend comme un appui.
const LOUD: u8 = 90;
/// Le plus long roulement, en pas (une noire).
const LONGEST_ROLL: u32 = 4;

/// Deux coups plus serrés que les trois quarts d'une double croche font un roulement (triples croches à 60, triolets à
/// 80) ; une double croche retardée par le swing du 2-step (90) n'en fait pas un.
const ROLL_GAP: u32 = STEP * 3 / 4;

/// Vrai si le tick tombe sur la grille des doubles croches.
const fn on_grid(t: u32) -> bool {
    t.is_multiple_of(STEP)
}

/// Les roulements d'une piste : les suites d'au moins deux coups plus serrés que `ROLL_GAP` qui en
/// comptent au moins un hors de la grille (un coup seul, joué un peu en avance ou en retard, n'en est pas un) ; pour
/// chacun, le tick où il part et celui de son dernier coup.
fn rolls(notes: &[Note]) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < notes.len() {
        let mut j = i;
        while j + 1 < notes.len() && notes[j + 1].start_tick - notes[j].start_tick < ROLL_GAP {
            j += 1;
        }
        if j > i && notes[i..=j].iter().any(|n| !on_grid(n.start_tick)) {
            out.push((notes[i].start_tick, notes[j].start_tick));
        }
        i = j + 1;
    }
    out
}

/// Les erreurs des roulements d'une piste : partis hors d'une croche, plus longs qu'une noire, trop nombreux.
fn roll_issues(name: &str, key: TrackKey, found: &[(u32, u32)]) -> Vec<String> {
    let mut out = Vec::new();
    for &(from, last) in found {
        if !from.is_multiple_of(2 * STEP) {
            out.push(format!("{name} : roulement parti hors d'une croche (tick {from})"));
        }
        if last - from > LONGEST_ROLL * STEP {
            out.push(format!("{name} : roulement de plus d'une noire (tick {from})"));
        }
    }
    let most = match key {
        TrackKey::Hat => 8,
        _ => 4,
    };
    if found.len() > most {
        out.push(format!(
            "{name} : {} roulements en 8 mesures (au plus {most})",
            found.len()
        ));
    }
    out
}

/// Les erreurs d'une piste.
fn track_issues(r: &Rhythm, key: TrackKey, notes: &[Note]) -> Vec<String> {
    let mut out = Vec::new();
    let name = key.id();
    let swung = r.style == Style::BoomBap || r.groove.swing().percent() != 50;
    // Le catalogue (reggaeton, afro…) appuie ses contretemps : c'est son rythme, pas une erreur.
    let syncopated = matches!(r.style, Style::World(_));
    for w in notes.windows(2) {
        if w[0].start_tick == w[1].start_tick {
            out.push(format!("{name} : deux coups au tick {}", w[0].start_tick));
        }
    }
    let found = rolls(notes);
    let in_roll = |t: u32| found.iter().any(|&(from, last)| (from..=last).contains(&t));
    // Un coup seul : ni la double croche d'avant ni celle d'après ne jouent (un remplissage en doubles croches passe).
    let alone = |t: u32| {
        !notes
            .iter()
            .any(|n| n.start_tick + STEP == t || n.start_tick == t + STEP)
    };
    for n in notes {
        let t = n.start_tick;
        if !swung && !t.is_multiple_of(15) && !t.is_multiple_of(20) {
            out.push(format!("{name} : hors des temps au tick {t}"));
        }
        let accent = matches!(key, TrackKey::Snare | TrackKey::Clap) && n.velocity >= LOUD;
        if !swung && !syncopated && accent && on_grid(t) && (t / STEP) % 2 == 1 && !in_roll(t) && alone(t) {
            out.push(format!(
                "{name} : coup fort sur un contretemps de double croche (pas {})",
                t / STEP % 16
            ));
        }
    }
    if !swung {
        out.extend(roll_issues(name, key, &found));
    }
    out
}

/// Vrai si les quatre cellules de deux mesures jouent exactement les mêmes coups sur toutes les pistes.
fn all_cells_alike(r: &Rhythm) -> bool {
    let cell = r.loop_ticks / 4;
    r.tracks.iter().all(|(_, notes)| {
        let of = |c: u32| -> Vec<(u32, i32)> {
            notes
                .iter()
                .filter(|n| n.start_tick / cell == c)
                .map(|n| (n.start_tick % cell, n.midi))
                .collect()
        };
        (1..4).all(|c| of(c) == of(0))
    })
}

/// Les erreurs d'une boucle, en clair ; aucune si elle est propre.
#[must_use]
pub fn issues(r: &Rhythm) -> Vec<String> {
    let mut out: Vec<String> = r
        .tracks
        .iter()
        .filter(|(key, _)| *key != TrackKey::Bass808 || r.style != Style::BoomBap)
        .flat_map(|(key, notes)| track_issues(r, *key, notes))
        .collect();
    if all_cells_alike(r) {
        out.push("les quatre cellules de deux mesures sont identiques".to_owned());
    }
    out
}

/// Ce qu'une boucle risque à l'oreille, même sans erreur : ses roulements, ses coups hors de la grille, ses
/// charlestons ouvertes. Les boucles les plus risquées sont celles à écouter d'abord.
#[must_use]
pub fn risk(r: &Rhythm) -> u32 {
    r.tracks
        .iter()
        .map(|(key, notes)| {
            let off = u32::try_from(notes.iter().filter(|n| !on_grid(n.start_tick)).count()).unwrap_or(u32::MAX);
            let rolled = u32::try_from(rolls(notes).len()).unwrap_or(u32::MAX);
            let opens = if *key == TrackKey::OpenHat {
                u32::try_from(notes.len()).unwrap_or(u32::MAX)
            } else {
                0
            };
            off + 4 * rolled + opens
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::rolls;
    use crate::note::Note;

    fn hats(ticks: &[u32]) -> Vec<Note> {
        ticks
            .iter()
            .map(|&start_tick| Note {
                start_tick,
                duration_ticks: 10,
                midi: 60,
                velocity: 80,
                open: false,
                glide_from: None,
            })
            .collect()
    }

    #[test]
    fn a_swung_sixteenth_is_not_a_roll() {
        // Le swing du 2-step retarde une double croche de 30 ticks : il reste 90 ticks jusqu'à la suivante.
        assert_eq!(rolls(&hats(&[0, 150, 240, 390])), []);
    }

    #[test]
    fn triplets_and_thirty_seconds_are_rolls() {
        assert_eq!(rolls(&hats(&[0, 60, 120])), [(0, 120)]);
        assert_eq!(rolls(&hats(&[240, 320, 400])), [(240, 400)]);
    }
}
