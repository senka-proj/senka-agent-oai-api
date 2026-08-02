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
#[derive(Serialize, Deserialize)]
#[derive(PartialEq, Debug, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum MessageRole {

    System,

    User,

    Assistant,

    Tool,

}


/// the thinking level of the *next response*
#[derive(Serialize, Deserialize)]
#[derive(PartialEq, Debug, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum ThinkingLevel {

    /// disable thinking
    Disabled,

    Low,

    High,

    XHigh,
    
    Max
    
}
