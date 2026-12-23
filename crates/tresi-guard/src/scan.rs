//! Lecture d'un fichier Rust et repérage des fonctions trop longues.

use std::fmt;
use std::path::Path;

use proc_macro2::Span;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

use crate::{MAX_FILE_LINES, MAX_FN_LINES};

/// Une règle de taille non tenue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Violation {
    /// Le fichier ne se lit pas comme du Rust.
    Unparsable {
        /// Le message de `syn`.
        error: String,
    },
    /// Le fichier dépasse [`MAX_FILE_LINES`].
    LongFile {
        /// Lignes du fichier.
        lines: usize,
    },
    /// Une fonction dépasse [`MAX_FN_LINES`].
    LongFn {
        /// Nom de la fonction.
        name: String,
        /// Ligne où elle commence.
        line: usize,
        /// Lignes de la fonction.
        lines: usize,
    },
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unparsable { error } => write!(f, "illisible : {error}"),
            Self::LongFile { lines } => write!(f, "fichier de {lines} lignes (au plus {MAX_FILE_LINES})"),
            Self::LongFn { name, line, lines } => {
                write!(
                    f,
                    "ligne {line} : `{name}` fait {lines} lignes (au plus {MAX_FN_LINES})"
                )
            }
        }
    }
}

/// Les règles non tenues par un fichier du disque.
///
/// # Errors
///
/// L'erreur de lecture du fichier.
pub fn check_file(path: &Path) -> std::io::Result<Vec<Violation>> {
    Ok(check_source(&std::fs::read_to_string(path)?))
}

/// Les règles non tenues par un texte source Rust.
#[must_use]
pub fn check_source(source: &str) -> Vec<Violation> {
    let mut found = Vec::new();
    let lines = source.lines().count();
    if lines > MAX_FILE_LINES {
        found.push(Violation::LongFile { lines });
    }
    match syn::parse_file(source) {
        Ok(file) => {
            let mut visitor = Functions { found: &mut found };
            visitor.visit_file(&file);
        }
        Err(e) => found.push(Violation::Unparsable { error: e.to_string() }),
    }
    found
}

struct Functions<'a> {
    found: &'a mut Vec<Violation>,
}

impl Functions<'_> {
    /// De la signature (sans les attributs ni la doc) à l'accolade fermante du corps.
    fn measure(&mut self, name: &syn::Ident, signature: Span, body: Span) {
        let (first, last) = (signature.start().line, body.end().line);
        let lines = last.saturating_sub(first) + 1;
        if lines > MAX_FN_LINES {
            self.found.push(Violation::LongFn {
                name: name.to_string(),
                line: first,
                lines,
            });
        }
    }
}

impl<'ast> Visit<'ast> for Functions<'_> {
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        self.measure(&f.sig.ident, f.sig.span(), f.block.span());
        visit::visit_item_fn(self, f);
    }

    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        self.measure(&f.sig.ident, f.sig.span(), f.block.span());
        visit::visit_impl_item_fn(self, f);
    }

    fn visit_trait_item_fn(&mut self, f: &'ast syn::TraitItemFn) {
        if let Some(body) = &f.default {
            self.measure(&f.sig.ident, f.sig.span(), body.span());
        }
        visit::visit_trait_item_fn(self, f);
    }
}

#[cfg(test)]
mod tests {
    use super::{Violation, check_source};
    use crate::{MAX_FILE_LINES, MAX_FN_LINES};

    fn function(body_lines: usize) -> String {
        format!("fn f() {{\n{}}}\n", "    let _ = 1;\n".repeat(body_lines))
    }

    #[test]
    fn a_function_at_the_limit_passes() {
        assert_eq!(check_source(&function(MAX_FN_LINES - 2)), []);
    }

    #[test]
    fn one_line_too_many_is_caught() {
        let found = check_source(&function(MAX_FN_LINES - 1));
        assert_eq!(
            found,
            [Violation::LongFn {
                name: "f".into(),
                line: 1,
                lines: MAX_FN_LINES + 1
            }]
        );
    }

    #[test]
    fn methods_and_trait_defaults_count_too() {
        let body = "    let _ = 1;\n".repeat(MAX_FN_LINES);
        let source =
            format!("impl S {{\n    fn m() {{\n{body}    }}\n}}\ntrait T {{\n    fn d() {{\n{body}    }}\n}}\n");
        let names: Vec<String> = check_source(&source)
            .into_iter()
            .filter_map(|v| {
                if let Violation::LongFn { name, .. } = v {
                    Some(name)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(names, ["m", "d"]);
    }

    #[test]
    fn doc_comments_do_not_count_but_long_files_do() {
        let doc = "/// doc\n".repeat(MAX_FILE_LINES);
        let found = check_source(&format!("{doc}{}", function(3)));
        assert_eq!(
            found,
            [Violation::LongFile {
                lines: MAX_FILE_LINES + 5
            }]
        );
    }

    #[test]
    fn braces_in_strings_do_not_fool_it() {
        assert_eq!(check_source("fn f() {\n    let _ = \"}}}{{{\";\n}\n"), []);
    }
}
