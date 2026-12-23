//! Liaison navigateur du moteur Tresi. Chaque fonction lit ses arguments, appelle le moteur et rend le résultat :
//! la logique est dans [`api`] (testable sans navigateur), la liaison dans [`bindings`].

pub mod api;
mod bindings;
