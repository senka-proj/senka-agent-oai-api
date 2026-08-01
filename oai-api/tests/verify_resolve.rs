//! tests/verify_resolve.rs
#[cfg(test)]
mod verify_resolve_test {
    use oai_api::chat_completions::request::{self, Message};
    use oai_api::chat_completions::response::Response;


    #[tokio::test]
    async fn verify_resolve_request() {

        let request1_str = r##"
        {
            "model": "deepseek-v4-flash",
            "messages": [
                {
                    "role": "system",
                    "content": "you are a helpful assistant."
                },
                {
                    "role": "user",
                    "content": "how's today's weather?"
                }
            ],
            "thinking_setting": "xhigh",
            "stream": false
        }
        "##;

        let request1: request::Request = serde_json::from_str(request1_str).unwrap();

        assert_eq!(request1.model, "deepseek-v4-flash");
        let messages = request1.messages;
        assert_eq!(messages[0],
            Message {
                role: request::MessageRole::System,
                content: "you are a helpful assistant.".to_string(),
                reasoning_content: None,
            }
        );
        assert_eq!(request1.thinking_setting, request::ReasoningSetting::XHigh);
        assert_eq!(request1.stream, false);


    }


    #[tokio::test]
    async fn verify_resolve_response() {

        let response_str = r##"
        {
          "id": "a62a657a-7b43-4fc8-9983-1f2eda6b25d3",
          "object": "chat.completion",
          "created": 1785547723,
          "model": "deepseek-v4-flash",
          "choices": [
            {
              "index": 0,
              "message": {
                "role": "assistant",
                "content": "Hello! How can I help you today?",
                "reasoning_content": "The user just said \"Hello!\" This is a simple greeting. I should respond in a friendly and open manner, perhaps asking how I can help them today. Keep it warm and inviting."
              },
              "logprobs": null,
              "finish_reason": "stop"
            }
          ],
          "usage": {
            "prompt_tokens": 91,
            "completion_tokens": 48,
            "total_tokens": 139,
            "prompt_tokens_details": {
              "cached_tokens": 0
            },
            "completion_tokens_details": {
              "reasoning_tokens": 38
            },
            "prompt_cache_hit_tokens": 0,
            "prompt_cache_miss_tokens": 91
          },
          "system_fingerprint": "fp_a18b46594c_prod0820_fp8_kvcache_20260402"
        }
        "##;

        let response: Response = serde_json::from_str(response_str).unwrap();

        // -- base response --
        assert_eq!(response.base.model, "deepseek-v4-flash");
        assert_eq!(response.base.choices.len(), 1);

        let choice = &response.base.choices[0];
        assert_eq!(choice.index, 0);
        assert_eq!(choice.message.role, request::MessageRole::Assistant);
        assert_eq!(choice.message.content, "Hello! How can I help you today?");
        assert!(choice.message.reasoning_content.is_some());
        assert!(choice.message.reasoning_content.as_ref().unwrap().contains("Hello!"));

        // -- usage --
        let usage = &response.usage;
        assert_eq!(usage.base.prompt_tokens, 91);
        assert_eq!(usage.base.completion_tokens, 48);
        assert_eq!(usage.base.total_tokens, 139);
        assert_eq!(usage.base.prompt_cache_hit_tokens, 0);
        assert_eq!(usage.base.prompt_cache_miss_tokens, 91);
        assert_eq!(usage.cached_tokens, 0);
        assert_eq!(usage.reasoning_tokens, 38);

    }

}

