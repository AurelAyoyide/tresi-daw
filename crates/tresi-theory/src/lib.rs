//! Théorie musicale de Tresi, en tempérament égal à douze demi-tons.
//!
//! Ce crate ne tire rien au hasard et ne connaît aucun style : il dit ce qui est vrai en musique, les compositeurs
//! décident ailleurs ce qu'ils en font.
//!
//! - [`pitch`] : la classe de hauteur (do à si) et la note MIDI ;
//! - [`pc_set`] : un ensemble de classes de hauteur ;
//! - [`scale`] : les 52 gammes et modes, et ce qu'on lit dedans (degrés, notes d'une plage) ;
//! - [`chord`] : les qualités d'accord, leur dictionnaire et les accords construits sur un degré ;
//! - [`voicing`] : la conduite des voix, la résolution de la septième, le registre de l'accompagnement, le drop 2 et
//!   les accords « shell » ;
//! - [`instrument`] : les tessitures des instruments et des voix, la transposition d'écriture ;
//! - [`maqam`] : les maqamat et leurs quarts de ton, le pitch bend MIDI ;
//! - [`rhythm`] : les lignes du temps (claves, tresillo, cloche bembé), le rythme euclidien, les tala ;
//! - [`meter`] : les mesures (4/4, 3/4, 6/8, 5/4, 7/8, 12/8…), le groupement des temps et les appuis ;
//! - [`grammar`] : la grammaire de l'harmonie (fonctions, cadences, dominantes secondaires, substitutions,
//!   renversements, accords de passage, relance, tension, contrepoint) ;
//! - [`error`] : les refus.

pub mod chord;
pub mod error;
pub mod grammar;
pub mod instrument;
pub mod maqam;
pub mod meter;
pub mod pc_set;
pub mod pitch;
pub mod rhythm;
pub mod scale;
pub mod voicing;
