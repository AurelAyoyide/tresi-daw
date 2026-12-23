//! Rien ne sonne hors de la gamme : chaque note est dans la gamme de la mélodie ou dans l'accord qui sonne, aucune
//! note mélodique ne contredit d'un demi-ton une note empruntée de l'accord, aucune note tenue ne frotte.

mod common;

use common::{Case, cases, ctx, layers};
use tresi_melody::support::{borrowed_twin, rubs};
use tresi_session::layer::{Layer, Role};

fn every_layer(c: &Case) -> Vec<Layer> {
    let mut all = layers(c);
    all.push(c.lead.clone());
    all
}

#[test]
fn every_note_is_in_the_scale_or_in_the_chord() {
    for energy in [20, 50, 90] {
        for c in cases(energy, 80) {
            let scale = c.plan.melody_scale.scale().classes(c.plan.harmony.tonic());
            for layer in every_layer(&c) {
                for n in layer.notes() {
                    let chord = ctx(&c).chord_at(n.start / 120);
                    let fine = scale.contains(n.pitch.class()) || chord.contains(n.pitch.class());
                    assert!(
                        fine,
                        "{} {} {:?} : {} hors gamme",
                        c.style.name,
                        c.seed,
                        layer.role(),
                        n.pitch
                    );
                }
            }
        }
    }
}

#[test]
fn melodic_notes_never_contradict_the_chord() {
    let mut checked = 0;
    for energy in [20, 50, 90] {
        for c in cases(energy, 80) {
            let scale = c.plan.melody_scale.scale().classes(c.plan.harmony.tonic());
            for layer in every_layer(&c)
                .iter()
                .filter(|l| matches!(l.role(), Role::Lead | Role::Counter | Role::Double))
            {
                for n in layer.notes() {
                    let chord = ctx(&c).chord_at(n.start / 120);
                    let name = (c.style.name, c.seed, layer.role(), n.start, n.pitch.value());
                    assert!(
                        borrowed_twin(&chord, scale, n.pitch).is_none(),
                        "{name:?} : contre une note empruntée"
                    );
                    assert!(
                        n.length < 240 || !rubs(&chord, n.pitch),
                        "{name:?} : tenue, elle frotte contre l'accord"
                    );
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 20_000, "assez de notes vérifiées ({checked})");
}
