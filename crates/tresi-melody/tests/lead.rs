//! La mélodie principale : les règles d'écriture, sur des centaines de boucles de chaque style, et son ressenti
//! comparé aux mesures du moteur 41 (fiches de style).

mod common;

use common::{Case, case, cases, mean};
use tresi_melody::lead::grid::Grid;
use tresi_session::layer::Role;
use tresi_style::StyleId;
use tresi_theory::chord::Chord;
use tresi_theory::pitch::Pitch;

const SEEDS: u64 = 150;

fn grid(c: &Case) -> Grid {
    Grid::of(c.groove, &c.style.melody)
}

fn chord(c: &Case, tick: u32) -> &Chord {
    &c.plan
        .harmony
        .chord_at(tick / 120)
        .expect("un accord sonne partout")
        .chord
}

#[test]
fn the_same_request_gives_the_same_melody() {
    for id in StyleId::ALL {
        assert_eq!(case(id.style(), 5, 50, 140).lead, case(id.style(), 5, 50, 140).lead);
    }
}

#[test]
fn notes_stay_in_the_register_and_in_the_harmony() {
    for c in cases(50, SEEDS) {
        let spec = c.style.roles.iter().find(|r| r.role == Role::Lead).expect("mélodie");
        let scale = c.plan.melody_scale.scale().classes(c.plan.harmony.tonic());
        assert_eq!(c.lead.role(), Role::Lead);
        for n in c.lead.notes() {
            assert!(
                (spec.register.min..=spec.register.max).contains(&n.pitch.value()),
                "{} {} : {}",
                c.style.name,
                c.seed,
                n.pitch
            );
            let fits = scale.contains(n.pitch.class()) || chord(&c, n.start).contains(n.pitch.class());
            assert!(
                fits,
                "{} {} : {} hors de la gamme et de l'accord",
                c.style.name, c.seed, n.pitch
            );
        }
    }
}

#[test]
fn strong_beats_land_on_chord_tones() {
    for c in cases(50, SEEDS) {
        let half_bar = grid(&c).bar_cells / 2 * grid(&c).cell * 120;
        for n in c.lead.notes().iter().filter(|n| n.start % half_bar == 0) {
            let chord = chord(&c, n.start);
            assert!(
                chord.contains(n.pitch.class()),
                "{} {} : {} sur l'appui {}",
                c.style.name,
                c.seed,
                n.pitch,
                n.start
            );
        }
    }
}

#[test]
fn held_notes_never_rub_against_the_chord() {
    for c in cases(50, SEEDS) {
        let cell_ticks = grid(&c).cell * 120;
        for n in c.lead.notes().iter().filter(|n| n.length > cell_ticks) {
            let chord = chord(&c, n.start);
            let rubs = !chord.contains(n.pitch.class())
                && [1, -1].iter().any(|&d| chord.contains(n.pitch.class().transpose(d)));
            assert!(
                !rubs,
                "{} {} : {} tenue frotte à {}",
                c.style.name, c.seed, n.pitch, n.start
            );
        }
    }
}

/// Les départs des notes de chaque phrase, comptés depuis le début de la phrase ; chaque note finit dans sa phrase.
fn phrase_onsets(c: &Case) -> Vec<Vec<u32>> {
    let g = grid(c);
    let phrase_ticks = g.phrase_cells * g.cell * 120;
    (0..g.phrases())
        .map(|k| {
            let from = u32::try_from(k).expect("petit") * phrase_ticks;
            let inside = c
                .lead
                .notes()
                .iter()
                .filter(|n| n.start >= from && n.start < from + phrase_ticks);
            inside
                .inspect(|n| assert!(n.start + n.length <= from + phrase_ticks, "{} {}", c.style.name, c.seed))
                .map(|n| n.start - from)
                .collect()
        })
        .collect()
}

/// La boucle finit au repos (la tonique ou la fondamentale de l'accord), sauf quand sa dernière phrase en rejoue
/// une autre : elle ramène alors au début, comme la moitié des boucles mesurées.
#[test]
fn the_loop_ends_at_rest_or_replays_a_phrase() {
    for c in cases(50, SEEDS) {
        let phrases = phrase_onsets(&c);
        let (last, before) = phrases.split_last().expect("des phrases");
        let replays = before.contains(last);
        let note = c.lead.notes().last().expect("des notes");
        let rest = [c.plan.harmony.tonic(), chord(&c, note.start).root];
        assert!(
            replays || rest.contains(&note.pitch.class()),
            "{} {} : finit sur {}",
            c.style.name,
            c.seed,
            note.pitch
        );
    }
}

/// Les phrases respirent, et l'accroche revient : entière, ou par sa première moitié (sa rime).
#[test]
fn phrases_breathe_and_the_hook_comes_back() {
    for c in cases(50, SEEDS) {
        let g = grid(&c);
        let half = g.phrase_cells / 2 * g.cell * 120;
        let phrases = phrase_onsets(&c);
        let rhyme = |p: &Vec<u32>| p.iter().copied().filter(|&t| t < half).collect::<Vec<_>>();
        let again = (1..phrases.len()).any(|k| rhyme(&phrases[k]) == rhyme(&phrases[0]));
        assert!(
            again,
            "{} {} : l'accroche ne revient pas ({phrases:?})",
            c.style.name, c.seed
        );
    }
}

/// Dans une phrase, une mélodie chantable ne saute jamais plus d'une octave, et rarement plus d'une quinte. Après un
/// souffle, l'accroche qui revient repart de sa note : ce retour peut sauter plus loin, jusqu'à une octave et une quinte.
#[test]
fn leaps_stay_singable() {
    let (mut moves, mut wide) = (0, 0);
    for c in cases(50, SEEDS) {
        let phrase_ticks = grid(&c).phrase_cells * grid(&c).cell * 120;
        for w in c.lead.notes().windows(2) {
            let leap = w[0].pitch.distance(w[1].pitch);
            let inside = w[0].start / phrase_ticks == w[1].start / phrase_ticks;
            moves += 1;
            wide += usize::from(leap > 7);
            let most = if inside { 12 } else { 19 };
            assert!(
                leap <= most,
                "{} {} : saut de {leap} à {}",
                c.style.name,
                c.seed,
                w[1].start
            );
        }
    }
    assert!(wide * 20 < moves, "{wide} sauts de plus d'une quinte sur {moves}");
}

fn pitch_span(c: &Case) -> u8 {
    let pitches = c.lead.notes().iter().map(|n| n.pitch);
    let (low, high) = pitches.fold((Pitch::new(127), Pitch::new(0)), |(l, h), p| {
        (l.min(Some(p)), h.max(Some(p)))
    });
    high.zip(low).map_or(0, |(h, l)| h.distance(l))
}

#[test]
fn the_melody_moves_but_stays_a_tune() {
    for c in cases(50, SEEDS) {
        let span = pitch_span(&c);
        assert!((3..=19).contains(&span), "{} {} : étendue {span}", c.style.name, c.seed);
    }
}

#[test]
fn the_feel_matches_the_measures_of_each_style() {
    let all = cases(50, SEEDS);
    for id in StyleId::ALL {
        let (style, got) = (id.style(), mean(&all, id.style().name));
        let want = style.melody;
        let name = style.name;
        assert!(
            (got.attacks_per_second / want.attacks_per_second - 1.0).abs() < 0.15,
            "{name} : {got:?}"
        );
        assert!(
            (got.median_seconds / want.median_seconds - 1.0).abs() < 0.25,
            "{name} : {got:?}"
        );
        assert!(
            (got.short_percent - f64::from(want.short_percent)).abs() < 8.0,
            "{name} : {got:?}"
        );
        assert!(
            (f64::from(want.long_percent) - 4.0..=f64::from(want.long_percent) + 3.0).contains(&got.long_percent),
            "{name} : {got:?}"
        );
    }
}

#[test]
fn energy_pushes_the_melody() {
    let (calm, wild) = (cases(10, SEEDS), cases(90, SEEDS));
    for id in StyleId::ALL {
        let (c, w) = (mean(&calm, id.style().name), mean(&wild, id.style().name));
        assert!(
            w.attacks_per_second > c.attacks_per_second * 1.25,
            "{} : {c:?} {w:?}",
            id.style().name
        );
        assert!(
            w.short_percent > c.short_percent + 10.0,
            "{} : {c:?} {w:?}",
            id.style().name
        );
    }
}
