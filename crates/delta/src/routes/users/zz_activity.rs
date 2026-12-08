use revolt_database::{Database, User};
use revolt_models::v0;
use revolt_result::{create_error, Result};
use rocket::{serde::json::Json, State};
use rocket_empty::EmptyResponse;
use serde::Deserialize;
use validator::Validate;

/// # Activity Data
#[derive(Deserialize, JsonSchema)]
pub struct DataActivity {
    /// What you are playing, or null when you stopped
    activity: Option<v0::UserActivity>,
}

/// # Set Activity (zz)
///
/// The desktop client reports the game you are playing. Everyone who can
/// see your status gets a UserUpdate. Invisible users keep it to themselves.
///
/// The activity is cleared when your last session disconnects.
#[openapi(tag = "User Information")]
#[put("/@me/zz_activity", data = "<data>")]
pub async fn activity(
    db: &State<Database>,
    mut user: User,
    data: Json<DataActivity>,
) -> Result<EmptyResponse> {
    let activity = data.into_inner().activity;
    if let Some(activity) = &activity {
        activity.validate().map_err(|error| {
            create_error!(FailedValidation {
                error: error.to_string()
            })
        })?;
    }

    user.zz_set_activity(db, activity).await?;
    Ok(EmptyResponse)
}
