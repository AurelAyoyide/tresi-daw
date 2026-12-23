//! Le jeu de l'instrument : les glissés de la 808, le scoop et le vibrato, mesurés sur les courbes.

mod common;

use common::cases;
use tresi_core::rng::Seed;
use tresi_harmony::plan;
use tresi_melody::bass::shared_bass;
use tresi_melody::play::{Bend, bends, legato, range};
use tresi_rhythm::{generate, parse_code};
use tresi_session::groove::Groove;
use tresi_session::layer::{Layer, LayerNote};
use tresi_session::request::{Amount, ChordSource, Request, StartFrom, StyleName};
use tresi_style::StyleId;
use tresi_style::play::{Expression, Scoop, Vibrato};

/// Des 808 de drill et de trap, avec leurs glissés.
fn basses() -> Vec<(Layer, Groove)> {
    let mut out = Vec::new();
    for (id, code) in [(StyleId::UkDrill, "drill"), (StyleId::Trap, "trap")] {
        let style = id.style();
        for seed in 1..40_u64 {
            let text = format!("{code}-{}-{}-140-{}-{}", 1, seed * 7_919, (seed * 13) % 101, seed % 12);
            let rhythm = generate(&parse_code(&text).unwrap_or_else(|e| panic!("{text} : {e}")));
            let request = Request {
                style: StyleName::new(style.name).expect("nom"),
                seed: Seed::new(seed).expect("graine"),
                key: None,
                energy: Amount::MIDDLE,
                ambiance: Amount::MIDDLE,
                start: StartFrom::Rhythm,
                chords: ChordSource::Automatic,
            };
            let harmony = plan(style, &request, rhythm.groove).expect("harmonie").harmony;
            out.push((shared_bass(&rhythm, &harmony).expect("basse"), rhythm.groove));
        }
    }
    out
}

fn at(curve: &[Bend], tick: u32) -> Option<i32> {
    curve.iter().find(|b| b.tick == tick).map(|b| b.cents)
}

#[test]
fn the_808_glides_from_the_note_it_slides_from() {
    let mut glides = 0;
    for (bass, groove) in basses() {
        let play = StyleId::UkDrill.style().play.bass;
        let curve = bends(&bass, play, groove);
        assert!(
            curve.windows(2).all(|w| w[0].tick < w[1].tick),
            "triée, un point par moment"
        );
        for n in bass
            .notes()
            .iter()
            .filter(|n| n.glide_from.is_some_and(|f| f != n.pitch))
        {
            let from = n.glide_from.expect("glissé");
            let want = 100 * (i32::from(from.value()) - i32::from(n.pitch.value()));
            assert_eq!(at(&curve, n.start), Some(want), "le glissé part de la note d'avant");
            let settled = curve
                .iter()
                .find(|b| b.tick > n.start && b.cents == 0)
                .map(|b| b.tick - n.start);
            assert!(
                settled.is_some_and(|t| t <= 90),
                "il rejoint la note en 90 ticks au plus"
            );
            glides += 1;
        }
        assert!(
            curve
                .iter()
                .all(|b| b.cents.unsigned_abs() <= u32::from(range(&curve)) * 100),
            "l'amplitude couvre la courbe"
        );
    }
    assert!(glides > 100, "assez de glissés vérifiés ({glides})");
}

#[test]
fn a_dry_lead_has_no_curve() {
    for c in cases(50, 30) {
        assert!(
            bends(&c.lead, c.style.play.lead, c.groove).is_empty(),
            "{} {}",
            c.style.name,
            c.seed
        );
    }
}

/// Un jeu chanté pour vérifier le scoop et le vibrato : aucune fiche ne l'a encore.
const SUNG: Expression = Expression {
    glide: None,
    scoop: Some(Scoop {
        cents: 60,
        ticks: 80,
        min_ticks: 360,
    }),
    vibrato: Some(Vibrato {
        cents: 20,
        rate_hz: 5.5,
        delay: 0.5,
        min_ticks: 480,
    }),
};

/// Le vibrato d'une note : il attend la moitié de la note, reste à 20 cents, et oscille sur une note d'une noire ou
/// plus. Rend vrai si la note devait osciller.
fn check_vibrato(curve: &[Bend], n: &LayerNote) -> bool {
    let inside: Vec<&Bend> = curve
        .iter()
        .filter(|b| b.tick > n.start + 80 && b.tick < n.start + n.length)
        .collect();
    assert!(
        inside.iter().all(|b| b.cents.abs() <= 20),
        "le vibrato reste à 20 cents"
    );
    assert!(
        inside.iter().all(|b| b.tick >= n.start + n.length / 2),
        "il attend la moitié de la note"
    );
    let swings = n.length >= 480;
    if swings {
        assert!(
            inside.iter().any(|b| b.cents > 10) && inside.iter().any(|b| b.cents < -10),
            "il oscille"
        );
    }
    swings
}

#[test]
fn scoops_lift_long_notes_after_a_rest_and_vibrato_waits_then_swings() {
    let (mut scoops, mut vibratos) = (0, 0);
    for c in cases(50, 60) {
        let curve = bends(&c.lead, SUNG, c.groove);
        let notes = c.lead.notes();
        for (i, n) in notes.iter().enumerate() {
            let rest = i == 0 || notes[i - 1].start + notes[i - 1].length + 120 <= n.start;
            let scooped = at(&curve, n.start) == Some(-60);
            assert_eq!(
                scooped,
                rest && n.length >= 360,
                "{} {} : scoop à {}",
                c.style.name,
                c.seed,
                n.start
            );
            scoops += usize::from(scooped);
            vibratos += usize::from(check_vibrato(&curve, n));
        }
    }
    assert!(
        scoops > 50 && vibratos > 50,
        "assez de notes vérifiées ({scoops} scoops, {vibratos} vibratos)"
    );
}

#[test]
fn every_curved_note_comes_back_to_its_written_pitch() {
    for c in cases(50, 40) {
        let curve = bends(&c.lead, SUNG, c.groove);
        for n in c.lead.notes() {
            let end = n.start + n.length;
            let next_bent = c
                .lead
                .notes()
                .iter()
                .any(|m| m.start == end && at(&curve, end).is_some_and(|x| x != 0));
            if curve
                .iter()
                .any(|b| b.tick > n.start && b.tick < end || b.tick == n.start && b.cents != 0)
                && !next_bent
            {
                assert_eq!(
                    at(&curve, end),
                    Some(0),
                    "{} {} : la note à {} revient",
                    c.style.name,
                    c.seed,
                    n.start
                );
            }
        }
    }
}

#[test]
fn the_bend_range_is_one_of_the_usual_ones() {
    let at = |cents| range(&[Bend { tick: 0, cents }]);
    assert_eq!(
        [at(0), at(-150), at(200), at(-201), at(1200), at(-1201)],
        [2, 2, 2, 12, 12, 24]
    );
}

#[test]
fn legato_glides_overlap_the_note_they_slide_from() {
    let glide = StyleId::UkDrill.style().play.bass.glide.expect("la 808 glisse");
    let (mut glides, mut missed) = (0, 0);
    for (bass, _) in basses() {
        let (before, after) = (bass.notes(), legato(&bass, glide));
        assert_eq!(before.len(), after.len());
        for i in 0..before.len() {
            let n = before[i];
            assert_eq!((n.start, n.pitch), (after[i].start, after[i].pitch), "rien ne bouge");
            let slides = i > 0 && n.glide_from.is_some_and(|f| f != n.pitch);
            if slides && before[i - 1].pitch == n.glide_from.expect("glissé") {
                let end = after[i - 1].start + after[i - 1].length;
                assert!(
                    end > n.start && end <= n.start + glide.ticks,
                    "la note d'avant passe sous le glissé"
                );
                glides += 1;
            } else if slides {
                missed += 1;
            }
            let next_slides = before
                .get(i + 1)
                .is_some_and(|m| m.glide_from.is_some_and(|f| f == n.pitch && f != m.pitch));
            if !next_slides {
                assert_eq!(
                    after[i].length, n.length,
                    "une note sans glissé après elle garde sa durée"
                );
            }
        }
    }
    assert!(
        glides > 100 && missed == 0,
        "{glides} glissés liés, {missed} sans la note d'où ils glissent"
    );
}
