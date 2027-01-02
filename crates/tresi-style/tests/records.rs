//! Chaque fiche est cohérente : un style mal écrit échoue ici, pas à l'écoute.

use tresi_session::groove::{Feel, Swing, Tempo};
use tresi_session::layer::Role;
use tresi_style::StyleId;
use tresi_style::record::{Maturity, Style};
use tresi_theory::chord::on_degree;
use tresi_theory::pc_set::PitchClassSet;
use tresi_theory::pitch::PitchClass;

fn styles() -> impl Iterator<Item = &'static Style> {
    StyleId::ALL.iter().map(|id| id.style())
}

#[test]
fn names_are_unique_and_found_back() {
    for id in StyleId::ALL {
        assert_eq!(StyleId::from_name(id.style().name), Some(id));
    }
    assert_eq!(StyleId::from_name("polka"), None);
}

#[test]
fn grooves_fit_the_session_model() {
    for s in styles() {
        let g = s.groove;
        assert!(
            g.tempo().min <= g.tempo().default && g.tempo().default <= g.tempo().max,
            "{}",
            s.name
        );
        assert!(
            Tempo::new(g.tempo().min).is_ok() && Tempo::new(g.tempo().max).is_ok(),
            "{}",
            s.name
        );
        assert!(
            Swing::new(g.swing.min).is_ok() && Swing::new(g.swing.max).is_ok() && g.swing.min <= g.swing.max,
            "{}",
            s.name
        );
        let half_time = g.feel() == Feel::HalfTime;
        assert_eq!(s.melody.half_time_from_bpm.is_some(), half_time, "{}", s.name);
        if let Some(bpm) = s.melody.half_time_from_bpm {
            assert!(
                bpm <= g.tempo().min,
                "{} : toute sa plage se compose à mi-vitesse",
                s.name
            );
        }
    }
}

#[test]
fn scales_and_progressions_are_drawable() {
    for s in styles() {
        assert!(
            !s.scales.is_empty() && s.scales.iter().all(|&(_, w)| w > 0),
            "{}",
            s.name
        );
        assert!(s.progressions.len() >= 3, "{} : au moins trois suites", s.name);
        for (i, p) in s.progressions.iter().enumerate() {
            assert!(
                p.weight > 0 && (2..=8).contains(&p.chords.len()),
                "{} {}",
                s.name,
                p.name
            );
            assert!(
                s.progressions[..i].iter().all(|q| q.name != p.name),
                "{} {}",
                s.name,
                p.name
            );
        }
    }
}

/// Les classes d'un accord de suite, sur la tonique do.
fn chord_classes(scale: tresi_theory::scale::ScaleId, degree: u8, alter: i8, intervals: &[u8]) -> PitchClassSet {
    let root = on_degree(scale.scale(), PitchClass::C, usize::from(degree), 1)
        .root
        .transpose(i32::from(alter));
    PitchClassSet::from_intervals(intervals).transpose(i32::from(root.value()))
}

#[test]
fn only_borrowed_chords_leave_their_scale() {
    for s in styles() {
        for p in s.progressions {
            let scale = p.scale.scale().classes(PitchClass::C);
            for step in p.chords {
                let classes = chord_classes(p.scale, step.degree, step.alter, step.kind.intervals());
                let inside = classes.iter().all(|c| scale.contains(c));
                assert_eq!(
                    !inside, step.borrowed,
                    "{} {} : degré {} {:?}",
                    s.name, p.name, step.degree, step.kind
                );
            }
        }
    }
}

#[test]
fn voicings_are_playable() {
    for s in styles() {
        let v = s.voicing;
        assert!(
            1 <= v.voices.min && v.voices.min <= v.voices.max && v.voices.max <= 8,
            "{}",
            s.name
        );
        for chance in [v.extension_chance, v.omit_chance, v.dyad_chance] {
            assert!((0.0..=1.0).contains(&chance), "{}", s.name);
        }
        let (low, high) = (
            i32::from(v.center) - i32::from(v.max_spread) / 2,
            i32::from(v.center) + i32::from(v.max_spread) / 2,
        );
        assert!(low >= 24 && high <= 96, "{} : accords dans un registre jouable", s.name);
    }
}

#[test]
fn roles_are_complete_and_well_placed() {
    for s in styles() {
        let roles: Vec<Role> = s.roles.iter().map(|r| r.role).collect();
        assert_eq!(
            roles.first(),
            Some(&Role::Lead),
            "{} : la mélodie principale d'abord",
            s.name
        );
        assert!(
            !roles.contains(&Role::Drums),
            "{} : la batterie vient de la rythmique",
            s.name
        );
        for (i, r) in s.roles.iter().enumerate() {
            assert!(!roles[..i].contains(&r.role), "{} : {:?} deux fois", s.name, r.role);
            assert!(r.presence > 0.0 && r.presence <= 1.0, "{} {:?}", s.name, r.role);
            assert!(
                r.register.min < r.register.max && r.register.max <= 127,
                "{} {:?}",
                s.name,
                r.role
            );
            assert!(
                0.0 < r.attacks_per_bar.min && r.attacks_per_bar.min <= r.attacks_per_bar.max,
                "{} {:?}",
                s.name,
                r.role
            );
        }
    }
}

#[test]
fn bass_chords_and_lead_go_from_low_to_high() {
    for s in styles() {
        let reg = |role: Role| s.roles.iter().find(|r| r.role == role).map(|r| r.register);
        let (lead, bass, chords) = (reg(Role::Lead), reg(Role::Bass), reg(Role::Chords));
        let (Some(lead), Some(bass), Some(chords)) = (lead, bass, chords) else {
            panic!("{} : rôle manquant", s.name)
        };
        assert!(
            bass.max < lead.min && chords.min > bass.min && lead.min > chords.min,
            "{} : grave, médium, aigu",
            s.name
        );
    }
}

#[test]
fn every_melody_is_unfinished_until_heard_and_has_its_document() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for s in styles() {
        assert_eq!(
            s.maturity,
            Maturity::Unfinished,
            "{} : une mélodie n'est finie qu'après l'écoute",
            s.name
        );
        assert!(root.join(s.doc).is_file(), "{} : {} manque", s.name, s.doc);
    }
}

#[test]
fn the_play_of_each_instrument_stays_musical() {
    for style in styles() {
        for (role, e) in [("mélodie", style.play.lead), ("basse", style.play.bass)] {
            let name = (style.name, role);
            assert!(
                e.glide.is_none_or(|g| (1..=480).contains(&g.ticks)),
                "{name:?} : glissé"
            );
            assert!(
                e.scoop
                    .is_none_or(|s| s.cents <= 200 && s.ticks > 0 && s.ticks < s.min_ticks),
                "{name:?} : scoop"
            );
            let vibrato = |v: tresi_style::play::Vibrato| {
                v.cents <= 50 && (3.0..=8.0).contains(&v.rate_hz) && (0.0..1.0).contains(&v.delay)
            };
            assert!(e.vibrato.is_none_or(vibrato), "{name:?} : vibrato");
        }
    }
}
