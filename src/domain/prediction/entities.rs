use derive_new::new;

use super::value_objects::RequestId;

/// Represents the context in which a code edit is being made
#[derive(Debug, Clone, new)]
pub struct EditContext {
    input_events: Option<String>,
    input_excerpt: Option<String>,
    outline: Option<String>,
}

impl EditContext {
    /// Get the input events, or empty string if None
    pub fn input_events(&self) -> &str {
        self.input_events.as_deref().unwrap_or("")
    }

    /// Get the input excerpt, or empty string if None
    pub fn input_excerpt(&self) -> &str {
        self.input_excerpt.as_deref().unwrap_or("")
    }

    /// Get the outline, if present
    pub fn outline(&self) -> Option<&str> {
        self.outline.as_deref()
    }

    /// Check if the context has any content
    #[allow(dead_code)]
    pub fn has_content(&self) -> bool {
        self.input_events.is_some() || self.input_excerpt.is_some()
    }
}

/// Domain entity representing a prediction result
#[derive(Debug, Clone, new)]
pub struct Prediction {
    request_id: RequestId,
    output: String,
}

impl Prediction {
    /// Get the request ID
    pub fn request_id(&self) -> &RequestId {
        &self.request_id
    }

    /// Get the output text
    pub fn output(&self) -> &str {
        &self.output
    }

    /// Check if the prediction has any output
    #[allow(dead_code)]
    pub fn has_output(&self) -> bool {
        !self.output.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_edit_context_new() {
        let context = EditContext::new(
            Some("User typed: hello".to_string()),
            Some("fn main() {}".to_string()),
            None,
        );

        assert_eq!(context.input_events(), "User typed: hello");
        assert_eq!(context.input_excerpt(), "fn main() {}");
        assert_eq!(context.outline(), None);
    }

    #[test]
    fn test_edit_context_with_outline() {
        let context = EditContext::new(
            Some("events".to_string()),
            Some("excerpt".to_string()),
            Some("outline content".to_string()),
        );

        assert_eq!(context.outline(), Some("outline content"));
    }

    #[test]
    fn test_edit_context_empty_values() {
        let context = EditContext::new(None, None, None);

        assert_eq!(context.input_events(), "");
        assert_eq!(context.input_excerpt(), "");
        assert_eq!(context.outline(), None);
    }

    #[test]
    fn test_edit_context_has_content() {
        let context_with_events = EditContext::new(Some("events".to_string()), None, None);
        assert!(context_with_events.has_content());

        let context_with_excerpt = EditContext::new(None, Some("excerpt".to_string()), None);
        assert!(context_with_excerpt.has_content());

        let context_empty = EditContext::new(None, None, None);
        assert!(!context_empty.has_content());

        let context_both = EditContext::new(
            Some("events".to_string()),
            Some("excerpt".to_string()),
            None,
        );
        assert!(context_both.has_content());
    }

    #[test]
    fn test_prediction_new() {
        let request_id = RequestId::generate();
        let output = "fn main() {\n    println!(\"Hello\");\n}".to_string();
        let prediction = Prediction::new(request_id.clone(), output.clone());

        assert_eq!(prediction.request_id(), &request_id);
        assert_eq!(prediction.output(), output);
    }

    #[test]
    fn test_prediction_has_output() {
        let request_id = RequestId::generate();

        let prediction_with_output = Prediction::new(request_id.clone(), "some code".to_string());
        assert!(prediction_with_output.has_output());

        let prediction_empty = Prediction::new(request_id.clone(), String::new());
        assert!(!prediction_empty.has_output());
    }

    #[test]
    fn test_prediction_output_retrieval() {
        let request_id = RequestId::generate();
        let expected_output = "// Generated code\nfn test() {}";
        let prediction = Prediction::new(request_id, expected_output.to_string());

        assert_eq!(prediction.output(), expected_output);
    }

    #[test]
    fn test_edit_context_partial_data() {
        let context = EditContext::new(Some("only events".to_string()), None, None);

        assert_eq!(context.input_events(), "only events");
        assert_eq!(context.input_excerpt(), "");
        assert_eq!(context.outline(), None);
    }

    #[test]
    fn test_multiple_predictions_unique_ids() {
        let id1 = RequestId::generate();
        let id2 = RequestId::generate();

        let pred1 = Prediction::new(id1.clone(), "output1".to_string());
        let pred2 = Prediction::new(id2.clone(), "output2".to_string());

        assert_ne!(pred1.request_id(), pred2.request_id());
    }
}
