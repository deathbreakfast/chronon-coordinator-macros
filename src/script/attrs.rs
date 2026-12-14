//! Parsing of the `#[chronon_coordinator_macros::script(...)]` attribute arguments.

use syn::{parenthesized, parse::Parse, parse::ParseStream, LitStr, Token};

#[cfg(feature = "default-job")]
use crate::script_default_job::DefaultJobSpec;

/// `#[chronon_coordinator_macros::script]` attributes: `name` plus optional `default_job(...)`.
pub(super) struct ScriptAttrs {
    pub(super) name: String,
    #[cfg(feature = "default-job")]
    pub(super) default_job: Option<DefaultJobSpec>,
}

impl Parse for ScriptAttrs {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut name: Option<String> = None;
        #[cfg(feature = "default-job")]
        let mut default_job: Option<DefaultJobSpec> = None;
        while !input.is_empty() {
            let key: syn::Ident = input.parse()?;
            if key == "name" {
                input.parse::<Token![=]>()?;
                let lit: LitStr = input.parse()?;
                if name.is_some() {
                    return Err(syn::Error::new(
                        key.span(),
                        "duplicate `name` in #[chronon_coordinator_macros::script]",
                    ));
                }
                name = Some(lit.value());
            } else if key == "default_job" {
                #[cfg(feature = "default-job")]
                {
                    let content;
                    parenthesized!(content in input);
                    if default_job.is_some() {
                        return Err(syn::Error::new(
                            key.span(),
                            "duplicate `default_job(...)` in #[chronon_coordinator_macros::script]",
                        ));
                    }
                    default_job = Some(content.parse()?);
                }
                #[cfg(not(feature = "default-job"))]
                {
                    return Err(syn::Error::new(
                        key.span(),
                        "`default_job(...)` requires the `default-job` feature on chronon-coordinator-macros",
                    ));
                }
            } else {
                return Err(syn::Error::new(
                    key.span(),
                    "expected `name` or `default_job` in #[chronon_coordinator_macros::script]",
                ));
            }
            if input.is_empty() {
                break;
            }
            input.parse::<Token![,]>()?;
        }
        let name = name.ok_or_else(|| {
            syn::Error::new(
                proc_macro2::Span::call_site(),
                "missing `name = \"...\"` for #[chronon_coordinator_macros::script]",
            )
        })?;
        Ok(Self {
            name,
            #[cfg(feature = "default-job")]
            default_job,
        })
    }
}

/// One script parameter after the context, with its `#[bind("...")]` removed.
pub(super) struct ScriptParam {
    /// The parameter as written, minus any `#[bind]` attribute.
    pub(super) pat_type: syn::PatType,
    /// Run value name from `#[bind("...")]`, if any.
    pub(super) bind: Option<String>,
}

/// Split `#[bind("name")]` off a script parameter.
///
/// `#[bind("run.attempt")] attempt: u32` fills `attempt` from the run's values unless the
/// job's params have an `attempt` key.
pub(super) fn take_bind(pat_type: &syn::PatType) -> syn::Result<ScriptParam> {
    let mut stripped = pat_type.clone();
    let mut bind: Option<String> = None;
    let mut kept = Vec::with_capacity(stripped.attrs.len());
    for attr in stripped.attrs.drain(..) {
        if !attr.path().is_ident("bind") {
            kept.push(attr);
            continue;
        }
        let lit: LitStr = attr
            .parse_args()
            .map_err(|_| syn::Error::new_spanned(&attr, "expected #[bind(\"run.value.name\")]"))?;
        let name = lit.value();
        if name.is_empty() {
            return Err(syn::Error::new_spanned(
                &lit,
                "#[bind] needs a run value name such as \"run.attempt\"",
            ));
        }
        if bind.is_some() {
            return Err(syn::Error::new_spanned(
                &attr,
                "duplicate #[bind] on one parameter",
            ));
        }
        bind = Some(name);
    }
    stripped.attrs = kept;
    Ok(ScriptParam {
        pat_type: stripped,
        bind,
    })
}

/// `sig` with every `#[bind]` attribute removed from its parameters.
pub(super) fn strip_binds(sig: &syn::Signature, params: &[ScriptParam]) -> syn::Signature {
    let mut sig = sig.clone();
    for (arg, param) in sig.inputs.iter_mut().skip(1).zip(params) {
        *arg = syn::FnArg::Typed(param.pat_type.clone());
    }
    sig
}
