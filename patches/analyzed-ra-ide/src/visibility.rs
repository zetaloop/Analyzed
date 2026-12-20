use std::{
    any::Any,
    fmt,
    panic::RefUnwindSafe,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use ide_db::base_db::CrateView;

use crate::{Analysis, AnalysisHost};

#[derive(Default)]
pub(crate) struct AnalysisGuard {
    value: Option<Box<dyn Any + Send + Sync + RefUnwindSafe>>,
    cancelled: Option<Arc<AtomicBool>>,
}

impl fmt::Debug for AnalysisGuard {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("AnalysisGuard")
    }
}

impl Analysis {
    pub fn with_guard(
        mut self,
        guard: impl Any + Send + Sync + RefUnwindSafe + 'static,
    ) -> Analysis {
        self.guard.value = Some(Box::new(guard));
        self
    }

    pub fn guard<T: Any>(&self) -> Option<&T> {
        let guard: &dyn Any = self.guard.value.as_deref()?;
        guard.downcast_ref()
    }

    // Some handlers discard cancelled subqueries while collecting their results.
    pub fn track_cancellation(&mut self) -> impl Fn() -> bool + use<> {
        let cancelled = self.guard.cancelled.get_or_insert_default().clone();
        move || cancelled.load(Ordering::Relaxed)
    }

    pub(super) fn mark_cancelled(&self) {
        if let Some(flag) = &self.guard.cancelled {
            flag.store(true, Ordering::Relaxed);
        }
    }
}

impl AnalysisHost {
    pub fn analysis_with_view(
        &self,
        view: Arc<CrateView>,
        activity: Arc<ide_db::gc::Activity>,
    ) -> Analysis {
        Analysis {
            db: self
                .db
                .clone()
                .with_snapshot_activity(activity)
                .with_crate_view(view),
            guard: Default::default(),
        }
    }
}
