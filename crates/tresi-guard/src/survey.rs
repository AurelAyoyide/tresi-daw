//! Le relevé des fonctions du moteur : celles que personne n'appelle hors des tests, et celles qui sont des copies.
//!
//! Il compare des noms et des textes : un champ ou une fonction du même nom ailleurs cache une fonction inutile, et une copie
//! dont on a changé un mot n'est pas vue. Le second lecteur cherche celles-là.

use std::collections::BTreeMap;

use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens;
use syn::visit::{self, Visit};

/// La taille, en signes, sous laquelle deux corps identiques ne sont pas une copie (`self.0`, `Self::new()`…).
const MIN_COPY: usize = 12;

/// Une fonction écrite hors des tests.
struct Function {
    file: String,
    name: String,
    body: String,
    size: usize,
    /// Combien de fois elle se nomme elle-même : s'appeler ne compte pas comme servir.
    own: usize,
    /// Imposée par un trait : c'est lui qui l'appelle.
    from_trait: bool,
}

/// Les fonctions de plusieurs fichiers, et les mots que leur code emploie.
#[derive(Default)]
pub struct Survey {
    functions: Vec<Function>,
    words: BTreeMap<String, usize>,
}

impl Survey {
    /// Ajoute un fichier, sans ses tests.
    ///
    /// # Errors
    ///
    /// L'erreur de `syn` si le fichier ne se lit pas comme du Rust.
    pub fn add(&mut self, file: &str, source: &str) -> syn::Result<()> {
        let mut parsed = syn::parse_file(source)?;
        parsed.items.retain(|i| !is_test_or_use(i));
        self.count(parsed.to_token_stream());
        let mut finder = Finder {
            file,
            from_trait: false,
            found: &mut self.functions,
        };
        finder.visit_file(&parsed);
        Ok(())
    }

    fn count(&mut self, tokens: TokenStream) {
        for token in tokens {
            match token {
                TokenTree::Group(g) => self.count(g.stream()),
                TokenTree::Ident(i) => *self.words.entry(i.to_string()).or_default() += 1,
                TokenTree::Punct(_) | TokenTree::Literal(_) => {}
            }
        }
    }

    /// Les fonctions que personne n'appelle hors des tests : `fichier nom`, triées.
    #[must_use]
    pub fn unused(&self) -> Vec<String> {
        let inside = |name: &str| -> usize {
            let same = self.functions.iter().filter(|f| f.name == name);
            same.map(|f| 1 + f.own).sum()
        };
        let called = |f: &Function| self.words.get(&f.name).is_some_and(|n| *n > inside(&f.name));
        let idle = self.functions.iter().filter(|f| !f.from_trait && f.name != "main");
        listed(idle.filter(|f| !called(f)))
    }

    /// Les fonctions dont le corps existe ailleurs, mot pour mot : `fichier nom`, triées.
    #[must_use]
    pub fn copies(&self) -> Vec<String> {
        let mut same: BTreeMap<&str, Vec<&Function>> = BTreeMap::new();
        for f in self.functions.iter().filter(|f| f.size >= MIN_COPY) {
            same.entry(&f.body).or_default().push(f);
        }
        listed(same.into_values().filter(|group| group.len() > 1).flatten())
    }
}

fn listed<'a>(functions: impl Iterator<Item = &'a Function>) -> Vec<String> {
    let mut out: Vec<String> = functions.map(|f| format!("{} {}", f.file, f.name)).collect();
    out.sort_unstable();
    // La deuxième du même nom dans le même fichier s'écrit « nom (2) » : elle ne se cache pas derrière la première.
    let rank = |i: usize| out[..i].iter().filter(|o| **o == out[i]).count() + 1;
    let numbered = |i: usize| {
        if rank(i) > 1 {
            format!("{} ({})", out[i], rank(i))
        } else {
            out[i].clone()
        }
    };
    (0..out.len()).map(numbered).collect()
}

/// Un test, ou un `use` : citer un nom n'est pas l'appeler.
fn is_test_or_use(item: &syn::Item) -> bool {
    match item {
        syn::Item::Use(_) => true,
        syn::Item::Mod(m) => is_test(&m.attrs),
        syn::Item::Fn(f) => is_test(&f.attrs),
        _ => false,
    }
}

fn is_test(attributes: &[syn::Attribute]) -> bool {
    let text = |a: &syn::Attribute| a.meta.to_token_stream().to_string();
    attributes.iter().map(text).any(|a| a == "test" || a == "cfg (test)")
}

struct Finder<'a> {
    file: &'a str,
    from_trait: bool,
    found: &'a mut Vec<Function>,
}

impl Finder<'_> {
    fn keep(&mut self, signature: &syn::Signature, block: &syn::Block) {
        let body = block.to_token_stream();
        let name = signature.ident.to_string();
        self.found.push(Function {
            file: self.file.to_owned(),
            own: count(body.clone(), &name),
            name,
            size: size(body.clone()),
            body: body.to_string(),
            from_trait: self.from_trait,
        });
    }
}

/// Combien de fois un nom est écrit dans ce code.
fn count(tokens: TokenStream, name: &str) -> usize {
    let one = |t| match t {
        TokenTree::Group(g) => count(g.stream(), name),
        TokenTree::Ident(i) => usize::from(i == name),
        TokenTree::Punct(_) | TokenTree::Literal(_) => 0,
    };
    tokens.into_iter().map(one).sum()
}

fn size(tokens: TokenStream) -> usize {
    let one = |t| {
        if let TokenTree::Group(g) = t {
            1 + size(g.stream())
        } else {
            1
        }
    };
    tokens.into_iter().map(one).sum()
}

impl<'ast> Visit<'ast> for Finder<'_> {
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        self.keep(&f.sig, &f.block);
        visit::visit_item_fn(self, f);
    }

    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        let outer = std::mem::replace(&mut self.from_trait, i.trait_.is_some());
        visit::visit_item_impl(self, i);
        self.from_trait = outer;
    }

    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        self.keep(&f.sig, &f.block);
        visit::visit_impl_item_fn(self, f);
    }
}
