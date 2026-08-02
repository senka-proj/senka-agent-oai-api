// use std::{error::Error, sync::{Arc, Mutex, MutexGuard, PoisonError}, time::Duration};
use std::{time::Duration};

///! chat_completions/client.rs

use reqwest::Client;
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderName};
use bon::Builder;

use crate::chat_completions::{request::{Message, Request, ThinkingLevel}, response::Response};


/// builder for chat completions client
#[derive(Builder)]
#[derive(Clone)]
pub struct ChatCompletionsClient {

    /// base url
    pub base_url: String,

    /// api key
    pub api_key: String,
    
    /// timeout to connect to the server & receive response
    /// default to 10 seconds
    #[builder(default = Duration::from_secs(10))]
    pub timeout: Duration,

    /// max retries time to connect to the server & receive response
    /// default to 5 times
    #[builder(default = 5)]
    pub max_retries: u8,

    /// network client
    #[builder(default = Client::new())]
    client: Client,

    /// headers
    #[builder(default = HeaderMap::new())]
    headers: HeaderMap,

}
    
fn parse_to_body_str(content: &InferenceContent) -> String {
    let request = Request {
        model: content.model.clone(),
        messages: content.messages.clone(),
        thinking_level: content.thinking_level,
        stream: content.stream,        
    };
        
    serde_json::to_string(&request).unwrap()
} 


impl ChatCompletionsClient {

    /// push `CONTENT_TYPE` and `AUTHORIZATION` header into request
    /// **CALL IT IN THE END OF CHAINED CALLING**
    pub fn initialize(mut self) -> Self {
        self.headers.insert(CONTENT_TYPE, "application/json".parse().unwrap());
        self.headers.insert(AUTHORIZATION, format!("Bearer {}", &self.api_key).parse().unwrap());
        self
    }

    pub fn add_header(&mut self, k: HeaderName, v: String) {
        self.headers.insert(k, v.parse().unwrap());
    }

    pub async fn send(&self, content: &InferenceContent) -> Response {

        let resp = self.client.post(self.base_url.clone())
            .headers(self.headers.clone())
            .body(parse_to_body_str(content))
            .send()
            .await
            .unwrap()
        ;
        let status = resp.status();
        let text = resp.text().await.unwrap();
    
        println!("resp status: {}", status);
        println!("resp text: {}", text);

        serde_json::from_str(&text).unwrap()
    }

}


/// information about the llm run
#[derive(Builder)]
pub struct InferenceContent {

    model: String,

    #[builder(default = vec![])]
    messages: Vec<Message>,

    #[builder(default = ThinkingLevel::Max)]
    thinking_level: ThinkingLevel,

    #[builder(default = false)]
    stream: bool

}


impl InferenceContent {

    pub fn get_messages(&self) -> &Vec<Message> {
        &self.messages
    }

    pub fn add_message(&mut self, new: Message) {
        self.messages.push(new);
    }

}

