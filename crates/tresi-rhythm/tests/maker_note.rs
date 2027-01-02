//! La note du moteur unique, calée sur l'oreille : les boucles validées passent, les boucles abîmées exprès tombent.
//! Une boucle qui passe tient sa fiche ; cela ne prouve pas qu'elle plaît.

mod damage;

use damage::{DAMAGES, loop_of};
use tresi_rhythm::maker::data::{memphis5, trap9};
use tresi_rhythm::maker::grade::{Grade, PASS, grade};
use tresi_rhythm::maker::sheet::Sheet;

/// Une fiche, et les versions que l'utilisateur a validées à l'oreille.
const HEARD: [(&Sheet, u32); 3] = [(&trap9::SHEET, 7), (&memphis5::SHEET, 3), (&memphis5::SHEET, 4)];

fn grades(sheet: &Sheet, version: u32, many: u64) -> Vec<Grade> {
    (0..many)
        .map(|n| grade(sheet, &loop_of(sheet.id, version, n)))
        .collect()
}

/// Les quatre boucles de trap 7 jugées « c'est carré », et les boucles de Memphis 3 et 4 posées dans `ecoute/`.
#[test]
fn the_loops_the_user_validated_pass() {
    let memphis = &memphis5::SHEET;
    let heard = [
        (&trap9::SHEET, 7, [0, 1, 2, 3]),
        (memphis, 3, [0, 1, 8, 15]),
        (memphis, 4, [0, 1, 8, 15]),
    ];
    for (sheet, version, loops) in heard {
        for n in loops {
            let g = grade(sheet, &loop_of(sheet.id, version, n));
            assert!(
                g.total >= PASS,
                "{}-{version} {n} : {:.1} {:?}",
                sheet.id,
                g.total,
                g.worst()
            );
        }
    }
}

/// Au-delà des boucles entendues, la trap 7 joue parfois trop de kicks pour un vrai morceau : la note le dit.
#[test]
fn most_loops_of_a_validated_version_pass() {
    for (sheet, version) in HEARD {
        let all = grades(sheet, version, 200);
        let passed = all.iter().filter(|g| g.total >= PASS).count();
        println!("{}-{version} : {passed}/200", sheet.id);
        assert!(passed >= 140, "{}-{version} : {passed}/200", sheet.id);
    }
}

#[test]
fn damaged_loops_fail() {
    for (sheet, heard) in HEARD {
        for version in [heard, sheet.version] {
            for (name, damage) in DAMAGES {
                let caught = |n: &u64| {
                    let (r, other) = (loop_of(sheet.id, version, *n), loop_of(sheet.id, version, n + 1));
                    grade(sheet, &damage(&r, &other)).total < PASS
                };
                let caught = (0..100).filter(caught).count();
                assert!(caught >= 98, "{}-{version}, {name} : {caught}/100", sheet.id);
            }
        }
    }
}

/// Chaque dimension notée sert : au moins un dégât la fait baisser.
#[test]
fn every_graded_dimension_is_moved_by_a_damage() {
    let sheet = &trap9::SHEET;
    let whole = loop_of(sheet.id, sheet.version, 1);
    let other = loop_of(sheet.id, sheet.version, 2);
    let mut damaged: Vec<Grade> = DAMAGES.iter().map(|d| grade(sheet, &(d.1)(&whole, &other))).collect();
    damaged.extend(damage::LIGHT.iter().map(|d| grade(sheet, &(d.1)(&whole, &other))));
    for (i, mark) in damaged[0].marks.iter().enumerate() {
        let moved = damaged.iter().any(|g| g.marks[i].score < 100.0);
        assert!(moved, "{} : aucun dégât ne la touche", mark.dimension.label());
    }
}
