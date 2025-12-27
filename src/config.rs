use crate::error::SlackError;

#[derive(Debug, Clone)]
pub struct Config {
    pub token: String,
    pub channel: Option<String>,
}

impl Config {
    pub fn from_env() -> Result<Self, SlackError> {
        let token = std::env::var("SLACK_CLI_TOKEN")
            .map_err(|_| SlackError::MissingConfig("SLACK_CLI_TOKEN".to_string()))?;

        let channel = std::env::var("SLACK_CLI_CHANNEL").ok();

        Ok(Config { token, channel })
    }

    pub fn get_channel(&self, cli_channel: Option<&str>) -> Result<String, SlackError> {
        cli_channel
            .map(String::from)
            .or_else(|| self.channel.clone())
            .ok_or_else(|| {
                SlackError::MissingConfig(
                    "channel (use --channel or set SLACK_CLI_CHANNEL)".to_string(),
                )
            })
    }
}
