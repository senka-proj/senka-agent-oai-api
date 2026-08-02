#[cfg(test)]
mod tests {

    use oai_api::chat_completions::{client::{ChatCompletionsClient, InferenceContent}, request::{Message, MessageRole}};
    use ::oai_api_macros::as_tool;
    use std::{collections::HashMap};


    #[as_tool]
    /// get today's weather
    async fn get_weather() -> String {
        "today is HEAVY RAINY".into()
    }


    #[tokio::test]
    async fn test_get_weather() {

        // 1. preparation

        let client = ChatCompletionsClient::builder()
            .base_url("https://api.deepseek.com/chat/completions".into())
            .api_key("sk-xxx".into())
            .build()
            .initialize()
        ;
    
        let mut tools = HashMap::new();
        let tools_mut_ref = &mut tools;
        tools_mut_ref.insert("get_weather".into(), get_weather_tool());
    
        let mut messages = vec![
            Message::builder()
                .role(MessageRole::System)
                .content("you are a helpful assistant.".into())
                .build(),                
            Message::builder()
                .role(MessageRole::User)
                .content("fetch today's weather".into())
                .build(),
        ];
        let messages_mut_ref = &mut messages;

        let content = InferenceContent::builder()
            .model("deepseek-v4-flash".into())
            .messages(messages_mut_ref.clone())
            .tools(tools_mut_ref.clone())
            .build()
        ;

        // ---
        // Turn 1
        // ---

        let resp1 = client.send(&content).await;
        let msg1 = resp1.get_message();
        let tc = &msg1.tool_calls.as_ref().unwrap()[0];

        assert_eq!(msg1.role, MessageRole::Assistant);
        assert!(msg1.tool_calls.is_some());
        assert!(msg1.tool_calls.as_ref().unwrap().len() == 1);
        assert!(tc.function.name == "get_weather");

        let exec_tool = tools_mut_ref.get("get_weather").unwrap();
        let argument_str = &tc.function.arguments;
        let argument = serde_json::from_str::<serde_json::Value>(&argument_str);
        let tool_resp = exec_tool.call(argument.unwrap()).await.unwrap();

        assert_eq!(tool_resp, serde_json::Value::String("today is HEAVY RAINY".into()));

        // ---
        // Turn 2
        // ---

        let mut messages2 = messages_mut_ref.clone();
        let message2_mut_ref = &mut messages2;
        message2_mut_ref.push(msg1.clone());
        message2_mut_ref.push(Message::builder()
            .role(MessageRole::Tool)
            .content(tool_resp.as_str().unwrap().to_string())
            .tool_call_id(tc.id.clone())
            .build()
        );

        let content2 = InferenceContent::builder()
            .model("deepseek-v4-flash".into())
            .messages(messages2)
            .build()
        ;

        let resp2 = client.send(&content2).await;
        let msg2 = resp2.get_message();

        assert!(msg2.role == MessageRole::Assistant);
        // assert_eq!("", format!("{}", msg2.content));
        eprintln!("{:?}", msg2.content);
        

    }

}