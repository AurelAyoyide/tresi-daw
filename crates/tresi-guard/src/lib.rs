//! Gardes du workspace : les règles du code sont vérifiées par des tests, pas par la bonne volonté.
//!
//! - une fonction (ou méthode) fait au plus [`MAX_FN_LINES`] lignes, de sa signature à son accolade fermante ;
//! - un fichier `.rs` fait au plus [`MAX_FILE_LINES`] lignes ;
//! - une fonction sert hors des tests et n'est pas la copie d'une autre (`Survey`, `tests/survey.rs`).
//!
//! Le test `tests/size.rs` parcourt tous les crates du workspace (sources et tests). Ce crate n'est utilisé par aucun
//! autre : il ne part jamais dans le moteur.

mod scan;
mod survey;

pub use scan::{Violation, check_file, check_source};
pub use survey::Survey;

/// Nombre de lignes au-delà duquel une fonction doit être découpée.
pub const MAX_FN_LINES: usize = 40;
/// Nombre de lignes au-delà duquel un fichier doit être découpé.
pub const MAX_FILE_LINES: usize = 250;
