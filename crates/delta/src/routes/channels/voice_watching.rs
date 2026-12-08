use revolt_database::{
    Database, User,
    util::reference::Reference,
    voice::{
        UserVoiceChannel, VoiceClient, get_channel_node, get_voice_channel_members,
        is_in_voice_channel,
    },
};
use revolt_result::{Result, create_error};
use rocket::{State, serde::json::Json};
use rocket_empty::EmptyResponse;
use serde::Deserialize;

/// # Watched Streams
#[derive(Deserialize, JsonSchema)]
pub struct DataWatching {
    /// Ids of the call members whose screen share you are watching
    streams: Vec<String>,
}

/// # Set Watched Streams (zz)
///
/// Tells everyone in the call whose screen share you are watching, so that
/// streams can show a viewer count. Sets the LiveKit participant attribute
/// `zz.watching` (comma separated user ids) with the server's own key: the
/// call token itself still cannot change any participant data.
///
/// You must be in the call, returns NotConnected otherwise. Ids of users who
/// are not in the call (and your own) are dropped.
#[openapi(tag = "Voice")]
#[put("/<target>/zz_watching", data = "<data>")]
pub async fn watching(
    db: &State<Database>,
    voice_client: &State<VoiceClient>,
    user: User,
    target: Reference<'_>,
    data: Json<DataWatching>,
) -> Result<EmptyResponse> {
    if !voice_client.is_enabled() {
        return Err(create_error!(LiveKitUnavailable));
    }

    let channel = target.as_channel(db).await?;
    let voice_channel = UserVoiceChannel::from_channel(&channel);

    if !is_in_voice_channel(&user.id, &voice_channel).await? {
        return Err(create_error!(NotConnected));
    }

    let node = get_channel_node(channel.id())
        .await?
        .ok_or_else(|| create_error!(NotConnected))?;

    let members = get_voice_channel_members(&voice_channel)
        .await?
        .unwrap_or_default();

    let mut streams: Vec<String> = data
        .into_inner()
        .streams
        .into_iter()
        .filter(|id| id != &user.id && members.contains(id))
        .collect();
    streams.sort();
    streams.dedup();

    voice_client
        .set_attribute(
            &node,
            &user.id,
            channel.id(),
            "zz.watching",
            &streams.join(","),
        )
        .await?;

    Ok(EmptyResponse)
}
