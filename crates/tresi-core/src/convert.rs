//! Toutes les conversions entre types de nombres du moteur sont ici, et seulement ici.
//!
//! Le moteur calcule en `f64` puis compte, indexe ou écrit des octets. Chaque fonction dit ce qu'elle attend et le
//! vérifie en mode débogage : une valeur qui ne tient pas est un bogue du moteur, pas une entrée de l'utilisateur.
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss,
    reason = "le seul module où les conversions sont permises : chacune est vérifiée ci-dessous"
)]

/// Le plus grand entier que le moteur manipule (ticks, comptes, graines exceptées) : bien en dessous de 2^31.
const LIMIT: f64 = 1_000_000_000.0;

fn is_whole(x: f64) -> bool {
    x.fract() == 0.0 && x.abs() < LIMIT
}

/// Un compte ou un indice déjà arrondi (`0.0`, `3.0`…) devenu `usize`.
#[must_use]
pub fn count(x: f64) -> usize {
    debug_assert!(is_whole(x) && x >= 0.0, "compte invalide : {x}");
    x as usize
}

/// Un entier déjà arrondi (vélocité, pas, hauteur) devenu `i32`.
#[must_use]
pub fn int(x: f64) -> i32 {
    debug_assert!(is_whole(x), "entier invalide : {x}");
    x as i32
}

/// Un octet déjà arrondi et borné (vélocité 1 à 127…) devenu `u8`.
#[must_use]
pub fn byte(x: f64) -> u8 {
    debug_assert!(is_whole(x) && (0.0..=255.0).contains(&x), "octet invalide : {x}");
    x as u8
}

/// Un indice entier positif ou nul (cellule, mesure, tirage dans une table) devenu `usize`.
#[must_use]
pub fn position(i: i32) -> usize {
    debug_assert!(i >= 0, "indice négatif : {i}");
    i as usize
}

/// Un tick déjà arrondi, positif ou nul, devenu `u32`.
#[must_use]
pub fn tick(x: f64) -> u32 {
    debug_assert!(is_whole(x) && x >= 0.0, "tick invalide : {x}");
    x as u32
}

/// Un indice ou une longueur de liste du moteur (quelques centaines au plus) devenu `i32`.
#[must_use]
pub fn small(n: usize) -> i32 {
    narrow(n)
}

/// Un entier converti vers un type plus étroit, quand le moteur garantit qu'il y tient (canal, tonalité, octet de
/// données déjà masqué, longueur de bloc MIDI…).
///
/// # Panics
///
/// Si la valeur ne tient pas : c'est un bogue du moteur, mieux vaut s'arrêter que d'écrire un fichier faux.
#[must_use]
pub fn narrow<T: TryFrom<U>, U: Copy + std::fmt::Debug>(x: U) -> T {
    T::try_from(x).unwrap_or_else(|_| panic!("valeur hors limites : {x:?}"))
}

#[cfg(test)]
mod tests {
    use super::{count, int, narrow, small, tick};

    #[test]
    fn whole_values_convert_exactly() {
        assert_eq!(count(3.0), 3);
        assert_eq!(int(-12.0), -12);
        assert_eq!(tick(15_360.0), 15_360);
        assert_eq!(small(128), 128);
        assert_eq!(narrow::<u8, i32>(-3 & 0x7f), 125);
        assert_eq!(narrow::<u16, u32>(480), 480);
    }

    #[test]
    #[should_panic(expected = "compte invalide")]
    #[cfg(debug_assertions)]
    fn fractions_are_bugs() {
        let _ = count(2.5);
    }

    #[test]
    #[should_panic(expected = "valeur hors limites")]
    fn narrowing_never_wraps() {
        let _: u8 = narrow(300_u32);
    }
}
