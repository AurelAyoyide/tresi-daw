//! Compare deux versions d'un style par des mesures qui ne passent pas par la note du moteur unique :
//! `cargo run -p tresi-rhythm --example comparer_pilotes -- trap 7 9`. Chaque version joue les mêmes 600 graines.

use std::collections::HashSet;

use tresi_rhythm::TrackKey::{self, Bass808, Hat, Kick, OpenHat, Perc, Snare};
use tresi_rhythm::{Note, Rhythm, Style, generate, parse_code};

const STEP: u32 = 120;
const BAR: u32 = 16 * STEP;
const CELL: u32 = 2 * BAR;
const LOOPS: u32 = 600;

/// Les places du kick dans 17 morceaux, en % (`docs/mesures/FORMES-ET-LIENS.md`).
const REAL_KICK: [(u32, f64); 12] = [
    (0, 93.0),
    (6, 32.0),
    (12, 71.0),
    (14, 21.0),
    (18, 28.0),
    (20, 60.0),
    (22, 9.0),
    (24, 0.0),
    (26, 44.0),
    (28, 6.0),
    (30, 12.0),
    (8, 0.0),
];

fn hits(r: &Rhythm, key: TrackKey, from: u32, long: u32) -> Vec<u32> {
    let inside = |n: &&Note| (from..from + long).contains(&n.start_tick);
    let notes = r.track(key).unwrap_or_default();
    notes.iter().filter(inside).map(|n| n.start_tick - from).collect()
}

fn per_loop(all: &[Rhythm], count: impl Fn(&Rhythm) -> u32) -> f64 {
    f64::from(all.iter().map(count).sum::<u32>()) / f64::from(LOOPS)
}

fn many(len: usize) -> u32 {
    u32::try_from(len).unwrap_or(u32::MAX)
}

/// Toutes les pistes d'une mesure, sans les forces.
fn bar(r: &Rhythm, b: u32) -> Vec<Vec<u32>> {
    r.tracks.iter().map(|(k, _)| hits(r, *k, b * BAR, BAR)).collect()
}

/// Écart moyen, en points de %, entre les places du kick et celles des vrais morceaux.
fn kick_gap(all: &[Rhythm]) -> f64 {
    let played = |step: u32| {
        per_loop(all, |r| {
            (0..4)
                .map(|c| many(hits(r, Kick, c * CELL + step * STEP, 1).len()))
                .sum()
        }) * 25.0
    };
    REAL_KICK.iter().map(|(s, p)| (played(*s) - p).abs()).sum::<f64>() / 12.0
}

/// Les boucles d'une version.
fn loops(style: Style, version: &str) -> Vec<Rhythm> {
    (0..LOOPS)
        .map(|i| {
            let (tempo, energy) = (style.tempo().default, [30, 50, 80][(i % 3) as usize]);
            let code = format!("{}-{version}-{}-{tempo}-{energy}-0", style.id(), i * 7_919 + 1_000);
            generate(&parse_code(&code).unwrap_or_else(|e| panic!("{code} : {e}")))
        })
        .collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let style = args
        .first()
        .and_then(|s| Style::from_prefix(s))
        .expect("un style, puis des versions");
    for version in &args[1..] {
        let all = loops(style, version);
        println!("## {}-{version}", style.id());
        for key in [Kick, Bass808, Snare, Hat, OpenHat, Perc] {
            let mean = per_loop(&all, |r| many(hits(r, key, 0, 8 * BAR).len())) / 4.0;
            let present = per_loop(&all, |r| u32::from(!hits(r, key, 0, 8 * BAR).is_empty())) * 100.0;
            println!(
                "{:8} {mean:5.2} par cellule, dans {present:3.0} % des boucles",
                key.id()
            );
        }
        println!(
            "écart des places du kick aux 17 morceaux : {:.1} points",
            kick_gap(&all)
        );
        let distinct = per_loop(&all, |r| many((0..8).map(|b| bar(r, b)).collect::<HashSet<_>>().len()));
        println!("mesures différentes sur 8 : {distinct:.1}");
        for key in [Kick, Bass808, Hat] {
            let moved = |a: u32, b: u32| {
                per_loop(&all, |r| {
                    u32::from(hits(r, key, a * CELL, CELL) != hits(r, key, b * CELL, CELL))
                }) * 100.0
            };
            println!(
                "{:8} change de A à B {:3.0} %, de B à la fin {:3.0} %",
                key.id(),
                moved(0, 1),
                moved(1, 3)
            );
        }
        let kicks: HashSet<Vec<u32>> = all.iter().map(|r| hits(r, Kick, 0, 8 * BAR)).collect();
        println!("lignes de kick différentes : {} sur {LOOPS}\n", kicks.len());
    }
}
