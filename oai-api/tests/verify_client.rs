#[cfg(test)]
mod tests {
    use oai_api::chat_completions::{client::{ChatCompletionsClient, InferenceContent}, request::{Message, MessageRole}};


    #[tokio::test]
    async fn resolve_response_from_deepseek() {

        let base_url = "https://api.deepseek.com/chat/completions".to_string();
        let api_key = "sk-xxx".to_string();

        let client = ChatCompletionsClient::builder()
            .base_url(base_url)
            .api_key(api_key)
            .build()
            .initialize()
        ;            

        let inference_content = InferenceContent::builder()
            .model("deepseek-v4-flash".into())
            .messages(vec![
                Message {
                    role: MessageRole::System,
                    content: "you are a helpful assistant.\ncurrently it's 2026-08-02 09:30 in Asia, Shanghai.".into(),
                    reasoning_content: None
                },
                Message {
                    role: MessageRole::User,
                    content: "what time is it now bro.".into(),
                    reasoning_content: None
                }
            ])
            .build()
        ;

        let resp = client.send(&inference_content).await;
        let msg = resp.get_message();

        assert_eq!(msg.role, MessageRole::Assistant);
        assert_eq!(msg.reasoning_content, Some("idk".into()));
        assert_eq!(msg.content, "idk");

    }

}