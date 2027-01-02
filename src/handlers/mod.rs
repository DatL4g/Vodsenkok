use std::str::SplitWhitespace;
use tracing::error;
use twilight_model::gateway::payload::incoming::MessageCreate;
use crate::handlers::aki::Aki;
use crate::handlers::command::Command;
use crate::handlers::cuck::Cuck;
use crate::handlers::feets::Feets;
use crate::handlers::froggie::Froggie;
use crate::handlers::jeff::Jeff;
use crate::handlers::ju::Ju;
use crate::handlers::katy::Katy;
use crate::handlers::kraugl::Kraugl;
use crate::handlers::nick::Nick;
use crate::handlers::six_seven::SixSeven;
use crate::handlers::vanish::Vanish;
use crate::handlers::washing::Washing;
use crate::state::SharedAppState;

mod vanish;
mod command;
mod feets;
mod washing;
mod cuck;
mod aki;
mod froggie;
mod jeff;
mod katy;
mod nick;
mod ju;
mod kraugl;
mod six_seven;
pub mod reaction;

fn try_parse<C: Command>(cmd_str: &str, args: SplitWhitespace<'_>) -> Option<C> {
    if C::matches(cmd_str) {
        C::parse(args)
    } else {
        None
    }
}

fn spawn_command<C: Command>(command: C, state: SharedAppState, msg: MessageCreate) {
    if !C::is_channel_allowed(&state, msg.channel_id) {
        return;
    }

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

    if let Some(cmd) = try_parse::<Vanish>(cmd_str, parts.clone()) {
        spawn_command(cmd, state, msg);
        return;
    }
    if let Some(cmd) = try_parse::<Feets>(cmd_str, parts.clone()) {
        spawn_command(cmd, state, msg);
        return;
    }
    if let Some(cmd) = try_parse::<Washing>(cmd_str, parts.clone()) {
        spawn_command(cmd, state, msg);
        return;
    }
    if let Some(cmd) = try_parse::<Cuck>(cmd_str, parts.clone()) {
        spawn_command(cmd, state, msg);
        return;
    }
    if let Some(cmd) = try_parse::<Aki>(cmd_str, parts.clone()) {
        spawn_command(cmd, state, msg);
        return;
    }
    if let Some(cmd) = try_parse::<Froggie>(cmd_str, parts.clone()) {
        spawn_command(cmd, state, msg);
        return;
    }
    if let Some(cmd) = try_parse::<Jeff>(cmd_str, parts.clone()) {
        spawn_command(cmd, state, msg);
        return;
    }
    if let Some(cmd) = try_parse::<Katy>(cmd_str, parts.clone()) {
        spawn_command(cmd, state, msg);
        return;
    }
    if let Some(cmd) = try_parse::<Nick>(cmd_str, parts.clone()) {
        spawn_command(cmd, state, msg);
        return;
    }
    if let Some(cmd) = try_parse::<Ju>(cmd_str, parts.clone()) {
        spawn_command(cmd, state, msg);
        return;
    }
    if let Some(cmd) = try_parse::<Kraugl>(cmd_str, parts.clone()) {
        spawn_command(cmd, state, msg);
        return;
    }
    if let Some(cmd) = try_parse::<SixSeven>(cmd_str, parts.clone()) {
        spawn_command(cmd, state, msg);
        return;
    }
}