use derive_new::new;
use std::env;

/// Configuration for Ollama service
#[derive(Debug, Clone, new)]
pub struct OllamaConfig {
    pub host: String,
    pub port: u16,
    pub model_name: String,
    pub context_length: u32,
}

impl OllamaConfig {
    /// Load configuration from environment variables
    ///
    /// Environment variables:
    /// - OLLAMA_HOST: Ollama server host (default: "http://localhost")
    /// - OLLAMA_PORT: Ollama server port (default: 11434)
    /// - MODEL_NAME: Model to use (default: "hf.co/bartowski/zed-industries_zeta-GGUF:Q4_K_M")
    /// - CONTEXT_LENGTH: Context window size (default: 8192)
    pub fn from_env() -> Self {
        Self {
            host: env::var("OLLAMA_HOST").unwrap_or_else(|_| "http://localhost".to_string()),
            port: env::var("OLLAMA_PORT")
                .unwrap_or_else(|_| "11434".to_string())
                .parse()
                .unwrap_or(11434),
            model_name: env::var("MODEL_NAME")
                .unwrap_or_else(|_| "hf.co/bartowski/zed-industries_zeta-GGUF:Q4_K_M".to_string()),
            context_length: env::var("CONTEXT_LENGTH")
                .unwrap_or_else(|_| "8192".to_string())
                .parse()
                .unwrap_or(8192),
        }
    }

    /// Get the full URL for the Ollama server
    pub fn url(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    #[test]
    fn test_ollama_config_new() {
        let config = OllamaConfig::new(
            "http://example.com".to_string(),
            8080,
            "test-model".to_string(),
            8192,
        );

        assert_eq!(config.host, "http://example.com");
        assert_eq!(config.port, 8080);
        assert_eq!(config.model_name, "test-model");
        assert_eq!(config.context_length, 8192);
    }

    #[test]
    fn test_ollama_config_url() {
        let config = OllamaConfig::new(
            "http://localhost".to_string(),
            11434,
            "model".to_string(),
            8192,
        );

        assert_eq!(config.url(), "http://localhost:11434");
    }

    #[test]
    fn test_ollama_config_from_env_uses_defaults_when_not_set() {
        // This test assumes env vars might be set or not, so we just test the logic
        // by checking that the config is created successfully
        let config = OllamaConfig::from_env();

        // Should have some host value (either default or from env)
        assert!(!config.host.is_empty());
        // Port should be a valid number
        assert!(config.port > 0);
        // Model name should not be empty
        assert!(!config.model_name.is_empty());
    }

    #[test]
    fn test_ollama_config_from_env_respects_environment() {
        // Set unique env vars for this test
        let test_host = "http://test-host-12345";
        let test_port = "7777";
        let test_model = "test-model-xyz";

        env::set_var("OLLAMA_HOST", test_host);
        env::set_var("OLLAMA_PORT", test_port);
        env::set_var("MODEL_NAME", test_model);

        let config = OllamaConfig::from_env();

        assert_eq!(config.host, test_host);
        assert_eq!(config.port, 7777);
        assert_eq!(config.model_name, test_model);

        // Cleanup
        env::remove_var("OLLAMA_HOST");
        env::remove_var("OLLAMA_PORT");
        env::remove_var("MODEL_NAME");
    }

    #[test]
    fn test_ollama_config_invalid_port_uses_default() {
        // Set a unique invalid value
        env::set_var("OLLAMA_PORT", "not-a-number-xyz");

        let config = OllamaConfig::from_env();

        // Should fall back to default when parsing fails
        assert_eq!(config.port, 11434);

        // Cleanup
        env::remove_var("OLLAMA_PORT");
    }

    #[test]
    fn test_ollama_config_clone() {
        let config1 = OllamaConfig::new("http://test".to_string(), 1234, "model".to_string(), 8192);
        let config2 = config1.clone();

        assert_eq!(config1.host, config2.host);
        assert_eq!(config1.port, config2.port);
        assert_eq!(config1.model_name, config2.model_name);
        assert_eq!(config1.context_length, config2.context_length);
    }

    #[test]
    fn test_ollama_config_debug() {
        let config = OllamaConfig::new("http://test".to_string(), 1234, "model".to_string(), 8192);

        let debug_str = format!("{:?}", config);
        assert!(debug_str.contains("http://test"));
        assert!(debug_str.contains("1234"));
        assert!(debug_str.contains("model"));
        assert!(debug_str.contains("8192"));
    }

    #[test]
    fn test_ollama_config_different_ports() {
        let config1 =
            OllamaConfig::new("http://localhost".to_string(), 8000, "m1".to_string(), 8192);
        let config2 = OllamaConfig::new(
            "http://localhost".to_string(),
            11434,
            "m2".to_string(),
            8192,
        );

        assert_eq!(config1.url(), "http://localhost:8000");
        assert_eq!(config2.url(), "http://localhost:11434");
    }

    #[test]
    fn test_ollama_config_url_formatting() {
        let config = OllamaConfig::new(
            "http://build21".to_string(),
            8080,
            "model".to_string(),
            8192,
        );

        let url = config.url();
        assert_eq!(url, "http://build21:8080");
        assert!(!url.ends_with('/'));
    }
}
