//! Les raccourcis qui gardent les fiches courtes : une grille, une ligne de basse, une percussion, une charleston.

use crate::maker::sheet::{Chances, Colour, Family, Line, Manner};
use crate::note::TrackKey;

/// Rien à jouer.
pub const SILENT: Chances = [0; 32];

/// Des places sûres, et des places jouées de temps en temps : (pas, %).
pub const fn often(places: &[usize], maybe: &[(usize, u8)]) -> Chances {
    let mut out = super::steps(maybe);
    let mut i = 0;
    while i < places.len() {
        out[places[i]] = 100;
        i += 1;
    }
    out
}

/// La même mesure deux fois.
pub const fn bars(places: &[usize], maybe: &[(usize, u8)]) -> Chances {
    let mut out = often(places, maybe);
    let mut i = 0;
    while i < 16 {
        out[i + 16] = out[i];
        i += 1;
    }
    out
}

/// Une note de basse sous chaque kick, aucune ailleurs.
pub const ON_KICKS: Line = Line {
    with: [100; 32],
    alone: SILENT,
    longest: None,
};

/// Une ligne de basse à elle, la même avec ou sans kick.
pub const fn own_line(steps: Chances) -> Line {
    Line {
        with: steps,
        alone: steps,
        longest: None,
    }
}

/// Un petit son, sa part des boucles en % et ses manières.
pub const fn groove(key: TrackKey, presence: u8, ways: &'static [(f64, Chances)]) -> Colour {
    Colour::Groove { key, presence, ways }
}

/// Une manière de charleston qui ne dépend pas de l'énergie, et sa chance de roulement par cellule.
pub const fn manner(weight: f64, steps: Chances, roll: f64) -> Manner {
    Manner {
        weight: (weight, weight),
        steps,
        roll,
    }
}

/// Une basse sous chaque kick.
pub const ALL: Chances = [100; 32];

/// Une ligne de basse : ses chances sous un kick, et seule.
pub const fn line(with: Chances, alone: Chances) -> Line {
    Line {
        with,
        alone,
        longest: None,
    }
}

/// La même ligne de basse, avec des notes plus courtes que les autres : `longest` pas au plus.
pub const fn held(longest: u32, line: Line) -> Line {
    Line {
        longest: Some(longest),
        ..line
    }
}

/// Des grosses caisses qui ont chacune leur ligne de basse, dans le même ordre.
pub const fn each<const N: usize>(kicks: &[(f64, Chances)]) -> [Family; N] {
    let mut out = [Family {
        weight: 0.0,
        kick: SILENT,
        line: 0,
    }; N];
    let mut i = 0;
    while i < N {
        out[i] = Family {
            weight: kicks[i].0,
            kick: kicks[i].1,
            line: i,
        };
        i += 1;
    }
    out
}
