//! chat_completions/request.rs
//! 

use serde::{Serialize, Deserialize};

/// request to the server
#[derive(Serialize, Deserialize)]
pub struct Response {

    /// model name
    pub model: String,

    /// messages
    pub messages: Vec<Message>,

    /// thinking settings
    pub thinking_setting: ReasoningSetting,

    /// streamed response
    pub stream: bool

}

/// a single message
#[derive(Serialize, Deserialize)]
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
pub enum MessageRole {

    System,

    User,

    Assistant,

    Tool,

}

/// the reasoning setting of the *next response*
#[derive(Serialize, Deserialize)]
pub enum ReasoningSetting {

    /// disable thinking
    Disabled,

    Low,

    High,

    XHigh,

    Max
    
}
