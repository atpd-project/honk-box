use super::*;
use crate::control::ReloadReply;
use honk_provider::subscription::SubscriptionSupervisor;

fn request() -> ActivationRequest {
    ActivationRequest {
        candidate: Config::default(),
        diagnostics: Vec::new(),
        sources: None,
        expected_group_revision: None,
        deferred_provider: None,
    }
}

fn reply(command: Option<ControlCommand>, outcome: ReloadOutcome) -> u64 {
    let Some(ControlCommand::ReloadConfig {
        request_id, result, ..
    }) = command
    else {
        panic!("not a reload: {command:?}");
    };
    let authorized = Vec::new();
    result
        .send(ReloadReply {
            outcome,
            authorized,
        })
        .unwrap();
    request_id
}

#[tokio::test]
async fn a_dispatched_activation_reconciles_only_while_awaited_and_names_each_outcome() {
    let mut supervisor = SubscriptionSupervisor::prepare(&mut Config::default(), None, Vec::new())
        .await
        .unwrap();
    let (commands, mut engine) = mpsc::channel(4);
    supervisor.start(commands.clone());
    let mut activation = Activation::new(commands, supervisor.handle());

    for (number, outcome) in [
        ReloadOutcome::Committed { generation: 5 },
        ReloadOutcome::Rejected,
        ReloadOutcome::CommittedDegraded { generation: 6 },
    ]
    .into_iter()
    .enumerate()
    {
        let pending = activation.dispatch(request()).await.unwrap();
        assert_eq!(reply(engine.recv().await, outcome), number as u64 + 1);
        let completion = pending.await;
        match outcome {
            ReloadOutcome::Rejected => {
                assert!(matches!(completion, Err(ActivationFailure::Rejected)));
            }
            ReloadOutcome::CommittedDegraded { .. } => {
                assert!(matches!(completion, Err(ActivationFailure::Degraded(6))));
            }
            _ => assert_eq!(completion.unwrap(), outcome),
        }
    }

    let pending = activation.dispatch(request()).await.unwrap();
    drop(engine.recv().await);
    assert!(matches!(pending.await, Err(ActivationFailure::Unconfirmed)));

    let pending = activation.dispatch(request()).await.unwrap();
    supervisor.shutdown().await.unwrap();
    reply(
        engine.recv().await,
        ReloadOutcome::Committed { generation: 7 },
    );
    tokio::task::yield_now().await;
    assert!(
        engine.try_recv().is_err(),
        "the workers were reconciled before anyone awaited the activation"
    );
    assert!(matches!(
        pending.await,
        Err(ActivationFailure::Reconciliation(Some(7)))
    ));
    assert!(matches!(
        engine.recv().await,
        Some(ControlCommand::Shutdown)
    ));

    // The stopped supervisor fails every reconciliation, so these tell which outcomes ask for one.
    let pending = activation.dispatch(request()).await.unwrap();
    reply(engine.recv().await, ReloadOutcome::Rejected);
    assert!(matches!(pending.await, Err(ActivationFailure::Rejected)));
    let pending = activation.dispatch(request()).await.unwrap();
    reply(
        engine.recv().await,
        ReloadOutcome::CommittedDegraded { generation: 8 },
    );
    assert!(matches!(
        pending.await,
        Err(ActivationFailure::Reconciliation(Some(8)))
    ));

    drop(engine);
    assert!(matches!(
        activation.dispatch(request()).await.err(),
        Some(ActivationFailure::EngineUnavailable)
    ));
}

/// The engine without a control plane reloads in a task of its own, which can die with its runtime.
#[test]
fn a_portable_reload_whose_task_dies_is_unconfirmed() {
    let runtime = || {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
    };
    let (caller, engine) = (runtime(), runtime());
    let core = caller.block_on(async {
        crate::engine::EngineCore::build_with_options(
            &Config::default(),
            None,
            None,
            None,
            // Without the instance lock it leaves the host's state database alone.
            false,
            None,
        )
        .unwrap()
    });
    let mut activation = core.activation();

    let pending = engine.block_on(activation.dispatch(request())).unwrap();
    drop(engine);
    assert!(matches!(
        caller.block_on(pending),
        Err(ActivationFailure::Unconfirmed)
    ));
}

/// A file over the source limit still loads, but only without the sources that writes need.
#[test]
fn a_configuration_loads_without_its_sources_only_if_it_refuses_writes() {
    for config_write in [false, true] {
        let mut text = serde_json::json!({
            "experimental": { "native_api": {
                "enabled": true,
                "secret": "long-enough",
                "config_write": config_write,
            } }
        })
        .to_string();
        text.push_str(&" ".repeat(honk_config::sources::SourceLimits::DEFAULT.max_bytes));
        let file = tempfile::Builder::new().suffix(".json").tempfile().unwrap();
        std::fs::write(file.path(), text).unwrap();

        let mut diagnostics = Vec::new();
        let loaded = load_operator_config_captured(file.path(), &mut diagnostics);
        if config_write {
            assert_eq!(
                loaded.unwrap_err().diagnostic.code,
                "config-byte-limit",
                "the error that lost the sources"
            );
        } else {
            let (config, sources) = loaded.unwrap();
            assert!(config.experimental.native_api.enabled);
            assert!(sources.is_none());
            assert!(
                diagnostics
                    .iter()
                    .all(|entry| entry.code != "config-byte-limit")
            );
        }
    }
}
