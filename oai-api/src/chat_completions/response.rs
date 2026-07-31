//! chat_completions/response.rs
//! 

use serde::{Serialize, Deserialize};
use super::request::{Message};


#[derive(Serialize, Deserialize)]
/// basic response from the server
struct BaseResponse {

    /// the creating time of the response
    /// in unix timestamp
    created: String,

    /// choices
    /// actually i don't know the root reason why it is designed as as vec.
    // choices: Vec<>,
    choices: Vec<ResponseChoice>,

}


#[derive(Serialize, Deserialize)]
/// raw response from the server
struct RawResponse {

    #[serde(flatten)]
    base: BaseResponse,

    usage: RawResponseUsage,

}


#[derive(Serialize, Deserialize)]
/// a clearer response
pub struct Response {

    #[serde(flatten)]
    base: BaseResponse,

    usage: ResponseUsage,

}


#[derive(Serialize, Deserialize)]
pub struct ResponseChoice {

    /// actually i don't know what is it
    index: u32,

    /// message
    message: Message,

}


#[derive(Serialize, Deserialize)]
/// basic structure of response
struct BaseResponseUsage {

    /// amount of input tokens
    prompt_tokens: u32,

    /// amount of output tokens
    completions_tokens: u32,

    /// total amount of tokens
    total_tokens: u32,

    /// i don't know what is it
    prompt_cache_hit_tokens: u32,

    /// amount of uncached(missed) tokens
    prompt_cache_miss_tokens: u32,

}


#[derive(Serialize, Deserialize)]
/// raw structure of response usage back from server
struct RawResponseUsage {

    #[serde(flatten)]
    base: BaseResponseUsage,

    response_prompt_tokens_details: ResponsePromptTokensDetails,

    completion_tokens_details: ResponseCompletionTokensDetails,

}


#[derive(Serialize, Deserialize)]
/// a clearer structure of response usage
pub struct ResponseUsage {

    #[serde(flatten)]
    base: BaseResponseUsage,

    /// amount of cached tokens
    cached_tokens: u32,

    /// amount of CoT tokens
    reasoning_tokens: u32

}


#[derive(Serialize, Deserialize)]
/// origin structure of cached_tokens field
struct ResponsePromptTokensDetails {

    cached_tokens: u32,

}


#[derive(Serialize, Deserialize)]
/// origin structure of reasoning_tokens field
struct ResponseCompletionTokensDetails {

    reasoning_tokens: u32

}


impl From<RawResponseUsage> for ResponseUsage {
    fn from(value: RawResponseUsage) -> Self {
        Self {
            base: value.base,
            cached_tokens: value.response_prompt_tokens_details.cached_tokens,
            reasoning_tokens: value.completion_tokens_details.reasoning_tokens,
        }
    }
}

impl From<RawResponse> for Response {
    fn from(value: RawResponse) -> Self {
        Self {
            base: value.base,
            usage: value.usage.into(),
        }
    }
}