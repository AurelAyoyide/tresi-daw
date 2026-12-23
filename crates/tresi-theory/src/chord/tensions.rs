//! Les tensions qu'une famille d'accords prend vraiment, selon l'usage : les dominantes prennent ♭9, 9, ♯9, ♯11, ♭13
//! et 13 ; les septièmes majeures 9, ♯11 et 13 ; les mineurs septième ♭9 (phrygien), 9, 11, ♭13 et 13 ; les
//! demi-diminués ♭9, 9, 11 et ♭13.

/// La famille d'un accord de trois sons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Major,
    Minor,
    Diminished,
    Augmented,
    Suspended,
    FlatFive,
}

/// Une tension : son intervalle, sa clé dans un nom d'accord, son symbole affiché.
pub(super) type Tension = (u8, &'static str, &'static str);

const B9: Tension = (13, "b9", "♭9");
const N9: Tension = (14, "9", "9");
const S9: Tension = (15, "sharp9", "♯9");
const N11: Tension = (17, "11", "11");
const S11: Tension = (18, "sharp11", "♯11");
const B13: Tension = (20, "b13", "♭13");
const N13: Tension = (21, "13", "13");

/// Tous les ensembles de tensions qu'un accord de cette famille et de cette septième peut prendre, le premier vide.
pub(super) fn sets(kind: Kind, seventh: Option<u8>) -> Vec<Vec<Tension>> {
    use Kind::{Augmented, Diminished, Major, Minor, Suspended};
    let none: &[&[Tension]] = &[&[]];
    match (kind, seventh) {
        (Major | Augmented | Suspended | Kind::FlatFive, Some(10)) => dominant(kind),
        (Major, Some(11 | 9)) => combine(&[
            &[&[], &[N9]],
            &[&[], &[S11]],
            if seventh == Some(9) { none } else { &[&[], &[N13]] },
        ]),
        (Minor, Some(10)) => combine(&[&[&[], &[B9], &[N9]], &[&[], &[N11]], &[&[], &[B13], &[N13]]]),
        (Minor, Some(11 | 9)) => combine(&[
            &[&[], &[N9]],
            &[&[], &[N11]],
            if seventh == Some(9) { none } else { &[&[], &[N13]] },
        ]),
        (Diminished, Some(10)) => combine(&[&[&[], &[B9], &[N9]], &[&[], &[N11]], &[&[], &[B13]]]),
        (Diminished, Some(9)) => combine(&[&[&[], &[N9]], &[&[], &[N11]]]),
        (Major, None) => vec![vec![], vec![N9], vec![N11], vec![S11], vec![N9, S11]],
        (Minor, None) => vec![vec![], vec![N9], vec![N11], vec![N9, N11]],
        (Suspended, None) => vec![vec![], vec![N9]],
        _ => vec![vec![]],
    }
}

fn dominant(kind: Kind) -> Vec<Vec<Tension>> {
    let nines: &[&[Tension]] = if kind == Kind::Major {
        &[&[], &[B9], &[N9], &[S9], &[B9, S9]]
    } else {
        &[&[], &[B9], &[N9]]
    };
    let elevens: &[&[Tension]] = if kind == Kind::Suspended {
        &[&[]]
    } else {
        &[&[], &[S11]]
    };
    let thirteens: &[&[Tension]] = if kind == Kind::Augmented {
        &[&[]]
    } else {
        &[&[], &[B13], &[N13]]
    };
    combine(&[nines, elevens, thirteens])
}

/// Toutes les combinaisons : une option de chaque groupe, dans l'ordre des groupes.
fn combine(groups: &[&[&[Tension]]]) -> Vec<Vec<Tension>> {
    groups.iter().fold(vec![vec![]], |sets, group| {
        sets.iter()
            .flat_map(|set| group.iter().map(move |option| [set.as_slice(), option].concat()))
            .collect()
    })
}
