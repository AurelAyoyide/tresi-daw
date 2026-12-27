//! Les écoles : le système turc en 53 commas, la théorie arabe en quarts de ton, les 22 shrutis, les règles des
//! ragas.

use tresi_theory::maqam::MAQAMAT;
use tresi_theory::raga::RAGAS;
use tresi_theory::school::arabic::{
    EGYPTIAN_E, HISTORICAL_THIRDS, RAST_THIRD_ORDER, Region, egyptian_e_rank, quarters, rast_third_higher,
};
use tresi_theory::school::raga_rules::{Ornament, all, ornaments_on, respects_varjit, rests_well, rules, shows_pakad};
use tresi_theory::school::shruti::{KONAR_NAMES, PER_SWARA, SWARA_SHRUTI, cents, name, octave, ratios};
use tresi_theory::school::turkish::{
    FIFTH, FOURTH, MAKAMS, OCTAVE, TETRACHORDS, comma_cents, degrees, degrees_cents, find, is_built_from_cesni,
    pentachord, tetrachord,
};
use tresi_theory::tuning;

#[test]
fn the_turkish_comma_and_cesni() {
    assert!((comma_cents() - 22.6415).abs() < 1e-3);
    for (name, steps) in TETRACHORDS {
        assert_eq!(steps.iter().sum::<u8>(), FOURTH, "{name}");
        assert_eq!(pentachord(name).map(|p| p.iter().sum::<u8>()), Some(FIFTH));
    }
    assert_eq!(tetrachord("hicaz"), Some(&[5, 12, 5][..]));
    assert_eq!(pentachord("Rast"), Some([9, 8, 5, 9]));
}

#[test]
fn turkish_makams_sum_to_the_octave_and_match_their_pages() {
    for m in MAKAMS {
        assert_eq!(m.ascending.iter().sum::<u8>(), OCTAVE, "{}", m.name);
        assert!(is_built_from_cesni(&m.ascending), "{}", m.name);
        if let Some(down) = m.descending {
            assert_eq!(down.iter().sum::<u8>(), OCTAVE, "{}", m.name);
            assert!(is_built_from_cesni(&down), "{}", m.name);
        }
    }
    // Rast (Turkish makam) : 203,77 ; 384,91 ; 498,11 ; 701,89 ; 905,66 ; 1086,79 cents.
    let rast = find("rast").map(|m| degrees_cents(&m.ascending));
    let want = [0.0, 203.77, 384.91, 498.11, 701.89, 905.66, 1086.79, 1200.0];
    let got = rast.unwrap_or_default();
    assert!(got.iter().zip(want).all(|(g, w)| (g - w).abs() < 0.02), "{got:?}");
    // Uşşak (Turkish makam) : segâh à 181,13 cents, acem à 792,45.
    let ussak = find("Uşşak").map(|m| degrees(&m.ascending));
    assert_eq!(ussak.map(|d| (d[1], d[5])), Some((8, 35)));
    // Le Hicaz et l'Uzzal ont les mêmes pas.
    assert_eq!(find("hicaz").map(|m| m.ascending), find("uzzal").map(|m| m.ascending));
}

#[test]
fn the_rast_third_by_school() {
    // L'arabe à 24 quarts de ton met la tierce à 7 quarts (350 cents), l'AEU à 17 commas (384,9 cents).
    let arabic = MAQAMAT.iter().find(|m| m.name == "Rast").and_then(quarters);
    assert_eq!(arabic.map(|q| q[2]), Some(7));
    let turkish = find("rast").map(|m| degrees(&m.ascending)[2]);
    assert_eq!(turkish, Some(17));
    assert!(rast_third_higher(Region::Turkey, Region::Egypt));
    assert!(rast_third_higher(Region::Syria, Region::Egypt));
    assert!(!rast_third_higher(Region::Egypt, Region::Syria));
    assert_eq!(RAST_THIRD_ORDER.len(), 3);
}

#[test]
fn quarter_tones_and_historical_thirds() {
    for m in MAQAMAT {
        let q = quarters(&m);
        assert!(q.as_ref().is_some_and(|q| q.iter().all(|&x| x < 24)), "{}", m.name);
    }
    let thirds: Vec<f64> = HISTORICAL_THIRDS
        .iter()
        .map(|(_, (n, d), _)| tuning::cents(*n, *d))
        .collect();
    assert!((thirds[0] - 354.5).abs() < 0.1 && (thirds[1] - 342.5).abs() < 0.1);
}

#[test]
fn the_egyptian_e_order() {
    assert_eq!(EGYPTIAN_E.len(), 12);
    let rank = |m, t| egyptian_e_rank(m, t).unwrap_or(usize::MAX);
    assert!(rank("Bayati", "ré") < rank("Rast", "do"));
    assert!(rank("Rast", "do") < rank("Sikah", "mi demi-bémol"));
    assert!(rank("Saba", "ré") < rank("Bayati", "ré"));
    assert!(rank("Hijaz", "ré") < rank("Hijaz", "do"));
}

#[test]
fn the_twenty_two_shrutis() {
    assert_eq!(PER_SWARA.iter().sum::<u8>(), 22);
    let mut total = 0;
    for (i, n) in PER_SWARA.iter().enumerate() {
        total += n;
        assert_eq!(SWARA_SHRUTI[i], total);
    }
    assert_eq!(octave(), (2, 1));
    let r = ratios();
    for want in [(9, 8), (5, 4), (4, 3), (3, 2), (5, 3), (15, 8), (81, 64), (27, 20)] {
        assert!(r.contains(&want), "{want:?}");
    }
    for (shruti, ratio) in KONAR_NAMES {
        assert!(r.contains(&ratio), "{shruti}");
    }
    let c = cents();
    assert!(c.windows(2).all(|w| w[0] < w[1] && w[1] - w[0] < 91.0));
    assert_eq!(name((3, 2)), Some("Alapini"));
    assert_eq!(name((81, 64)), None);
}

#[test]
fn every_raga_has_its_rules_and_they_agree_with_its_scale() {
    for raga in RAGAS {
        let r = rules(raga.name);
        assert!(r.is_some(), "{}", raga.name);
        let r = r.unwrap_or_else(|| unreachable!());
        assert!(!r.source.is_empty() && !r.aroha.is_empty() && !r.avaroha.is_empty());
        let scale: Vec<i32> = raga.aroha.iter().map(|&n| i32::from(n)).collect();
        assert!(respects_varjit(r, &scale), "{}", raga.name);
        // Les descentes peuvent remonter d'un pas (Bageshri : m P D) : seules les montées sont jugées.
        for line in r.aroha {
            let notes: Vec<i32> = line.notes.iter().map(|&n| i32::from(n)).collect();
            assert!(respects_varjit(r, &notes), "{} {:?}", raga.name, line.notes);
        }
    }
    assert_eq!(all().count(), RAGAS.len());
}

#[test]
fn raga_rules_judge_a_line() {
    let malkauns = rules("malkauns").unwrap_or_else(|| unreachable!());
    assert!(!respects_varjit(malkauns, &[0, 2, 3]));
    assert!(respects_varjit(malkauns, &[0, 3, 5]));
    assert!(shows_pakad(malkauns, &[12, 15, 17, 20, 17, 15, 17, 15, 12]));
    assert_eq!(ornaments_on(malkauns, 3), vec![Ornament::Andolan]);
    let bhim = rules("Bhimpalasi").unwrap_or_else(|| unreachable!());
    assert!(!rests_well(bhim, &[0, 3, 2]));
    assert!(rests_well(bhim, &[5, 3, 2, 0]));
    assert!(!respects_varjit(bhim, &[0, 2]) && respects_varjit(bhim, &[3, 2]));
    let marwa = rules("marwa").unwrap_or_else(|| unreachable!());
    assert!(!respects_varjit(marwa, &[6, 7]) && !respects_varjit(marwa, &[9, 7]));
    assert_eq!(marwa.pakad.len(), 2);
}
