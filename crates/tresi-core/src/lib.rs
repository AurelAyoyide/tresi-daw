//! Noyau du moteur Tresi, sans dépendance externe.
//!
//! - [`rng`] : le hasard reproductible des graines (sfc32 et dérivation des graines par un sel) ;
//! - [`num`] : l'arrondi et les bornes du moteur ;
//! - [`convert`] : les seules conversions entre types de nombres, vérifiées ;
//! - [`text`] : la lecture des codes (espaces, chiffres) ;
//! - [`weights`] : le tirage pondéré dans une table ordonnée ;
//! - [`collections`] : ensembles et tables qui gardent l'ordre d'insertion ;
//! - [`time`] : ticks et pas de la grille ;
//! - [`midi`] : écriture d'un fichier MIDI standard.

pub mod collections;
pub mod convert;
pub mod midi;
pub mod num;
pub mod rng;
pub mod text;
pub mod time;
pub mod weights;
