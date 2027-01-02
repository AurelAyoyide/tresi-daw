//! Le moteur unique (« le beatmaker ») : il compose une boucle dans un ordre fixe, chaque décision lisant les
//! précédentes : l'idée (forme, famille de kick, manière de charleston), la grosse caisse et la basse ensemble, le
//! contretemps et ses appels, la charleston, les couleurs dans les trous, l'histoire sur 8 mesures. Il fait plusieurs
//! essais, les note (`grade`) et garde le meilleur. Le hasard, toujours à graine, ne choisit qu'entre des options de la
//! fiche (`sheet`), chacune avec sa preuve. Voir `docs/rythmes/MOTEUR-UNIQUE.md`.

pub mod data;
pub mod dimension;
pub mod faults;
pub mod form;
pub mod gate;
pub mod grade;
mod hats;
mod low;
mod parts;
pub mod pattern;
mod play;
pub mod proof;
mod rest;
pub mod sheet;
mod story;
mod turns;

use tresi_session::groove::Swing;

use crate::maker::form::Form;
use crate::maker::pattern::Pattern;
use crate::maker::sheet::Sheet;
use crate::names::same_text;
use crate::note::{Extras, Rhythm, TrackKey};
use crate::settings::Settings;
use crate::style::Style;
use crate::styles::common::{groove_in, rhythm, stream};

/// Les fiches du moteur unique. Un style de plus s'ajoute ici.
pub const SHEETS: &[&Sheet] = &[
    &data::trap9::SHEET,
    &data::memphis5::SHEET,
    &data::ukunder5::SHEET,
    &data::jerk5::SHEET,
    &data::pluggnb5::SHEET,
    &data::phonk5::SHEET,
    &data::driftphonk7::SHEET,
    &data::driftfunk2::SHEET,
    &data::brphonk6::SHEET,
    &data::rage4::SHEET,
    &data::hoodtrap7::SHEET,
    &data::supertrap5::SHEET,
    &data::drill6::SHEET,
    &data::nydrill3::SHEET,
    &data::sexydrill3::SHEET,
    &data::chicagodrill3::SHEET,
    &data::afrodrill3::SHEET,
    &data::drillfr2::SHEET,
    &data::winnersdrill2::SHEET,
    &data::rnbdrill2::SHEET,
    &data::compton3::SHEET,
    &data::crunk5::SHEET,
    &data::gfunk4::SHEET,
    &data::gfunk4::GLIDING,
    &data::hyphy5::SHEET,
    &data::lofi5::SHEET,
    &data::lofi5::GLIDING,
    &data::neptunes7::SHEET,
    &data::newwest4::SHEET,
    &data::ratchet4::SHEET,
    &data::rnbwest3::SHEET,
    &data::swag7::SHEET,
    &data::swag7::GLIDING,
    &data::westbounce4::SHEET,
    &data::westcoast4::SHEET,
    &data::westcoast4::GLIDING,
    &data::boombap4::SHEET,
    &data::funkcarioca4::SHEET,
    &data::funkcent5::SHEET,
    &data::mandelao5::SHEET,
    &data::bregafunk5::SHEET,
    &data::reggaeton3::SHEET,
    &data::reggaetonrich2::SHEET,
    &data::reggaetonoldschool3::SHEET,
    &data::reggaetonmoderne3::SHEET,
    &data::neoperreo2::SHEET,
    &data::dembow3::SHEET,
    &data::moombahton3::SHEET,
    &data::dancehall3::SHEET,
    &data::dancehall3::GLIDING,
    &data::dancehallclassique2::SHEET,
    &data::dancehallclassique2::GLIDING,
    &data::dancehallmcgregor4::SHEET,
    &data::dancehallmcgregor4::GLIDING,
    &data::dancehallrim2::SHEET,
    &data::dancehallrim2::GLIDING,
    &data::dancehalltrap4::SHEET,
    &data::shatta2::SHEET,
    &data::afrodancehall3::SHEET,
    &data::afrobeats5::SHEET,
    &data::afrobeatsclassique2::SHEET,
    &data::afropop3::SHEET,
    &data::afroswing4::SHEET,
    &data::afrotrap4::SHEET,
    &data::coupedecale3::SHEET,
    &data::house5::SHEET,
    &data::house5::GLIDING,
    &data::techhouse5::SHEET,
    &data::afrohouse4::SHEET,
    &data::afrohouse4::GLIDING,
    &data::ukgarage5::SHEET,
    &data::dnb5::SHEET,
    &data::jerseyclub5::SHEET,
    &data::jerseydrill5::SHEET,
    &data::gqom5::SHEET,
    &data::threestep4::SHEET,
    &data::threestep4::GLIDING,
    &data::bouyon2::SHEET,
    &data::kompa5::SHEET,
];

/// Combien d'essais sont notés avant d'en garder un.
pub const ATTEMPTS: u32 = 8;

/// La fiche d'une version, si ce moteur la joue.
#[must_use]
pub fn sheet(id: &str, version: u32) -> Option<&'static Sheet> {
    SHEETS.iter().copied().find(|s| s.id == id && s.version == version)
}

/// Les pistes d'une version, si ce moteur la joue.
#[must_use]
pub const fn tracks(id: &str, version: u32) -> Option<&'static [TrackKey]> {
    let mut i = 0;
    while i < SHEETS.len() {
        if same_text(SHEETS[i].id, id) && SHEETS[i].version == version {
            return Some(SHEETS[i].tracks);
        }
        i += 1;
    }
    None
}

/// La plus haute version d'un style jouée ici, `least` s'il n'y en a pas au-dessus ; avec `validated`, seules comptent les
/// fiches validées à l'écoute.
#[must_use]
pub const fn newest(id: &str, least: u32, validated: bool) -> u32 {
    let (mut best, mut i) = (least, 0);
    while i < SHEETS.len() {
        let s = SHEETS[i];
        if same_text(s.id, id) && s.version > best && (s.validated_on.is_some() || !validated) {
            best = s.version;
        }
        i += 1;
    }
    best
}

/// Une boucle composée, avec ce qu'il faut pour la vérifier.
#[derive(Clone, Debug)]
pub struct Made {
    /// La boucle.
    pub rhythm: Rhythm,
    /// La forme choisie.
    pub form: Form,
    /// Ses quatre cellules, avant les coups rares posés sur toute la boucle.
    pub cells: [Pattern; 4],
    /// Sa note.
    pub grade: grade::Grade,
    /// Combien d'essais ont été notés : on s'arrête au premier sans faute.
    pub tries: u32,
}

/// Un essai.
fn attempt(style: Style, sheet: &Sheet, settings: &Settings, number: u32) -> Made {
    let salt = 0x006d_0000 + (number << 8);
    let mut rng = stream(settings, salt);
    let idea = story::idea(&mut rng, sheet, settings.e());
    let cells = story::tell(&mut rng, sheet, &idea);
    let mut full = cells.clone();
    rest::spots(&mut rng, sheet, &mut full);
    let swing = Swing::new(sheet.swing.value).expect("swing de la fiche entre 50 et 75 (`faults`)");
    let extras = if style == Style::Trap {
        Extras::Trap
    } else {
        Extras::World
    };
    let tracks = play::tracks(sheet, settings, &full, salt);
    let rhythm = rhythm(
        style,
        settings,
        groove_in(sheet.meter.value, style, settings, swing),
        extras,
        tracks,
    );
    let grade = grade::grade(sheet, &rhythm);
    Made {
        rhythm,
        form: idea.form,
        cells,
        grade,
        tries: number + 1,
    }
}

/// Compose une boucle : le meilleur de [`ATTEMPTS`] essais ; à note égale, le premier.
#[must_use]
pub fn compose(style: Style, sheet: &Sheet, settings: &Settings) -> Made {
    let mut best = attempt(style, sheet, settings, 0);
    for number in 1..ATTEMPTS {
        if best.grade.total >= 100.0 {
            break;
        }
        let next = attempt(style, sheet, settings, number);
        if next.grade.total > best.grade.total {
            best = next;
        }
        best.tries = number + 1;
    }
    best
}

#[cfg(test)]
mod tests {
    use super::SHEETS;

    #[test]
    fn a_style_has_one_sheet_per_version() {
        for (i, a) in SHEETS.iter().enumerate() {
            assert!(SHEETS[..i].iter().all(|b| (a.id, a.version) != (b.id, b.version)));
        }
    }
}
