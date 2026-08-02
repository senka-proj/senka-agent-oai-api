//! chat_completions/request.rs
//! 

use serde::{Deserialize, Serialize};

use crate::tool::{ToolDefinition, ToolCall};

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

    /// tools
    pub tools: Vec<ToolDefinition>,
    
}


/// a single message
#[derive(Serialize, Deserialize)]
#[derive(PartialEq, Debug, Clone)]
#[derive(bon::Builder)]
pub struct Message {

    /// role
    pub role: MessageRole,

    /// content of message
    pub content: String,

    /// reasoning content of message ( CoT )
    #[serde(skip_serializing_if = "Option::is_none")] 
    pub reasoning_content: Option<String>,

    /// tool calls
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,

    /// tool call id
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,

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
