use serenity::async_trait;
use serenity::model::prelude::*;use serenity::prelude::*;
use serenity::all::{CreateInteractionResponse, CreateInteractionResponseMessage};
use dotenvy;
use anyhow;
struct Handler;

#[async_trait]
impl EventHandler for Handler {
    async fn ready(&self, ctx: Context, ready: Ready) {
        println!("{} is connected!", ready.user.name);

        let register_cmd = serenity::builder::CreateCommand::new("register_vc_notifications")
            .description("Register to receive VC notifications");

        let unregister_cmd = serenity::builder::CreateCommand::new("unregister_vc_notifications")
            .description("Unregister from VC notifications");

        let _ = ctx.http.create_global_command(&register_cmd).await;
        let _ = ctx.http.create_global_command(&unregister_cmd).await;

        println!("Global commands registered (may take up to 1 hour to appear).");
    }
async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
    if let Interaction::Command(cmd) = interaction {
        let mut success_message = String::new();
        let mut error_message = String::new();

        match cmd.data.name.as_str() {
            "register_vc_notifications" => {
                if let Some(guild_id) = cmd.guild_id {
                    if let Ok(member) = guild_id.member(&ctx.http, cmd.user.id).await {
                        match guild_id.roles(&ctx.http).await {
                            Ok(roles) => {
                                if let Some(role) = roles.values().find(|r| r.name == "vc_notifications") {
                                    if let Err(e) = member.add_role(&ctx.http, role).await {
                                        error_message = format!("Failed to add role: {}", e);
                                    } else {
                                        success_message = "You are now registered for VC notifications.".to_string();
                                    }
                                } else {
                                    error_message = "The 'vc_notifications' role was not found on this server.".to_string();
                                }
                            },
                            Err(_) => error_message = "Could not fetch roles for this server.".to_string(),
                        }
                    }
                }
            }
            "unregister_vc_notifications" => {
                if let Some(guild_id) = cmd.guild_id {
                    if let Ok(member) = guild_id.member(&ctx.http, cmd.user.id).await {
                        match guild_id.roles(&ctx.http).await {
                            Ok(roles) => {
                                if let Some(role) = roles.values().find(|r| r.name == "vc_notifications") {
                                    if let Err(e) = member.remove_role(&ctx.http, role).await {
                                        error_message = format!("Failed to remove role: {}", e);
                                    } else {
                                        success_message = "You are no longer registered for VC notifications.".to_string();
                                    }
                                } else {
                                    error_message = "The 'vc_notifications' role was not found on this server.".to_string();
                                }
                            },
                            Err(_) => error_message = "Could not fetch roles for this server.".to_string(),
                        }
                    }
                }
            }
            _ => return,
        };

        let content = if error_message.is_empty() {
            success_message
        } else {
            error_message
        };
let message_builder = CreateInteractionResponseMessage::new().content(content);
let response = CreateInteractionResponse::Message(message_builder);
        if let Err(why) = cmd.create_response(&ctx.http, response).await {
            println!("Cannot respond to slash command: {}", why);
        }
    }
}
    async fn voice_state_update(&self, ctx: Context, _old: Option<VoiceState>, new: VoiceState) {
        let user_id = new.user_id;
        let channel_id = match new.channel_id { Some(id) => id, None => return };
        let guild_id = match new.guild_id { Some(id) => id, None => return };

        let roles = match guild_id.roles(&ctx.http).await { Ok(r) => r, Err(_) => return };
        let vc_role = match roles.values().find(|role| role.name == "vc_notifications") { Some(r) => r, None => return };
        let members = match guild_id.members(&ctx.http, None, None).await { Ok(m) => m, Err(_) => return };
        let channel_name = match channel_id.to_channel(&ctx.http).await {
            Ok(serenity::model::channel::Channel::Guild(gc)) => gc.name.clone(),
            _ => return
        };
        let guild_name = if let Some(guild) = ctx.cache.guild(guild_id) {
            guild.name.clone()
        } else if let Ok(guild) = ctx.http.get_guild(guild_id).await {
            guild.name
        } else {
            "unknown".to_string()
        };

        for member in members.iter().filter(|m| m.roles.contains(&vc_role.id) && m.user.id != user_id) {
            if let Ok(dm) = member.user.create_dm_channel(&ctx.http).await {
                let _ = dm.say(&ctx.http, &format!(
                    "Hey there, {} joined the {} voice channel on the {} server",
                    user_id.mention(),
                    channel_name,
                    guild_name
                )).await;
            }
        }
    }
}
#[tokio::main]
async fn main() -> anyhow::Result<()> {
	dotenvy::dotenv().ok();
    let token = std::env::var("bot_token")?;
    let intents = GatewayIntents::GUILD_MESSAGES
    | GatewayIntents::DIRECT_MESSAGES
    | GatewayIntents::GUILD_VOICE_STATES
    | GatewayIntents::MESSAGE_CONTENT
    | GatewayIntents::GUILD_MEMBERS;
    let mut client = Client::builder(&token, intents)
        .event_handler(Handler)
        .await
        .expect("Error creating client");

    if let Err(why) = client.start().await {
        println!("Client error: {:?}", why);
    }
				anyhow::Ok(())
}
