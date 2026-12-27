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
//! - [`maqam`] : les maqamat, leurs familles et leurs quarts de ton, le pitch bend MIDI ;
//! - [`raga`] : les thaat, des ragas (montée, descente, notes maîtresses, heure), les 72 melakarta ;
//! - [`school`] : les écoles, chacune sourcée : le système turc en 53 commas, la théorie arabe en 24 quarts de ton
//!   et ses écarts régionaux, les 22 shrutis, les règles de chaque raga (notes interdites, pakad, ornements) ;
//! - [`tuning`] : les accordages (Pythagore, mésotonique, juste, gamelan) ;
//! - [`spectral`] : la série harmonique et les accords spectraux ;
//! - [`orchestration`] : les limites des intervalles graves, l'instrument de chaque ligne et de chaque voix ;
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
pub mod orchestration;
pub mod pc_set;
pub mod pitch;
pub mod raga;
pub mod rhythm;
pub mod scale;
pub mod school;
pub mod spectral;
pub mod tuning;
pub mod voicing;
