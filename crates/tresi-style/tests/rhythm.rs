//! La fiche et la rythmique du même style disent le même groove : une mélodie de la fiche tombe avec la batterie.

use tresi_rhythm::Style as Rhythm;
use tresi_style::StyleId;

fn rhythm_of(id: StyleId) -> Rhythm {
    match id {
        StyleId::Drill => Rhythm::Drill,
        StyleId::BoomBap => Rhythm::BoomBap,
        StyleId::Trap => Rhythm::Trap,
        StyleId::Rage => Rhythm::Rage,
    }
}

#[test]
fn tempo_and_feel_match_the_rhythm_engine() {
    for id in StyleId::ALL {
        let (style, rhythm) = (id.style(), rhythm_of(id));
        let range = rhythm.tempo();
        let g = style.groove;
        assert_eq!(
            (g.tempo.min, g.tempo.max, g.default_tempo),
            (range.min, range.max, range.default),
            "{}",
            style.name
        );
        assert_eq!(g.feel, rhythm.feel(), "{}", style.name);
        assert_eq!(style.name, rhythm.id(), "{}", style.name);
    }
}
