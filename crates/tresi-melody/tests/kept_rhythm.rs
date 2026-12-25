//! Le motif d'une boucle tient d'abord à son rythme (`docs/mesures/MELODIES-REPRISES.md`) : une phrase aux notes
//! neuves garde le rythme de l'accroche dans 33 % des cas sur les 100 mélodies de trap et 38 % sur les 27 de UK drill,
//! et 82 % des boucles de trap n'ont qu'un ou deux rythmes de phrase. Le choix se fait par boucle : toutes ses phrases
//! neuves gardent le rythme dans 29 % des boucles de trap qui en ont (35 % en UK drill), certaines seulement dans 16 %
//! (20 %). Avant ce réglage, le moteur le gardait dans
//! 12 % et 9 % des cas, et 6 % de ses boucles de trap n'avaient qu'un rythme (39 % dans le kit).

mod common;

use common::{case, replays, top_line};
use tresi_style::StyleId;

const SEEDS: u64 = 300;

fn phrases(id: StyleId, seed: u64) -> Vec<Vec<(u32, u8)>> {
    top_line(&case(id.style(), seed, 50, 140)).1
}

fn rhythm(p: &[(u32, u8)]) -> Vec<u32> {
    p.iter().map(|n| n.0).collect()
}

/// Les parts (en %) : des phrases aux notes neuves qui gardent le rythme de l'accroche, des boucles qui n'ont qu'un
/// ou deux rythmes de phrase, et des boucles à phrases neuves qui le gardent sur toutes.
fn shares(id: StyleId) -> (f64, f64, f64) {
    let (mut new, mut kept, mut few, mut loops, mut whole) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for seed in 0..SEEDS {
        let all = phrases(id, seed);
        let fresh: Vec<bool> = (1..all.len())
            .filter(|&k| !all[..k].iter().any(|p| replays(p, &all[k])))
            .map(|k| rhythm(&all[k]) == rhythm(&all[0]))
            .collect();
        new += real(fresh.len());
        kept += real(fresh.iter().filter(|&&k| k).count());
        if !fresh.is_empty() {
            loops += 1.0;
            if fresh.iter().all(|&k| k) {
                whole += 1.0;
            }
        }
        let mut rhythms: Vec<Vec<u32>> = all.iter().map(|p| rhythm(p)).collect();
        rhythms.sort_unstable();
        rhythms.dedup();
        if rhythms.len() <= 2 {
            few += 1.0;
        }
    }
    let total = f64::from(u32::try_from(SEEDS).expect("petit"));
    (100.0 * kept / new, 100.0 * few / total, 100.0 * whole / loops)
}

fn real(n: usize) -> f64 {
    f64::from(u32::try_from(n).expect("petit"))
}

#[test]
fn trap_keeps_the_hook_rhythm_like_the_kit() {
    let (kept, few, whole) = shares(StyleId::Trap);
    assert!(
        (19.0..=39.0).contains(&whole),
        "trap : {whole:.0} % des boucles gardent le rythme partout (kit : 29 %)"
    );
    assert!(
        (23.0..=43.0).contains(&kept),
        "trap : {kept:.0} % des phrases neuves gardent le rythme (kit : 33 %)"
    );
    assert!(
        few >= 60.0,
        "trap : {few:.0} % des boucles ont un ou deux rythmes (kit : 82 %)"
    );
}

#[test]
fn uk_drill_keeps_the_hook_rhythm_like_the_kit() {
    let (kept, few, whole) = shares(StyleId::UkDrill);
    assert!(
        (23.0..=47.0).contains(&whole),
        "UK drill : {whole:.0} % des boucles gardent le rythme partout (kit : 35 %)"
    );
    assert!(
        (28.0..=48.0).contains(&kept),
        "UK drill : {kept:.0} % des phrases neuves gardent le rythme (kit : 38 %)"
    );
    assert!(
        few >= 60.0,
        "UK drill : {few:.0} % des boucles ont un ou deux rythmes (kit : 82 %)"
    );
}
