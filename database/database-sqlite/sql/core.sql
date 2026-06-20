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

CREATE TABLE IF NOT EXISTS member (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    role TEXT NOT NULL,
    active INTEGER NOT NULL CHECK (active IN (0, 1)),
    active_due_date INTEGER,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
    -- FOREIGN KEY(role) REFERENCES member_role(id)
);

CREATE TABLE IF NOT EXISTS entity (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS topic (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    summary TEXT NOT NULL,
    description TEXT,
    status INTEGER NOT NULL,
    priority INTEGER NOT NULL,
    assign_member_id INTEGER NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    FOREIGN KEY(assign_member_id) REFERENCES member(id)
);

CREATE TABLE IF NOT EXISTS comment (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    entity_type INTEGER NOT NULL,  -- see entity(id)
    entity_id INTEGER NOT NULL,
    content TEXT NOT NULL,
    author INTEGER NOT NULL,
    created_at INTEGER NOT NULL,
    FOREIGN KEY(entity_type) REFERENCES entity(id),
    FOREIGN KEY(author) REFERENCES member(id)
);

CREATE INDEX IF NOT EXISTS idx_comment_entity ON comment(entity_type, entity_id);

CREATE TABLE IF NOT EXISTS task (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    entity_type INTEGER NOT NULL,  -- see entity(id)
    entity_id INTEGER NOT NULL,
    comment_id INTEGER NOT NULL, -- see comment(id)
    summary TEXT NOT NULL,
    status INTEGER NOT NULL,
    due_date INTEGER NOT NULL,
    assign_member_id INTEGER NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    FOREIGN KEY(entity_type) REFERENCES entity(id),
    FOREIGN KEY(assign_member_id) REFERENCES member(id),
    FOREIGN KEY(comment_id) REFERENCES comment(id)
);

CREATE INDEX IF NOT EXISTS idx_task_parent ON task(entity_type, entity_id);
CREATE INDEX IF NOT EXISTS idx_task_assign_member ON task(assign_member_id);

-- CREATE TABLE IF NOT EXISTS entity_relation (
--     id INTEGER PRIMARY KEY AUTOINCREMENT,
--     name TEXT NOT NULL,         -- duplicate
--     name_reverse TEXT NOT NULL, -- is duplicated by
--     created_at INTEGER NOT NULL
-- );

CREATE TABLE IF NOT EXISTS entity_link (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    source_type INTEGER NOT NULL,  -- see entity(id)
    source_id INTEGER NOT NULL,
    target_type INTEGER NOT NULL,  -- see entity(id)
    target_id INTEGER NOT NULL,
    relation INTEGER NOT NULL,
    created_at INTEGER NOT NULL,
    FOREIGN KEY(source_type) REFERENCES entity(id),
    FOREIGN KEY(target_type) REFERENCES entity(id),
    -- FOREIGN KEY(relation) REFERENCES entity_relation(id)
);

CREATE INDEX IF NOT EXISTS idx_entity_link_source ON entity_link(source_type, source_id);
CREATE INDEX IF NOT EXISTS idx_entity_link_target ON entity_link(target_type, target_id);

-- CREATE TABLE IF NOT EXISTS custom_field (
--     id INTEGER PRIMARY KEY AUTOINCREMENT,
--     entity_type TEXT NOT NULL, -- task/topic/risk/feature/issue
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
