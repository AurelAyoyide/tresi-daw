//! Le modèle commun de Tresi : ce que le DAW ouvre quand on appuie sur play.
//!
//! Une session réunit la demande de l'utilisateur, un groove que la batterie et la mélodie lisent toutes les deux,
//! une piste d'harmonie et des couches qui ont chacune un rôle (voir `docs/MELODIE-DECISION.md`). Ce crate ne
//! compose rien : il décrit, et refuse ce qui est incohérent.
//!
//! - [`drums`] : où tombent les kicks et les snares, que la mélodie entend ;
//! - [`groove`] : tempo, mesure, ressenti, swing, longueur de la boucle, appuis de chaque pas ;
//! - [`harmony`] : la tonalité, la gamme et les accords placés dans le temps ;
//! - [`layer`] : les rôles et les notes d'une couche ;
//! - [`request`] : ce que l'utilisateur a demandé ;
//! - [`session`] : la session entière ;
//! - [`error`] : les refus.

pub mod drums;
pub mod error;
pub mod groove;
pub mod harmony;
pub mod layer;
pub mod request;
pub mod session;
