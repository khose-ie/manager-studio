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

--------------------------------------------------
-- MOD: RISK MANAGEMENT
--------------------------------------------------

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
