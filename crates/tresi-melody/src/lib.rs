//! Les compositeurs de rôle : chacun lit la session (groove, harmonie, fiche du style) et rend une couche.
//!
//! - [`bass`] : la basse partagée, dont la batterie décide quand elle frappe et l'harmonie quelle note elle joue.
//! - [`lead`] : la mélodie principale, écrite en phrases (accroche, réponse, retour, conclusion).
//! - [`duo`] : la mélodie et la batterie, dans un sens ou dans l'autre (la batterie d'abord, ou la mélodie d'abord).
//! - [`chords`] : les accords du style (voix, extensions, tenus ou rejoués).
//! - [`counter`], [`pad`], [`arp`], [`double`] : la contre-mélodie dans les silences de la mélodie, la nappe, l'arpège
//!   et la doublure à l'octave.
//! - [`ensemble`] : quelles couches jouent, selon la fiche et l'Énergie.
//! - [`play`] : le jeu de l'instrument (glissé, scoop, vibrato), en courbes de hauteur posées sur les notes.

pub mod arp;
pub mod bass;
pub mod chords;
pub mod counter;
pub mod double;
pub mod duo;
pub mod ensemble;
pub mod lead;
pub mod pad;
pub mod play;
pub mod support;
