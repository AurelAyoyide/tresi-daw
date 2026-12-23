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
}

impl Kind {
    /// Vrai si la phrase se termine sur la tonique (ou la fondamentale de l'accord).
    #[must_use]
    pub const fn closes(self) -> bool {
        matches!(self, Self::Close | Self::HookClose | Self::Fresh)
    }
}

const fn kinds(form: PhraseForm) -> [Kind; 4] {
    use Kind::{Answer, Close, Fresh, Hook, HookClose};
    match form {
        PhraseForm::AbAbClose => [Hook, Answer, Hook, Close],
        PhraseForm::AabaClose => [Hook, Hook, Answer, HookClose],
        PhraseForm::AaabClose => [Hook, Hook, Hook, Close],
        PhraseForm::Aabc => [Hook, Hook, Answer, Fresh],
        PhraseForm::Abac => [Hook, Answer, Hook, Fresh],
    }
}

/// Le rôle de chacune des `phrases` phrases : la forme se répète par quatre, et la dernière phrase conclut toujours.
#[must_use]
pub fn plan(form: PhraseForm, phrases: usize) -> Vec<Kind> {
    let mut out: Vec<Kind> = kinds(form).iter().copied().cycle().take(phrases).collect();
    if let Some(last) = out.last_mut() {
        *last = match *last {
            Kind::Hook => Kind::HookClose,
            Kind::Answer => Kind::Close,
            other => other,
        };
    }
    out
}
