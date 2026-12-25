//! Le toucher de la mélodie, comparé aux kits (`docs/mesures/MELODIES-REPRISES.md`) : en trap, écart type des forces
//! 8,7, les temps pas plus forts, 31 % de mélodies jouées en arrière avec 35 % de leurs notes en retard ; en UK drill,
//! écart type 5,2, les temps plus forts de 11, 19 % de mélodies en arrière avec 29 % de notes en retard. Jamais une
//! note en avance ; une phrase rejouée garde ses forces.

mod common;

use common::{Case, phrased};
use tresi_style::StyleId;

const BEAT: u32 = 480;
const SIXTEENTH: u32 = 120;

fn of(all: &[Case], id: StyleId) -> Vec<&Case> {
    all.iter().filter(|c| c.style.name == id.style().name).collect()
}

fn spread(values: &[f64]) -> f64 {
    let n = f64::from(u32::try_from(values.len()).expect("petit"));
    let mean = values.iter().sum::<f64>() / n;
    (values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n).sqrt()
}

/// Le retard d'une note sur la grille des doubles croches (le swing du groove mis à part : il n'y en a pas ici).
fn late(start: u32) -> u32 {
    start % SIXTEENTH
}

#[test]
fn velocities_spread_and_lean_on_the_beat_as_in_the_kits() {
    let all = phrased(50, 200);
    for (id, want_spread, want_accent) in [(StyleId::Trap, 8.7, 0.0), (StyleId::UkDrill, 5.2, 11.0)] {
        let mine = of(&all, id);
        let spreads: Vec<f64> = mine
            .iter()
            .map(|c| spread(&c.lead.notes().iter().map(|n| f64::from(n.velocity)).collect::<Vec<_>>()))
            .collect();
        let median = {
            let mut s = spreads.clone();
            s.sort_by(f64::total_cmp);
            s[s.len() / 2]
        };
        assert!(
            (median - want_spread).abs() < 2.0,
            "{id:?} : écart type {median:.1} (kit {want_spread})"
        );
        let notes = mine.iter().flat_map(|c| c.lead.notes().iter());
        let (on, off): (Vec<_>, Vec<_>) = notes.partition(|n| n.start % BEAT == 0);
        let mean = |v: &[&tresi_session::layer::LayerNote]| {
            v.iter().map(|n| f64::from(n.velocity)).sum::<f64>() / f64::from(u32::try_from(v.len()).expect("petit"))
        };
        let accent = mean(&on) - mean(&off);
        assert!(
            (accent - want_accent).abs() < 3.0,
            "{id:?} : temps plus forts de {accent:.1} (kit {want_accent})"
        );
    }
}

#[test]
fn some_melodies_are_played_behind_the_beat_never_ahead() {
    let all = phrased(50, 300);
    for (id, want_melodies, want_notes, most) in [(StyleId::Trap, 31.0, 35.0, 58), (StyleId::UkDrill, 19.0, 29.0, 35)] {
        let mine = of(&all, id);
        let shares: Vec<f64> = mine
            .iter()
            .map(|c| {
                let notes = c.lead.notes();
                let k = notes.iter().filter(|n| late(n.start) > 0).count();
                100.0 * f64::from(u32::try_from(k).expect("petit"))
                    / f64::from(u32::try_from(notes.len()).expect("petit"))
            })
            .collect();
        let behind: Vec<f64> = shares.iter().copied().filter(|&s| s > 0.0).collect();
        let melodies = 100.0 * f64::from(u32::try_from(behind.len()).expect("petit"))
            / f64::from(u32::try_from(mine.len()).expect("petit"));
        assert!(
            (melodies - want_melodies).abs() < 10.0,
            "{id:?} : {melodies:.0} % de mélodies en arrière"
        );
        let notes = behind.iter().sum::<f64>() / f64::from(u32::try_from(behind.len().max(1)).expect("petit"));
        assert!(
            (notes - want_notes).abs() < 10.0,
            "{id:?} : {notes:.0} % de notes en retard"
        );
        for c in &mine {
            // Un retard reste sous la moitié d'une double croche : jamais une note en avance sur la suivante.
            assert!(
                c.lead.notes().iter().all(|n| late(n.start) <= most),
                "{id:?} {} : retard trop grand",
                c.seed
            );
        }
    }
}

#[test]
fn a_replayed_phrase_keeps_its_velocities() {
    let (mut same, mut replays) = (0u32, 0u32);
    for c in phrased(50, 200)
        .iter()
        .filter(|c| c.style.name == StyleId::Trap.style().name)
    {
        let grid = tresi_melody::lead::grid::Grid::of(c.groove, &c.style.melody);
        let span = grid.phrase_cells * grid.cell * SIXTEENTH;
        let phrase = |k: u32| -> Vec<(u32, u8, u8)> {
            let inside = c.lead.notes().iter().filter(|n| n.start / span == k);
            inside
                .map(|n| (n.start - k * span, n.pitch.value(), n.velocity))
                .collect()
        };
        let all: Vec<_> = (0..4).map(phrase).collect();
        for (k, p) in all.iter().enumerate().skip(1) {
            let notes = |q: &Vec<(u32, u8, u8)>| q.iter().map(|n| (n.0, n.1)).collect::<Vec<_>>();
            if let Some(before) = all[..k].iter().find(|q| common::replays(&notes(q), &notes(p))) {
                replays += 1;
                // une reprise change une note par mesure (`common::replays`) : les autres gardent leur force
                let mut kept = before.iter().zip(p).filter(|(a, b)| a.1 == b.1);
                same += u32::from(kept.all(|(a, b)| a.2 == b.2));
            }
        }
    }
    assert!(
        replays > 50 && same == replays,
        "{same} reprises sur {replays} gardent leurs forces"
    );
}
