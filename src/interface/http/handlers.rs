use actix_web::{
    web::{Data, Json},
    HttpRequest, HttpResponse, Responder,
};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio_util::sync::CancellationToken;
use tracing::{error, info};
use uuid::Uuid;

use crate::{
    application::{
        dto::{
            prediction_request::PredictEditsRequestDto,
            prediction_response::PredictEditsResponseDto,
        },
        use_cases::generate_prediction::GeneratePredictionUseCase,
    },
    domain::{model::services::ModelService, prediction::entities::EditContext},
    infrastructure::observability::metrics::Timer,
};

/// Shared application state
pub struct AppState<M: ModelService> {
    pub prediction_use_case: GeneratePredictionUseCase<M>,
    /// Track active requests for cancellation support
    pub active_requests: Arc<RwLock<HashMap<String, CancellationToken>>>,
}

/// HTTP handler for prediction requests
///
/// This endpoint receives prediction requests from Zed, executes the use case,
/// and returns the generated prediction.
pub async fn predict_edits<M: ModelService + 'static>(
    request_dto: Json<PredictEditsRequestDto>,
    state: Data<AppState<M>>,
    _req: HttpRequest,
) -> impl Responder {
    let _timer = Timer::new("predict_edits_handler");

    // Create a unique request ID for this request
    let request_id = Uuid::new_v4().to_string();

    // Create a cancellation token to handle client disconnection
    // This will be used to cancel long-running Ollama requests when the client disconnects
    let cancellation_token = CancellationToken::new();

    // Store the cancellation token for this request
    {
        let mut active_requests = state.active_requests.write().await;
        // Cancel previous requests from the same client (basic debouncing)
        // Note: In a real implementation, you'd want more sophisticated client tracking
        for (_, token) in active_requests.iter() {
            token.cancel();
        }
        active_requests.clear();
        active_requests.insert(request_id.clone(), cancellation_token.clone());
    }

    // For proper client disconnection detection, Actix-web handlers are automatically cancelled
    // when the client disconnects, so we don't need an additional monitoring task
    // The cancellation token will be used within the Ollama client for select! operations

    info!("📨 Received prediction request from Zed");
    info!(
        "Request: {}",
        serde_json::to_string_pretty(&*request_dto).unwrap_or_default()
    );

    // Convert DTO to domain entity
    let edit_context = EditContext::new(
        request_dto.input_events.clone(),
        request_dto.input_excerpt.clone(),
        request_dto.outline.clone(),
    );

    // Execute use case with cancellation support
    match state
        .prediction_use_case
        .execute_with_cancellation(edit_context, Some(cancellation_token.clone()))
        .await
    {
        Ok(prediction) => {
            // Remove completed request from tracking
            let mut active_requests = state.active_requests.write().await;
            active_requests.remove(&request_id);

            // Convert domain entity to DTO
            let response_dto = PredictEditsResponseDto {
                output_excerpt: prediction.output().to_string(),
                request_id: prediction.request_id().as_str().to_string(),
            };

            info!("✅ Sending prediction response to Zed");
            info!(
                "Response: {}",
                serde_json::to_string_pretty(&response_dto).unwrap_or_default()
            );

            HttpResponse::Ok().json(response_dto)
        }
        Err(e) => {
            // Remove failed request from tracking
            let mut active_requests = state.active_requests.write().await;
            active_requests.remove(&request_id);

            error!("❌ Error generating prediction: {}", e);

            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": e.to_string()
            }))
        }
    }
}

/// Health check handler
///
/// Returns a simple OK response to indicate the server is running
pub async fn health_check() -> impl Responder {
    HttpResponse::Ok().body("OK")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::prediction::{services::PromptBuilder, value_objects::Prompt};
    use actix_web::{test, web, App};
    use async_trait::async_trait;

    // Mock model service for testing
    #[derive(Clone)]
    struct MockModelService {
        response: String,
        should_fail: bool,
    }

    #[async_trait]
    impl ModelService for MockModelService {
        async fn generate(&self, _prompt: Prompt) -> anyhow::Result<String> {
            if self.should_fail {
                Err(anyhow::anyhow!("Mock generation failed"))
            } else {
                Ok(self.response.clone())
            }
        }

        fn model_name(&self) -> &str {
            "mock-model"
        }
    }

    #[actix_web::test]
    async fn test_health_check() {
        let app =
            test::init_service(App::new().route("/health", web::get().to(health_check))).await;

        let req = test::TestRequest::get().uri("/health").to_request();
        let resp = test::call_service(&app, req).await;

        assert!(resp.status().is_success());
        let body = test::read_body(resp).await;
        assert_eq!(body, "OK");
    }

    #[actix_web::test]
    async fn test_predict_edits_success() {
        let mock_service = MockModelService {
            response: "fn main() { println!(\"Generated\"); }".to_string(),
            should_fail: false,
        };

        let prompt_builder = PromptBuilder::new();
        let use_case = GeneratePredictionUseCase::new(mock_service, prompt_builder);

        let app_state = web::Data::new(AppState {
            prediction_use_case: use_case,
            active_requests: Arc::new(RwLock::new(HashMap::new())),
        });

        let app = test::init_service(App::new().app_data(app_state).route(
            "/predict_edits",
            web::post().to(predict_edits::<MockModelService>),
        ))
        .await;

        let request_dto = PredictEditsRequestDto {
            input_events: Some("User typed: hello".to_string()),
            input_excerpt: Some("fn main() {}".to_string()),
            outline: None,
            speculated_output: None,
            can_collect_data: false,
            diagnostic_groups: vec![],
        };

        let req = test::TestRequest::post()
            .uri("/predict_edits")
            .set_json(&request_dto)
            .to_request();

        let resp = test::call_service(&app, req).await;

        assert!(resp.status().is_success());

        let body: PredictEditsResponseDto = test::read_body_json(resp).await;
        assert_eq!(
            body.output_excerpt,
            "fn main() { println!(\"Generated\"); }"
        );
        assert!(!body.request_id.is_empty());
    }

    #[actix_web::test]
    async fn test_predict_edits_with_empty_context() {
        let mock_service = MockModelService {
            response: "default output".to_string(),
            should_fail: false,
        };

        let prompt_builder = PromptBuilder::new();
        let use_case = GeneratePredictionUseCase::new(mock_service, prompt_builder);

        let app_state = web::Data::new(AppState {
            prediction_use_case: use_case,
            active_requests: Arc::new(RwLock::new(HashMap::new())),
        });

        let app = test::init_service(App::new().app_data(app_state).route(
            "/predict_edits",
            web::post().to(predict_edits::<MockModelService>),
        ))
        .await;

        let request_dto = PredictEditsRequestDto {
            input_events: None,
            input_excerpt: None,
            outline: None,
            speculated_output: None,
            can_collect_data: false,
            diagnostic_groups: vec![],
        };

        let req = test::TestRequest::post()
            .uri("/predict_edits")
            .set_json(&request_dto)
            .to_request();

        let resp = test::call_service(&app, req).await;

        assert!(resp.status().is_success());

        let body: PredictEditsResponseDto = test::read_body_json(resp).await;
        assert_eq!(body.output_excerpt, "default output");
    }

    #[actix_web::test]
    async fn test_predict_edits_model_failure() {
        let mock_service = MockModelService {
            response: String::new(),
            should_fail: true,
        };

        let prompt_builder = PromptBuilder::new();
        let use_case = GeneratePredictionUseCase::new(mock_service, prompt_builder);

        let app_state = web::Data::new(AppState {
            prediction_use_case: use_case,
            active_requests: Arc::new(RwLock::new(HashMap::new())),
        });

        let app = test::init_service(App::new().app_data(app_state).route(
            "/predict_edits",
            web::post().to(predict_edits::<MockModelService>),
        ))
        .await;

        let request_dto = PredictEditsRequestDto {
            input_events: Some("events".to_string()),
            input_excerpt: Some("excerpt".to_string()),
            outline: None,
            speculated_output: None,
            can_collect_data: false,
            diagnostic_groups: vec![],
        };

        let req = test::TestRequest::post()
            .uri("/predict_edits")
            .set_json(&request_dto)
            .to_request();

        let resp = test::call_service(&app, req).await;

        assert!(resp.status().is_server_error());

        let body: serde_json::Value = test::read_body_json(resp).await;
        assert!(body["error"]
            .as_str()
            .unwrap()
            .contains("generation failed"));
    }

    #[actix_web::test]
    async fn test_predict_edits_with_outline() {
        let mock_service = MockModelService {
            response: "generated with outline".to_string(),
            should_fail: false,
        };

        let prompt_builder = PromptBuilder::new();
        let use_case = GeneratePredictionUseCase::new(mock_service, prompt_builder);

        let app_state = web::Data::new(AppState {
            prediction_use_case: use_case,
            active_requests: Arc::new(RwLock::new(HashMap::new())),
        });

        let app = test::init_service(App::new().app_data(app_state).route(
            "/predict_edits",
            web::post().to(predict_edits::<MockModelService>),
        ))
        .await;

        let request_dto = PredictEditsRequestDto {
            input_events: Some("events".to_string()),
            input_excerpt: Some("excerpt".to_string()),
            outline: Some("This is an outline".to_string()),
            speculated_output: None,
            can_collect_data: false,
            diagnostic_groups: vec![],
        };

        let req = test::TestRequest::post()
            .uri("/predict_edits")
            .set_json(&request_dto)
            .to_request();

        let resp = test::call_service(&app, req).await;

        assert!(resp.status().is_success());

        let body: PredictEditsResponseDto = test::read_body_json(resp).await;
        assert_eq!(body.output_excerpt, "generated with outline");
    }

    #[actix_web::test]
    async fn test_health_check_endpoint() {
        let app =
            test::init_service(App::new().route("/health", web::get().to(health_check))).await;

        let req = test::TestRequest::get().uri("/health").to_request();

        let resp = test::call_service(&app, req).await;

        assert!(resp.status().is_success());

        let body = test::read_body(resp).await;
        assert_eq!(body, "OK");
    }

    #[actix_web::test]
    async fn test_predict_edits_unique_request_ids() {
        let mock_service = MockModelService {
            response: "output".to_string(),
            should_fail: false,
        };

        let prompt_builder = PromptBuilder::new();
        let use_case = GeneratePredictionUseCase::new(mock_service, prompt_builder);

        let app_state = web::Data::new(AppState {
            prediction_use_case: use_case,
            active_requests: Arc::new(RwLock::new(HashMap::new())),
        });

        let app = test::init_service(App::new().app_data(app_state).route(
            "/predict_edits",
            web::post().to(predict_edits::<MockModelService>),
        ))
        .await;

        let request_dto = PredictEditsRequestDto {
            input_events: Some("events".to_string()),
            input_excerpt: Some("excerpt".to_string()),
            outline: None,
            speculated_output: None,
            can_collect_data: false,
            diagnostic_groups: vec![],
        };

        // Make two requests
        let req1 = test::TestRequest::post()
            .uri("/predict_edits")
            .set_json(&request_dto)
            .to_request();

        let req2 = test::TestRequest::post()
            .uri("/predict_edits")
            .set_json(&request_dto)
            .to_request();

        let resp1 = test::call_service(&app, req1).await;
        let resp2 = test::call_service(&app, req2).await;

        let body1: PredictEditsResponseDto = test::read_body_json(resp1).await;
        let body2: PredictEditsResponseDto = test::read_body_json(resp2).await;

        // Request IDs should be unique
        assert_ne!(body1.request_id, body2.request_id);
    }
}
