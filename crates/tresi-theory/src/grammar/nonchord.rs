//! Les notes étrangères : les notes d'une mélodie qui ne sont pas dans l'accord, nommées par la façon dont elles
//! arrivent et repartent. C'est ce qui rend une ligne mélodique vivante sans brouiller l'harmonie.
//!
//! - note de passage : arrive et repart par degré, dans le même sens (do – ré – mi sur do majeur) ;
//! - broderie : arrive par degré et revient à la même note (do – ré – do) ;
//! - retard : la note de l'accord précédent est tenue, puis descend d'un degré sur une note de l'accord (4 – 3) ;
//! - appoggiature : arrive par saut, sur le temps, et se résout par degré dans l'autre sens ;
//! - échappée : arrive par degré et repart par saut dans l'autre sens ;
//! - anticipation : la note de l'accord suivant, jouée juste avant lui.
//!
//! Un degré est un demi-ton ou un ton ; au-delà, c'est un saut.

use crate::pc_set::PitchClassSet;
use crate::pitch::Pitch;

/// La sorte d'une note étrangère.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NonChordTone {
    /// Par degré, puis par degré dans le même sens.
    Passing,
    /// Par degré, puis retour à la note de départ.
    Neighbor,
    /// Tenue depuis l'accord précédent, puis un degré plus bas.
    Suspension,
    /// Par saut, puis par degré dans l'autre sens.
    Appoggiatura,
    /// Par degré, puis par saut dans l'autre sens.
    Escape,
    /// La note de l'accord suivant, en avance.
    Anticipation,
}

/// Le mouvement de `from` à `to` en demi-tons, signé.
fn motion(from: Pitch, to: Pitch) -> i32 {
    i32::from(to.value()) - i32::from(from.value())
}

fn is_step(m: i32) -> bool {
    matches!(m.abs(), 1 | 2)
}

/// La sorte de `note`, jouée entre `previous` et `next`, sur l'accord `chord`, avant l'accord `next_chord`. Rien si
/// `note` est une note de `chord` ou si son mouvement ne correspond à aucune sorte connue.
#[must_use]
pub fn classify(
    previous: Pitch,
    note: Pitch,
    next: Pitch,
    chord: PitchClassSet,
    next_chord: PitchClassSet,
) -> Option<NonChordTone> {
    if chord.contains(note.class()) {
        return None;
    }
    let (into, out) = (motion(previous, note), motion(note, next));
    let opposite = into.signum() == -out.signum() && into != 0;
    if into == 0 && is_step(out) && out < 0 && chord.contains(next.class()) {
        Some(NonChordTone::Suspension)
    } else if out == 0 && next_chord.contains(note.class()) {
        Some(NonChordTone::Anticipation)
    } else if is_step(into) && is_step(out) && into.signum() == out.signum() {
        Some(NonChordTone::Passing)
    } else if is_step(into) && next == previous {
        Some(NonChordTone::Neighbor)
    } else if !is_step(into) && into != 0 && is_step(out) && opposite {
        Some(NonChordTone::Appoggiatura)
    } else if is_step(into) && !is_step(out) && out != 0 && opposite {
        Some(NonChordTone::Escape)
    } else {
        None
    }
}
