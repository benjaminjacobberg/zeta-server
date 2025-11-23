use std::time::Instant;
use tracing::info;

/// Timer utility for measuring execution time
///
/// Automatically logs the elapsed time when dropped
pub struct Timer {
    name: String,
    start: Instant,
}

impl Timer {
    /// Create a new timer with the given name
    ///
    /// Logs when the timer starts and automatically logs
    /// the elapsed time when the timer is dropped
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        info!("⏱️  Timer '{}' started", name);
        Self {
            name,
            start: Instant::now(),
        }
    }

    /// Get the elapsed time without dropping the timer
    #[allow(dead_code)]
    pub fn elapsed(&self) -> std::time::Duration {
        self.start.elapsed()
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        let elapsed = self.start.elapsed();
        info!("⏱️  Timer '{}' completed in {:?}", self.name, elapsed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn test_timer_creation() {
        let timer = Timer::new("test_timer");
        assert_eq!(timer.name, "test_timer");
    }

    #[test]
    fn test_timer_elapsed() {
        let timer = Timer::new("elapsed_test");
        thread::sleep(Duration::from_millis(10));
        let elapsed = timer.elapsed();

        // Should have elapsed at least 10ms
        assert!(elapsed >= Duration::from_millis(10));
    }

    #[test]
    fn test_timer_string_conversion() {
        let timer = Timer::new("test".to_string());
        assert_eq!(timer.name, "test");
    }

    #[test]
    fn test_timer_str_slice() {
        let timer = Timer::new("slice_test");
        assert_eq!(timer.name, "slice_test");
    }

    #[test]
    fn test_timer_drop_is_called() {
        // This test verifies that drop is called
        // The drop implementation will log, but we can't easily
        // capture that in a test without a logging framework mock
        {
            let _timer = Timer::new("drop_test");
            // Timer will be dropped at end of scope
        }
        // If we get here, drop was called successfully
    }

    #[test]
    fn test_multiple_timers() {
        let timer1 = Timer::new("timer1");
        thread::sleep(Duration::from_millis(5));
        let timer2 = Timer::new("timer2");

        let elapsed1 = timer1.elapsed();
        let elapsed2 = timer2.elapsed();

        // timer1 should have more elapsed time
        assert!(elapsed1 > elapsed2);
    }

    #[test]
    fn test_timer_nested_scopes() {
        let outer = Timer::new("outer");
        {
            let _inner = Timer::new("inner");
            thread::sleep(Duration::from_millis(5));
        } // inner drops here

        let outer_elapsed = outer.elapsed();
        assert!(outer_elapsed >= Duration::from_millis(5));
    }

    #[test]
    fn test_timer_zero_duration() {
        let timer = Timer::new("zero");
        let elapsed = timer.elapsed();

        // Even with no sleep, some time should pass
        // but it should be very small
        assert!(elapsed < Duration::from_secs(1));
    }

    #[test]
    fn test_timer_name_preservation() {
        let name = "my_custom_timer";
        let timer = Timer::new(name);
        assert_eq!(timer.name, name);
    }

    #[test]
    fn test_timer_with_special_characters() {
        let timer = Timer::new("timer-with-dashes_and_underscores.dots");
        assert_eq!(timer.name, "timer-with-dashes_and_underscores.dots");
    }
}
