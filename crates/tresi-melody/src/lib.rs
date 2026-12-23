//! Les compositeurs de rôle : chacun lit la session (groove, harmonie, fiche du style) et rend une couche.
//!
//! - [`bass`] : la basse partagée, dont la batterie décide quand elle frappe et l'harmonie quelle note elle joue.
//! - [`lead`] : la mélodie principale, écrite en phrases (accroche, réponse, retour, conclusion).

pub mod bass;
pub mod lead;
