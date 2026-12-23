use async_trait::async_trait;
use module::{Error, Module};
use poise::serenity_prelude as serenity;
use serenity::Mentionable;

const PREFIX: &str = "!";

pub struct Tricks;

#[async_trait]
impl Module for Tricks {
    fn name(&self) -> &'static str {
        "tricks"
    }

    async fn on_event(
        &self,
        ctx: &serenity::Context,
        event: &serenity::FullEvent,
    ) -> Result<(), Error> {
        let serenity::FullEvent::Message { new_message: msg } = event else {
            return Ok(());
        };
        if msg.author.bot {
            return Ok(());
        }

        let Some(rest) = msg.content.strip_prefix(PREFIX) else {
            return Ok(());
        };
        let name = rest.split_whitespace().next().unwrap_or("");
        let Some(reply) = find_trick(name) else {
            return Ok(());
        };

        let text = reply.replace("{user}", &msg.author.mention().to_string());
        let message = serenity::CreateMessage::new()
            .content(text)
            .allowed_mentions(serenity::CreateAllowedMentions::new().users([msg.author.id]));
        msg.channel_id.send_message(ctx, message).await?;
        Ok(())
    }
}

/// The reply for a trick, or None if there isn't one with that name.
fn find_trick(name: &str) -> Option<&'static str> {
    match name {
        "hi" => Some("hello {user}"),
        _ => None,
    }
}
