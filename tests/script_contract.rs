//! Integration contract: expanded `#[script]` surface hosts actually call.

#![allow(
    missing_docs,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::unused_async
)]

use chronon_core::ScriptContext;

#[chronon_coordinator_macros::script(name = "contract_tick")]
pub async fn contract_tick(ctx: Box<dyn ScriptContext>) -> anyhow::Result<()> {
    let _ = ctx;
    Ok(())
}

#[chronon_coordinator_macros::script(
    name = "contract_sweep",
    default_job(job = "contract-sweep-job", cron = "*/15 * * * * *")
)]
pub async fn contract_sweep(ctx: Box<dyn ScriptContext>) -> anyhow::Result<()> {
    let _ = ctx;
    Ok(())
}

#[test]
fn script_macro_handle_and_name_happy() {
    assert_eq!(ContractTickScript::NAME, "contract_tick");
    let handle = ContractTickScript::handle();
    assert_eq!(handle.name(), "contract_tick");
}

#[test]
fn script_macro_default_job_expands_happy() {
    assert_eq!(ContractSweepScript::NAME, "contract_sweep");
    let handle = ContractSweepScript::handle();
    assert_eq!(handle.name(), "contract_sweep");
}

mod bind {
    use std::sync::atomic::{AtomicU32, Ordering};

    use chronon_core::{ChrononError, RunValues, ScriptContext, TemplateErrorReason};
    use chronon_executor::ScriptDescriptor;
    use serde_json::{json, Value};

    static SEEN_ATTEMPT: AtomicU32 = AtomicU32::new(0);

    #[chronon_coordinator_macros::script(name = "contract_bind")]
    pub async fn contract_bind(
        ctx: Box<dyn ScriptContext>,
        #[bind("run.attempt")] attempt: u32,
        limit: u32,
    ) -> anyhow::Result<()> {
        let _ = (ctx, limit);
        SEEN_ATTEMPT.store(attempt, Ordering::SeqCst);
        Ok(())
    }

    #[chronon_coordinator_macros::script(name = "contract_bind_child")]
    pub async fn contract_bind_child(
        ctx: Box<dyn ScriptContext>,
        #[bind("child.index")] index: u32,
    ) -> anyhow::Result<()> {
        let _ = (ctx, index);
        Ok(())
    }

    struct RunCtx {
        actor: Value,
        values: RunValues,
    }

    impl ScriptContext for RunCtx {
        fn label(&self) -> &'static str {
            "contract"
        }

        fn actor_json(&self) -> &Value {
            &self.actor
        }

        fn run(&self) -> &RunValues {
            &self.values
        }
    }

    fn ctx_at_attempt(attempt: u32) -> Box<dyn ScriptContext> {
        let values: RunValues = serde_json::from_value(json!({
            "run": {"id": "r1", "attempt": attempt, "scheduled_for": "2026-01-01T00:00:00Z", "trigger": "cron"},
            "job": {"id": "j1", "name": "job", "revision": 1, "concurrency": 1},
            "script": {"name": "contract_bind"},
            "root": {"run_id": "r1", "job_name": "job"},
        }))
        .unwrap();
        Box::new(RunCtx {
            actor: json!({}),
            values,
        })
    }

    fn descriptor(name: &str) -> &'static ScriptDescriptor {
        chronon_coordinator::inventory::iter::<ScriptDescriptor>
            .into_iter()
            .find(|d| d.name == name)
            .expect("script registered")
    }

    #[tokio::test]
    async fn bound_param_takes_the_run_value_and_a_job_param_overrides_it_happy() {
        let invoke = descriptor("contract_bind").invoke;
        invoke(ctx_at_attempt(2), json!({"limit": 5}))
            .await
            .unwrap();
        assert_eq!(SEEN_ATTEMPT.load(Ordering::SeqCst), 2);
        invoke(ctx_at_attempt(2), json!({"limit": 5, "attempt": 9}))
            .await
            .unwrap();
        assert_eq!(SEEN_ATTEMPT.load(Ordering::SeqCst), 9);
    }

    #[tokio::test]
    async fn missing_run_value_is_a_template_error_sad() {
        let err = (descriptor("contract_bind_child").invoke)(ctx_at_attempt(1), json!({}))
            .await
            .unwrap_err();
        assert!(matches!(
            err,
            ChrononError::Template {
                reason: TemplateErrorReason::Missing,
                ..
            }
        ));
    }

    #[test]
    fn signature_marks_bound_params_happy() {
        let signature: Value =
            serde_json::from_str(descriptor("contract_bind").signature_json).unwrap();
        assert_eq!(
            signature,
            json!({"attempt": {"type": "u32", "bind": "run.attempt"}, "limit": "u32"})
        );
        let params = ContractBindParams {
            attempt: None,
            limit: 3,
        };
        assert_eq!(serde_json::to_value(&params).unwrap(), json!({"limit": 3}));
    }
}
