use crate::client::SlackClient;
use crate::error::SlackError;

pub struct SayResult {
    pub channel: String,
    pub ts: String,
}

pub async fn say(
    client: &SlackClient,
    channel: &str,
    message: &str,
    thread_ts: Option<&str>,
) -> Result<SayResult, SlackError> {
    let response = client.post_message(channel, message, thread_ts).await?;

    Ok(SayResult {
        channel: response.channel,
        ts: response.ts,
    })
}
