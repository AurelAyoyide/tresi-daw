//! Les gammes : le catalogue est cohérent, et les lectures dans une gamme disent vrai.

mod common;

use common::{p, pc, values};
use tresi_theory::pc_set::PitchClassSet;
use tresi_theory::pitch::PitchClass;
use tresi_theory::scale::{SCALES, ScaleId};

#[test]
fn the_catalog_has_52_scales_in_id_order() {
    assert_eq!(SCALES.len(), 52);
    for (index, id) in ScaleId::ALL.iter().enumerate() {
        assert_eq!(SCALES[index].id, *id);
        assert_eq!(id.scale().id, *id);
    }
}

#[test]
fn every_scale_is_well_formed() {
    for scale in &SCALES {
        assert_eq!(scale.intervals.first(), Some(&0), "{}", scale.name);
        assert!(scale.intervals.windows(2).all(|w| w[0] < w[1]), "{}", scale.name);
        assert!(scale.intervals.iter().all(|&i| i < 12), "{}", scale.name);
        assert!(scale.len() >= 5, "{}", scale.name);
        for tone in scale.characteristic {
            assert!(scale.intervals.contains(tone), "{} : {tone}", scale.name);
        }
    }
    let mut names: Vec<_> = SCALES.iter().map(|s| s.name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), SCALES.len());
}

#[test]
fn c_major_and_a_minor_share_the_white_keys() {
    let white: Vec<u8> = vec![0, 2, 4, 5, 7, 9, 11];
    let classes = |set: PitchClassSet| set.iter().map(PitchClass::value).collect::<Vec<_>>();
    assert_eq!(classes(ScaleId::Major.scale().classes(pc(0))), white);
    assert_eq!(classes(ScaleId::Minor.scale().classes(pc(9))), white);
}

#[test]
fn degrees_wrap_across_octaves() {
    let major = ScaleId::Major.scale();
    assert_eq!(major.pitch_of_degree(p(60), 0), Some(p(60)));
    assert_eq!(major.pitch_of_degree(p(60), 7), Some(p(72)));
    assert_eq!(major.pitch_of_degree(p(60), -1), Some(p(59)));
    assert_eq!(major.pitch_of_degree(p(60), 9), Some(p(76)));
    assert_eq!(major.pitch_of_degree(p(120), 14), None);
    assert_eq!(major.degree_of(pc(0), pc(7)), Some(4));
    assert_eq!(major.degree_of(pc(0), pc(6)), None);
}

#[test]
fn pitches_between_and_nearest() {
    let penta = ScaleId::MinPenta.scale();
    assert_eq!(
        values(&penta.pitches_between(pc(9), p(57), p(69))),
        [57, 60, 62, 64, 67, 69]
    );
    let major = ScaleId::Major.scale();
    assert_eq!(
        major.nearest(pc(0), p(61)),
        Some(p(60)),
        "à égale distance, la plus grave"
    );
    assert_eq!(major.nearest(pc(0), p(66)), Some(p(65)));
    assert_eq!(major.nearest(pc(0), p(64)), Some(p(64)));
}

#[test]
fn held_clashes_follow_the_reference_chord() {
    let set = |id: ScaleId| {
        id.scale()
            .clashes_over_reference()
            .iter()
            .map(PitchClass::value)
            .collect::<Vec<_>>()
    };
    assert_eq!(set(ScaleId::Major), [5], "la quarte frotte contre la tierce majeure");
    assert_eq!(set(ScaleId::Mixolydian), [5, 9], "le triton de la dominante est voulu");
}
