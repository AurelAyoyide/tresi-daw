//! Les mesures musicales d'une couche, sans hasard : ce qui s'entend, mis en nombres.
//!
//! - [`feel`] : le ressenti d'une mélodie (attaques par seconde, durée médiane, notes courtes et longues), comparé au
//!   ressenti mesuré d'un style.
//! - [`score`] : la note d'une mélodie, de 0 à 1, sur six dimensions (ressenti, mouvement, variété, arc, ambitus,
//!   rythme). Le tri de candidats garde la mélodie la mieux notée.
//! - [`curve`] : la zone idéale d'une mesure, d'où vient chaque note.

pub mod curve;
pub mod feel;
pub mod score;
