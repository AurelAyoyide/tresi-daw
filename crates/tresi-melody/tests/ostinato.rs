//! La mélodie rapide de UK drill, comparée aux 8 mélodies rapides des 27 du kit PRODBYLJS
//! (`docs/mesures/MELODIES-REPRISES.md`) : toutes en croches, de 4 à 8 attaques par mesure, un seul rythme de mesure
//! dans 6 sur 8, 4 ou 5 hauteurs par mesure, la moitié des intervalles plus grands que la tierce majeure.

mod common;

use common::{Case, case, layers, of};
use tresi_melody::lead::fast;
use tresi_session::layer::Role;
use tresi_style::StyleId;

const SEEDS: u64 = 300;

fn fast_cases(id: StyleId) -> Vec<Case> {
    (0..SEEDS)
        .map(|seed| case(id.style(), seed, 50, 140))
        .filter(|c| fast(c.style, &c.request))
        .collect()
}

/// Les attaques de chaque mesure : (départ dans la mesure, hauteur).
fn bars(c: &Case) -> Vec<Vec<(u32, u8)>> {
    let bar = c.groove.loop_ticks() / c.groove.bars();
    (0..c.groove.bars())
        .map(|b| {
            let inside = c.lead.notes().iter().filter(|n| n.start / bar == b);
            inside.map(|n| (n.start - b * bar, n.pitch.value())).collect()
        })
        .collect()
}

#[test]
fn about_a_third_of_uk_drill_loops_are_fast_and_no_trap_loop() {
    let share = 100.0 * f64::from(u32::try_from(fast_cases(StyleId::UkDrill).len()).expect("petit"));
    let share = share / f64::from(u32::try_from(SEEDS).expect("petit"));
    assert!(
        (20.0..=40.0).contains(&share),
        "UK drill : {share:.0} % de mélodies rapides (kit : 30 %)"
    );
    assert!(
        fast_cases(StyleId::Trap).is_empty(),
        "la trap n'a pas de mélodie rapide"
    );
}

#[test]
fn the_fast_melody_plays_four_to_eight_eighths_a_bar_on_one_rhythm() {
    let eighth = 240;
    for c in fast_cases(StyleId::UkDrill) {
        let all = bars(&c);
        let rhythm = |b: &Vec<(u32, u8)>| b.iter().map(|n| n.0).collect::<Vec<_>>();
        for (k, b) in all.iter().enumerate() {
            let last = k + 1 == all.len();
            assert!(
                last || (4..=8).contains(&b.len()),
                "graine {} : {} attaques",
                c.seed,
                b.len()
            );
            assert!(
                b.iter().all(|n| n.0 % eighth == 0),
                "graine {} : hors des croches",
                c.seed
            );
            let first = rhythm(&all[0]);
            assert!(
                last || rhythm(b) == first,
                "graine {} : la mesure {k} change de rythme",
                c.seed
            );
        }
        assert!(
            c.lead.notes().iter().all(|n| n.length <= eighth),
            "graine {} : une note dépasse la croche",
            c.seed
        );
    }
}

#[test]
fn the_fast_melody_is_an_arpeggio_of_few_pitches() {
    let (mut moves, mut leaps) = (0u32, 0u32);
    for c in fast_cases(StyleId::UkDrill) {
        for b in bars(&c) {
            let mut classes: Vec<u8> = b.iter().map(|n| n.1 % 12).collect();
            classes.sort_unstable();
            classes.dedup();
            assert!(
                classes.len() <= 5,
                "graine {} : {} hauteurs dans une mesure",
                c.seed,
                classes.len()
            );
        }
        let pitches: Vec<u8> = c.lead.notes().iter().map(|n| n.pitch.value()).collect();
        for w in pitches.windows(2) {
            moves += 1;
            leaps += u32::from(w[0].abs_diff(w[1]) > 4);
        }
    }
    let share = 100.0 * f64::from(leaps) / f64::from(moves.max(1));
    assert!((30.0..=75.0).contains(&share), "{share:.0} % de sauts (kit : 49 %)");
}

#[test]
fn no_arpeggio_or_counter_melody_plays_over_the_fast_melody() {
    for c in fast_cases(StyleId::UkDrill) {
        let all = layers(&c);
        assert!(
            of(&all, Role::Arp).is_none(),
            "graine {} : un arpège sur la mélodie rapide",
            c.seed
        );
        assert!(
            of(&all, Role::Counter).is_none(),
            "graine {} : une contre-mélodie",
            c.seed
        );
    }
}
