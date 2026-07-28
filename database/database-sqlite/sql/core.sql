PRAGMA foreign_keys = ON;

--------------------------------------------------
-- COMMON
--------------------------------------------------

CREATE TABLE IF NOT EXISTS database_info (
    _key TEXT PRIMARY KEY NOT NULL,
    _value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS database_version (
    main INTEGER NOT NULL,
    minor INTEGER NOT NULL,
    applied_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS modules (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,  -- develop/meeting/risk/effort
    created_at INTEGER NOT NULL
);

--------------------------------------------------
-- CORE
--------------------------------------------------

-- CREATE TABLE IF NOT EXISTS member_role (
--     id INTEGER PRIMARY KEY AUTOINCREMENT,
--     name TEXT NOT NULL,
--     alias TEXT NOT NULL,
--     created_at INTEGER NOT NULL
-- );

CREATE TABLE IF NOT EXISTS members (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    role TEXT,
    avatar TEXT,
    active INTEGER NOT NULL CHECK (active IN (0, 1)),
    active_due_date INTEGER,
    available INTEGER NOT NULL CHECK (available IN (0, 1)),
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
    -- FOREIGN KEY(role) REFERENCES member_role(id)
);

-- CREATE TABLE IF NOT EXISTS entities (
--     id INTEGER PRIMARY KEY AUTOINCREMENT,
--     name TEXT NOT NULL,
--     created_at INTEGER NOT NULL
-- );

CREATE TABLE IF NOT EXISTS tasks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    summary TEXT NOT NULL,
    description TEXT,
    assign_member_id INTEGER,
    priority INTEGER NOT NULL,
    status INTEGER NOT NULL,
    due_date INTEGER,
    available INTEGER NOT NULL CHECK (available IN (0, 1)),
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    FOREIGN KEY(assign_member_id) REFERENCES members(id)
);

CREATE TABLE IF NOT EXISTS tasks_comments (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    task_id INTEGER NOT NULL,
    content TEXT NOT NULL,
    author INTEGER NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    FOREIGN KEY(task_id) REFERENCES tasks(id),
    FOREIGN KEY(author) REFERENCES members(id)
);

CREATE INDEX IF NOT EXISTS idx_tasks_comments_task ON tasks_comments(task_id);

CREATE TABLE IF NOT EXISTS tasks_actions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    task_id INTEGER NOT NULL,
    comment_id INTEGER NOT NULL,
    summary TEXT NOT NULL,
    assign_member_id INTEGER NOT NULL,
    closed INTEGER NOT NULL CHECK (closed IN (0, 1)),
    due_date INTEGER NOT NULL,
    remark TEXT,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    FOREIGN KEY(assign_member_id) REFERENCES members(id),
    FOREIGN KEY(task_id) REFERENCES tasks(id),
    FOREIGN KEY(comment_id) REFERENCES tasks_comments(id)
);

CREATE INDEX IF NOT EXISTS idx_tasks_actions_task ON tasks_actions(task_id);
CREATE INDEX IF NOT EXISTS idx_tasks_actions_comment ON tasks_actions(comment_id);
CREATE INDEX IF NOT EXISTS idx_tasks_actions_assign_member ON tasks_actions(assign_member_id);

CREATE TABLE IF NOT EXISTS tasks_activities (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    task_id INTEGER NOT NULL,
    member_id INTEGER NOT NULL,
    field TEXT NOT NULL, -- assign_member_id/priority/status/due_date
    old_value INTEGER NOT NULL,
    new_value INTEGER NOT NULL,
    created_at INTEGER NOT NULL,
    FOREIGN KEY(task_id) REFERENCES tasks(id),
    FOREIGN KEY(member_id) REFERENCES members(id)
);

-- CREATE TABLE IF NOT EXISTS entity_relation (
--     id INTEGER PRIMARY KEY AUTOINCREMENT,
--     name TEXT NOT NULL,         -- duplicate
--     name_reverse TEXT NOT NULL, -- is duplicated by
--     created_at INTEGER NOT NULL
-- );

CREATE TABLE IF NOT EXISTS entity_link (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    source_id INTEGER NOT NULL,
    source_type TEXT NOT NULL, -- task/risk/feature/issue
    target_id INTEGER NOT NULL,
    target_type TEXT NOT NULL, -- task/risk/feature/issue
    relation INTEGER NOT NULL,
    created_at INTEGER NOT NULL
    -- FOREIGN KEY(source_type) REFERENCES entity(id),
    -- FOREIGN KEY(target_type) REFERENCES entity(id),
    -- FOREIGN KEY(relation) REFERENCES entity_relation(id)
);

CREATE INDEX IF NOT EXISTS idx_entity_link_source ON entity_link(source_type, source_id);
CREATE INDEX IF NOT EXISTS idx_entity_link_target ON entity_link(target_type, target_id);

-- CREATE TABLE IF NOT EXISTS custom_field (
--     id INTEGER PRIMARY KEY AUTOINCREMENT,
--     entity_type TEXT NOT NULL, -- task/risk/feature/issue
--     field_name TEXT NOT NULL,
--     field_type TEXT NOT NULL,  -- text/number/date/enum/url
--     enum_options TEXT,
--     created_at INTEGER NOT NULL
-- );

-- CREATE TABLE IF NOT EXISTS custom_field_value (
--     id INTEGER PRIMARY KEY AUTOINCREMENT,
--     field_id INTEGER NOT NULL,
--     entity_id INTEGER NOT NULL,
--     value_text TEXT,
--     value_number REAL,
--     value_date INTEGER,
--     created_at INTEGER NOT NULL,
--     FOREIGN KEY(field_id) REFERENCES custom_field(id)
-- );

-- CREATE INDEX IF NOT EXISTS idx_custom_value_entity ON custom_field_value(field_id, entity_id);
