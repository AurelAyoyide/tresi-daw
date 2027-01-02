//! Chaque fiche désigne la rythmique de son nom : ses tempos et son ressenti en viennent, sans être recopiés.

use tresi_style::StyleId;

#[test]
fn every_record_points_to_its_own_rhythm() {
    for id in StyleId::ALL {
        let style = id.style();
        // La UK drill garde le préfixe de code d'avant les sous-genres : les codes déjà donnés restent valides.
        let prefix = if id == StyleId::UkDrill { "drill" } else { style.name };
        assert_eq!(style.groove.rhythm.id(), prefix, "{}", style.name);
    }
}
