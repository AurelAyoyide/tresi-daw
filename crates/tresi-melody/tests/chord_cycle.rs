//! La couche d'accords se répète à chaque tour de la suite, comme dans les vraies boucles
//! (`docs/mesures/MELODIES-REPRISES.md` : la suite revient toutes les quatre mesures ou moins dans 76 % des mélodies
//! de trap et toutes celles de UK drill). Avant ce réglage, chaque venue d'un accord retirait ses notes ajoutées et sa
//! place : au second tour, la boucle ne rejouait plus le premier.

mod common;

use common::{case, layers, of};
use tresi_core::time::STEP_TICKS;
use tresi_session::layer::Role;
use tresi_style::StyleId;

const SEEDS: u64 = 150;

/// Pour chaque accord de la session, les hauteurs que la couche d'accords y joue, triées.
fn sounding(id: StyleId, seed: u64) -> Vec<(String, Vec<u8>)> {
    let c = case(id.style(), seed, 50, 140);
    let all = layers(&c);
    let Some(chords) = of(&all, Role::Chords) else {
        return Vec::new();
    };
    let events = c.plan.harmony.chords();
    events
        .iter()
        .map(|e| {
            let (from, to) = (e.start * STEP_TICKS, (e.start + e.length) * STEP_TICKS);
            let mut pitches: Vec<u8> = chords
                .notes()
                .iter()
                .filter(|n| (from..to).contains(&n.start))
                .map(|n| n.pitch.value())
                .collect();
            pitches.sort_unstable();
            pitches.dedup();
            (format!("{:?}", e.chord), pitches)
        })
        .collect()
}

/// Le nombre de venues d'un accord déjà entendu, et celles qui ne sonnent pas comme la première.
fn returns(id: StyleId) -> (usize, Vec<String>) {
    let (mut seen, mut wrong) = (0, Vec::new());
    for seed in 0..SEEDS {
        let all = sounding(id, seed);
        for (k, (chord, pitches)) in all.iter().enumerate() {
            if let Some((_, first)) = all[..k].iter().find(|(c, _)| c == chord) {
                seen += 1;
                if first != pitches {
                    wrong.push(format!("graine {seed}, accord {k} : {first:?} puis {pitches:?}"));
                }
            }
        }
    }
    (seen, wrong)
}

#[test]
fn a_chord_that_comes_back_sounds_the_same() {
    for id in [StyleId::Trap, StyleId::UkDrill] {
        let (seen, wrong) = returns(id);
        assert!(seen > 100, "{id:?} : trop peu de retours d'accord ({seen}) pour juger");
        assert!(
            wrong.is_empty(),
            "{id:?} : {} retours différents : {:?}",
            wrong.len(),
            &wrong[..wrong.len().min(3)]
        );
    }
}
