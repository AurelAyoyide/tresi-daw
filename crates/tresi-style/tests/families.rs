//! Les familles de styles : chaque style en a une, chaque famille a au moins un style, et la drill d'avant les
//! sous-genres est devenue la UK drill sans changer ses codes de rythme.

use std::collections::HashSet;

use tresi_rhythm::Style as Rhythm;
use tresi_style::{Family, StyleId};

#[test]
fn every_family_has_a_style_and_the_families_share_out_all_styles() {
    let mut seen = Vec::new();
    for family in Family::ALL {
        let members: Vec<StyleId> = family.members().collect();
        assert!(!members.is_empty(), "{}", family.label());
        seen.extend(members);
    }
    assert_eq!(seen.len(), StyleId::ALL.len());
    for id in StyleId::ALL {
        assert!(seen.contains(&id), "{}", id.style().name);
    }
}

#[test]
fn family_labels_are_unique() {
    let labels: HashSet<&str> = Family::ALL.iter().map(|f| f.label()).collect();
    assert_eq!(labels.len(), Family::ALL.len());
}

#[test]
fn the_drill_is_now_the_uk_drill_of_the_drill_family() {
    let style = StyleId::UkDrill.style();
    assert_eq!((style.name, style.label), ("ukdrill", "UK drill"));
    assert_eq!(StyleId::UkDrill.family(), Family::Drill);
    assert_eq!(StyleId::from_name("drill"), None);
}

#[test]
fn rhythm_codes_keep_their_drill_prefix() {
    assert_eq!(Rhythm::UkDrill.id(), "drill");
    assert_eq!(Rhythm::from_prefix("drill"), Some(Rhythm::UkDrill));
}

#[test]
fn hood_trap_super_trap_plugg_and_rage_belong_to_the_trap_family() {
    assert_eq!(StyleId::SuperTrap.family(), Family::Trap);
    assert_eq!(StyleId::Rage.family(), Family::Trap);
    assert_eq!(StyleId::HoodTrap.family(), Family::Trap);
    assert_eq!(StyleId::Trap.family(), Family::Trap);
    assert_eq!(StyleId::BoomBap.family(), Family::BoomBap);
    assert_eq!(StyleId::Swag.family(), Family::Rap2000);
}
