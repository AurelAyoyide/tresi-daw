//! Les couches d'accompagnement : accords, contre-mélodie, nappe, arpège, doublure, sur des centaines de sessions.

mod common;

use common::{Case, cases, ctx, layers, of};
use tresi_session::layer::{Layer, LayerNote, Role};

const SEEDS: u64 = 120;

fn chord_has(c: &Case, n: &LayerNote) -> bool {
    ctx(c).chord_at(n.start / 120).contains(n.pitch.class())
}

#[test]
fn the_same_session_gives_the_same_layers() {
    for c in cases(50, 10) {
        assert_eq!(layers(&c), layers(&c), "{} {}", c.style.name, c.seed);
    }
}

#[test]
fn every_layer_stays_in_its_register_and_in_the_loop() {
    for c in cases(80, SEEDS) {
        for layer in layers(&c) {
            let spec = c.style.roles.iter().find(|r| r.role == layer.role()).expect("rôle");
            for n in layer.notes() {
                let name = (c.style.name, c.seed, layer.role());
                assert!(
                    (spec.register.min..=spec.register.max).contains(&n.pitch.value()),
                    "{name:?} : {}",
                    n.pitch
                );
                assert!(
                    n.start + n.length <= c.groove.loop_ticks(),
                    "{name:?} : dépasse la boucle"
                );
            }
        }
    }
}

#[test]
fn chords_play_their_chord_with_scale_colours_only() {
    for c in cases(50, SEEDS) {
        let scale = c.plan.melody_scale.scale().classes(c.plan.harmony.tonic());
        let layers = layers(&c);
        let chords = of(&layers, Role::Chords).expect("des accords, toujours");
        for n in chords.notes() {
            assert!(
                chord_has(&c, n) || scale.contains(n.pitch.class()),
                "{} {} : {}",
                c.style.name,
                c.seed,
                n.pitch
            );
        }
    }
}

/// Les accords joués ensemble, attaque par attaque.
fn attacks(layer: &Layer) -> Vec<Vec<u8>> {
    let mut out: Vec<(u32, Vec<u8>)> = Vec::new();
    for n in layer.notes() {
        match out.last_mut() {
            Some((start, voices)) if *start == n.start => voices.push(n.pitch.value()),
            _ => out.push((n.start, vec![n.pitch.value()])),
        }
    }
    out.into_iter().map(|(_, v)| v).collect()
}

#[test]
fn chord_voicings_are_playable_and_move_little() {
    for c in cases(50, SEEDS) {
        let (spec, layers) = (c.style.voicing, layers(&c));
        let voicings = attacks(of(&layers, Role::Chords).expect("accords"));
        for v in &voicings {
            assert!(
                (2..=spec.voices.max as usize).contains(&v.len()),
                "{} {} : {v:?}",
                c.style.name,
                c.seed
            );
            assert!(
                v[v.len() - 1] - v[0] <= spec.max_spread + 12,
                "{} {} : {v:?}",
                c.style.name,
                c.seed
            );
        }
        let moved: u32 = voicings.windows(2).map(|w| u32::from(w[0][0].abs_diff(w[1][0]))).sum();
        let changes = u32::try_from(voicings.len().max(2) - 1).expect("petit");
        assert!(
            moved / changes <= 5,
            "{} {} : la basse de l'accord saute de {} en moyenne",
            c.style.name,
            c.seed,
            moved / changes
        );
    }
}

#[test]
fn held_chords_strike_once_and_comped_chords_follow_the_record() {
    for c in cases(50, SEEDS) {
        let layers = layers(&c);
        let strikes = attacks(of(&layers, Role::Chords).expect("accords")).len();
        let chords = c.plan.harmony.chords().len();
        if c.style.voicing.held {
            assert_eq!(strikes, chords, "{} {}", c.style.name, c.seed);
        } else {
            let per_bar = f64::from(u32::try_from(strikes).expect("petit")) / f64::from(c.groove.bars());
            let span = c
                .style
                .roles
                .iter()
                .find(|r| r.role == Role::Chords)
                .expect("accords")
                .attacks_per_bar;
            assert!(
                per_bar >= span.min * 0.75 && per_bar <= span.max + 0.5,
                "{} {} : {per_bar}",
                c.style.name,
                c.seed
            );
        }
    }
}

#[test]
fn pads_and_arpeggios_play_chord_tones() {
    for c in cases(90, SEEDS) {
        for layer in layers(&c).iter().filter(|l| matches!(l.role(), Role::Pad | Role::Arp)) {
            for n in layer.notes() {
                assert!(
                    chord_has(&c, n),
                    "{} {} {:?} : {}",
                    c.style.name,
                    c.seed,
                    layer.role(),
                    n.pitch
                );
            }
            let overlap =
                layer.role() == Role::Arp && layer.notes().windows(2).any(|w| w[0].start + w[0].length > w[1].start);
            assert!(!overlap, "{} {} : l'arpège se chevauche", c.style.name, c.seed);
        }
    }
}

#[test]
fn the_counter_melody_answers_in_the_silences_below_the_lead() {
    let mut answers = 0;
    for c in cases(90, SEEDS) {
        let layers = layers(&c);
        let Some(counter) = of(&layers, Role::Counter) else {
            continue;
        };
        for n in counter.notes() {
            answers += 1;
            let sounding = c
                .lead
                .notes()
                .iter()
                .any(|l| l.start <= n.start && n.start < l.start + l.length);
            assert!(
                !sounding,
                "{} {} : la contre-mélodie couvre la mélodie à {}",
                c.style.name, c.seed, n.start
            );
            let before = c
                .lead
                .notes()
                .iter()
                .rev()
                .find(|l| l.start < n.start)
                .map_or(127, |l| l.pitch.value());
            assert!(
                n.pitch.value() < before,
                "{} {} : au-dessus de la mélodie",
                c.style.name,
                c.seed
            );
        }
    }
    assert!(answers > 500, "des réponses sont bien vérifiées ({answers})");
}

#[test]
fn the_double_is_the_lead_an_octave_up() {
    for c in cases(90, SEEDS) {
        let layers = layers(&c);
        let Some(double) = of(&layers, Role::Double) else {
            continue;
        };
        for n in double.notes() {
            let twin = c
                .lead
                .notes()
                .iter()
                .any(|l| l.start == n.start && l.pitch.value() + 12 == n.pitch.value());
            assert!(twin, "{} {} : {} sans note de mélodie", c.style.name, c.seed, n.pitch);
        }
    }
}
