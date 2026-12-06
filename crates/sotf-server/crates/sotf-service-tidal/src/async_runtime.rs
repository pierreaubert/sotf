use sotf_services::ServiceError;

/// Holds the runtime used to drive async HTTP calls when no ambient tokio
/// runtime is available.
pub(super) struct AsyncRuntime {
    /// Fallback runtime used when the caller is a plain thread with no
    /// ambient tokio runtime.
    ///
    /// `Option` so `Drop` can move it out: dropping a `Runtime` inside an
    /// async context panics, so in that case it is handed to a dedicated
    /// thread instead.
    pub(super) fallback: Option<tokio::runtime::Runtime>,
}

impl AsyncRuntime {
    pub(super) fn new() -> Result<Self, ServiceError> {
        let fallback = tokio::runtime::Builder::new_current_thread()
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
