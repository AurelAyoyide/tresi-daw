//! La mélodie principale : les règles d'écriture, sur des centaines de boucles de chaque style, et son ressenti
//! comparé aux mesures du moteur 41 (fiches de style).

mod common;

use common::{Case, case, cases, mean, phrased};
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

/// Les appuis (début et milieu de mesure) tombent sur une note de l'accord, sauf dans une phrase reprise telle quelle
/// sur un autre accord : dans les kits, environ la moitié des appuis sont hors de l'accord sonnant
/// (`docs/mesures/MELODIES-REPRISES.md`), le moteur en garde au moins 95 % dessus (98 % le 2026-12-24).
#[test]
fn strong_beats_land_on_chord_tones() {
    let (mut strong, mut fit) = (0u32, 0u32);
    for c in cases(50, SEEDS) {
        let half_bar = grid(&c).bar_cells / 2 * grid(&c).cell * 120;
        for n in c.lead.notes().iter().filter(|n| n.start % half_bar == 0) {
            strong += 1;
            fit += u32::from(chord(&c, n.start).contains(n.pitch.class()));
        }
    }
    let share = 100.0 * f64::from(fit) / f64::from(strong);
    assert!(share >= 95.0, "{share:.0} % des appuis sur une note de l'accord");
}

/// Une note tenue ne frotte pas contre l'accord (à un demi-ton d'une de ses notes sans en être), sauf dans une phrase
/// reprise telle quelle sur un autre accord : dans les kits, 15 % des notes tenues de trap frottent et 8 % de UK drill
/// (`docs/mesures/MELODIES-REPRISES.md`) ; le moteur reste en dessous (7 % et 4 % le 2026-12-24). Les styles qui
/// recalent leurs reprises n'en ont aucune.
#[test]
fn held_notes_rub_less_than_in_the_kits() {
    let mut counts: std::collections::BTreeMap<&str, (u32, u32)> = std::collections::BTreeMap::new();
    for c in cases(50, SEEDS) {
        // tenue : deux cases ou plus, comme le moteur la juge ; le swing allonge une note d'une case, jouée liée, un
        // peu au-delà d'une case
        let held_ticks = grid(&c).cell * 120 * 3 / 2;
        let entry = counts.entry(c.style.name).or_default();
        for n in c.lead.notes().iter().filter(|n| n.length > held_ticks) {
            let chord = chord(&c, n.start);
            let rubs = !chord.contains(n.pitch.class())
                && [1, -1].iter().any(|&d| chord.contains(n.pitch.class().transpose(d)));
            *entry = (entry.0 + 1, entry.1 + u32::from(rubs));
        }
    }
    for (name, (held, rub)) in counts {
        let ceiling = match name {
            _ if name == StyleId::Trap.style().name => 15.0,
            _ if name == StyleId::UkDrill.style().name => 8.0,
            _ => 0.0,
        };
        let share = 100.0 * f64::from(rub) / f64::from(held.max(1));
        assert!(
            share <= ceiling,
            "{name} : {share:.1} % des notes tenues frottent (au plus {ceiling} %)"
        );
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
    for c in phrased(50, SEEDS) {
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
    let all = phrased(50, SEEDS);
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
