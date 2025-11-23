use derive_new::new;
use uuid::Uuid;

/// Value object representing a unique prediction request identifier
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestId(String);

impl RequestId {
    /// Generate a new unique request ID
    pub fn generate() -> Self {
        Self(Uuid::new_v4().to_string().replace("-", ""))
    }

    /// Get the ID as a string slice
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<RequestId> for String {
    fn from(id: RequestId) -> String {
        id.0
    }
}

/// Value object representing a prompt for code generation
#[derive(Debug, Clone, new)]
pub struct Prompt {
    content: String,
}

impl Prompt {
    /// Get the prompt content as a string slice
    pub fn content(&self) -> &str {
        &self.content
    }
}

impl From<Prompt> for String {
    fn from(prompt: Prompt) -> String {
        prompt.content
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_request_id_generate() {
        let id1 = RequestId::generate();
        let id2 = RequestId::generate();

        // Each generated ID should be unique
        assert_ne!(id1, id2);

        // ID should not contain hyphens (they're replaced)
        assert!(!id1.as_str().contains('-'));

        // ID should be 32 characters (UUID without hyphens)
        assert_eq!(id1.as_str().len(), 32);
    }

    #[test]
    fn test_request_id_as_str() {
        let id = RequestId::generate();
        let id_str = id.as_str();

        assert!(!id_str.is_empty());
        assert_eq!(id_str.len(), 32);
    }

    #[test]
    fn test_request_id_into_string() {
        let id = RequestId::generate();
        let id_str = id.as_str().to_string();
        let id_string: String = id.clone().into();

        assert_eq!(id_str, id_string);
    }

    #[test]
    fn test_prompt_new() {
        let content = "Test prompt content".to_string();
        let prompt = Prompt::new(content.clone());

        assert_eq!(prompt.content(), content);
    }

    #[test]
    fn test_prompt_content() {
        let content = "### Instruction:\nGenerate code".to_string();
        let prompt = Prompt::new(content.clone());

        assert_eq!(prompt.content(), content.as_str());
    }

    #[test]
    fn test_prompt_into_string() {
        let content = "Test content".to_string();
        let prompt = Prompt::new(content.clone());
        let prompt_string: String = prompt.into();

        assert_eq!(prompt_string, content);
    }

    #[test]
    fn test_prompt_empty() {
        let prompt = Prompt::new(String::new());
        assert_eq!(prompt.content(), "");
    }

    #[test]
    fn test_prompt_multiline() {
        let content = "Line 1\nLine 2\nLine 3".to_string();
        let prompt = Prompt::new(content.clone());

        assert_eq!(prompt.content(), content);
        assert!(prompt.content().contains('\n'));
    }
}
