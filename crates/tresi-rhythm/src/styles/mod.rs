//! Les moteurs des styles : un dossier par style, un fichier par piste.

mod boombap;
pub(crate) mod common;
mod drill;
mod hoodtrap;
mod ornament;
mod rage;
mod supertrap;
mod trap;

use crate::note::Rhythm;
use crate::settings::Settings;
use crate::style::Style;

/// La boucle d'un style, pour des réglages déjà validés.
pub fn generate(style: Style, settings: &Settings) -> Rhythm {
    if let Some(sheet) = crate::maker::sheet(style.id(), settings.version) {
        return crate::maker::compose(style, sheet, settings).rhythm;
    }
    match style {
        Style::UkDrill => drill::generate(settings),
        Style::BoomBap => boombap::generate(settings),
        Style::Trap => trap::generate(settings),
        Style::HoodTrap => hoodtrap::generate(settings),
        Style::Rage => rage::generate(settings),
        Style::SuperTrap => supertrap::generate(settings),
        Style::World(w) => crate::world::generate(w, settings),
    }
}
