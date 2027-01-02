//! La forme d'une boucle : quatre cellules de deux mesures. Chacune joue une section (A, B ou C), telle quelle, retouchée
//! (A′) ou avec la fin de phrase. Deux mesures par cellule et quatre cellules : la maille d'une mesure vient de la réponse
//! de B (elle garde ou non la première mesure de A), celle de quatre mesures de la reprise (A B puis A B′).

use crate::maker::pattern::{Pattern, distance};
use crate::note::TrackKey;

/// Comment une cellule joue sa section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Echo {
    /// Telle quelle.
    Same,
    /// Retouchée : un ou deux coups changent.
    Touched,
    /// Avec la fin de phrase, dans sa seconde mesure.
    Ending,
}

/// Une cellule : sa section (0 : A, 1 : B, 2 : C) et sa façon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    /// La section.
    pub section: usize,
    /// La façon.
    pub echo: Echo,
}

/// Une forme : son nom et ses quatre cellules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Form {
    /// Son nom, comme `A B A B′`.
    pub name: &'static str,
    /// Ses cellules.
    pub places: [Place; 4],
}

/// Une forme écrite en courts : section, façon.
#[must_use]
pub const fn form(name: &'static str, places: [(usize, Echo); 4]) -> Form {
    let mut out = [Place {
        section: 0,
        echo: Echo::Same,
    }; 4];
    let mut i = 0;
    while i < 4 {
        out[i] = Place {
            section: places[i].0,
            echo: places[i].1,
        };
        i += 1;
    }
    Form { name, places: out }
}

/// Une retouche.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Touch {
    /// Un coup de moins sur cette piste, jamais sur un temps fort.
    Less(TrackKey),
    /// Une note de basse de plus, dans un trou.
    Low,
    /// Un coup d'appel de plus ou de moins.
    Call,
}

/// Une fin de phrase, dans la seconde mesure de la dernière cellule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    /// Un remplissage qui monte : la piste et ses ticks dans le dernier temps.
    Fill(TrackKey, &'static [u32]),
    /// Un roulement qui monte jusqu'au dernier coup de la piste posé sur un temps : les pas qu'il couvre avant ce coup, les
    /// ticks entre deux coups.
    Lead(TrackKey, u32, u32),
    /// Des notes de basse en plus à ces pas, là où elle se tait.
    LowRun(&'static [u8]),
    /// Un kick change dans la seconde moitié de la mesure, avec sa basse.
    Kick(&'static [u8]),
    /// Ces pistes se taisent à partir de ce pas de la mesure.
    Mute(&'static [TrackKey], u32),
}

/// Ce qu'une retouche peut changer au plus, en coups.
const MOST_TOUCHED: usize = 4;
/// L'écart compté quand deux cellules qui doivent différer sont pareilles.
const COPIED: usize = 10;

/// De combien quatre cellules s'écartent d'une forme, en coups ; 0 si elle est tenue. `bar` : les ticks d'une mesure.
#[must_use]
pub fn misfit(form: &Form, cells: &[Pattern; 4], bar: u32) -> usize {
    let pairs = (0..4).flat_map(|i| (0..i).map(move |j| (i, j)));
    pairs
        .map(|(i, j)| strays(form.places[i], form.places[j], (&cells[i], &cells[j]), bar))
        .sum()
}

/// L'écart d'une cellule face à une cellule d'avant.
fn strays(place: Place, before: Place, (now, then): (&Pattern, &Pattern), bar: u32) -> usize {
    let changed = distance(now, then, 0..2 * bar);
    let copied = if changed == 0 { COPIED } else { 0 };
    if place.section != before.section {
        return copied;
    }
    if before.echo != Echo::Same {
        return 0;
    }
    match place.echo {
        Echo::Same => changed,
        Echo::Touched => copied + changed.saturating_sub(MOST_TOUCHED),
        Echo::Ending => copied + distance(now, then, 0..bar),
    }
}
