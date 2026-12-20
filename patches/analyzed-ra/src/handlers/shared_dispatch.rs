use crate::{
    global_state::GlobalStateSnapshot, main_loop::Task,
    shared_global_state::PendingGlobalStateSnapshot,
};

pub(crate) fn on_with_thread_intent<const RUSTFMT: bool>(
    world: PendingGlobalStateSnapshot,
    request: lsp_server::Request,
    f: impl FnOnce(ide::Cancellable<GlobalStateSnapshot>) -> Task,
) -> impl FnOnce() -> Task {
    move || {
        let mut world = world.activate(RUSTFMT);
        let (false, Ok(snapshot)) = (RUSTFMT, &mut world) else {
            return f(world);
        };
        let token = snapshot.shared.snapshot_token(&snapshot.analysis);
        let cancelled = snapshot.analysis.track_cancellation();
        let task = f(world);
        if cancelled() && token.replay_after_write() {
            Task::Retry(request)
        } else {
            task
        }
    }
}
