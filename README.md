# slack-cli

A command-line interface for sending messages to Slack and waiting for replies.

## Installation

```bash
cargo build --release
# Binary will be at ./target/release/slack-cli
```

## Slack App Setup

1. Go to [api.slack.com/apps](https://api.slack.com/apps) and click "Create New App"
2. Choose "From scratch" and give it a name (e.g., "CLI Bot")
3. Select your workspace

### Configure Bot Token Scopes

1. In the left sidebar, go to **OAuth & Permissions**
2. Under **Bot Token Scopes**, add these scopes:
   - `chat:write` - Send messages
   - `chat:write.public` - Send to channels the bot isn't a member of
   - `channels:history` - Read channel messages (for `ask` command)
   - `groups:history` - Read private channel messages (optional)

### Install to Workspace

1. At the top of **OAuth & Permissions**, click "Install to Workspace"
2. Authorize the app
3. Copy the **Bot User OAuth Token** (starts with `xoxb-`)

### Get Channel ID

1. In Slack, right-click on the channel name
2. Click "View channel details"
3. At the bottom, copy the Channel ID (starts with `C`)

## Configuration

Set these environment variables:

```bash
# Required: Your bot token
export SLACK_CLI_TOKEN="xoxb-your-token-here"

# Optional: Default channel ID
export SLACK_CLI_CHANNEL="C1234567890"
```

## Usage

### Send a message (`say`)

```bash
# Send to default channel
slack-cli say "Hello, world!"

# Send to specific channel
slack-cli -c C1234567890 say "Hello, world!"

# Reply to a thread
slack-cli say "Thread reply" --thread 1234567890.123456

# Get JSON output
slack-cli --output json say "Hello!"
```

### Ask and wait for reply (`ask`)

```bash
# Ask a question and wait for a reply
slack-cli ask "Can someone approve this deployment?"

# Wait up to 10 minutes with 10-second polling
slack-cli ask "Status check?" --timeout 600 --poll-interval 10

# JSON output (useful for scripts)
slack-cli --output json ask "Approval needed"
```

The `ask` command will:
1. Send your message to the channel
2. Wait for either:
   - A threaded reply to your message
   - A new message in the channel
3. Print the reply and exit

## JSON Output

Use `--output json` for machine-readable output:

**say command:**
```json
{"channel":"C1234567890","ts":"1234567890.123456"}
```

**ask command:**
```json
{
  "original_ts": "1234567890.123456",
  "reply_ts": "1234567890.789012",
  "reply_user": "U1234567890",
  "reply_text": "Approved!"
}
```

## Claude Code Integration

This CLI is designed to work with Claude Code. Example usage:

```bash
# In a Claude Code session, ask for human approval
RESPONSE=$(slack-cli --output json ask "Deploy to production? Reply 'yes' to confirm.")
echo "Got response: $RESPONSE"
```
