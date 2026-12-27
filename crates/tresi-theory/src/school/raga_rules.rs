//! Ce qui fait un raga au-delà de sa gamme : les notes interdites (*varjit*), les notes faibles où l'on ne s'arrête
//! pas, la phrase signature (*pakad*), les ornements obligés (*andolan*, *meend*, *kan*) et les variantes de montée
//! et de descente, chacune avec son auteur.
//!
//! Sources : les pages Wikipédia (en) de chaque raga, lues le 2026-12-27 (le champ `source` de chaque fiche) ; les
//! auteurs qu'elles citent (Bhatkhande, Patwardhan, Bor, Kaufmann…) sont nommés dans chaque variante. Les notes
//! sont des classes de hauteur (0 = *Sa*, 1 = *re* komal… 11 = *Ni*) ; dans une montée ou une descente, un nombre
//! négatif est sous *Sa*, 12 et plus au-dessus du *Sa* aigu.
//!
//! **Les gharanas.** Aucune source lue n'attribue une montée ou une descente à une gharana (Agra, Gwalior, Kirana,
//! Jaipur…) : les pages nomment des auteurs, pas des écoles, et un chanteur de l'Agra gharana (Arun Kashalkar,
//! entretien Yale-NUS) dit que l'identité d'un raga est dans son *chalan* (sa démarche), pas dans sa gamme. Les
//! variantes sont donc rangées par auteur ; une variante de gharana ne sera ajoutée qu'avec une source qui la nomme.

pub use super::raga_north::NORTH;
pub use super::raga_north2::NORTH2;

/// Un ornement de la musique hindoustanie.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ornament {
    /// Une oscillation lente autour de la note (*andolan*).
    Andolan,
    /// Un glissé d'une note à une autre (*meend*).
    Meend,
    /// Une note d'appui très brève avant la note (*kan*) : `from` est la note ornée, `to` la note d'appui.
    Kan,
    /// Une oscillation que la source décrit sans la nommer *andolan*.
    Oscillation,
    /// Une note seulement effleurée en passant, jamais tenue (*abhasi*).
    Grazed,
}

/// Un ornement posé sur une note (`from`), vers une autre note pour un glissé ou un appui (`to`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gesture {
    /// L'ornement.
    pub kind: Ornament,
    /// La note où il part (classe de hauteur).
    pub from: u8,
    /// La note où il arrive, pour un glissé ou un appui.
    pub to: Option<u8>,
}

/// Une suite de notes et son auteur (ou la page qui la donne sans auteur).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Line {
    /// Les notes.
    pub notes: &'static [i8],
    /// Qui la donne.
    pub by: &'static str,
}

/// Les règles d'un raga.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RagaRules {
    /// Son nom, celui de [`crate::raga::RAGAS`].
    pub name: &'static str,
    /// Les notes interdites en montant.
    pub varjit_up: &'static [u8],
    /// Les notes interdites en descendant.
    pub varjit_down: &'static [u8],
    /// Les notes faibles : on y passe, on ne s'y arrête pas.
    pub weak: &'static [u8],
    /// Les phrases signatures (classes de hauteur : l'octave n'est pas toujours écrite par les sources).
    pub pakad: &'static [Line],
    /// Les ornements que la source donne pour obligés ou caractéristiques.
    pub ornaments: &'static [Gesture],
    /// Les montées données par les sources.
    pub aroha: &'static [Line],
    /// Les descentes données par les sources.
    pub avaroha: &'static [Line],
    /// Ce que la source dit sans chiffre.
    pub remarks: &'static [&'static str],
    /// La page lue.
    pub source: &'static str,
}

/// Toutes les fiches.
pub fn all() -> impl Iterator<Item = &'static RagaRules> {
    NORTH.iter().chain(NORTH2.iter())
}

/// La fiche du raga nommé `name`, la casse ignorée.
#[must_use]
pub fn rules(name: &str) -> Option<&'static RagaRules> {
    all().find(|r| r.name.eq_ignore_ascii_case(name))
}

fn class(n: i32) -> u8 {
    u8::try_from(n.rem_euclid(12)).unwrap_or(0)
}

/// Vrai si la ligne `notes` (demi-tons au-dessus de *Sa*) ne pose aucune note interdite : ni en montant une note de
/// `varjit_up`, ni en descendant une note de `varjit_down`.
#[must_use]
pub fn respects_varjit(rules: &RagaRules, notes: &[i32]) -> bool {
    notes.windows(2).all(|w| match w[1].cmp(&w[0]) {
        std::cmp::Ordering::Greater => !rules.varjit_up.contains(&class(w[1])),
        std::cmp::Ordering::Less => !rules.varjit_down.contains(&class(w[1])),
        std::cmp::Ordering::Equal => true,
    })
}

/// Vrai si la ligne `notes` ne finit pas sur une note faible.
#[must_use]
pub fn rests_well(rules: &RagaRules, notes: &[i32]) -> bool {
    notes.last().is_none_or(|&n| !rules.weak.contains(&class(n)))
}

/// Vrai si la ligne `notes` contient une des phrases signatures, note après note, à n'importe quelle octave.
#[must_use]
pub fn shows_pakad(rules: &RagaRules, notes: &[i32]) -> bool {
    let line: Vec<u8> = notes.iter().map(|&n| class(n)).collect();
    rules.pakad.iter().any(|p| {
        let want: Vec<u8> = p.notes.iter().map(|&n| class(i32::from(n))).collect();
        !want.is_empty() && line.windows(want.len()).any(|w| w == want.as_slice())
    })
}

/// Les ornements qui partent de la note `note` (classe de hauteur).
#[must_use]
pub fn ornaments_on(rules: &RagaRules, note: u8) -> Vec<Ornament> {
    rules
        .ornaments
        .iter()
        .filter(|g| g.from == note % 12)
        .map(|g| g.kind)
        .collect()
}
