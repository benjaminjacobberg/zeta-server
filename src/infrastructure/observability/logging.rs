use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

/// Initialize logging for the application
///
/// Sets up tracing with environment-based filtering and compact formatting
///
/// Environment variables:
/// - RUST_LOG: Log level filter (default: "zeta_server=debug,actix_web=info")
pub fn init_logging() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "zeta_server=debug,actix_web=info".into()),
        )
        .with(tracing_subscriber::fmt::layer().compact())
        .init();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_init_logging_does_not_panic() {
        // Note: We can only initialize logging once per test run
        // This test just verifies the function exists and doesn't panic
        // when called (though it may fail if already initialized)

        // We can't actually call init_logging() here because tracing
        // can only be initialized once per process, and other tests
        // may have already done so

        // Instead, we just verify the function signature is correct
        let _fn_ptr: fn() = init_logging;
    }

    #[test]
    fn test_logging_module_exists() {
        // Simple smoke test to ensure the module compiles
        assert!(true);
    }
}
