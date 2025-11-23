use anyhow::Result;
use tokio_util::sync::CancellationToken;
use tracing::{info, warn};

use crate::domain::{
    model::services::ModelService,
    prediction::{
        entities::{EditContext, Prediction},
        services::PromptBuilder,
        value_objects::RequestId,
    },
};

/// Use case for generating code predictions
///
/// This encapsulates the business logic for taking edit context,
/// building a prompt, and generating a prediction using an LLM.
pub struct GeneratePredictionUseCase<M: ModelService> {
    model_service: M,
    prompt_builder: PromptBuilder,
}

impl<M: ModelService> GeneratePredictionUseCase<M> {
    /// Create a new GeneratePredictionUseCase
    pub fn new(model_service: M, prompt_builder: PromptBuilder) -> Self {
        Self {
            model_service,
            prompt_builder,
        }
    }

    /// Execute the use case: generate a prediction from edit context
    ///
    /// # Arguments
    /// * `context` - The edit context containing user edits and code excerpt
    ///
    /// # Returns
    /// * `Ok(Prediction)` - The generated prediction with a unique request ID
    /// * `Err` - If the model service fails to generate a prediction
    #[allow(dead_code)]
    pub async fn execute(&self, context: EditContext) -> Result<Prediction> {
        self.execute_with_cancellation(context, None).await
    }

    /// Execute the use case: generate a prediction from edit context with optional cancellation
    ///
    /// # Arguments
    /// * `context` - The edit context containing user edits and code excerpt
    /// * `cancellation_token` - Optional cancellation token to cancel the request
    ///
    /// # Returns
    /// * `Ok(Prediction)` - The generated prediction with a unique request ID
    /// * `Err` - If the model service fails to generate a prediction or is cancelled
    pub async fn execute_with_cancellation(
        &self,
        context: EditContext,
        cancellation_token: Option<CancellationToken>,
    ) -> Result<Prediction> {
        info!("📝 Building prompt from edit context");

        // Warn about unsupported features
        if let Some(outline) = context.outline() {
            warn!("⚠️  Outline provided but not yet supported: {}", outline);
        }

        // Build prompt using domain service
        let prompt = self.prompt_builder.build_from_context(&context);

        info!("🔨 Prompt built successfully");
        info!("Prompt content:\n{}", prompt.content());

        // Generate prediction using model service
        info!(
            "🚀 Requesting completion from model: {}",
            self.model_service.model_name()
        );

        // Check for cancellation before making the request
        if let Some(ref token) = cancellation_token {
            if token.is_cancelled() {
                return Err(anyhow::anyhow!("Request cancelled by client"));
            }
        }

        let output = self
            .model_service
            .generate_with_cancellation(prompt, cancellation_token)
            .await?;

        info!("✅ Received completion ({} bytes)", output.len());

        // Generate unique request ID
        let request_id = RequestId::generate();

        // Create domain entity
        let prediction = Prediction::new(request_id, output);

        Ok(prediction)
    }

    /// Get the model name being used
    pub fn model_name(&self) -> &str {
        self.model_service.model_name()
    }
}

// Allow cloning if the model service supports it
impl<M: ModelService + Clone> Clone for GeneratePredictionUseCase<M> {
    fn clone(&self) -> Self {
        Self {
            model_service: self.model_service.clone(),
            prompt_builder: self.prompt_builder.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::prediction::value_objects::Prompt;
    use async_trait::async_trait;

    // Mock model service for testing
    #[derive(Clone)]
    struct MockModelService {
        name: String,
        response: String,
        should_fail: bool,
    }

    #[async_trait]
    impl ModelService for MockModelService {
        async fn generate(&self, _prompt: Prompt) -> Result<String> {
            if self.should_fail {
                Err(anyhow::anyhow!("Mock error: generation failed"))
            } else {
                Ok(self.response.clone())
            }
        }

        fn model_name(&self) -> &str {
            &self.name
        }

        async fn is_available(&self) -> bool {
            !self.should_fail
        }
    }

    #[tokio::test]
    async fn test_generate_prediction_use_case_success() {
        let mock_service = MockModelService {
            name: "test-model".to_string(),
            response: "fn main() { println!(\"Generated\"); }".to_string(),
            should_fail: false,
        };

        let prompt_builder = PromptBuilder::new();
        let use_case = GeneratePredictionUseCase::new(mock_service, prompt_builder);

        let context = EditContext::new(
            Some("User typed: hello".to_string()),
            Some("fn main() {}".to_string()),
            None,
        );

        let result = use_case.execute(context).await;

        assert!(result.is_ok());
        let prediction = result.unwrap();
        assert_eq!(
            prediction.output(),
            "fn main() { println!(\"Generated\"); }"
        );
        assert!(!prediction.request_id().as_str().is_empty());
    }

    #[tokio::test]
    async fn test_generate_prediction_use_case_with_outline() {
        let mock_service = MockModelService {
            name: "test-model".to_string(),
            response: "generated code".to_string(),
            should_fail: false,
        };

        let prompt_builder = PromptBuilder::new();
        let use_case = GeneratePredictionUseCase::new(mock_service, prompt_builder);

        let context = EditContext::new(
            Some("events".to_string()),
            Some("excerpt".to_string()),
            Some("This is an outline".to_string()),
        );

        let result = use_case.execute(context).await;

        // Should succeed even with outline (just warns)
        assert!(result.is_ok());
        assert_eq!(result.unwrap().output(), "generated code");
    }

    #[tokio::test]
    async fn test_generate_prediction_use_case_empty_context() {
        let mock_service = MockModelService {
            name: "test-model".to_string(),
            response: "default response".to_string(),
            should_fail: false,
        };

        let prompt_builder = PromptBuilder::new();
        let use_case = GeneratePredictionUseCase::new(mock_service, prompt_builder);

        let context = EditContext::new(None, None, None);

        let result = use_case.execute(context).await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap().output(), "default response");
    }

    #[tokio::test]
    async fn test_generate_prediction_use_case_model_failure() {
        let mock_service = MockModelService {
            name: "failing-model".to_string(),
            response: String::new(),
            should_fail: true,
        };

        let prompt_builder = PromptBuilder::new();
        let use_case = GeneratePredictionUseCase::new(mock_service, prompt_builder);

        let context = EditContext::new(
            Some("events".to_string()),
            Some("excerpt".to_string()),
            None,
        );

        let result = use_case.execute(context).await;

        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("generation failed"));
    }

    #[tokio::test]
    async fn test_generate_prediction_use_case_model_name() {
        let mock_service = MockModelService {
            name: "my-custom-model".to_string(),
            response: "output".to_string(),
            should_fail: false,
        };

        let prompt_builder = PromptBuilder::new();
        let use_case = GeneratePredictionUseCase::new(mock_service, prompt_builder);

        assert_eq!(use_case.model_name(), "my-custom-model");
    }

    #[tokio::test]
    async fn test_generate_prediction_use_case_unique_request_ids() {
        let mock_service = MockModelService {
            name: "test-model".to_string(),
            response: "output".to_string(),
            should_fail: false,
        };

        let prompt_builder = PromptBuilder::new();
        let use_case = GeneratePredictionUseCase::new(mock_service, prompt_builder);

        let context1 = EditContext::new(Some("e1".to_string()), Some("c1".to_string()), None);
        let context2 = EditContext::new(Some("e2".to_string()), Some("c2".to_string()), None);

        let pred1 = use_case.execute(context1).await.unwrap();
        let pred2 = use_case.execute(context2).await.unwrap();

        // Each prediction should have a unique request ID
        assert_ne!(pred1.request_id(), pred2.request_id());
    }

    #[tokio::test]
    async fn test_generate_prediction_use_case_clone() {
        let mock_service = MockModelService {
            name: "test-model".to_string(),
            response: "output".to_string(),
            should_fail: false,
        };

        let prompt_builder = PromptBuilder::new();
        let use_case1 = GeneratePredictionUseCase::new(mock_service, prompt_builder);
        let use_case2 = use_case1.clone();

        assert_eq!(use_case1.model_name(), use_case2.model_name());

        let context = EditContext::new(Some("e".to_string()), Some("c".to_string()), None);

        let result1 = use_case1.execute(context.clone()).await;
        let result2 = use_case2.execute(context).await;

        assert!(result1.is_ok());
        assert!(result2.is_ok());
    }

    #[tokio::test]
    async fn test_generate_prediction_use_case_empty_response() {
        let mock_service = MockModelService {
            name: "test-model".to_string(),
            response: String::new(),
            should_fail: false,
        };

        let prompt_builder = PromptBuilder::new();
        let use_case = GeneratePredictionUseCase::new(mock_service, prompt_builder);

        let context = EditContext::new(Some("e".to_string()), Some("c".to_string()), None);

        let result = use_case.execute(context).await;

        assert!(result.is_ok());
        let prediction = result.unwrap();
        assert_eq!(prediction.output(), "");
        assert!(!prediction.has_output());
    }

    #[tokio::test]
    async fn test_generate_prediction_use_case_large_output() {
        let large_output = "x".repeat(10000);
        let mock_service = MockModelService {
            name: "test-model".to_string(),
            response: large_output.clone(),
            should_fail: false,
        };

        let prompt_builder = PromptBuilder::new();
        let use_case = GeneratePredictionUseCase::new(mock_service, prompt_builder);

        let context = EditContext::new(Some("e".to_string()), Some("c".to_string()), None);

        let result = use_case.execute(context).await;

        assert!(result.is_ok());
        let prediction = result.unwrap();
        assert_eq!(prediction.output().len(), 10000);
    }

    #[tokio::test]
    async fn test_generate_prediction_use_case_multiline_output() {
        let mock_service = MockModelService {
            name: "test-model".to_string(),
            response: "line1\nline2\nline3".to_string(),
            should_fail: false,
        };

        let prompt_builder = PromptBuilder::new();
        let use_case = GeneratePredictionUseCase::new(mock_service, prompt_builder);

        let context = EditContext::new(Some("e".to_string()), Some("c".to_string()), None);

        let result = use_case.execute(context).await;

        assert!(result.is_ok());
        let prediction = result.unwrap();
        assert!(prediction.output().contains('\n'));
        assert!(prediction.output().contains("line1"));
        assert!(prediction.output().contains("line3"));
    }
}
