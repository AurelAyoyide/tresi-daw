//! La forme de la boucle : quelle phrase joue où, et comment chacune se termine.

use tresi_style::record::PhraseForm;

/// Le rôle d'une phrase dans la boucle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// L'accroche, ou son retour.
    Hook,
    /// La réponse : elle reprend le début de l'accroche puis s'ouvre.
    Answer,
    /// La réponse qui conclut.
    Close,
    /// L'accroche qui revient et conclut.
    HookClose,
    /// Une phrase nouvelle, qui conclut.
    Fresh,
    /// Une phrase nouvelle, ouverte.
    FreshOpen,
    /// La reprise d'une phrase déjà jouée (son rang dans la boucle), telle quelle sur l'accord du moment.
    Again(usize),
    /// La reprise d'une phrase déjà jouée qui garde sa première moitié et change la fin.
    Varied(usize),
}

impl Kind {
    /// Vrai si la phrase se termine sur la tonique (ou la fondamentale de l'accord).
    #[must_use]
    pub const fn closes(self) -> bool {
        matches!(self, Self::Close | Self::HookClose | Self::Fresh)
    }

    /// De combien de degrés la phrase monte ou descend son registre : la réponse un peu plus bas, la fin et la phrase
    /// nouvelle plus haut, une reprise à la place de l'accroche.
    #[must_use]
    pub const fn lift(self) -> i32 {
        match self {
            Self::Hook | Self::Again(_) | Self::Varied(_) => 0,
            Self::Answer => -1,
            Self::Close | Self::HookClose => 1,
            Self::Fresh | Self::FreshOpen => 2,
        }
    }
}

const fn kinds(form: PhraseForm) -> [Kind; 4] {
    use Kind::{Again, Answer, Close, Fresh, FreshOpen, Hook, HookClose, Varied};
    match form {
        PhraseForm::AbAbClose => [Hook, Answer, Hook, Close],
        PhraseForm::AabaClose => [Hook, Hook, Answer, HookClose],
        PhraseForm::AaabClose => [Hook, Hook, Hook, Close],
        PhraseForm::Aabc => [Hook, Hook, Answer, Fresh],
        PhraseForm::Abac => [Hook, Answer, Hook, Fresh],
        PhraseForm::Abab => [Hook, Answer, Again(0), Again(1)],
        PhraseForm::Aabb => [Hook, Again(0), Answer, Again(2)],
        PhraseForm::Aaaa => [Hook, Again(0), Again(0), Again(0)],
        PhraseForm::Abcb => [Hook, Answer, FreshOpen, Again(1)],
        PhraseForm::AbAbVaried => [Hook, Answer, Varied(0), Varied(1)],
        PhraseForm::Abcd => [Hook, Answer, FreshOpen, Fresh],
    }
}

/// Le rôle de chacune des `phrases` phrases : la forme se répète par quatre (une reprise vise une phrase de son bloc
/// de quatre), et une dernière phrase d'accroche ou de réponse conclut. Une reprise finale reste une reprise : dans
/// les boucles mesurées, la quatrième phrase rejoue une phrase d'avant plus d'une fois sur deux.
#[must_use]
pub fn plan(form: PhraseForm, phrases: usize) -> Vec<Kind> {
    let block = |i: usize, kind: Kind| match kind {
        Kind::Again(j) => Kind::Again(i / 4 * 4 + j),
        Kind::Varied(j) => Kind::Varied(i / 4 * 4 + j),
        other => other,
    };
    let mut out: Vec<Kind> = kinds(form)
        .iter()
        .copied()
        .cycle()
        .take(phrases)
        .enumerate()
        .map(|(i, k)| block(i, k))
        .collect();
    if let Some(last) = out.last_mut() {
        *last = match *last {
            Kind::Hook => Kind::HookClose,
            Kind::Answer => Kind::Close,
            other => other,
        };
    }
    out
}
