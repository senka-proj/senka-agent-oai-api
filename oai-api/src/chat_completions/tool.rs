//! chat_completions/tool.rs
//!

use std::sync::Arc;
use std::{clone, future::Future};
use std::pin::Pin;
use serde::{Serialize, Deserialize};
use std::collections::HashMap;


#[derive(Serialize, Deserialize)]
#[derive(PartialEq, Debug, Clone)]
pub struct ToolDefinition {
    
    pub r#type: String,

    pub function: FunctionDefinition,

}


#[derive(Serialize, Deserialize)]
#[derive(PartialEq, Debug, Clone)]
pub struct FunctionDefinition {

    pub name: String,

    pub description: String,

    pub parameters: ParametersDefinition,

}


#[derive(Serialize, Deserialize)]
#[derive(PartialEq, Debug, Clone)]
pub struct ParametersDefinition {

    pub r#type: String,

    pub properties: HashMap<String, PropertyDefinition>,

    pub required: Vec<String>,

}


#[derive(Serialize, Deserialize)]
#[derive(PartialEq, Debug, Clone)]
pub struct PropertyDefinition {

    pub r#type: String,

    pub description: String,

}


pub trait Tool: Send + Sync {

    fn definition(&self) -> ToolDefinition;

    fn call(
        &self,
        args: serde_json::Value,
    ) -> Pin<Box<dyn Future<Output = Result<serde_json::Value, ToolError>> + Send + '_>>;

}


#[derive(Debug)]
pub enum ToolError {

    ArgsParseError(String),

    ExecutionError(String),

    ResultSerializeError(String),

}


impl std::fmt::Display for ToolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}


impl std::error::Error for ToolError {}


/// tool calls that *need to be executed in client-side*
// #[derive(bon::Builder)]
#[derive(Serialize, Deserialize)]
#[derive(PartialEq, Debug, Clone)]
pub struct ToolCall {

    /// tool call id
    pub id: String,

    /// type; default to `function`
    pub r#type: String,

    /// information about how the method would be calling
    pub function: ToolCallFunction,

}


/// information about how the function would be calling
#[derive(Serialize, Deserialize)]
#[derive(PartialEq, Debug, Clone)]
pub struct ToolCallFunction {

    /// name of function to call
    pub name: String,

    /// arguments *IN JSON FORMAT*
    pub arguments: String,

}


impl ToolCallFunction {
    pub fn get_arguments_parsed(&self) -> serde_json::Result<serde_json::Value> {
        serde_json::from_str(&self.arguments)
    }
}
