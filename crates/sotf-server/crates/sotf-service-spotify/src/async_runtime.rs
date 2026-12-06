use sotf_services::ServiceError;

/// Holds the runtime used to drive async HTTP calls when no ambient tokio
/// runtime is available.
///
/// Copied from `sotf-service-tidal/src/async_runtime.rs` — the two provider
/// crates deliberately stay independent (no cross-crate dep).
pub(super) struct AsyncRuntime {
    /// Fallback runtime used when the caller is not already inside one.
    ///
    /// This is a *multi-thread* runtime on purpose: librespot's `Session`
    /// captures `Handle::current()` and spawns long-lived tasks (packet
    /// dispatch, keepalive) that must keep being driven after `block_on`
    /// returns. A multi-thread runtime's workers do exactly that; a
    /// current-thread runtime would only make progress while `block_on` is
    /// active, silently stalling the session.
    ///
    /// `Option` so `Drop` can move it out: dropping a `Runtime` inside an
    /// async context panics, so in that case it is handed to a dedicated
    /// thread instead.
    pub(super) fallback: Option<tokio::runtime::Runtime>,
}

impl AsyncRuntime {
    pub(super) fn new() -> Result<Self, ServiceError> {
        let fallback = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .map_err(|e| ServiceError::Other(format!("Failed to build tokio runtime: {e}")))?;
        Ok(Self {
            fallback: Some(fallback),
        })
    }

    /// Reject contexts where a synchronous bridge cannot drive the caller's runtime.
    pub(super) fn ensure_supported(&self) -> Result<(), ServiceError> {
        if let Ok(handle) = tokio::runtime::Handle::try_current()
            && !matches!(
                handle.runtime_flavor(),
                tokio::runtime::RuntimeFlavor::MultiThread
            )
        {
            return Err(ServiceError::Other(
                "Synchronous service calls cannot run inside a current-thread Tokio runtime; use a blocking thread".to_string(),
            ));
        }
        Ok(())
    }

    pub(super) fn block_on<T>(
        &self,
        fut: impl std::future::Future<Output = Result<T, ServiceError>>,
    ) -> Result<T, ServiceError> {
        self.ensure_supported()?;
        match tokio::runtime::Handle::try_current() {
            Ok(handle) => tokio::task::block_in_place(|| handle.block_on(fut)),
            Err(_) => self.fallback().block_on(fut),
        }
    }

    fn fallback(&self) -> &tokio::runtime::Runtime {
        self.fallback
            .as_ref()
            .expect("fallback runtime missing (taken by Drop)")
    }
}

impl Drop for AsyncRuntime {
    fn drop(&mut self) {
        let Some(runtime) = self.fallback.take() else {
            return;
        };
        if tokio::runtime::Handle::try_current().is_ok() {
            // Inside any tokio context, dropping a Runtime panics ("Cannot
            // drop a runtime in a context where blocking is not allowed").
            // Move the shutdown onto a plain thread with no runtime context.
            std::thread::spawn(move || drop(runtime));
        } else {
            drop(runtime);
        }
    }
}
