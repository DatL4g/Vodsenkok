use tracing::error;
use twilight_model::gateway::payload::incoming::MessageCreate;
use crate::state::SharedAppState;

pub mod vanish;

pub async fn handle_message_create(state: SharedAppState, msg: MessageCreate) {
    let result = if let Some(count) = parse_vanish_command(&msg.content) {
        vanish::run(state, msg, count).await
    } else {
        return;
    };

    if let Err(err) = result {
        error!(?err, command = "!v", "Command handler failed");
    }
}

pub fn parse_vanish_command(content: &str) -> Option<usize> {
    let mut parts = content.split_whitespace();
    let cmd = parts.next()?;

    if !cmd.eq_ignore_ascii_case("!v") {
        return None;
    }

    match parts.next() {
        None => Some(1),
        Some(num) => {
            if parts.next().is_some() {
                return None;
            }
            num.parse::<isize>().ok().map(|n| n.clamp(1, 5) as usize)
        }
    }
}