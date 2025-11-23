use actix_web::{middleware, web, App, HttpServer};
use anyhow::Result;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::info;

use super::handlers::{health_check, predict_edits, AppState};
use crate::{
    application::use_cases::generate_prediction::GeneratePredictionUseCase,
    domain::model::services::ModelService, interface::config::AppConfig,
};

/// Build and run the HTTP server
///
/// Sets up an Actix-web server with the following:
/// - Logging middleware
/// - Compression middleware
/// - /predict_edits endpoint (POST)
/// - /health endpoint (GET)
///
/// # Arguments
/// * `config` - Application configuration (host, port)
/// * `prediction_use_case` - The use case for generating predictions
///
/// # Returns
/// * `Ok(())` - Server ran successfully
/// * `Err` - Server failed to start or encountered an error
pub async fn run<M>(
    config: AppConfig,
    prediction_use_case: GeneratePredictionUseCase<M>,
) -> Result<()>
where
    M: ModelService + Clone + 'static,
{
    let bind_addr = config.bind_address();
    info!("🎯 Binding HTTP server to {}", bind_addr);

    let app_state = web::Data::new(AppState {
        prediction_use_case,
        active_requests: Arc::new(RwLock::new(HashMap::new())),
    });

    HttpServer::new(move || {
        App::new()
            .app_data(app_state.clone())
            // Middleware
            .wrap(middleware::Logger::default())
            .wrap(middleware::Compress::default())
            // Routes
            .route("/predict_edits", web::post().to(predict_edits::<M>))
            .route("/health", web::get().to(health_check))
    })
    .bind(&bind_addr)?
    .workers(4) // Number of worker threads
    .run()
    .await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::prediction::{services::PromptBuilder, value_objects::Prompt};
    use async_trait::async_trait;

    // Mock model service for testing
    #[derive(Clone)]
    struct MockModelService {
        name: String,
    }

    #[async_trait]
    impl ModelService for MockModelService {
        async fn generate(&self, _prompt: Prompt) -> anyhow::Result<String> {
            Ok("mock output".to_string())
        }

        fn model_name(&self) -> &str {
            &self.name
        }
    }

    #[test]
    fn test_server_module_exists() {
        // Simple smoke test to ensure the module compiles
        assert!(true);
    }

    #[test]
    fn test_mock_model_service() {
        let mock = MockModelService {
            name: "test-model".to_string(),
        };

        assert_eq!(mock.model_name(), "test-model");
    }

    #[tokio::test]
    async fn test_use_case_creation() {
        let mock_service = MockModelService {
            name: "test-model".to_string(),
        };

        let prompt_builder = PromptBuilder::new();
        let use_case = GeneratePredictionUseCase::new(mock_service, prompt_builder);

        assert_eq!(use_case.model_name(), "test-model");
    }

    // Note: Actually running the server in tests would require binding to a port,
    // which can cause conflicts. Integration tests should be in a separate file.
}
