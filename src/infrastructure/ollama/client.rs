use anyhow::Result;
use async_trait::async_trait;
use ollama_rs::{generation::completion::request::GenerationRequest, models::ModelOptions, Ollama};
use tokio_util::sync::CancellationToken;
use tracing::{debug, info};

use crate::domain::{model::services::ModelService, prediction::value_objects::Prompt};

use super::config::OllamaConfig;

/// Implementation of ModelService using Ollama
#[derive(Clone)]
pub struct OllamaModelService {
    client: Ollama,
    config: OllamaConfig,
}

impl OllamaModelService {
    /// Create a new OllamaModelService with the given configuration
    pub fn new(config: OllamaConfig) -> Self {
        let host = config.host.clone();
        let port = config.port;
        let client = Ollama::new(host, port);
        Self { client, config }
    }

    /// Test the connection to Ollama by listing available models
    ///
    /// Returns Ok(()) if connection is successful, Err otherwise
    pub async fn test_connection(&self) -> Result<()> {
        match self.client.list_local_models().await {
            Ok(models) => {
                info!(
                    "📦 Available models: {:?}",
                    models.iter().map(|m| &m.name).collect::<Vec<_>>()
                );
                Ok(())
            }
            Err(e) => Err(anyhow::anyhow!("Failed to connect to Ollama: {}", e)),
        }
    }
}

#[async_trait]
impl ModelService for OllamaModelService {
    async fn generate(&self, prompt: Prompt) -> Result<String> {
        let prompt_str: String = prompt.into();
        let options = ModelOptions::default().num_ctx(self.config.context_length as u64);
        let request =
            GenerationRequest::new(self.config.model_name.clone(), prompt_str).options(options);

        debug!("📤 Sending request to Ollama");
        let response = self.client.generate(request).await?;
        debug!("📥 Received response from Ollama");

        Ok(response.response)
    }

    async fn generate_with_cancellation(
        &self,
        prompt: Prompt,
        cancellation_token: Option<CancellationToken>,
    ) -> Result<String> {
        let prompt_str: String = prompt.into();
        let options = ModelOptions::default().num_ctx(self.config.context_length as u64);
        let request =
            GenerationRequest::new(self.config.model_name.clone(), prompt_str).options(options);

        debug!("📤 Sending request to Ollama");

        // Create the future for the Ollama request
        let ollama_future = self.client.generate(request);

        // If we have a cancellation token, wrap the future with cancellation support
        let response = if let Some(token) = cancellation_token {
            info!("🚀 Ollama request with cancellation support");
            tokio::select! {
                result = ollama_future => {
                    match result {
                        Ok(response) => {
                            debug!("📥 Received response from Ollama");
                            response
                        }
                        Err(e) => return Err(anyhow::anyhow!("Ollama request failed: {}", e)),
                    }
                }
                _ = token.cancelled() => {
                    info!("🛑 Ollama request cancelled by client");
                    return Err(anyhow::anyhow!("Request cancelled by client"));
                }
                _ = tokio::time::sleep(tokio::time::Duration::from_secs(30)) => {
                    info!("⏱️  Ollama request timed out after 30 seconds");
                    return Err(anyhow::anyhow!("Request timed out after 30 seconds"));
                }
            }
        } else {
            // No cancellation token, proceed normally
            info!("🚀 Ollama request without cancellation support");
            match ollama_future.await {
                Ok(response) => {
                    debug!("📥 Received response from Ollama");
                    response
                }
                Err(e) => return Err(anyhow::anyhow!("Ollama request failed: {}", e)),
            }
        };

        Ok(response.response)
    }

    fn model_name(&self) -> &str {
        &self.config.model_name
    }

    async fn is_available(&self) -> bool {
        self.test_connection().await.is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ollama_model_service_new() {
        let config = OllamaConfig::new(
            "http://localhost".to_string(),
            11434,
            "test-model".to_string(),
            8192,
        );

        let service = OllamaModelService::new(config.clone());

        assert_eq!(service.model_name(), "test-model");
        assert_eq!(service.config.host, "http://localhost");
        assert_eq!(service.config.port, 11434);
    }

    #[test]
    fn test_ollama_model_service_model_name() {
        let config = OllamaConfig::new(
            "http://localhost".to_string(),
            11434,
            "my-custom-model".to_string(),
            8192,
        );

        let service = OllamaModelService::new(config);

        assert_eq!(service.model_name(), "my-custom-model");
    }

    #[test]
    fn test_ollama_model_service_clone() {
        let config = OllamaConfig::new("http://test".to_string(), 1234, "model".to_string(), 8192);

        let service1 = OllamaModelService::new(config);
        let service2 = service1.clone();

        assert_eq!(service1.model_name(), service2.model_name());
        assert_eq!(service1.config.host, service2.config.host);
        assert_eq!(service1.config.port, service2.config.port);
    }

    #[test]
    fn test_ollama_model_service_with_default_config() {
        let config = OllamaConfig::from_env();
        let service = OllamaModelService::new(config);

        // Should have a model name
        assert!(!service.model_name().is_empty());
    }

    #[test]
    fn test_ollama_model_service_different_configs() {
        let config1 = OllamaConfig::new(
            "http://localhost".to_string(),
            11434,
            "model1".to_string(),
            8192,
        );
        let config2 = OllamaConfig::new(
            "http://server2".to_string(),
            8080,
            "model2".to_string(),
            8192,
        );

        let service1 = OllamaModelService::new(config1);
        let service2 = OllamaModelService::new(config2);

        assert_ne!(service1.model_name(), service2.model_name());
        assert_ne!(service1.config.host, service2.config.host);
    }
}
