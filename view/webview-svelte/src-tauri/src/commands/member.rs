use ontrack_studio_common::data::member::{MemberData, MemberUpdateData};
use ontrack_studio_database::database;
// use serde::{Deserialize, Serialize};
// use serde_with::{DisplayFromStr, serde_as};

// use specta::Type;
use crate::commands::ViewError;

// #[serde_as]
// #[derive(Deserialize, Serialize, Type)]
// pub enum MemberRequest
// {
//     CreateMember(String),

//     DeleteMember(#[specta(type = String)]
//                  #[serde_as(as = "DisplayFromStr")]
//                  i64),

//     UpdateMember(#[specta(type = String)]
//                  #[serde_as(as = "DisplayFromStr")]
//                  i64,
//                  MemberUpdateData),

//     RetrieveMember(#[specta(type = String)]
//                    #[serde_as(as = "DisplayFromStr")]
//                    i64),

//     ItemizeMembers,
// }

// #[derive(Deserialize, Serialize, Type)]
// pub enum MemberResponse
// {
//     None,
//     MemberId(#[specta(type = String)] i64),
//     MemberData(MemberData),
//     MemberList(Vec<MemberData>),
// }

// #[tauri::command]
// #[specta::specta]
// pub async fn member_execute(command: MemberRequest) -> Result<MemberResponse, ViewError>
// {
//     match command
//     {
//         MemberRequest::CreateMember(name) => create_member(&name).await,
//         MemberRequest::DeleteMember(id) => delete_member(id).await,
//         MemberRequest::UpdateMember(id, data) => update_member(id, &data).await,
//         MemberRequest::RetrieveMember(id) => retrieve_member(id).await,
//         MemberRequest::ItemizeMembers => itemize_members().await,
//     }
// }

#[tauri::command]
#[specta::specta]
pub async fn create_member(name: &str) -> Result<(), ViewError>
{
    database()?.members().create(name)?;
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn delete_member(id: String) -> Result<(), ViewError>
{
    database()?.members().delete(id.parse()?)?;
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn update_member(id: String, data: MemberUpdateData) -> Result<(), ViewError>
{
    database()?.members().update(id.parse()?, &data)?;
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn retrieve_member(id: String) -> Result<MemberData, ViewError>
{
    let member = database()?.members().retrieve(id.parse()?)?;
    Ok(member)
}

#[tauri::command]
#[specta::specta]
pub async fn itemize_members() -> Result<Vec<MemberData>, ViewError>
{
    let members = database()?.members().itemize()?;
    Ok(members)
}
