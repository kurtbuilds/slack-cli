mod client;
mod commands;
mod config;
mod error;

use clap::{Parser, Subcommand, ValueEnum};
use client::SlackClient;
use config::Config;
use serde::Serialize;

#[derive(Parser)]
#[command(name = "slack-cli")]
#[command(about = "A CLI for interacting with Slack")]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Channel ID (overrides SLACK_CLI_CHANNEL)
    #[arg(short, long, global = true)]
    channel: Option<String>,

    /// Output format
    #[arg(long, global = true, default_value = "text")]
    output: OutputFormat,
}

#[derive(Clone, ValueEnum)]
enum OutputFormat {
    Text,
    Json,
}

#[derive(Subcommand)]
enum Commands {
    /// Send a message to a channel
    Say {
        /// The message to send
        message: String,

        /// Reply to a specific thread (thread timestamp)
        #[arg(long)]
        thread: Option<String>,
    },

    /// Send a message and wait for a reply
    Ask {
        /// The question to ask
        message: String,

        /// Maximum seconds to wait for a reply
        #[arg(long, default_value = "300")]
        timeout: u64,

        /// Seconds between polling for replies
        #[arg(long, default_value = "5")]
        poll_interval: u64,
    },
}

#[derive(Serialize)]
struct SayOutput {
    channel: String,
    ts: String,
}

#[derive(Serialize)]
struct AskOutput {
    original_ts: String,
    reply_ts: String,
    reply_user: Option<String>,
    reply_text: Option<String>,
}

#[tokio::main]
async fn main() {
    if let Err(e) = run().await {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let config = Config::from_env()?;
    let client = SlackClient::new(config.token.clone());

    match cli.command {
        Commands::Say { message, thread } => {
            let channel = config.get_channel(cli.channel.as_deref())?;
            let result =
                commands::say::say(&client, &channel, &message, thread.as_deref()).await?;

            match cli.output {
                OutputFormat::Text => {
                    println!("Message sent to {} (ts: {})", result.channel, result.ts);
                }
                OutputFormat::Json => {
                    let output = SayOutput {
                        channel: result.channel,
                        ts: result.ts,
                    };
                    println!("{}", serde_json::to_string(&output)?);
                }
            }
        }

        Commands::Ask {
            message,
            timeout,
            poll_interval,
        } => {
            let channel = config.get_channel(cli.channel.as_deref())?;

            match cli.output {
                OutputFormat::Text => {
                    eprintln!("Sending question and waiting for reply...");
                }
                OutputFormat::Json => {}
            }

            let result =
                commands::ask::ask(&client, &channel, &message, timeout, poll_interval).await?;

            match cli.output {
                OutputFormat::Text => {
                    if let Some(text) = &result.reply.text {
                        println!("{}", text);
                    }
                }
                OutputFormat::Json => {
                    let output = AskOutput {
                        original_ts: result.original_ts,
                        reply_ts: result.reply.ts,
                        reply_user: result.reply.user,
                        reply_text: result.reply.text,
                    };
                    println!("{}", serde_json::to_string(&output)?);
                }
            }
        }
    }

    Ok(())
}
