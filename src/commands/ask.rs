use crate::client::{Message, SlackClient};
use crate::error::SlackError;
use std::time::{Duration, Instant};
use tokio::time::sleep;

pub struct AskResult {
    pub original_ts: String,
    pub reply: Message,
}

pub async fn ask(
    client: &SlackClient,
    channel: &str,
    message: &str,
    timeout_secs: u64,
    poll_interval_secs: u64,
) -> Result<AskResult, SlackError> {
    // Send the question
    let post_result = client.post_message(channel, message, None).await?;
    let original_ts = post_result.ts.clone();

    let timeout = Duration::from_secs(timeout_secs);
    let poll_interval = Duration::from_secs(poll_interval_secs);
    let start = Instant::now();

    // Poll for replies
    loop {
        if start.elapsed() > timeout {
            return Err(SlackError::Timeout(timeout_secs));
        }

        // Wait before polling (give people time to respond)
        sleep(poll_interval).await;

        // Check for threaded replies
        let replies = client.get_replies(channel, &original_ts).await?;
        // First message is always the original, replies start at index 1
        if replies.len() > 1 {
            for reply in replies.iter().skip(1) {
                // Skip bot messages (our own messages)
                if reply.bot_id.is_none() {
                    return Ok(AskResult {
                        original_ts,
                        reply: reply.clone(),
                    });
                }
            }
        }

        // Check for new messages in channel after our message
        let history = client.get_history(channel, Some(&original_ts), 10).await?;
        for msg in history {
            // Skip our original message and bot messages
            if msg.ts != original_ts && msg.bot_id.is_none() {
                // Skip threaded replies (we handle those above)
                if msg.thread_ts.is_none() || msg.thread_ts.as_ref() == Some(&msg.ts) {
                    return Ok(AskResult {
                        original_ts,
                        reply: msg,
                    });
                }
            }
        }
    }
}
