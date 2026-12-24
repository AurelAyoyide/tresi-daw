//! Quelles couches jouent : aussi souvent que la fiche le dit, penché par l'Énergie. L'arpège et la contre-mélodie
//! se comptent sur les boucles en phrases : sous une mélodie rapide, ils ne jouent jamais (`tests/ostinato.rs`).

mod common;

use common::{Case, cases, layers, of};
use tresi_melody::lead::fast;
use tresi_session::layer::Role;
use tresi_style::StyleId;

#[test]
fn layers_play_as_often_as_the_record_says() {
    for energy in [20, 80] {
        let all = cases(energy, 300);
        for id in StyleId::ALL {
            let style = id.style();
            let mine: Vec<&Case> = all.iter().filter(|c| c.style.name == style.name).collect();
            for spec in style
                .roles
                .iter()
                .filter(|r| matches!(r.role, Role::Counter | Role::Pad | Role::Arp | Role::Double))
            {
                let silent_over_fast = matches!(spec.role, Role::Counter | Role::Arp);
                let counted: Vec<&&Case> = mine
                    .iter()
                    .filter(|c| !silent_over_fast || !fast(c.style, &c.request))
                    .collect();
                let played = counted.iter().filter(|c| of(&layers(c), spec.role).is_some()).count();
                let share = f64::from(u32::try_from(played).expect("petit"))
                    / f64::from(u32::try_from(counted.len()).expect("petit"));
                // Deux fois moins au calme, une fois et demie à fond : à 20, 0,7 fois la présence ; à 80, 1,3 fois.
                let want = (spec.presence * if energy == 20 { 0.7 } else { 1.3 }).min(1.0);
                assert!(
                    (share - want).abs() < 0.1,
                    "{} {:?} à {energy} : {share:.2} pour {want:.2}",
                    style.name,
                    spec.role
                );
            }
        }
    }
}
