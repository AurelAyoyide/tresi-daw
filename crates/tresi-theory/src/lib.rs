//! Théorie musicale de Tresi, en tempérament égal à douze demi-tons.
//!
//! Ce crate ne tire rien au hasard et ne connaît aucun style : il dit ce qui est vrai en musique, les compositeurs
//! décident ailleurs ce qu'ils en font.
//!
//! - [`pitch`] : la classe de hauteur (do à si) et la note MIDI ;
//! - [`pc_set`] : un ensemble de classes de hauteur ;
//! - [`scale`] : les 52 gammes et modes, et ce qu'on lit dedans (degrés, notes d'une plage) ;
//! - [`chord`] : les qualités d'accord, leur dictionnaire et les accords construits sur un degré ;
//! - [`voicing`] : la conduite des voix, la résolution de la septième et le registre de l'accompagnement ;
//! - [`error`] : les refus.

pub mod chord;
pub mod error;
pub mod pc_set;
pub mod pitch;
pub mod scale;
pub mod voicing;
