//! Legal pages and the Libro de Reclamaciones (docs/qa/vacios-mvp.md,
//! MVP-06).
//!
//! The pages are served by the API itself, so the app and the store
//! listing have stable URLs without a separate website: Google Play asks
//! for a privacy policy URL and a page explaining how to delete an
//! account, and the consumer-protection code asks for a virtual Libro de
//! Reclamaciones reachable by anyone, customer or not.
//!
//! THE TEXTS ARE DRAFTS. They carry placeholders for the company's legal
//! details and must be reviewed by a lawyer before launch.

pub mod complaints;
pub mod pages;
