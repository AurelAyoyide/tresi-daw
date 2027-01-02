//! Ce que les sources d'un genre ne disent presque jamais, et que les fiches partagent : la forme, l'énergie, la variété. Rien ici
//! n'est mesuré, et chaque fiche le déclare.

use crate::maker::form::{Echo, Form, form};
use crate::maker::sheet::Proof;

const S: Echo = Echo::Same;
const T: Echo = Echo::Touched;
const E: Echo = Echo::Ending;

/// Les formes de la trap et de Memphis, sans reprise exacte de quatre mesures.
pub const FORMS: &[(Form, f64)] = &[
    (form("A B A B′", [(0, S), (1, S), (0, S), (1, E)]), 3.0),
    (form("A B A′ B′", [(0, S), (1, S), (0, T), (1, E)]), 2.0),
    (form("A A′ B B′", [(0, S), (0, T), (1, S), (1, E)]), 2.0),
    (form("A B A C", [(0, S), (1, S), (0, S), (2, E)]), 2.0),
];

/// Les mêmes sans retouche, pour une batterie si vide qu'une section n'y a parfois aucun coup à perdre.
pub const SPARE_FORMS: &[(Form, f64)] = &[
    (form("A B A B′", [(0, S), (1, S), (0, S), (1, E)]), 3.0),
    (form("A B A C", [(0, S), (1, S), (0, S), (2, E)]), 2.0),
    (form("A B C B′", [(0, S), (1, S), (2, S), (1, E)]), 2.0),
];

/// Les formes des versions validées le 2027-01-02, avec leurs poids : trois sections, et une retouche quand l'une revient.
pub const HEARD_FORMS: &[(Form, f64)] = &[
    (form("A B A′ C", [(0, S), (1, S), (0, T), (2, E)]), 4.0),
    (form("A A′ B C", [(0, S), (0, T), (1, S), (2, E)]), 2.0),
    (form("A B B′ C", [(0, S), (1, S), (1, T), (2, E)]), 1.5),
    (form("A B A′ B′", [(0, S), (1, S), (0, T), (1, E)]), 1.5),
    (form("A B C A′", [(0, S), (1, S), (2, S), (0, E)]), 1.0),
    (form("A B C B′", [(0, S), (1, S), (2, S), (1, E)]), 1.0),
    (form("A A′ B A′", [(0, S), (0, T), (1, S), (0, E)]), 1.0),
];
pub const FORMS_HEARD: Proof = Proof::Heard("les formes validées le 2027-01-02 (docs/rythmes/FORME.md)");

pub const NO_FORM: Proof = Proof::Unverified("les sources montrent deux à quatre mesures, pas la forme sur huit");
pub const NO_ANSWER: Proof = Proof::Unverified("la part des pistes qui changent n'a pas été comptée dans les sources");
pub const NO_TOUCH: Proof = Proof::Unverified("les retouches n'ont pas été comptées dans les sources");
pub const NO_ENDING: Proof =
    Proof::Unverified("les remplissages viennent de la version validée ; le reste des fins est choisi");

/// Ce que l'énergie fait aux chances, repris des anciens moteurs.
pub const ENERGY: (f64, f64) = (0.7, 1.3);
pub const NO_ENERGY: Proof = Proof::Unverified("aucune source ne donne l'énergie d'un morceau");

/// La part de boucles différentes est un but, pas une mesure.
pub const GOAL: Proof = Proof::Unverified("objectif de qualité choisi, pas une valeur mesurée");
