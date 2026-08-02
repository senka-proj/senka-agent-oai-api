//! chat_completions/request.rs
//! 

use serde::{Deserialize, Serialize};

/// request to the server
#[derive(Serialize, Deserialize)]
#[derive(PartialEq, Debug)]
pub struct Request {

    /// model name
    pub model: String,

    /// messages
    pub messages: Vec<Message>,

    /// thinking level
    pub thinking_level: ThinkingLevel,

    /// streamed response
    pub stream: bool,
    
}


/// a single message
#[derive(Serialize, Deserialize)]
#[derive(PartialEq, Debug, Clone)]
pub struct Message {

    /// role
    pub role: MessageRole,

    /// content of message
    pub content: String,

    /// reasoning content of message ( CoT )
    /// OPTIONAL
    pub reasoning_content: Option<String>,

}


/// the sender role of certain message
#[derive(Deserialize)]
#[derive(PartialEq, Debug, Clone, Copy)]
pub enum MessageRole {

    #[serde(alias = "system")]
    System,
    
    #[serde(alias = "user")]
    User,

    #[serde(alias = "assistant")]
    Assistant,

    #[serde(alias = "tool")]
    Tool,

}

pub(crate) fn message_role_to_lowercase_str(role: &MessageRole) -> &'static str {
    match *role {
        MessageRole::System => "system",
        MessageRole::Assistant => "assistant",
        MessageRole::User => "user",
        MessageRole::Tool => "tool", 
    }
}


impl Serialize for MessageRole {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer
    {
        let lower_case_value = message_role_to_lowercase_str(self);
        serializer.serialize_str(lower_case_value)
    }
}


/// the thinking level of the *next response*
#[derive(Serialize, Deserialize)]
#[derive(PartialEq, Debug, Clone, Copy)]
pub enum ThinkingLevel {

    /// disable thinking
    #[serde(alias = "disabled")] 
    Disabled,

    #[serde(alias = "low")]
    Low,

    #[serde(alias = "high")]
    High,

    #[serde(alias = "xhigh")]
    XHigh,
    
    #[serde(alias = "max")]
    Max
    
}
