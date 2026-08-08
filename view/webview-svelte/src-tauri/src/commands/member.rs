use ontrack_studio_common::data::member::{MemberData, MemberUpdateData};
use ontrack_studio_database::database;
use serde::{Deserialize, Serialize};
use serde_with::{DisplayFromStr, serde_as};
use specta::Type;

use crate::commands::ViewError;

#[serde_as]
#[derive(Deserialize, Serialize, Type)]
pub enum MemberRequest
{
    CreateMember(String),

    DeleteMember(#[specta(type = String)]
                 #[serde_as(as = "DisplayFromStr")]
                 i64),

    UpdateMember(#[specta(type = String)]
                 #[serde_as(as = "DisplayFromStr")]
                 i64,
                 MemberUpdateData),

    RetrieveMember(#[specta(type = String)]
                   #[serde_as(as = "DisplayFromStr")]
                   i64),

    ItemizeMembers,
}

#[derive(Deserialize, Serialize, Type)]
pub enum MemberResponse
{
    None,
    MemberId(#[specta(type = String)] i64),
    MemberData(MemberData),
    MemberList(Vec<MemberData>),
}

#[tauri::command]
#[specta::specta]
pub async fn member_execute(command: MemberRequest) -> Result<MemberResponse, ViewError>
{
    match command
    {
        MemberRequest::CreateMember(name) => create_member(&name).await,
        MemberRequest::DeleteMember(id) => delete_member(id).await,
        MemberRequest::UpdateMember(id, data) => update_member(id, &data).await,
        MemberRequest::RetrieveMember(id) => retrieve_member(id).await,
        MemberRequest::ItemizeMembers => itemize_members().await,
    }
}

async fn create_member(name: &str) -> Result<MemberResponse, ViewError>
{
    database()?.members().create(name)?;
    Ok(MemberResponse::None)
}

async fn delete_member(id: i64) -> Result<MemberResponse, ViewError>
{
    database()?.members().delete(id)?;
    Ok(MemberResponse::None)
}

async fn update_member(id: i64, data: &MemberUpdateData) -> Result<MemberResponse, ViewError>
{
    database()?.members().update(id, data)?;
    Ok(MemberResponse::None)
}

async fn retrieve_member(id: i64) -> Result<MemberResponse, ViewError>
{
    Ok(MemberResponse::MemberData(database()?.members().retrieve(id)?))
}

async fn itemize_members() -> Result<MemberResponse, ViewError>
{
    Ok(MemberResponse::MemberList(database()?.members().itemize()?))
}
