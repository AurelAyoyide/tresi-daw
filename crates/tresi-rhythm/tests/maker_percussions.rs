//! Le moteur unique loin de la trap : un kick sur tous les temps avec un clap dessus, aucune charleston, une ouverte sur les
//! contretemps, deux percussions, et des boucles sans grosse caisse. Cette fiche d'essai n'est pas un style.

mod essai;

use essai::{SHEET, loops};
use tresi_rhythm::TrackKey::{self, Conga, Kick};
use tresi_rhythm::maker::Made;
use tresi_rhythm::maker::gate::refusals;

fn share(all: &[Made], key: TrackKey) -> usize {
    let plays = |m: &&Made| m.rhythm.track(key).is_some_and(|n| !n.is_empty());
    all.iter().filter(plays).count()
}

#[test]
fn a_sheet_far_from_trap_passes_the_gate() {
    let found = refusals(&SHEET, &loops(&SHEET, 600));
    assert!(found.is_empty(), "{found:#?}");
}

/// Une piste de la fiche garde sa part : ni la réponse ni la forme ne font entrer ce que la boucle n'a pas.
#[test]
fn a_part_stays_out_of_the_loops_that_do_not_play_it() {
    let all = loops(&SHEET, 400);
    assert!((240..=360).contains(&share(&all, Kick)), "kick : {}", share(&all, Kick));
    assert!(
        (150..=250).contains(&share(&all, Conga)),
        "conga : {}",
        share(&all, Conga)
    );
    for made in all.iter().filter(|m| share(std::slice::from_ref(m), Kick) == 1) {
        assert!(!made.cells[0].hits(Kick).is_empty(), "{}", made.rhythm.seed);
    }
}
