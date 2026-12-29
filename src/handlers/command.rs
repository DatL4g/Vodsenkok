use std::str::SplitWhitespace;
use tracing::info;
use twilight_model::gateway::payload::incoming::MessageCreate;
use twilight_model::id::Id;
use twilight_model::id::marker::ChannelMarker;
use crate::error::BotResult;
use crate::state::SharedAppState;

pub trait Command: Sized + Send + 'static {
    const NAME: &'static str;
    const NSFW: bool = false;

    fn prefix() -> &'static str {
        "!"
    }

    fn matches(cmd: &str) -> bool {
        let prefix = Self::prefix();

        cmd.len() == prefix.len() + Self::NAME.len()
            && cmd.is_ascii()
            && cmd.starts_with(prefix)
            && cmd[prefix.len()..].eq_ignore_ascii_case(Self::NAME)
    }

    fn allowed_channel(state: &SharedAppState) -> Option<Id<ChannelMarker>> {
        None
    }

    fn is_channel_allowed(state: &SharedAppState, channel_id: Id<ChannelMarker>) -> bool {
        if Self::NSFW {
            let Some(nsfw) = state.config.nsfw_channel() else {
                info!("NSFW Channel not found");
                return false;
            };

            if channel_id != nsfw {
                return false;
            }
        }

        if let Some(allowed) = Self::allowed_channel(state) {
            return channel_id == allowed;
        }

        true
    }

    fn parse(args: SplitWhitespace<'_>) -> Option<Self>;

    fn execute(self, state: SharedAppState, msg: MessageCreate) -> impl Future<Output = BotResult<()>> + Send;
}
