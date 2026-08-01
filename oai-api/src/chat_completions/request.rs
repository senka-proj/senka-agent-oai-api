//! chat_completions/request.rs
//! 

use serde::{Serialize, Deserialize};

/// request to the server
#[derive(Serialize, Deserialize)]
#[derive(PartialEq, Debug)]
pub struct Request {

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
#[derive(PartialEq, Debug)]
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
#[derive(PartialEq, Debug)]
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

/// the reasoning setting of the *next response*
#[derive(Serialize, Deserialize)]
#[derive(PartialEq, Debug)]
pub enum ReasoningSetting {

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
