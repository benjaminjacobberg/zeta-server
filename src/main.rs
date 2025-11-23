mod application;
mod domain;
mod infrastructure;
mod interface;

use anyhow::Result;
use tracing::info;

use application::use_cases::generate_prediction::GeneratePredictionUseCase;
use domain::{model::services::ModelService, prediction::services::PromptBuilder};
use infrastructure::{
    observability::logging,
    ollama::{client::OllamaModelService, config::OllamaConfig},
};
use interface::{config::AppConfig, http::server};

#[actix_web::main]
async fn main() -> Result<()> {
    // Initialize observability (logging)
    logging::init_logging();

    info!("🚀 Zeta Server");

    // Load configurations from environment
    let app_config = AppConfig::from_env();
    let ollama_config = OllamaConfig::from_env();

    info!("⚙️  Configuration loaded:");
    info!("   Server Host: {}", app_config.server_host);
    info!("   Server Port: {}", app_config.server_port);
    info!("   Bind Address: {}", app_config.bind_address());
    info!("   Ollama Host: {}", ollama_config.host);
    info!("   Ollama Port: {}", ollama_config.port);
    info!("   Ollama URL: {}", ollama_config.url());
    info!("   Model Name: {}", ollama_config.model_name);

    // Initialize infrastructure layer - Ollama Model Service
    info!("🔧 Initializing infrastructure layer...");
    let model_service = OllamaModelService::new(ollama_config);
    info!("✅ Ollama model service created");

    // Test connection to Ollama (optional but recommended)
    info!("🔌 Testing connection to Ollama...");
    match model_service.test_connection().await {
        Ok(()) => {
            info!("✅ Successfully connected to Ollama");
        }
        Err(e) => {
            tracing::warn!("⚠️  Could not connect to Ollama: {}", e);
            tracing::warn!("⚠️  Server will start anyway, but requests may fail");
            tracing::warn!(
                "⚠️  Make sure Ollama is running at {}",
                model_service.model_name()
            );
        }
    }
    info!("");

    // Initialize domain layer - Domain Services
    info!("🏗️  Initializing domain layer...");
    let prompt_builder = PromptBuilder::new();
    info!("✅ Prompt builder created");

    // Initialize application layer - Use Cases
    info!("📦 Initializing application layer...");
    let prediction_use_case = GeneratePredictionUseCase::new(model_service, prompt_builder);
    info!("✅ Prediction use case created");
    info!("   Using model: {}", prediction_use_case.model_name());

    // Start interface layer - HTTP Server
    info!("🌐 Starting HTTP server...");
    info!("📍 Endpoints:");
    info!("   POST http://{}/predict_edits", app_config.bind_address());
    info!("   GET  http://{}/health", app_config.bind_address());
    info!("🔍 For Zed integration, set:");
    info!(
        "   export ZED_PREDICT_EDITS_URL=http://{}/predict_edits",
        app_config.bind_address()
    );
    info!("✨ Server is ready to accept connections!");

    // Run the server (this blocks until shutdown)
    server::run(app_config, prediction_use_case).await?;

    Ok(())
}
