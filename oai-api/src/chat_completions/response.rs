//! chat_completions/response.rs

use serde::{Serialize, Deserialize, Deserializer};
use super::request::Message;


#[derive(Serialize, Deserialize, PartialEq, Debug)]
/// basic response from the server
pub struct BaseResponse {

    /// response id
    id: String,

    /// response type
    object: String,

    /// the creating time of the response
    /// in unix timestamp
    pub created: u64,

    /// the model used for this response
    pub model: String,

    /// choices
    pub choices: Vec<ResponseChoice>,

}


#[derive(Serialize, Deserialize, PartialEq, Debug)]
/// raw response from the server
struct RawResponse {

    #[serde(flatten)]
    base: BaseResponse,

    usage: RawResponseUsage,

}


#[derive(Serialize, PartialEq, Debug)]
/// a clearer response
pub struct Response {

    #[serde(flatten)]
    pub base: BaseResponse,

    pub usage: ResponseUsage,

}

impl Response {
    pub fn get_message(&self) -> &Message {
        &self.base.choices[0].message 
    }
}

/// custom deserialization: deserialize via `RawResponse` then convert via `From`.
impl<'de> Deserialize<'de> for Response {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where D: Deserializer<'de> {
        let raw = RawResponse::deserialize(deserializer)?;
        Ok(raw.into())
    }
}


#[derive(Serialize, Deserialize, PartialEq, Debug)]
pub struct ResponseChoice {

    /// index of this choice
    pub index: u32,

    /// the message
    pub message: Message,

}


#[derive(Serialize, Deserialize, PartialEq, Debug)]
/// basic structure of response usage
pub struct BaseResponseUsage {

    /// amount of input tokens
    pub prompt_tokens: u32,

    /// amount of output tokens
    pub completion_tokens: u32,

    /// total amount of tokens
    pub total_tokens: u32,

    /// cached input tokens (cache hit)
    pub prompt_cache_hit_tokens: u32,

    /// amount of uncached (missed) tokens
    pub prompt_cache_miss_tokens: u32,

}


#[derive(Serialize, Deserialize, PartialEq, Debug)]
/// raw structure of response usage back from server
struct RawResponseUsage {

    #[serde(flatten)]
    base: BaseResponseUsage,

    prompt_tokens_details: ResponsePromptTokensDetails,

    completion_tokens_details: ResponseCompletionTokensDetails,

}


#[derive(Serialize, Deserialize, PartialEq, Debug)]
/// a clearer structure of response usage
pub struct ResponseUsage {

    #[serde(flatten)]
    pub base: BaseResponseUsage,

    /// amount of cached tokens
    pub cached_tokens: u32,

    /// amount of CoT (reasoning) tokens
    pub reasoning_tokens: u32,

}


#[derive(Serialize, Deserialize, PartialEq, Debug)]
/// origin structure of cached_tokens field
struct ResponsePromptTokensDetails {

    cached_tokens: u32,

}


#[derive(Serialize, Deserialize, PartialEq, Debug)]
/// origin structure of reasoning_tokens field
struct ResponseCompletionTokensDetails {

    reasoning_tokens: u32,

}


impl From<RawResponseUsage> for ResponseUsage {
    fn from(value: RawResponseUsage) -> Self {
        Self {
            base: value.base,
            cached_tokens: value.prompt_tokens_details.cached_tokens,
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
