use domain::{SessionId, SessionState, SourceSpec};
use orchestration::{IngestionSession, SessionManager, ShutdownSignal};
use pipeline::ProcessingPipeline;

// === SessionManager tests ===

fn file_spec(id: &str) -> SourceSpec {
    SourceSpec::File {
        source_id: id.into(),
        path: "/test.wav".into(),
    }
}

#[test]
fn create_session_returns_id() {
    let mut mgr = SessionManager::new();
    let id = mgr.create_session(file_spec("f1"));
    assert!(id.as_str().starts_with("session-"));
}

#[test]
fn create_multiple_sessions_gives_unique_ids() {
    let mut mgr = SessionManager::new();
    let id1 = mgr.create_session(file_spec("f1"));
    let id2 = mgr.create_session(file_spec("f2"));
    let id3 = mgr.create_session(file_spec("f3"));
    assert_ne!(id1, id2);
    assert_ne!(id2, id3);
}

#[tokio::test]
async fn start_existing_session_succeeds() {
    let mut mgr = SessionManager::new();
    let id = mgr.create_session(file_spec("f1"));
    assert!(mgr.start(&id).is_ok());
}

#[test]
fn start_nonexistent_session_returns_error() {
    let mut mgr = SessionManager::new();
    let bogus = SessionId::new("nonexistent");
    assert!(mgr.start(&bogus).is_err());
}

#[tokio::test]
async fn stop_existing_session_succeeds() {
    let mut mgr = SessionManager::new();
    let id = mgr.create_session(file_spec("f1"));
    mgr.start(&id).unwrap();
    assert!(mgr.stop(&id).is_ok());
}

#[test]
fn stop_nonexistent_session_returns_error() {
    let mut mgr = SessionManager::new();
    let bogus = SessionId::new("ghost");
    assert!(mgr.stop(&bogus).is_err());
}

#[test]
fn status_existing_session() {
    let mut mgr = SessionManager::new();
    let id = mgr.create_session(file_spec("f1"));
    let status = mgr.status(&id).unwrap();
    assert_eq!(status.state, SessionState::Created);
    assert!(status.error_message.is_none());
}

#[tokio::test]
async fn status_after_start() {
    let mut mgr = SessionManager::new();
    let id = mgr.create_session(file_spec("f1"));
    mgr.start(&id).unwrap();
    let status = mgr.status(&id).unwrap();
    assert_eq!(status.state, SessionState::Running);
}

#[tokio::test]
async fn status_after_stop() {
    let mut mgr = SessionManager::new();
    let id = mgr.create_session(file_spec("f1"));
    mgr.start(&id).unwrap();
    mgr.stop(&id).unwrap();
    let status = mgr.status(&id).unwrap();
    assert_eq!(status.state, SessionState::Stopped);
}

#[test]
fn status_nonexistent_returns_none() {
    let mgr = SessionManager::new();
    let bogus = SessionId::new("nope");
    assert!(mgr.status(&bogus).is_none());
}

#[test]
fn list_sessions_empty() {
    let mgr = SessionManager::new();
    assert!(mgr.list_sessions().is_empty());
}

#[test]
fn list_sessions_returns_all() {
    let mut mgr = SessionManager::new();
    mgr.create_session(file_spec("f1"));
    mgr.create_session(file_spec("f2"));
    mgr.create_session(file_spec("f3"));
    assert_eq!(mgr.list_sessions().len(), 3);
}

#[test]
fn session_manager_default_impl() {
    let mgr = SessionManager::default();
    assert!(mgr.list_sessions().is_empty());
}

// === IngestionSession tests ===

fn session_file_spec() -> SourceSpec {
    SourceSpec::File {
        source_id: "test".into(),
        path: "/audio.wav".into(),
    }
}

#[test]
fn new_session_is_created() {
    let session = IngestionSession::new(session_file_spec());
    assert_eq!(session.state(), SessionState::Created);
}

#[test]
fn new_session_has_unique_id() {
    let s1 = IngestionSession::new(session_file_spec());
    let s2 = IngestionSession::new(session_file_spec());
    assert_ne!(s1.id(), s2.id());
}

#[test]
fn id_has_session_prefix() {
    let session = IngestionSession::new(session_file_spec());
    assert!(session.id().as_str().starts_with("session-"));
}

#[tokio::test]
async fn start_transitions_to_running() {
    let mut session = IngestionSession::new(session_file_spec());
    session.start(ProcessingPipeline::new(vec![]), 5000);
    assert_eq!(session.state(), SessionState::Running);
}

#[tokio::test]
async fn stop_transitions_to_stopped() {
    let mut session = IngestionSession::new(session_file_spec());
    session.start(ProcessingPipeline::new(vec![]), 5000);
    session.stop();
    assert_eq!(session.state(), SessionState::Stopped);
}

#[test]
fn fail_transitions_to_failed_with_message() {
    let mut session = IngestionSession::new(session_file_spec());
    session.fail("connection timeout".into());
    assert_eq!(session.state(), SessionState::Failed);
    let status = session.status();
    assert_eq!(status.error_message.as_deref(), Some("connection timeout"));
}

#[tokio::test]
async fn status_reflects_current_state() {
    let mut session = IngestionSession::new(session_file_spec());
    let status = session.status();
    assert_eq!(status.state, SessionState::Created);
    assert!(status.error_message.is_none());
    assert_eq!(status.session_id, *session.id());

    session.start(ProcessingPipeline::new(vec![]), 5000);
    let status = session.status();
    assert_eq!(status.state, SessionState::Running);
}

#[test]
fn status_source_summary_contains_type() {
    let session = IngestionSession::new(session_file_spec());
    let status = session.status();
    assert!(status.source_summary.contains("File"));
}

#[test]
fn spec_returns_original_spec() {
    let session = IngestionSession::new(session_file_spec());
    assert_eq!(session.spec().source_id(), "test");
}

// === ShutdownSignal tests ===

#[tokio::test]
async fn trigger_signals_shutdown() {
    let signal = ShutdownSignal::new();
    let rx = signal.subscribe();
    assert!(!*rx.borrow());
    signal.trigger();
    assert!(*rx.borrow());
}

#[tokio::test]
async fn subscribe_returns_independent_receiver() {
    let signal = ShutdownSignal::new();
    let rx1 = signal.subscribe();
    let rx2 = signal.subscribe();
    signal.trigger();
    assert!(*rx1.borrow());
    assert!(*rx2.borrow());
}

#[tokio::test]
async fn wait_resolves_after_trigger() {
    let signal = ShutdownSignal::new();
    let rx = signal.subscribe();

    let handle = tokio::spawn(async move {
        ShutdownSignal::wait(rx).await;
    });

    // Give the spawned task a moment to start waiting
    tokio::task::yield_now().await;
    signal.trigger();

    // wait() should complete
    tokio::time::timeout(std::time::Duration::from_secs(1), handle)
        .await
        .expect("wait() should have resolved")
        .expect("task should not panic");
}

#[tokio::test]
async fn wait_resolves_immediately_if_already_triggered() {
    let signal = ShutdownSignal::new();
    signal.trigger();
    let rx = signal.subscribe();

    // Should resolve immediately since already signaled
    tokio::time::timeout(
        std::time::Duration::from_millis(50),
        ShutdownSignal::wait(rx),
    )
    .await
    .expect("wait() should resolve immediately when already triggered");
}

#[test]
fn shutdown_signal_default_impl() {
    let signal = ShutdownSignal::default();
    let rx = signal.subscribe();
    assert!(!*rx.borrow());
}
