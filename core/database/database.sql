PRAGMA foreign_keys = ON;

--------------------------------------------------
-- COMMON
--------------------------------------------------

CREATE TABLE IF NOT EXISTS database_version (
    version INTEGER PRIMARY KEY,
    applied_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS module (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,  -- develop/meeting/effort
    created_at INTEGER NOT NULL
);

--------------------------------------------------
-- CORE
--------------------------------------------------

CREATE TABLE IF NOT EXISTS member (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    role TEXT NOT NULL,
    state INTEGER NOT NULL,
    state_due_date INTEGER,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
);

CREATE TABLE IF NOT EXISTS task (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    summary TEXT NOT NULL,
    description TEXT,
    status INTEGER NOT NULL,
    priority INTEGER,
    assign_member_id INTEGER,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    FOREIGN KEY(assign_member_id) REFERENCES member(id)
);

CREATE TABLE IF NOT EXISTS topic (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    summary TEXT NOT NULL,
    description TEXT,
    status INTEGER NOT NULL,
    priority INTEGER,
    assign_member_id INTEGER,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    FOREIGN KEY(assign_member_id) REFERENCES member(id)
);

CREATE TABLE IF NOT EXISTS risk (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    summary TEXT NOT NULL,
    description TEXT,
    influence TEXT,
    occurrence_rate INTEGER,
    assign_member_id INTEGER,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    FOREIGN KEY(assign_member_id) REFERENCES member(id)
);

CREATE TABLE IF NOT EXISTS action (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    parent_type TEXT NOT NULL,  -- task/topic/risk/feature/issue
    parent_id INTEGER NOT NULL,
    summary TEXT NOT NULL,
    done INTEGER,  -- 0/1 for false/true
    assign_member_id INTEGER,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    FOREIGN KEY(assign_member_id) REFERENCES member(id)
);

CREATE INDEX IF NOT EXISTS idx_action_parent ON action(parent_type, parent_id);
CREATE INDEX IF NOT EXISTS idx_action_assign_member ON action(assign_member_id);

CREATE TABLE IF NOT EXISTS comment (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    entity_type TEXT NOT NULL,  -- task/topic/risk/feature/issue
    entity_id INTEGER NOT NULL,
    content TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    author TEXT
);

CREATE INDEX IF NOT EXISTS idx_comment_entity ON comment(entity_type, entity_id);

CREATE TABLE IF NOT EXISTS entity_link (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    source_type TEXT NOT NULL,  -- task/topic/risk/feature/issue
    source_id INTEGER NOT NULL,
    target_type TEXT NOT NULL,  -- task/topic/risk/feature/issue
    target_id INTEGER NOT NULL,
    link_type TEXT,  -- duplicate/relate/causal
    created_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_entity_link_source ON entity_link(source_type, source_id);
CREATE INDEX IF NOT EXISTS idx_entity_link_target ON entity_link(target_type, target_id);

CREATE TABLE IF NOT EXISTS custom_field (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    entity_type TEXT NOT NULL, -- task/topic/risk/feature/issue
    field_name TEXT NOT NULL,
    field_type TEXT NOT NULL,  -- text/number/date/enum/url
    enum_options TEXT,
    created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS custom_field_value (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    field_id INTEGER NOT NULL,
    entity_id INTEGER NOT NULL,
    value_text TEXT,
    value_number REAL,
    value_date INTEGER,
    created_at INTEGER NOT NULL,
    FOREIGN KEY(field_id) REFERENCES custom_field(id)
);

CREATE INDEX IF NOT EXISTS idx_custom_value_entity ON custom_field_value(field_id, entity_id);

--------------------------------------------------
-- MOD: DEVELOP
--------------------------------------------------

CREATE TABLE IF NOT EXISTS feature (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    summary TEXT NOT NULL,
    description TEXT,
    status INTEGER NOT NULL,
    priority INTEGER,
    assign_member_id INTEGER,
    story_id INTEGER,
    release_id INTEGER,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    FOREIGN KEY(assign_member_id) REFERENCES member(id)
);

CREATE INDEX IF NOT EXISTS idx_feature_story ON feature(story_id);
CREATE INDEX IF NOT EXISTS idx_feature_release ON feature(release_id);
CREATE INDEX IF NOT EXISTS idx_feature_assign_member ON feature(assign_member_id);

CREATE TABLE IF NOT EXISTS story (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    description TEXT,
    created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS issue (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    summary TEXT NOT NULL,
    description TEXT,
    status INTEGER NOT NULL,
    priority INTEGER,
    assign_member_id INTEGER,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    FOREIGN KEY(assign_member_id) REFERENCES member(id)
);

CREATE INDEX IF NOT EXISTS idx_issue_assign_member ON issue(assign_member_id);

CREATE TABLE IF NOT EXISTS release (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    description TEXT,
    start_date INTEGER,
    end_date INTEGER,
    created_at INTEGER NOT NULL
);

--------------------------------------------------
-- MOD: MEETING
--------------------------------------------------

CREATE TABLE IF NOT EXISTS meeting (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT,
    start_time INTEGER NOT NULL,
    end_time INTEGER,
    created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS meeting_note (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    meeting_id INTEGER NOT NULL,
    content_markdown TEXT NOT NULL,
    raw_json TEXT,
    generated_at INTEGER NOT NULL,
    FOREIGN KEY(meeting_id) REFERENCES meeting(id)
);

CREATE TABLE IF NOT EXISTS operation (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    meeting_id INTEGER NOT NULL,
    entity_type TEXT NOT NULL,
    entity_id INTEGER NOT NULL,
    operation_type TEXT NOT NULL,
    target_id INTEGER,
    field_name TEXT,
    old_value TEXT,
    new_value TEXT,
    timestamp INTEGER NOT NULL,
    FOREIGN KEY(meeting_id) REFERENCES meeting(id)
);

CREATE INDEX IF NOT EXISTS idx_operation_meeting ON operation(meeting_id);
CREATE INDEX IF NOT EXISTS idx_operation_entity ON operation(entity_type, entity_id);

--------------------------------------------------
-- MOD: EFFORT
--------------------------------------------------

CREATE TABLE IF NOT EXISTS member_effort (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    member_id INTEGER NOT NULL,
    task_id INTEGER,
    action_id INTEGER,
    hours REAL,
    created_at INTEGER NOT NULL,
    FOREIGN KEY(member_id) REFERENCES member(id)
);

CREATE INDEX IF NOT EXISTS idx_member_effort_member_id ON member_effort(member_id);

CREATE TABLE IF NOT EXISTS entity_effort (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    entity_type TEXT NOT NULL,
    entity_id INTEGER NOT NULL,
    hours REAL,
    created_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_entity_effort_entity ON entity_effort(entity_type, entity_id);
