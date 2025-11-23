use derive_new::new;
use std::env;

/// Application-wide configuration for the HTTP server
#[derive(Debug, Clone, new)]
pub struct AppConfig {
    pub server_host: String,
    pub server_port: u16,
}

impl AppConfig {
    /// Load configuration from environment variables
    ///
    /// Environment variables:
    /// - HOST: Server host (default: "127.0.0.1")
    /// - PORT: Server port (default: 9000)
    pub fn from_env() -> Self {
        Self {
            server_host: env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
            server_port: env::var("PORT")
                .unwrap_or_else(|_| "9000".to_string())
                .parse()
                .unwrap_or(9000),
        }
    }

    /// Get the bind address as a string (host:port)
    pub fn bind_address(&self) -> String {
        format!("{}:{}", self.server_host, self.server_port)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_config_new() {
        let config = AppConfig::new("0.0.0.0".to_string(), 8080);

        assert_eq!(config.server_host, "0.0.0.0");
        assert_eq!(config.server_port, 8080);
    }

    #[test]
    fn test_app_config_bind_address() {
        let config = AppConfig::new("127.0.0.1".to_string(), 9000);

        assert_eq!(config.bind_address(), "127.0.0.1:9000");
    }

    #[test]
    fn test_app_config_from_env_uses_defaults() {
        // Test that config is created successfully
        let config = AppConfig::from_env();

        // Should have some host value (either default or from env)
        assert!(!config.server_host.is_empty());
        // Port should be a valid number
        assert!(config.server_port > 0);
    }

    #[test]
    fn test_app_config_from_env_with_custom_values() {
        // Set unique values to avoid conflicts
        let test_host = "192.168.1.100";
        let test_port = "7654";

        env::set_var("HOST", test_host);
        env::set_var("PORT", test_port);

        let config = AppConfig::from_env();

        assert_eq!(config.server_host, test_host);
        assert_eq!(config.server_port, 7654);

        // Cleanup
        env::remove_var("HOST");
        env::remove_var("PORT");
    }

    #[test]
    fn test_app_config_invalid_port_uses_default() {
        env::set_var("PORT", "not-a-number");

        let config = AppConfig::from_env();

        // Should fall back to default when parsing fails
        assert_eq!(config.server_port, 9000);

        // Cleanup
        env::remove_var("PORT");
    }

    #[test]
    fn test_app_config_clone() {
        let config1 = AppConfig::new("localhost".to_string(), 3000);
        let config2 = config1.clone();

        assert_eq!(config1.server_host, config2.server_host);
        assert_eq!(config1.server_port, config2.server_port);
    }

    #[test]
    fn test_app_config_debug() {
        let config = AppConfig::new("test-host".to_string(), 1234);

        let debug_str = format!("{:?}", config);
        assert!(debug_str.contains("test-host"));
        assert!(debug_str.contains("1234"));
    }

    #[test]
    fn test_app_config_different_ports() {
        let config1 = AppConfig::new("localhost".to_string(), 8000);
        let config2 = AppConfig::new("localhost".to_string(), 9000);

        assert_eq!(config1.bind_address(), "localhost:8000");
        assert_eq!(config2.bind_address(), "localhost:9000");
    }

    #[test]
    fn test_app_config_different_hosts() {
        let config1 = AppConfig::new("127.0.0.1".to_string(), 9000);
        let config2 = AppConfig::new("0.0.0.0".to_string(), 9000);

        assert_eq!(config1.bind_address(), "127.0.0.1:9000");
        assert_eq!(config2.bind_address(), "0.0.0.0:9000");
    }

    #[test]
    fn test_app_config_localhost_variations() {
        let config1 = AppConfig::new("localhost".to_string(), 8080);
        let config2 = AppConfig::new("127.0.0.1".to_string(), 8080);

        assert!(config1.bind_address().contains("localhost"));
        assert!(config2.bind_address().contains("127.0.0.1"));
    }

    #[test]
    fn test_app_config_high_port_number() {
        let config = AppConfig::new("localhost".to_string(), 65535);

        assert_eq!(config.server_port, 65535);
        assert_eq!(config.bind_address(), "localhost:65535");
    }

    #[test]
    fn test_app_config_low_port_number() {
        let config = AppConfig::new("localhost".to_string(), 80);

        assert_eq!(config.server_port, 80);
        assert_eq!(config.bind_address(), "localhost:80");
    }
}
