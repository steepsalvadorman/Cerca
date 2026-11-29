//! Reports between the people of a job, and suspending accounts
//! (docs/qa/vacios-mvp.md, MVP-13).

pub mod reports;
pub mod suspension;

pub use reports::{report_routes, PostgresReportRepository, ReportError, ReportRepository};
