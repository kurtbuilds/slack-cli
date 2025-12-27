use crate::error::SlackError;
use reqwest::Client;
use serde::{Deserialize, Serialize};

const SLACK_API_BASE: &str = "https://slack.com/api";

pub struct SlackClient {
    client: Client,
    token: String,
}

#[derive(Debug, Serialize)]
struct PostMessageRequest<'a> {
    channel: &'a str,
    text: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    thread_ts: Option<&'a str>,
}

#[derive(Debug, Deserialize)]
pub struct SlackResponse<T> {
    pub ok: bool,
    pub error: Option<String>,
    #[serde(flatten)]
    pub data: Option<T>,
}

#[derive(Debug, Deserialize)]
pub struct PostMessageData {
    pub ts: String,
    pub channel: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Message {
    pub ts: String,
    pub text: Option<String>,
    pub user: Option<String>,
    pub bot_id: Option<String>,
    pub thread_ts: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct HistoryData {
    pub messages: Vec<Message>,
}

#[derive(Debug, Deserialize)]
pub struct RepliesData {
    pub messages: Vec<Message>,
}

impl SlackClient {
    pub fn new(token: String) -> Self {
        SlackClient {
            client: Client::new(),
            token,
        }
    }

    pub async fn post_message(
        &self,
        channel: &str,
        text: &str,
        thread_ts: Option<&str>,
    ) -> Result<PostMessageData, SlackError> {
        let request = PostMessageRequest {
            channel,
            text,
            thread_ts,
        };

        let response = self
            .client
            .post(format!("{}/chat.postMessage", SLACK_API_BASE))
            .bearer_auth(&self.token)
            .json(&request)
            .send()
            .await?;

        let slack_response: SlackResponse<PostMessageData> = response.json().await?;

        if slack_response.ok {
            slack_response
                .data
                .ok_or_else(|| SlackError::Api("No data in response".to_string()))
        } else {
            Err(SlackError::Api(
                slack_response.error.unwrap_or_else(|| "Unknown error".to_string()),
            ))
        }
    }

    pub async fn get_history(
        &self,
        channel: &str,
        oldest: Option<&str>,
        limit: u32,
    ) -> Result<Vec<Message>, SlackError> {
        let mut url = format!(
            "{}/conversations.history?channel={}&limit={}",
            SLACK_API_BASE, channel, limit
        );

        if let Some(ts) = oldest {
            url.push_str(&format!("&oldest={}", ts));
        }

        let response = self
            .client
            .get(&url)
            .bearer_auth(&self.token)
            .send()
            .await?;

        let slack_response: SlackResponse<HistoryData> = response.json().await?;

        if slack_response.ok {
            Ok(slack_response
                .data
                .map(|d| d.messages)
                .unwrap_or_default())
        } else {
            Err(SlackError::Api(
                slack_response.error.unwrap_or_else(|| "Unknown error".to_string()),
            ))
        }
    }

    pub async fn get_replies(
        &self,
        channel: &str,
        thread_ts: &str,
    ) -> Result<Vec<Message>, SlackError> {
        let url = format!(
            "{}/conversations.replies?channel={}&ts={}",
            SLACK_API_BASE, channel, thread_ts
        );

        let response = self
            .client
            .get(&url)
            .bearer_auth(&self.token)
            .send()
            .await?;

        let slack_response: SlackResponse<RepliesData> = response.json().await?;

        if slack_response.ok {
            Ok(slack_response
                .data
                .map(|d| d.messages)
                .unwrap_or_default())
        } else {
            Err(SlackError::Api(
                slack_response.error.unwrap_or_else(|| "Unknown error".to_string()),
            ))
        }
    }
}
