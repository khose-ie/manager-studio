use manager_studio_common::data::{FeaturePriority, FeatureStatus};
use rusqlite::types::Value;

use crate::common::{SqlComparation, SqlRelation};
use crate::samples::{
    SampleCreateBuilder, SampleData, SamplePatch, SampleQueryBuilder, SampleTable, SampleTemplate,
    SampleUpdateBuilder,
};

pub type FeatureSample<'a> = SampleTemplate<FeatureTable<'a>>;

pub struct FeatureData
{
    pub id: i64,
    pub summary: String,
    pub description: Option<String>,
    pub status: FeatureStatus,
    pub priority: Option<FeaturePriority>,
    pub assign_member_id: Option<i64>,
    pub story_id: Option<i64>,
    pub release_id: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
}

impl SampleData for FeatureData
{
    fn from_row(row: &rusqlite::Row) -> anyhow::Result<Self>
    where
        Self: Sized,
    {
        let status: i64 = row.get(3)?;
        let priority: Option<i64> = row.get(4)?;

        Ok(Self {
            id: row.get(0)?,
            summary: row.get(1)?,
            description: row.get(2)?,
            status: FeatureStatus::from(status),
            priority: priority.map(FeaturePriority::from),
            assign_member_id: row.get(5)?,
            story_id: row.get(6)?,
            release_id: row.get(7)?,
            created_at: row.get(8)?,
            updated_at: row.get(9)?,
        })
    }
}

pub struct FeatureCreateBuilder
{
    pub summary: String,
}

impl FeatureCreateBuilder
{
    pub fn new(summary: &str) -> Self
    {
        Self { summary: summary.to_string() }
    }
}

impl SampleCreateBuilder for FeatureCreateBuilder
{
    fn crate_sql(&self) -> (&'static str, &'static str, Vec<Value>)
    {
        (
            "summary, status, created_at, updated_at",
            "?1, ?2, strftime('%s','now'), strftime('%s','now')",
            vec![Value::Text(self.summary.clone()), Value::Integer(FeatureStatus::default().as_int())],
        )
    }
}

#[derive(Default)]
pub struct FeatureUpdateBuilder<'a>
{
    pub summary: Option<&'a str>,
    pub description: SamplePatch<&'a str>,
    pub status: Option<FeatureStatus>,
    pub priority: SamplePatch<FeaturePriority>,
    pub assign_member_id: SamplePatch<i64>,
    pub story_id: SamplePatch<i64>,
    pub release_id: SamplePatch<i64>,
}

impl<'a> FeatureUpdateBuilder<'a>
{
    pub fn new() -> Self
    {
        Self::default()
    }

    pub fn set_summary(mut self, summary: &'a str) -> Self
    {
        self.summary = Some(summary);
        self
    }

    pub fn set_description(mut self, description: Option<&'a str>) -> Self
    {
        self.description = match description
        {
            Some(description) => SamplePatch::set(description),
            None => SamplePatch::clear(),
        };
        self
    }

    pub fn set_status(mut self, status: FeatureStatus) -> Self
    {
        self.status = Some(status);
        self
    }

    pub fn set_priority(mut self, priority: Option<FeaturePriority>) -> Self
    {
        self.priority = match priority
        {
            Some(priority) => SamplePatch::set(priority),
            None => SamplePatch::clear(),
        };
        self
    }

    pub fn set_assign_member_id(mut self, member_id: Option<i64>) -> Self
    {
        self.assign_member_id = match member_id
        {
            Some(member_id) => SamplePatch::set(member_id),
            None => SamplePatch::clear(),
        };
        self
    }

    pub fn set_story_id(mut self, story_id: Option<i64>) -> Self
    {
        self.story_id = match story_id
        {
            Some(story_id) => SamplePatch::set(story_id),
            None => SamplePatch::clear(),
        };
        self
    }

    pub fn set_release_id(mut self, release_id: Option<i64>) -> Self
    {
        self.release_id = match release_id
        {
            Some(release_id) => SamplePatch::set(release_id),
            None => SamplePatch::clear(),
        };
        self
    }
}

impl SampleUpdateBuilder for FeatureUpdateBuilder<'_>
{
    fn update_sql(&self) -> Option<(String, Vec<Value>)>
    {
        let mut sql = String::new();
        let mut params = Vec::new();

        let mut updated = false;

        if let Some(summary) = self.summary
        {
            sql.push_str(&format!("summary = ?{}, ", params.len() + 1));
            params.push(Value::Text(summary.to_string()));
            updated = true;
        }

        match self.description
        {
            SamplePatch::Set(description) =>
            {
                sql.push_str(&format!("description = ?{}, ", params.len() + 1));
                params.push(Value::Text(description.to_string()));
                updated = true;
            }
            SamplePatch::Clear =>
            {
                sql.push_str(&format!("description = ?{}, ", params.len() + 1));
                params.push(Value::Null);
                updated = true;
            }
            SamplePatch::Unchanged => {}
        }

        if let Some(status) = self.status
        {
            sql.push_str(&format!("status = ?{}, ", params.len() + 1));
            params.push(Value::Integer(status.as_int()));
            updated = true;
        }

        match self.priority
        {
            SamplePatch::Set(priority) =>
            {
                sql.push_str(&format!("priority = ?{}, ", params.len() + 1));
                params.push(Value::Integer(priority.as_int()));
                updated = true;
            }
            SamplePatch::Clear =>
            {
                sql.push_str(&format!("priority = ?{}, ", params.len() + 1));
                params.push(Value::Null);
                updated = true;
            }
            SamplePatch::Unchanged => {}
        }

        match self.assign_member_id
        {
            SamplePatch::Set(assign_member_id) =>
            {
                sql.push_str(&format!("assign_member_id = ?{}, ", params.len() + 1));
                params.push(Value::Integer(assign_member_id));
                updated = true;
            }
            SamplePatch::Clear =>
            {
                sql.push_str(&format!("assign_member_id = ?{}, ", params.len() + 1));
                params.push(Value::Null);
                updated = true;
            }
            SamplePatch::Unchanged => {}
        }

        match self.story_id
        {
            SamplePatch::Set(story_id) =>
            {
                sql.push_str(&format!("story_id = ?{}, ", params.len() + 1));
                params.push(Value::Integer(story_id));
                updated = true;
            }
            SamplePatch::Clear =>
            {
                sql.push_str(&format!("story_id = ?{}, ", params.len() + 1));
                params.push(Value::Null);
                updated = true;
            }
            SamplePatch::Unchanged => {}
        }

        match self.release_id
        {
            SamplePatch::Set(release_id) =>
            {
                sql.push_str(&format!("release_id = ?{}, ", params.len() + 1));
                params.push(Value::Integer(release_id));
                updated = true;
            }
            SamplePatch::Clear =>
            {
                sql.push_str(&format!("release_id = ?{}, ", params.len() + 1));
                params.push(Value::Null);
                updated = true;
            }
            SamplePatch::Unchanged => {}
        }

        if !updated
        {
            return None;
        }

        sql.push_str("updated_at = strftime('%s','now')");

        Some((sql, params))
    }
}

pub enum FeatureCondition
{
    Status(FeatureStatus),
    Priority(FeaturePriority),
    AssignMember(i64),
    Story(i64),
    Release(i64),
    CreatedAt(i64),
    UpdatedAt(i64),
}

pub struct FeatureQueryBuilder
{
    conditions: Vec<(SqlRelation, SqlComparation, FeatureCondition)>,
}

impl FeatureQueryBuilder
{
    pub fn new() -> Self
    {
        Self { conditions: Vec::new() }
    }

    pub fn push_condition(
        mut self, relation: SqlRelation, comparation: SqlComparation, condition: FeatureCondition,
    ) -> Self
    {
        let mut relation = relation;

        self.conditions.is_empty().then(|| relation = SqlRelation::First);
        self.conditions.push((relation, comparation, condition));
        self
    }
}

impl SampleQueryBuilder for FeatureQueryBuilder
{
    fn query_sql(&self) -> (String, Vec<Value>)
    {
        let mut sql = String::new();
        let mut params = Vec::new();

        for (relationship, comparation, condition) in &self.conditions
        {
            sql.push_str(relationship.as_str());

            match condition
            {
                FeatureCondition::Status(s) =>
                {
                    sql.push_str(&format!("status {} ?{} ", comparation.as_str(), params.len() + 1));
                    params.push(Value::Integer(s.as_int()));
                }
                FeatureCondition::Priority(p) =>
                {
                    sql.push_str(&format!("priority {} ?{} ", comparation.as_str(), params.len() + 1));
                    params.push(Value::Integer(p.as_int()));
                }
                FeatureCondition::AssignMember(id) =>
                {
                    sql.push_str(&format!("assign_member_id {} ?{} ", comparation.as_str(), params.len() + 1));
                    params.push(Value::Integer(*id));
                }
                FeatureCondition::Story(id) =>
                {
                    sql.push_str(&format!("story_id {} ?{} ", comparation.as_str(), params.len() + 1));
                    params.push(Value::Integer(*id));
                }
                FeatureCondition::Release(id) =>
                {
                    sql.push_str(&format!("release_id {} ?{} ", comparation.as_str(), params.len() + 1));
                    params.push(Value::Integer(*id));
                }
                FeatureCondition::CreatedAt(v) =>
                {
                    sql.push_str(&format!("created_at {} ?{} ", comparation.as_str(), params.len() + 1));
                    params.push(Value::Integer(*v));
                }
                FeatureCondition::UpdatedAt(v) =>
                {
                    sql.push_str(&format!("updated_at {} ?{} ", comparation.as_str(), params.len() + 1));
                    params.push(Value::Integer(*v));
                }
            }
        }

        (sql, params)
    }
}

pub struct FeatureTable<'a>
{
    _marker: std::marker::PhantomData<&'a ()>,
}

impl<'a> SampleTable for FeatureTable<'a>
{
    type Data = FeatureData;

    type CreateBuilder = FeatureCreateBuilder;

    type UpdateBuilder = FeatureUpdateBuilder<'a>;

    type QueryBuilder = FeatureQueryBuilder;

    fn name() -> &'static str
    {
        "feature"
    }

    fn columns() -> &'static str
    {
        "id, summary, description, status, priority, assign_member_id, story_id, release_id, created_at, updated_at"
    }
}

#[cfg(test)]
mod tests
{
    use super::*;
    use crate::utest::{insert_member, setup_database};

    #[test]
    fn feature_sample_supports_create_search_update_query_and_remove()
    {
        let database = setup_database("feature_sample");
        let member_id = insert_member(&database, "Bob");

        let feature_id = FeatureSample::create(&database, &FeatureCreateBuilder::new("Roadmap feature"))
            .expect("should create feature");

        let created_feature = FeatureSample::search(&database, feature_id)
            .expect("search should succeed")
            .expect("created feature should exist");

        assert_eq!(created_feature.id, feature_id);
        assert_eq!(created_feature.summary, "Roadmap feature");
        assert!(created_feature.description.is_none());
        assert_eq!(created_feature.status.as_int(), FeatureStatus::New.as_int());
        assert!(created_feature.priority.is_none());
        assert!(created_feature.assign_member_id.is_none());
        assert!(created_feature.story_id.is_none());
        assert!(created_feature.release_id.is_none());
        assert!(created_feature.created_at > 0);
        assert_eq!(created_feature.created_at, created_feature.updated_at);

        FeatureSample::update(
            &database,
            feature_id,
            FeatureUpdateBuilder::new()
                .set_summary("Ship roadmap feature")
                .set_description(Some("Cover feature CRUD operations"))
                .set_status(FeatureStatus::Done)
                .set_priority(Some(FeaturePriority::Critical))
                .set_assign_member_id(Some(member_id))
                .set_story_id(Some(10))
                .set_release_id(Some(20)),
        )
        .expect("should update feature");

        let updated_feature = FeatureSample::search(&database, feature_id)
            .expect("search after update should succeed")
            .expect("updated feature should exist");

        assert_eq!(updated_feature.summary, "Ship roadmap feature");
        assert_eq!(updated_feature.description.as_deref(), Some("Cover feature CRUD operations"));
        assert_eq!(updated_feature.status.as_int(), FeatureStatus::Done.as_int());
        assert_eq!(
            updated_feature.priority.map(|priority| priority.as_int()),
            Some(FeaturePriority::Critical.as_int())
        );
        assert_eq!(updated_feature.assign_member_id, Some(member_id));
        assert_eq!(updated_feature.story_id, Some(10));
        assert_eq!(updated_feature.release_id, Some(20));
        assert!(updated_feature.updated_at >= updated_feature.created_at);

        let second_feature_id = FeatureSample::create(&database, &FeatureCreateBuilder::new("Backlog feature"))
            .expect("should create second feature");

        FeatureSample::update(
            &database,
            second_feature_id,
            FeatureUpdateBuilder::new()
                .set_status(FeatureStatus::Implementing)
                .set_priority(Some(FeaturePriority::Low)),
        )
        .expect("should update second feature");

        let queried_features = FeatureSample::query(
            &database,
            FeatureQueryBuilder::new()
                .push_condition(
                    SqlRelation::And,
                    SqlComparation::Equal,
                    FeatureCondition::Status(FeatureStatus::Done),
                )
                .push_condition(
                    SqlRelation::And,
                    SqlComparation::Equal,
                    FeatureCondition::Priority(FeaturePriority::Critical),
                ),
        )
        .expect("query should succeed");

        assert_eq!(queried_features.len(), 1);
        assert_eq!(queried_features[0].id, feature_id);

        FeatureSample::remove(&database, feature_id).expect("should remove feature");

        let removed_feature = FeatureSample::search(&database, feature_id).expect("search after remove should succeed");
        assert!(removed_feature.is_none());
    }
}
