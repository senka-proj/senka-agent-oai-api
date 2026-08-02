//! integration tests for `#[as_tool]` macro

use oai_api_macros::as_tool;
use oai_api::tool::Tool;

// -- basic tool: integers --
#[as_tool]
/// Add two numbers together
async fn add(
    #[arg(desc = "the first number")]
    a: u32,
    #[arg(desc = "the second number")]
    b: u32,
) -> u32 {
    a + b
}

// -- tool with optional arg --
#[as_tool]
/// Greet someone, optionally with a title
async fn greet(
    #[arg(desc = "person's name")]
    name: String,
    #[arg(desc = "optional title")]
    title: Option<String>,
) -> String {
    match title {
        Some(t) => format!("{} {}", t, name),
        None => format!("Hello, {}", name),
    }
}

// -- tool with multi-line doc comment --
#[as_tool]
/// Check the weather for a given city.
/// Returns a brief summary of current conditions.
async fn weather(
    #[arg(desc = "city name")]
    city: String,
) -> String {
    format!("Sunny in {}", city)
}

// -- tool with bool + float params --
#[as_tool]
/// Set threshold with options
async fn configure(
    #[arg(desc = "whether to enable")]
    enabled: bool,
    #[arg(desc = "threshold value")]
    threshold: f64,
    #[arg(desc = "optional offset")]
    offset: Option<f64>,
) -> String {
    format!("enabled={}, threshold={}, offset={:?}", enabled, threshold, offset)
}


#[cfg(test)]
mod tests {
    use super::*;

    // ===================== definition() — basic =====================

    #[test]
    fn definition_has_tool_type() {
        let tool = add_tool();
        let def = tool.definition();
        assert_eq!(def.r#type, "function");
    }

    #[test]
    fn definition_has_parameters_type() {
        let tool = add_tool();
        let def = tool.definition();
        assert_eq!(def.function.parameters.r#type, "object");
    }

    #[test]
    fn definition_has_correct_name() {
        let tool = add_tool();
        let def = tool.definition();
        assert_eq!(def.function.name, "add");
    }

    #[test]
    fn definition_has_doc_description() {
        let tool = add_tool();
        let def = tool.definition();
        assert_eq!(def.function.description, "Add two numbers together");
    }

    // ===================== definition() — params =====================

    #[test]
    fn definition_has_params() {
        let tool = add_tool();
        let def = tool.definition();
        let props = &def.function.parameters.properties;
        assert_eq!(props.len(), 2);
        assert!(props.contains_key("a"));
        assert!(props.contains_key("b"));
        assert_eq!(props["a"].r#type, "number");
        assert_eq!(props["b"].r#type, "number");
    }

    #[test]
    fn definition_required_params() {
        let tool = add_tool();
        let def = tool.definition();
        let required = &def.function.parameters.required;
        assert_eq!(required.len(), 2);
        assert!(required.contains(&"a".to_string()));
        assert!(required.contains(&"b".to_string()));
    }

    #[test]
    fn optional_param_not_required() {
        let tool = greet_tool();
        let def = tool.definition();
        let required = &def.function.parameters.required;
        assert_eq!(required.len(), 1);
        assert!(required.contains(&"name".to_string()));
        assert!(!required.contains(&"title".to_string()));
    }

    // ===================== definition() — types =====================

    #[test]
    fn string_param_type() {
        let tool = greet_tool();
        let def = tool.definition();
        assert_eq!(def.function.parameters.properties["name"].r#type, "string");
    }

    #[test]
    fn bool_param_type() {
        let tool = configure_tool();
        let def = tool.definition();
        assert_eq!(def.function.parameters.properties["enabled"].r#type, "boolean");
    }

    #[test]
    fn float_param_type() {
        let tool = configure_tool();
        let def = tool.definition();
        assert_eq!(def.function.parameters.properties["threshold"].r#type, "number");
    }

    #[test]
    fn option_param_type_uses_inner() {
        let tool = greet_tool();
        let def = tool.definition();
        // Option<String> → "string"
        assert_eq!(def.function.parameters.properties["title"].r#type, "string");
    }

    #[test]
    fn option_float_param_type_uses_inner() {
        let tool = configure_tool();
        let def = tool.definition();
        // Option<f64> → "number"
        assert_eq!(def.function.parameters.properties["offset"].r#type, "number");
    }

    // ===================== definition() — multi-line doc =====================

    #[test]
    fn multi_line_doc_concatenated() {
        let tool = weather_tool();
        let def = tool.definition();
        assert_eq!(
            def.function.description,
            "Check the weather for a given city.\nReturns a brief summary of current conditions."
        );
    }

    #[test]
    fn greet_description() {
        let tool = greet_tool();
        let def = tool.definition();
        assert_eq!(def.function.description, "Greet someone, optionally with a title");
    }

    // ===================== call() — success =====================

    #[tokio::test]
    async fn call_tool_success() {
        let tool = add_tool();
        let args = serde_json::json!({"a": 3, "b": 4});
        let result = tool.call(args).await.unwrap();
        assert_eq!(result, serde_json::json!(7));
    }

    #[tokio::test]
    async fn call_tool_with_optional() {
        let tool = greet_tool();
        let args = serde_json::json!({"name": "Alice"});
        let result = tool.call(args).await.unwrap();
        assert_eq!(result, serde_json::json!("Hello, Alice"));

        let args2 = serde_json::json!({"name": "Alice", "title": "Dr."});
        let result2 = tool.call(args2).await.unwrap();
        assert_eq!(result2, serde_json::json!("Dr. Alice"));
    }

    #[tokio::test]
    async fn call_tool_bool_and_float() {
        let tool = configure_tool();
        let args = serde_json::json!({"enabled": true, "threshold": 0.75});
        let result = tool.call(args).await.unwrap();
        assert_eq!(result, serde_json::json!("enabled=true, threshold=0.75, offset=None"));

        // with optional offset
        let args2 = serde_json::json!({"enabled": false, "threshold": 1.5, "offset": 0.1});
        let result2 = tool.call(args2).await.unwrap();
        assert_eq!(result2, serde_json::json!("enabled=false, threshold=1.5, offset=Some(0.1)"));
    }

    // ===================== call() — error =====================

    #[tokio::test]
    async fn call_tool_bad_args() {
        let tool = add_tool();
        // "a" is a string, not a number
        let args = serde_json::json!({"a": "not_a_number", "b": 4});
        let result = tool.call(args).await;
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("ArgsParseError"), "expected ArgsParseError, got: {err}");
    }

    #[tokio::test]
    async fn call_tool_missing_required_arg() {
        let tool = add_tool();
        // missing "b"
        let args = serde_json::json!({"a": 3});
        let result = tool.call(args).await;
        assert!(result.is_err());
    }

    // ===================== original function survives =====================

    #[tokio::test]
    async fn original_function_still_works() {
        let result = add(10, 20).await;
        assert_eq!(result, 30);
    }

    #[tokio::test]
    async fn greet_original_still_works() {
        let result = greet("Bob".into(), Some("Mr.".into())).await;
        assert_eq!(result, "Mr. Bob");
    }

    // ===================== factory fn =====================

    #[test]
    fn factory_returns_arc_dyn_tool() {
        let tool: std::sync::Arc<dyn Tool> = add_tool();
        let def = tool.definition();
        assert_eq!(def.function.name, "add");
    }
}
