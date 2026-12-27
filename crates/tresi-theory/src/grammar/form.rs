//! La forme d'un morceau entier : ses sections, leur longueur, leur énergie, et le plan de ses tonalités.
//!
//! Les formes d'usage, de la chanson d'aujourd'hui à la sonate de Mozart :
//! - rap : intro, refrain, couplet de 16 mesures, refrain, couplet, refrain, outro ;
//! - pop : couplet, pré-refrain, refrain, deux fois, puis un pont et le dernier refrain ;
//! - AABA : la chanson de 32 mesures du jazz et de Broadway ;
//! - binaire (A A B B, les danses de Bach), ternaire (A B A, le menuet et son trio), rondo (A B A C A) ;
//! - sonate : exposition (premier thème, transition, second thème dans une autre tonalité), développement,
//!   réexposition (les deux thèmes dans la tonalité d'origine), coda ;
//! - blues de 12 mesures.

use super::chord;
use super::key::Key;
use super::modulation::relative;
use crate::chord::{Chord, ChordKind};
use crate::pitch::PitchClass;

/// Une section de morceau.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[expect(missing_docs, reason = "chaque variante porte le nom de sa section")]
pub enum Section {
    Intro,
    Verse,
    PreChorus,
    Chorus,
    Bridge,
    Outro,
    A,
    B,
    C,
    FirstTheme,
    Transition,
    SecondTheme,
    Development,
    Coda,
    Blues,
}

/// Une forme de morceau.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[expect(missing_docs, reason = "chaque variante porte le nom de sa forme")]
pub enum Form {
    Rap,
    Pop,
    Aaba,
    Binary,
    Ternary,
    Rondo,
    Sonata,
    TwelveBarBlues,
}

use Section::{
    A, B, Blues, Bridge, C, Chorus, Coda, Development, FirstTheme, Intro, Outro, PreChorus, SecondTheme, Transition,
    Verse,
};

/// Les sections de `form` dans l'ordre, chacune avec son nombre de mesures.
#[must_use]
pub fn sections(form: Form) -> &'static [(Section, u8)] {
    match form {
        Form::Rap => &[
            (Intro, 4),
            (Chorus, 8),
            (Verse, 16),
            (Chorus, 8),
            (Verse, 16),
            (Chorus, 8),
            (Outro, 4),
        ],
        Form::Pop => &[
            (Intro, 4),
            (Verse, 8),
            (PreChorus, 4),
            (Chorus, 8),
            (Verse, 8),
            (PreChorus, 4),
            (Chorus, 8),
            (Bridge, 8),
            (Chorus, 8),
            (Outro, 4),
        ],
        Form::Aaba => &[(A, 8), (A, 8), (B, 8), (A, 8)],
        Form::Binary => &[(A, 8), (A, 8), (B, 8), (B, 8)],
        Form::Ternary => &[(A, 8), (B, 8), (A, 8)],
        Form::Rondo => &[(A, 8), (B, 8), (A, 8), (C, 8), (A, 8)],
        Form::Sonata => &[
            (FirstTheme, 16),
            (Transition, 8),
            (SecondTheme, 16),
            (Development, 32),
            (FirstTheme, 16),
            (SecondTheme, 16),
            (Coda, 8),
        ],
        Form::TwelveBarBlues => &[(Blues, 12)],
    }
}

/// L'énergie d'usage d'une section, de 0 à 10 : le refrain et le développement portent le morceau, l'intro et
/// l'outro l'ouvrent et le ferment.
#[must_use]
pub const fn energy(section: Section) -> u8 {
    match section {
        Intro | Outro | Coda => 3,
        Verse | A | FirstTheme => 5,
        PreChorus | Transition | B | C | Blues => 6,
        SecondTheme => 7,
        Bridge => 8,
        Chorus | Development => 9,
    }
}

/// La tonalité de chaque section de `form` dans `home`. La sonate pose son second thème à la dominante (ou à la
/// relative majeure en mineur) et son développement à la relative ; la réexposition revient à `home`. Le pont d'une
/// chanson pop et le B d'une forme ternaire passent à la sous-dominante. Le reste reste à `home`.
#[must_use]
pub fn key_plan(form: Form, home: Key) -> Vec<Key> {
    let elsewhere = if home.minor {
        relative(home)
    } else {
        Key {
            tonic: home.tonic.transpose(7),
            ..home
        }
    };
    let mut second_theme_seen = false;
    sections(form)
        .iter()
        .map(|&(section, _)| match (form, section) {
            (Form::Sonata, SecondTheme) if !second_theme_seen => {
                second_theme_seen = true;
                elsewhere
            }
            (Form::Sonata, Development) => relative(home),
            (Form::Pop, Bridge) | (Form::Ternary, B) => Key {
                tonic: home.tonic.transpose(5),
                ..home
            },
            _ => home,
        })
        .collect()
}

/// Le blues de 12 mesures sur `tonic` : I7 I7 I7 I7, IV7 IV7 I7 I7, V7 IV7 I7 V7 (la dernière relance le tour).
#[must_use]
pub fn twelve_bar_blues(tonic: PitchClass) -> Vec<Chord> {
    [0, 0, 0, 0, 5, 5, 0, 0, 7, 5, 0, 7]
        .iter()
        .map(|&d| chord(tonic.transpose(d), ChordKind::Dominant7))
        .collect()
}
