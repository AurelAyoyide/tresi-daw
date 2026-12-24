//! Les tensions tenues, comparées aux kits (`docs/mesures/MELODIES-REPRISES.md`) : sur la ligne du dessus, 27 % des
//! notes tenues d'un temps ou plus sont une neuvième, une onzième ou une treizième de l'accord en UK drill, 17 % en
//! trap ; aucune ne frotte d'un demi-ton contre une note de l'accord.

mod common;

use common::{Case, phrased};
use tresi_melody::support::chord_at;
use tresi_style::StyleId;

const BEAT: u32 = 480;

/// (notes tenues de la ligne du dessus, celles qui sont une tension de l'accord).
fn tensions(c: &Case) -> (u32, u32) {
    let notes = c.lead.notes();
    let top = notes
        .iter()
        .filter(|n| !notes.iter().any(|m| m.start == n.start && m.pitch > n.pitch));
    top.filter(|n| n.length >= BEAT - 60).fold((0, 0), |(held, tense), n| {
        let chord = chord_at(&c.plan.harmony, n.start / 120);
        let interval = chord.root.interval_to(n.pitch.class());
        let tension = !chord.contains(n.pitch.class()) && [2, 5, 9].contains(&interval);
        (held + 1, tense + u32::from(tension))
    })
}

#[test]
fn held_notes_take_tensions_as_in_the_kits() {
    let all = phrased(50, 300);
    for (id, low, high) in [(StyleId::UkDrill, 17.0, 37.0), (StyleId::Trap, 9.0, 25.0)] {
        let (held, tense) = all
            .iter()
            .filter(|c| c.style.name == id.style().name)
            .map(tensions)
            .fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
        let share = 100.0 * f64::from(tense) / f64::from(held.max(1));
        assert!(
            (low..=high).contains(&share),
            "{id:?} : {share:.0} % des notes tenues sont une tension"
        );
    }
}
