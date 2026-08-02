//! chat_completions/tool.rs
//! 

use serde::{Deserialize, Serialize};


/// tools for llm to invoke
#[derive(Serialize, Deserialize)]
pub struct Tool {

    /// tool name
    /// - according to openai:
    /// - must be a-z, A-Z, 0-9, underscores and dashes allowed
    /// - max length is 64
    pub name: String,

    /// description of tool
    pub description: String,

    /// params of tool
    pub parameters: Vec<ToolParameter>,

    /// tool to invoke

}


/// parameters of tool
#[derive(Serialize, Deserialize)]
pub struct ToolParameter {

    /// param name
    pub name: String,

    /// param type
    pub t: ToolParameterType,

    /// param description
    pub description: String,

}


#[derive(Serialize, Deserialize)]
pub enum ToolParameterType {

    /// TODO: IDK how to define a *object*
    #[serde(alias = "object")]
    Object,

    #[serde(alias = "array")]
    Array,

    #[serde(alias = "string")]
    String,

    #[serde(alias = "number")]
    Number,

    #[serde(alias = "boolean")]
    Boolean,

    #[serde(alias = "null")]
    Null,

}

