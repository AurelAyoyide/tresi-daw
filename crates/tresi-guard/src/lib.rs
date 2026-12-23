//! Gardes du workspace : les règles de taille du code sont vérifiées par un test, pas par la bonne volonté.
//!
//! - une fonction (ou méthode) fait au plus [`MAX_FN_LINES`] lignes, de sa signature à son accolade fermante ;
//! - un fichier `.rs` fait au plus [`MAX_FILE_LINES`] lignes.
//!
//! Le test `tests/size.rs` parcourt tous les crates du workspace (sources et tests). Ce crate n'est utilisé par aucun
//! autre : il ne part ni dans le WASM ni dans le moteur.

mod scan;

pub use scan::{Violation, check_file, check_source};

/// Nombre de lignes au-delà duquel une fonction doit être découpée.
pub const MAX_FN_LINES: usize = 40;
/// Nombre de lignes au-delà duquel un fichier doit être découpé.
pub const MAX_FILE_LINES: usize = 250;
