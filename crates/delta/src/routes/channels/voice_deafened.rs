use revolt_database::{
    events::client::EventV1,
    util::reference::Reference,
    voice::{is_in_voice_channel, update_voice_state, UserVoiceChannel, VoiceClient},
    Database, User,
};
use revolt_models::v0::PartialUserVoiceState;
use revolt_result::{create_error, Result};
use rocket::{serde::json::Json, State};
use rocket_empty::EmptyResponse;
use serde::Deserialize;

/// # Deafened State
#[derive(Deserialize, JsonSchema)]
pub struct DataDeafened {
    /// Whether you turned off call audio
    deafened: bool,
}

/// # Set Deafened (zz)
///
/// Upstream never updates `is_receiving` of a voice state (LiveKit cannot
/// tell that a client muted its output), so the client reports it here and
/// everyone gets a UserVoiceStateUpdate, like for the microphone.
///
/// You must be in the call, returns NotConnected otherwise.
#[openapi(tag = "Voice")]
#[put("/<target>/zz_deafened", data = "<data>")]
pub async fn deafened(
    db: &State<Database>,
    voice_client: &State<VoiceClient>,
    user: User,
    target: Reference<'_>,
    data: Json<DataDeafened>,
) -> Result<EmptyResponse> {
    if !voice_client.is_enabled() {
        return Err(create_error!(LiveKitUnavailable));
    }

    let channel = target.as_channel(db).await?;
    let voice_channel = UserVoiceChannel::from_channel(&channel);

    if !is_in_voice_channel(&user.id, &voice_channel).await? {
        return Err(create_error!(NotConnected));
    }

    let partial = PartialUserVoiceState {
        is_receiving: Some(!data.into_inner().deafened),
        ..Default::default()
    };

    update_voice_state(&voice_channel, &user.id, &partial).await?;

    EventV1::UserVoiceStateUpdate {
        id: user.id.clone(),
        channel_id: channel.id().to_string(),
        data: partial,
    }
    .p(channel.id().to_string())
    .await;

    Ok(EmptyResponse)
}
