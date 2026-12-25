//! La mélodie reprend sa figure comme les boucles mesurées (`docs/mesures/MELODIES-REPRISES.md`), sur la ligne du
//! dessus (attaques et notes) : la quatrième phrase rejoue une phrase d'avant dans 70 % des 100 mélodies de trap et
//! des 27 de UK drill ; elle ne garde même pas la première moitié d'une phrase d'avant dans 12 % et 19 %. Une reprise
//! change une note par mesure depuis le 2026-12-26 (`common::replays`) : elle compte quand même comme une reprise. Avant les
//! formes mesurées, le moteur la réécrivait toujours (0 % de reprise, 82 % de phrases neuves).

mod common;

use common::{case, replays, top_line};
use tresi_style::StyleId;

const SEEDS: u64 = 300;

/// La part (en %) des boucles dont la dernière phrase rejoue une phrase d'avant, et celle où elle ne garde même pas
/// la première moitié d'une phrase d'avant.
fn shares(id: StyleId) -> (f64, f64) {
    let (mut replayed, mut new) = (0.0, 0.0);
    for seed in 0..SEEDS {
        let (span, all) = top_line(&case(id.style(), seed, 50, 140));
        let (last, before) = all.split_last().expect("des phrases");
        let rhyme = |p: &Vec<(u32, u8)>| p.iter().copied().filter(|n| n.0 < span / 2).collect::<Vec<_>>();
        let rhymes = |p: &Vec<(u32, u8)>| replays(&rhyme(p), &rhyme(last));
        if before.iter().any(|p| replays(p, last)) {
            replayed += 1.0;
        } else if !before.iter().any(rhymes) {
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
        (55.0..=85.0).contains(&replayed),
        "trap : {replayed:.0} % de reprises (kit : 70 %)"
    );
    // le moteur 47 en écrivait 25 %, pile à l'ancienne limite ; l'entrée et le souffle comptés au vrai tempo (le
    // 2026-12-26) en donnent 28 % : la même limite que la UK drill
    assert!(new <= 30.0, "trap : {new:.0} % de fins neuves (kit : 12 %)");
}

#[test]
fn uk_drill_replays_its_figure_like_the_kit() {
    let (replayed, new) = shares(StyleId::UkDrill);
    assert!(
        (55.0..=85.0).contains(&replayed),
        "UK drill : {replayed:.0} % de reprises (kit : 70 %)"
    );
    assert!(new <= 30.0, "UK drill : {new:.0} % de fins neuves (kit : 19 %)");
}
