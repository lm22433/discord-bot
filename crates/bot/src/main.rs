use module::{Context, Data, Error, Module};
use poise::serenity_prelude as serenity;

/// Every module the bot loads. Add new ones here.
fn modules() -> Vec<Box<dyn Module>> {
    vec![Box::new(module_tricks::Tricks)]
}

/// Check that the bot is alive
#[poise::command(slash_command)]
async fn ping(ctx: Context<'_>) -> Result<(), Error> {
    ctx.say("Pong!").await?;
    Ok(())
}

async fn handle_event(
    ctx: poise::FrameworkContext<'_, Data, Error>,
    event: &serenity::FullEvent,
) -> Result<(), Error> {
    for module in &ctx.user_data().await.modules {
        if let Err(why) = module.on_event(ctx.serenity_context, event).await {
            println!("{} failed: {why}", module.name());
        }
    }
    Ok(())
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let token = std::env::var("DISCORD_TOKEN").expect("DISCORD_TOKEN is not set");

    let modules = modules();
    let mut commands = vec![ping()];
    for module in &modules {
        commands.extend(module.commands());
    }

    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands,
            event_handler: |ctx, event| Box::pin(handle_event(ctx, event)),
            ..Default::default()
        })
        .setup(|ctx, ready, framework| {
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                println!("{} is connected!", ready.user.name);
                Ok(Data { modules })
            })
        })
        .build();

    let intents =
        serenity::GatewayIntents::non_privileged() | serenity::GatewayIntents::MESSAGE_CONTENT;

    let mut client = serenity::ClientBuilder::new(token, intents)
        .framework(framework)
        .await
        .expect("Err creating client");

    if let Err(why) = client.start().await {
        println!("Client error: {why:?}");
    }
}
