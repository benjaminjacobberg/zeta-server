use derive_new::new;
use serde::{Deserialize, Serialize};

/// DTO for outgoing prediction responses to Zed
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, new)]
pub struct PredictEditsResponseDto {
    pub output_excerpt: String,
    pub request_id: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_predict_edits_response_dto_new() {
        let dto = PredictEditsResponseDto::new(
            "fn main() { println!(\"Hello\"); }".to_string(),
            "abc123".to_string(),
        );

        assert_eq!(dto.output_excerpt, "fn main() { println!(\"Hello\"); }");
        assert_eq!(dto.request_id, "abc123");
    }

    #[test]
    fn test_predict_edits_response_dto_serialize() {
        let dto = PredictEditsResponseDto {
            output_excerpt: "test code".to_string(),
            request_id: "test-id-123".to_string(),
        };

        let json = serde_json::to_string(&dto).unwrap();

        assert!(json.contains("test code"));
        assert!(json.contains("test-id-123"));
        assert!(json.contains("output_excerpt"));
        assert!(json.contains("request_id"));
    }

    #[test]
    fn test_predict_edits_response_dto_serialize_pretty() {
        let dto = PredictEditsResponseDto {
            output_excerpt: "code".to_string(),
            request_id: "id".to_string(),
        };

        let json = serde_json::to_string_pretty(&dto).unwrap();

        assert!(json.contains("\"output_excerpt\""));
        assert!(json.contains("\"request_id\""));
        assert!(json.contains("\"code\""));
        assert!(json.contains("\"id\""));
    }

    #[test]
    fn test_predict_edits_response_dto_empty_output() {
        let dto = PredictEditsResponseDto::new(String::new(), "id123".to_string());

        assert_eq!(dto.output_excerpt, "");
        assert_eq!(dto.request_id, "id123");
    }

    #[test]
    fn test_predict_edits_response_dto_multiline_output() {
        let output = "fn main() {\n    println!(\"Line 1\");\n    println!(\"Line 2\");\n}";
        let dto = PredictEditsResponseDto::new(output.to_string(), "id".to_string());

        assert!(dto.output_excerpt.contains('\n'));
        assert!(dto.output_excerpt.contains("Line 1"));
        assert!(dto.output_excerpt.contains("Line 2"));
    }

    #[test]
    fn test_predict_edits_response_dto_clone() {
        let dto1 = PredictEditsResponseDto {
            output_excerpt: "output".to_string(),
            request_id: "req123".to_string(),
        };

        let dto2 = dto1.clone();

        assert_eq!(dto1, dto2);
        assert_eq!(dto1.output_excerpt, dto2.output_excerpt);
        assert_eq!(dto1.request_id, dto2.request_id);
    }

    #[test]
    fn test_predict_edits_response_dto_debug() {
        let dto = PredictEditsResponseDto {
            output_excerpt: "test output".to_string(),
            request_id: "test-request-id".to_string(),
        };

        let debug_str = format!("{:?}", dto);
        assert!(debug_str.contains("test output"));
        assert!(debug_str.contains("test-request-id"));
    }

    #[test]
    fn test_predict_edits_response_dto_equality() {
        let dto1 = PredictEditsResponseDto::new("output".to_string(), "id1".to_string());
        let dto2 = PredictEditsResponseDto::new("output".to_string(), "id1".to_string());
        let dto3 = PredictEditsResponseDto::new("output".to_string(), "id2".to_string());

        assert_eq!(dto1, dto2);
        assert_ne!(dto1, dto3);
    }

    #[test]
    fn test_predict_edits_response_dto_roundtrip() {
        let original = PredictEditsResponseDto {
            output_excerpt: "fn test() {}".to_string(),
            request_id: "abc-def-123".to_string(),
        };

        let json = serde_json::to_string(&original).unwrap();
        let deserialized: PredictEditsResponseDto = serde_json::from_str(&json).unwrap();

        assert_eq!(original, deserialized);
    }

    #[test]
    fn test_predict_edits_response_dto_special_characters() {
        let dto = PredictEditsResponseDto {
            output_excerpt: "code with \"quotes\" and 'apostrophes'".to_string(),
            request_id: "id-with-dashes".to_string(),
        };

        let json = serde_json::to_string(&dto).unwrap();
        let deserialized: PredictEditsResponseDto = serde_json::from_str(&json).unwrap();

        assert_eq!(dto, deserialized);
    }
}
