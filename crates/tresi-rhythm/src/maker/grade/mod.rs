//! La note d'une boucle, dimension par dimension. Elle lit la boucle finie, pas ce que le moteur croit avoir écrit : elle
//! note donc aussi les anciennes versions. Le total est la moyenne entre la moyenne et la pire note : une seule
//! dimension ratée suffit à faire tomber une boucle sous la barre.
//!
//! Une bonne note dit qu'une boucle tient sa fiche et n'a aucune erreur connue. Elle ne dit pas qu'elle plaît.

mod colours;
mod drums;
mod facts;
mod line;
mod whole;

use tresi_core::convert::small;

use crate::maker::dimension::Dimension;
use crate::maker::grade::facts::Facts;
pub use crate::maker::grade::facts::flat;
use crate::maker::sheet::Sheet;
use crate::note::Rhythm;

/// La note en dessous de laquelle une boucle est refusée.
pub const PASS: f64 = 85.0;

/// La note d'une dimension.
#[derive(Clone, Debug)]
pub struct Mark {
    /// La dimension.
    pub dimension: Dimension,
    /// De 0 à 100.
    pub score: f64,
    /// Ce qui lui coûte des points ; vide à 100.
    pub why: String,
}

/// La note d'une boucle.
#[derive(Clone, Debug)]
pub struct Grade {
    /// Le total, de 0 à 100.
    pub total: f64,
    /// Le détail.
    pub marks: Vec<Mark>,
}

impl Grade {
    /// La pire note.
    #[must_use]
    pub fn worst(&self) -> Option<&Mark> {
        self.marks.iter().min_by(|a, b| a.score.total_cmp(&b.score))
    }
}

/// Une note qui perd des points : les fautes trouvées, et leur coût.
#[derive(Default)]
struct Tally {
    lost: f64,
    why: Vec<String>,
}

impl Tally {
    /// Retire des points, si `cost` en vaut la peine.
    fn lose(&mut self, cost: f64, why: impl Into<String>) {
        if cost > 0.0 {
            self.lost += cost;
            self.why.push(why.into());
        }
    }

    fn mark(self, dimension: Dimension) -> Mark {
        Mark {
            dimension,
            score: (100.0 - self.lost).max(0.0),
            why: self.why.join(" ; "),
        }
    }
}

/// Une vérification : sa dimension, et ce qu'elle compte.
type Check = (Dimension, fn(&Facts) -> Tally);

/// Les dimensions qu'une boucle seule montre. Les quatre autres se vérifient sur beaucoup de boucles
/// (`tests/maker_styles.rs`) : contenu de B et C, retouches, énergie, variété.
const CHECKS: &[Check] = &[
    (Dimension::Instruments, whole::instruments),
    (Dimension::Tempo, whole::tempo),
    (Dimension::Swing, whole::swing),
    (Dimension::Density, whole::density),
    (Dimension::Skeleton, drums::skeleton),
    (Dimension::Low, line::low),
    (Dimension::Pitch, line::pitch),
    (Dimension::Backbeat, drums::backbeat),
    (Dimension::Hats, drums::hats),
    (Dimension::Rolls, drums::rolls),
    (Dimension::Colours, colours::colours),
    (Dimension::Links, line::links),
    (Dimension::Forces, whole::forces),
    (Dimension::Forms, whole::forms),
    (Dimension::Endings, whole::endings),
    (Dimension::Rules, whole::rules),
];

/// Note une boucle selon une fiche.
#[must_use]
pub fn grade(sheet: &Sheet, rhythm: &Rhythm) -> Grade {
    let facts = Facts::read(sheet, rhythm);
    let marks: Vec<Mark> = CHECKS.iter().map(|(d, check)| check(&facts).mark(*d)).collect();
    let mean = marks.iter().map(|m| m.score).sum::<f64>() / f64::from(small(marks.len()));
    let worst = marks.iter().map(|m| m.score).fold(100.0, f64::min);
    Grade {
        total: f64::midpoint(mean, worst),
        marks,
    }
}
