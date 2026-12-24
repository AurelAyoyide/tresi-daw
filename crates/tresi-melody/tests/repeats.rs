//! La mélodie reprend sa figure comme les boucles mesurées (`docs/mesures/MELODIES-REPRISES.md`) : la quatrième
//! phrase rejoue une phrase d'avant dans 55 % des 100 mélodies de trap et 67 % des 27 de UK drill ; elle est neuve
//! dans 5 % et 0 %. Avant ce réglage, le moteur la réécrivait toujours (0 % de reprise, 82 % de phrases neuves).

mod common;

use common::{Case, case};
use tresi_melody::lead::grid::Grid;
use tresi_style::StyleId;

const SEEDS: u64 = 300;

/// Les départs des notes de chaque phrase, comptés depuis le début de la phrase.
fn phrases(c: &Case) -> Vec<Vec<u32>> {
    let g = Grid::of(c.groove, &c.style.melody);
    let span = g.phrase_cells * g.cell * 120;
    (0..g.phrases())
        .map(|k| {
            let from = u32::try_from(k).expect("petit") * span;
            let inside = c
                .lead
                .notes()
                .iter()
                .filter(|n| n.start >= from && n.start < from + span);
            inside.map(|n| n.start - from).collect()
        })
        .collect()
}

/// La part (en %) des boucles dont la dernière phrase rejoue une phrase d'avant, et celle où elle ne garde même pas
/// la première moitié d'une phrase d'avant.
fn shares(id: StyleId) -> (f64, f64) {
    let (mut replayed, mut new) = (0.0, 0.0);
    for seed in 0..SEEDS {
        let c = case(id.style(), seed, 50, 140);
        let g = Grid::of(c.groove, &c.style.melody);
        let half = g.phrase_cells / 2 * g.cell * 120;
        let all = phrases(&c);
        let (last, before) = all.split_last().expect("des phrases");
        let rhyme = |p: &Vec<u32>| p.iter().copied().filter(|&t| t < half).collect::<Vec<_>>();
        if before.contains(last) {
            replayed += 1.0;
        } else if !before.iter().any(|p| rhyme(p) == rhyme(last)) {
            new += 1.0;
        }
    }
    let total = f64::from(u32::try_from(SEEDS).expect("petit"));
    (100.0 * replayed / total, 100.0 * new / total)
}

#[test]
fn trap_replays_its_figure_like_the_kit() {
    let (replayed, new) = shares(StyleId::Trap);
    assert!(
        (40.0..=70.0).contains(&replayed),
        "trap : {replayed:.0} % de reprises (kit : 55 %)"
    );
    assert!(new <= 15.0, "trap : {new:.0} % de fins neuves (kit : 5 %)");
}

#[test]
fn uk_drill_replays_its_figure_like_the_kit() {
    let (replayed, new) = shares(StyleId::UkDrill);
    assert!(
        (52.0..=82.0).contains(&replayed),
        "UK drill : {replayed:.0} % de reprises (kit : 67 %)"
    );
    assert!(new <= 15.0, "UK drill : {new:.0} % de fins neuves (kit : 0 %)");
}
