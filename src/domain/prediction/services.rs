use super::{entities::EditContext, value_objects::Prompt};

/// Domain service for building prompts from edit context
#[derive(Clone)]
pub struct PromptBuilder {
    template: String,
}

impl PromptBuilder {
    /// Create a new PromptBuilder with the default template
    pub fn new() -> Self {
        Self {
            template: r#"### Instruction:
You are a code completion assistant and your task is to analyze user edits and then rewrite an excerpt that the user provides, suggesting the appropriate edits within the excerpt, taking into account the cursor location.

### User Edits:

{}

### User Excerpt:

{}

### Response:
"#.to_string(),
        }
    }

    /// Build a prompt from the given edit context
    pub fn build_from_context(&self, context: &EditContext) -> Prompt {
        let content = self
            .template
            .replacen("{}", context.input_events(), 1)
            .replacen("{}", context.input_excerpt(), 1);

        Prompt::new(content)
    }
}

impl Default for PromptBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prompt_builder_new() {
        let builder = PromptBuilder::new();
        assert!(builder.template.contains("Instruction"));
        assert!(builder.template.contains("User Edits"));
        assert!(builder.template.contains("User Excerpt"));
    }

    #[test]
    fn test_prompt_builder_default() {
        let builder = PromptBuilder::default();
        assert!(builder.template.contains("Instruction"));
    }

    #[test]
    fn test_build_from_context_with_content() {
        let builder = PromptBuilder::new();
        let context = EditContext::new(
            Some("User typed: hello world".to_string()),
            Some("fn main() {\n    // cursor here\n}".to_string()),
            None,
        );

        let prompt = builder.build_from_context(&context);

        assert!(prompt.content().contains("User typed: hello world"));
        assert!(prompt.content().contains("fn main() {"));
        assert!(prompt.content().contains("cursor here"));
    }

    #[test]
    fn test_build_from_context_empty() {
        let builder = PromptBuilder::new();
        let context = EditContext::new(None, None, None);

        let prompt = builder.build_from_context(&context);

        // Should still have the template structure
        assert!(prompt.content().contains("### Instruction:"));
        assert!(prompt.content().contains("### User Edits:"));
        assert!(prompt.content().contains("### User Excerpt:"));
    }

    #[test]
    fn test_build_from_context_only_events() {
        let builder = PromptBuilder::new();
        let context = EditContext::new(Some("typed: test".to_string()), None, None);

        let prompt = builder.build_from_context(&context);

        assert!(prompt.content().contains("typed: test"));
    }

    #[test]
    fn test_build_from_context_only_excerpt() {
        let builder = PromptBuilder::new();
        let context = EditContext::new(None, Some("fn test() {}".to_string()), None);

        let prompt = builder.build_from_context(&context);

        assert!(prompt.content().contains("fn test() {}"));
    }

    #[test]
    fn test_prompt_builder_clone() {
        let builder1 = PromptBuilder::new();
        let builder2 = builder1.clone();

        let context = EditContext::new(
            Some("events".to_string()),
            Some("excerpt".to_string()),
            None,
        );

        let prompt1 = builder1.build_from_context(&context);
        let prompt2 = builder2.build_from_context(&context);

        assert_eq!(prompt1.content(), prompt2.content());
    }

    #[test]
    fn test_prompt_structure() {
        let builder = PromptBuilder::new();
        let context = EditContext::new(
            Some("edit1".to_string()),
            Some("excerpt1".to_string()),
            None,
        );

        let prompt = builder.build_from_context(&context);
        let content = prompt.content();

        // Check that sections appear in order
        let instruction_pos = content.find("### Instruction:").unwrap();
        let edits_pos = content.find("### User Edits:").unwrap();
        let excerpt_pos = content.find("### User Excerpt:").unwrap();
        let response_pos = content.find("### Response:").unwrap();

        assert!(instruction_pos < edits_pos);
        assert!(edits_pos < excerpt_pos);
        assert!(excerpt_pos < response_pos);
    }

    #[test]
    fn test_multiple_braces_replacement() {
        let builder = PromptBuilder::new();
        let context = EditContext::new(
            Some("first replacement".to_string()),
            Some("second replacement".to_string()),
            None,
        );

        let prompt = builder.build_from_context(&context);
        let content = prompt.content();

        // Check that both replacements occurred
        assert!(content.contains("first replacement"));
        assert!(content.contains("second replacement"));

        // Original {} should be replaced
        assert_eq!(content.matches("{}").count(), 0);
    }
}
