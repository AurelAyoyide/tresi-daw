//! Le tri de candidats : la mélodie gardée est mieux notée qu'une version écrite sans tri, sur des centaines de
//! sessions, et le tri ne trahit aucune dimension.

mod common;

use common::{Case, cases};
use tresi_checks::score::{Score, score};
use tresi_melody::lead::{draft, target};
use tresi_session::drums::Drums;
use tresi_style::StyleId;

fn unsorted(c: &Case) -> Score {
    let layer = draft(
        c.style,
        &c.request,
        c.groove,
        &Drums::none(),
        &c.plan.harmony,
        c.plan.melody_scale,
    )
    .expect("version");
    score(&layer, c.groove, target(c.style, &c.request))
}

fn sorted(c: &Case) -> Score {
    score(&c.lead, c.groove, target(c.style, &c.request))
}

/// La moyenne de chaque dimension : total, ressenti, mouvement, variété, arc, ambitus, rythme.
fn means(scores: &[Score]) -> [f64; 7] {
    let n = f64::from(u32::try_from(scores.len()).expect("petit"));
    let sum = |f: &dyn Fn(&Score) -> f64| scores.iter().map(f).sum::<f64>() / n;
    [
        sum(&|s| s.total),
        sum(&|s| s.feel),
        sum(&|s| s.motion),
        sum(&|s| s.variety),
        sum(&|s| s.arc),
        sum(&|s| s.range),
        sum(&|s| s.rhythm),
    ]
}

#[test]
fn the_kept_melody_scores_better_than_an_unsorted_one() {
    let all = cases(50, 90);
    for id in StyleId::ALL {
        let mine: Vec<&Case> = all.iter().filter(|c| c.style.name == id.style().name).collect();
        let before = means(&mine.iter().map(|c| unsorted(c)).collect::<Vec<_>>());
        let after = means(&mine.iter().map(|c| sorted(c)).collect::<Vec<_>>());
        println!("{} : sans tri {before:.3?}", id.style().name);
        println!("{} : avec tri {after:.3?}", id.style().name);
        assert!(
            after[0] > before[0] + 0.03,
            "{} : {:.3} contre {:.3}",
            id.style().name,
            after[0],
            before[0]
        );
        for d in 1..7 {
            assert!(
                after[d] > before[d] - 0.05,
                "{} : la dimension {d} recule ({:.3} contre {:.3})",
                id.style().name,
                after[d],
                before[d]
            );
        }
    }
}

#[test]
fn no_candidate_beats_the_kept_one() {
    for c in cases(50, 12) {
        let kept = sorted(&c).total;
        assert!(kept >= unsorted(&c).total, "{} {}", c.style.name, c.seed);
    }
}
