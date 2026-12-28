use std::str::SplitWhitespace;
use tracing::error;
use twilight_model::gateway::payload::incoming::MessageCreate;
use crate::handlers::command::Command;
use crate::handlers::vanish::Vanish;
use crate::state::SharedAppState;

pub mod vanish;
mod command;

fn try_parse<C: Command>(cmd_str: &str, args: SplitWhitespace<'_>) -> Option<C> {
    if C::matches(cmd_str) {
        C::parse(args)
    } else {
        None
    }
}

fn spawn_command<C: Command>(command: C, state: SharedAppState, msg: MessageCreate) {
    tokio::spawn(async move {
        if let Err(err) = command.execute(state, msg).await {
            error!(?err, prefix = C::prefix(), name = C::NAME, "Command handler failed");
        }
    });
}

pub fn dispatch_message_create(state: SharedAppState, msg: MessageCreate) {
    let mut parts = msg.content.split_whitespace();
    let Some(cmd_str) = parts.next() else {
        return;
    };

    if let Some(cmd) = try_parse::<Vanish>(cmd_str, parts) {
        spawn_command(cmd, state, msg);
        return;
    }
}