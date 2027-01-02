//! L'état de chaque genre : un genre en attente porte son badge et renvoie à un document qui existe.

mod common;

use common::rust_dir;
use tresi_rhythm::{Maturity, Style};

#[test]
fn an_unfinished_genre_points_to_a_real_document() {
    for style in Style::ALL {
        if let Maturity::Unfinished { doc, .. } = style.maturity() {
            assert!(
                rust_dir().join(doc).is_file(),
                "{} : le document {doc} n'existe pas",
                style.id()
            );
        }
    }
}

/// Le badge « bêta » suit l'état : la trap validée n'en a pas, le zouglou pas encore validé en porte un.
#[test]
fn the_beta_badge_follows_maturity() {
    let trap = Style::from_prefix("trap").expect("trap");
    assert_eq!(trap.display_name(), "trap");
    let zouglou = Style::from_prefix("zouglou").expect("zouglou");
    assert_eq!(zouglou.display_name(), "zouglou (bêta)");
}
