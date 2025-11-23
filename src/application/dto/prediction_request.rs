use serde::{Deserialize, Serialize};

/// DTO for incoming prediction requests from Zed
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct PredictEditsRequestDto {
    pub input_events: Option<String>,
    pub input_excerpt: Option<String>,
    #[serde(default)]
    pub outline: Option<String>,
    #[serde(default)]
    pub speculated_output: Option<String>,
    #[serde(default)]
    pub can_collect_data: bool,
    #[serde(default)]
    pub diagnostic_groups: Vec<serde_json::Value>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_predict_edits_request_dto_deserialize_full() {
        let json = r#"{
            "input_events": "User typed: hello",
            "input_excerpt": "fn main() {}",
            "outline": "// Main function",
            "speculated_output": "fn main() { hello }",
            "can_collect_data": true,
            "diagnostic_groups": [{"type": "error", "message": "test"}]
        }"#;

        let dto: PredictEditsRequestDto = serde_json::from_str(json).unwrap();

        assert_eq!(dto.input_events, Some("User typed: hello".to_string()));
        assert_eq!(dto.input_excerpt, Some("fn main() {}".to_string()));
        assert_eq!(dto.outline, Some("// Main function".to_string()));
        assert_eq!(
            dto.speculated_output,
            Some("fn main() { hello }".to_string())
        );
        assert_eq!(dto.can_collect_data, true);
        assert_eq!(dto.diagnostic_groups.len(), 1);
    }

    #[test]
    fn test_predict_edits_request_dto_deserialize_minimal() {
        let json = r#"{
            "input_events": "test",
            "input_excerpt": "code"
        }"#;

        let dto: PredictEditsRequestDto = serde_json::from_str(json).unwrap();

        assert_eq!(dto.input_events, Some("test".to_string()));
        assert_eq!(dto.input_excerpt, Some("code".to_string()));
        assert_eq!(dto.outline, None);
        assert_eq!(dto.speculated_output, None);
        assert_eq!(dto.can_collect_data, false);
        assert_eq!(dto.diagnostic_groups.len(), 0);
    }

    #[test]
    fn test_predict_edits_request_dto_deserialize_with_defaults() {
        let json = r#"{
            "input_events": null,
            "input_excerpt": null
        }"#;

        let dto: PredictEditsRequestDto = serde_json::from_str(json).unwrap();

        assert_eq!(dto.input_events, None);
        assert_eq!(dto.input_excerpt, None);
        assert_eq!(dto.outline, None);
        assert_eq!(dto.can_collect_data, false);
        assert_eq!(dto.diagnostic_groups.len(), 0);
    }

    #[test]
    fn test_predict_edits_request_dto_missing_optional_fields() {
        // Test that missing optional fields get defaults
        let json = r#"{"input_events": "test"}"#;

        let dto: PredictEditsRequestDto = serde_json::from_str(json).unwrap();

        assert_eq!(dto.input_events, Some("test".to_string()));
        assert_eq!(dto.input_excerpt, None);
        assert_eq!(dto.can_collect_data, false);
        assert_eq!(dto.diagnostic_groups.len(), 0);
    }

    #[test]
    fn test_predict_edits_request_dto_empty_diagnostic_groups() {
        let json = r#"{
            "input_events": "test",
            "input_excerpt": "code",
            "diagnostic_groups": []
        }"#;

        let dto: PredictEditsRequestDto = serde_json::from_str(json).unwrap();

        assert_eq!(dto.diagnostic_groups.len(), 0);
    }

    #[test]
    fn test_predict_edits_request_dto_multiple_diagnostic_groups() {
        let json = r#"{
            "input_events": "test",
            "input_excerpt": "code",
            "diagnostic_groups": [
                {"type": "error", "message": "error 1"},
                {"type": "warning", "message": "warning 1"}
            ]
        }"#;

        let dto: PredictEditsRequestDto = serde_json::from_str(json).unwrap();

        assert_eq!(dto.diagnostic_groups.len(), 2);
    }

    #[test]
    fn test_predict_edits_request_dto_clone() {
        let dto1 = PredictEditsRequestDto {
            input_events: Some("events".to_string()),
            input_excerpt: Some("excerpt".to_string()),
            outline: None,
            speculated_output: None,
            can_collect_data: false,
            diagnostic_groups: vec![],
        };

        let dto2 = dto1.clone();

        assert_eq!(dto1.input_events, dto2.input_events);
        assert_eq!(dto1.input_excerpt, dto2.input_excerpt);
    }

    #[test]
    fn test_predict_edits_request_dto_debug() {
        let dto = PredictEditsRequestDto {
            input_events: Some("test".to_string()),
            input_excerpt: Some("code".to_string()),
            outline: None,
            speculated_output: None,
            can_collect_data: true,
            diagnostic_groups: vec![],
        };

        let debug_str = format!("{:?}", dto);
        assert!(debug_str.contains("test"));
        assert!(debug_str.contains("code"));
    }
}
