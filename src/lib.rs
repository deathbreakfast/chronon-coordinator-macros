//! Chronon×coordinator proc-macro crate (product hosts).
//!
//! Provides [`script`] for auto-registering scheduled Rust functions with upstream
//! `chronon-executor` inventory, product typed scheduling via `chronon-coordinator`,
//! and optional `default_job(...)` bootstrap.
//!
//! # Getting started
//!
//! ```ignore
//! use chronon_core::ScriptContext;
//! use chronon_valence_identity::valence_from_context;
//!
//! #[chronon_coordinator_macros::script(name = "daily_cleanup")]
//! pub async fn daily_cleanup(ctx: Box<dyn ScriptContext>) -> anyhow::Result<()> {
//!     let valence = valence_from_context(&*ctx)?;
//!     let _ = valence;
//!     Ok(())
//! }
//! ```
//!
//! # Feature flags
//!
//! | Feature | Default | Purpose |
//! |---------|---------|---------|
//! | `default-job` | yes | `default_job(...)` on [`script`] emits `DefaultJobDescriptor` inventory for boot bootstrap |

use proc_macro::TokenStream;

mod script;

#[cfg(feature = "default-job")]
mod script_default_job;

/// Marks an async function as a Chronon script.
///
/// # Requirements
///
/// - Function must be `async`
/// - First parameter must be `Box<dyn ScriptContext>`
/// - Return type must be `Result<()>` (for example `anyhow::Result<()>`)
/// - `name` attribute is required and must be unique
/// - optional `default_job(job = "...", cron = "..." | run_once | manual)`
/// - Parameters after `ScriptContext` must be simple identifiers
///
/// # Binding run values
///
/// `#[bind("name")]` on a parameter fills it from the run's values
/// (`chronon_core::ScriptContext::run`), decoded to the parameter's type, unless the job's
/// params have a key with the parameter's name, which wins. Names are listed in
/// `chronon_core::template::RUN_VALUE_NAMES`; a name the run has no value for fails the run with
/// `ChrononError::Template`. In the generated params struct a bound field is an `Option`, and
/// the script's signature metadata records it as `{"type": "u32", "bind": "run.attempt"}`.
///
/// ```ignore
/// #[chronon_coordinator_macros::script(name = "export_page")]
/// pub async fn export_page(
///     ctx: Box<dyn ScriptContext>,
///     #[bind("run.attempt")] attempt: u32,
///     page_size: u32,
/// ) -> anyhow::Result<()> {
///     let _ = (ctx, attempt, page_size);
///     Ok(())
/// }
/// ```
#[proc_macro_attribute]
pub fn script(attr: TokenStream, item: TokenStream) -> TokenStream {
    script::script_impl(attr, item)
}
