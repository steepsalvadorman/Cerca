//! What a person can do with their own account beyond signing in
//! (docs/qa/vacios-mvp.md, MVP-06): recover the password, verify the
//! email, and delete the account. The last is a store requirement: Google
//! Play and the App Store both reject an app whose accounts cannot be
//! deleted from inside it.

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod interfaces;
