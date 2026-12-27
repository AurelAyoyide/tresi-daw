//! Les écoles : là où une tradition orale n'a pas une seule valeur juste, chaque école devient une donnée nommée et
//! sourcée, qu'une fiche de style choisira.
//!
//! - [`turkish`] : le système turc d'Arel-Ezgi-Uzdilek, l'octave en 53 commas, les tétracordes et pentacordes, des
//!   makams construits pas à pas ;
//! - [`arabic`] : la théorie arabe en 24 quarts de ton (proposée au Congrès du Caire, 1932), les tierces neutres
//!   historiques et les écarts régionaux décrits par les sources ;
//! - [`shruti`] : les 22 shrutis (leur répartition chez Bharata, leurs rapports dans la lecture moderne) ;
//! - [`raga_rules`] : pour chaque raga de [`crate::raga::RAGAS`], les notes interdites, les notes faibles, la phrase
//!   signature (*pakad*), les ornements obligés et les variantes de montée et de descente, avec leur auteur.
//!
//! Règle de ce module : chaque valeur porte sa source (dans le code ou dans `docs/THEORIE-AUDIT.md`). Ce qu'aucune
//! source lue ne fixe n'est pas deviné : le champ reste vide (`None`, liste vide) et le commentaire le dit. Les
//! valeurs « d'usage » de [`crate::maqam`] et [`crate::raga`] ne changent pas.

pub mod arabic;
mod raga_north;
mod raga_north2;
pub mod raga_rules;
pub mod shruti;
pub mod turkish;
