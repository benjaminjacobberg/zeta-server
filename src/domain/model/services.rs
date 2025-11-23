use anyhow::Result;
use async_trait::async_trait;
use tokio_util::sync::CancellationToken;

use crate::domain::prediction::value_objects::Prompt;

/// Trait defining the contract for language model services
/// This abstracts away the specific LLM provider (Ollama, OpenAI, etc.)
#[async_trait]
pub trait ModelService: Send + Sync {
    /// Generate text completion from a prompt
    async fn generate(&self, prompt: Prompt) -> Result<String>;

    /// Generate text completion from a prompt with optional cancellation support
    async fn generate_with_cancellation(
        &self,
        prompt: Prompt,
        cancellation_token: Option<CancellationToken>,
    ) -> Result<String> {
        // Default implementation that ignores cancellation for backwards compatibility
        let _ = cancellation_token; // Suppress unused variable warning
        self.generate(prompt).await
    }

    /// Get the model name being used
    fn model_name(&self) -> &str;

    /// Check if the model is available
    #[allow(dead_code)]
    async fn is_available(&self) -> bool {
        true // Default implementation
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Mock implementation for testing
    #[derive(Clone)]
    struct MockModelService {
        name: String,
        response: String,
        available: bool,
    }

    #[async_trait]
    impl ModelService for MockModelService {
        async fn generate(&self, _prompt: Prompt) -> Result<String> {
            Ok(self.response.clone())
        }

        fn model_name(&self) -> &str {
            &self.name
        }

        async fn is_available(&self) -> bool {
            self.available
        }
    }

    #[tokio::test]
    async fn test_mock_model_service_generate() {
        let service = MockModelService {
            name: "test-model".to_string(),
            response: "Generated code".to_string(),
            available: true,
        };

        let prompt = Prompt::new("Test prompt".to_string());
        let result = service.generate(prompt).await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "Generated code");
    }

    #[tokio::test]
    async fn test_mock_model_service_name() {
        let service = MockModelService {
            name: "my-model".to_string(),
            response: String::new(),
            available: true,
        };

        assert_eq!(service.model_name(), "my-model");
    }

    #[tokio::test]
    async fn test_mock_model_service_availability() {
        let available_service = MockModelService {
            name: "available-model".to_string(),
            response: String::new(),
            available: true,
        };

        let unavailable_service = MockModelService {
            name: "unavailable-model".to_string(),
            response: String::new(),
            available: false,
        };

        assert!(available_service.is_available().await);
        assert!(!unavailable_service.is_available().await);
    }

    #[tokio::test]
    async fn test_mock_model_service_empty_response() {
        let service = MockModelService {
            name: "test-model".to_string(),
            response: String::new(),
            available: true,
        };

        let prompt = Prompt::new("Test".to_string());
        let result = service.generate(prompt).await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "");
    }

    #[tokio::test]
    async fn test_mock_model_service_multiline_response() {
        let service = MockModelService {
            name: "test-model".to_string(),
            response: "Line 1\nLine 2\nLine 3".to_string(),
            available: true,
        };

        let prompt = Prompt::new("Generate code".to_string());
        let result = service.generate(prompt).await;

        assert!(result.is_ok());
        let output = result.unwrap();
        assert!(output.contains("Line 1"));
        assert!(output.contains("Line 2"));
        assert!(output.contains("Line 3"));
    }

    // Test that the trait can be used with Box<dyn>
    #[tokio::test]
    async fn test_trait_object() {
        let service: Box<dyn ModelService> = Box::new(MockModelService {
            name: "boxed-model".to_string(),
            response: "boxed response".to_string(),
            available: true,
        });

        assert_eq!(service.model_name(), "boxed-model");
        let prompt = Prompt::new("test".to_string());
        let result = service.generate(prompt).await;
        assert!(result.is_ok());
    }
}
