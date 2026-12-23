//! Noyau du moteur Tresi, sans dépendance externe.
//!
//! - [`rng`] : le hasard reproductible des graines (sfc32, `mixSeed`), identique au JavaScript ;
//! - [`js`] : les nombres qui se comportent comme en JavaScript (arrondi, bornes, espaces de `trim`) ;
//! - [`weights`] : le tirage pondéré dans une table ordonnée comme `Object.entries` ;
//! - [`collections`] : ensembles et tables qui gardent l'ordre d'insertion (`Set`, `Map`) ;
//! - [`time`] : ticks et pas de la grille ;
//! - [`midi`] : écriture d'un fichier MIDI standard.

pub mod collections;
pub mod js;
pub mod midi;
pub mod rng;
pub mod time;
pub mod weights;
