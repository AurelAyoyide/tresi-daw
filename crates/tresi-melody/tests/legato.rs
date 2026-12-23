//! Les glissés de la 808 écrits en notes liées, pour un séquenceur en mono avec portamento : liés à la note d'avant
//! quand elle sonne encore, sinon ouverts par une note d'appui.

mod common;

use common::basses;
use tresi_melody::play::{GRACE_TICKS, legato};
use tresi_session::layer::LayerNote;
use tresi_style::StyleId;

/// Ce que `legato` a fait de la note `before[i]` : liée à la note d'avant, ouverte par une note d'appui, ou laissée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Written {
    Linked,
    Graced,
    Plain,
}

/// Vérifie la note `before[i]`, écrite à partir de `after[j]` ; dit ce qui en a été fait.
fn check_written(before: &[LayerNote], i: usize, after: &[LayerNote], j: usize, glide_ticks: u32) -> Written {
    let n = before[i];
    let Some(from) = n.glide_from.filter(|&f| f != n.pitch) else {
        assert_eq!((after[j].start, after[j].pitch), (n.start, n.pitch), "rien ne bouge");
        return Written::Plain;
    };
    let sounding = i > 0 && before[i - 1].pitch == from && before[i - 1].start + before[i - 1].length >= n.start;
    if sounding {
        assert_eq!((after[j].start, after[j].pitch), (n.start, n.pitch), "rien ne bouge");
        let end = after[j - 1].start + after[j - 1].length;
        assert!(
            end > n.start && end <= n.start + glide_ticks,
            "la note d'avant passe sous le glissé"
        );
        return Written::Linked;
    }
    let (grace, late) = (after[j], after[j + 1]);
    assert_eq!(
        (grace.start, grace.pitch, grace.glide_from),
        (n.start, from, None),
        "la note d'appui"
    );
    assert_eq!(
        (late.start, late.pitch),
        (n.start + GRACE_TICKS, n.pitch),
        "la note qui glisse part après"
    );
    assert_eq!(
        late.start + late.length,
        n.start + n.length,
        "elle finit au même endroit"
    );
    assert!(
        grace.start + grace.length > late.start,
        "la note d'appui passe sous elle"
    );
    Written::Graced
}

#[test]
fn legato_glides_overlap_the_note_they_slide_from() {
    let glide = StyleId::UkDrill.style().play.bass.glide.expect("la 808 glisse");
    let mut counts = [0; 3];
    for (bass, _) in basses() {
        let (before, after) = (bass.notes(), legato(&bass, glide));
        let mut j = 0;
        for i in 0..before.len() {
            let written = check_written(before, i, &after, j, glide.ticks);
            counts[written as usize] += 1;
            let next_links = before.get(i + 1).is_some_and(|m| {
                m.glide_from.is_some_and(|f| f == before[i].pitch && f != m.pitch)
                    && before[i].start + before[i].length >= m.start
            });
            if written != Written::Graced && !next_links {
                assert_eq!(
                    after[j].length, before[i].length,
                    "une note sans glissé après elle garde sa durée"
                );
            }
            j += if written == Written::Graced { 2 } else { 1 };
        }
        assert_eq!(j, after.len(), "aucune note en trop");
    }
    let [linked, graced, _] = counts;
    assert!(
        linked > 100 && graced > 40,
        "{linked} glissés liés, {graced} ouverts par une note d'appui"
    );
}
