CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);

CREATE TABLE categories (
  id INTEGER PRIMARY KEY,
  name TEXT NOT NULL UNIQUE COLLATE NOCASE CHECK (length(trim(name)) BETWEEN 1 AND 40),
  builtin INTEGER NOT NULL DEFAULT 0
);
INSERT INTO categories (name, builtin) VALUES
  ('Study', 1), ('Coding', 1), ('Work', 1), ('Reading', 1), ('Personal projects', 1);

CREATE TABLE tasks (
  id INTEGER PRIMARY KEY,
  title TEXT NOT NULL CHECK (length(trim(title)) BETWEEN 1 AND 200),
  description TEXT NOT NULL DEFAULT '',
  category TEXT NOT NULL,
  priority INTEGER NOT NULL DEFAULT 1 CHECK (priority BETWEEN 0 AND 2),
  estimate_min INTEGER CHECK (estimate_min IS NULL OR estimate_min BETWEEN 1 AND 6000),
  created_at INTEGER NOT NULL DEFAULT (unixepoch()),
  done_at INTEGER
);

-- `day` is the local calendar day the session ended on, so streaks and goals match the wall clock.
CREATE TABLE sessions (
  id INTEGER PRIMARY KEY,
  kind TEXT NOT NULL,
  category TEXT NOT NULL,
  task_id INTEGER REFERENCES tasks (id) ON DELETE SET NULL,
  started_at INTEGER NOT NULL,
  ended_at INTEGER NOT NULL,
  planned_secs INTEGER NOT NULL,
  focus_secs INTEGER NOT NULL,
  completed INTEGER NOT NULL,
  day TEXT NOT NULL
);
CREATE INDEX sessions_day ON sessions (day);
CREATE INDEX sessions_task ON sessions (task_id);

-- category NULL means the rule applies to every category.
CREATE TABLE rules (
  id INTEGER PRIMARY KEY,
  kind TEXT NOT NULL CHECK (kind IN ('site', 'app')),
  pattern TEXT NOT NULL,
  allow INTEGER NOT NULL DEFAULT 0,
  category TEXT,
  enabled INTEGER NOT NULL DEFAULT 1
);
CREATE UNIQUE INDEX rules_unique ON rules (kind, pattern, allow, ifnull(category, ''));

-- `target` is the rule that matched, never the full URL.
CREATE TABLE distractions (
  id INTEGER PRIMARY KEY,
  at INTEGER NOT NULL DEFAULT (unixepoch()),
  day TEXT NOT NULL DEFAULT (date('now', 'localtime')),
  kind TEXT NOT NULL,
  target TEXT NOT NULL,
  closed INTEGER NOT NULL
);
CREATE INDEX distractions_day ON distractions (day);

CREATE TABLE xp_events (
  id INTEGER PRIMARY KEY,
  day TEXT NOT NULL DEFAULT (date('now', 'localtime')),
  amount INTEGER NOT NULL,
  reason TEXT NOT NULL
);
CREATE UNIQUE INDEX xp_goal_once ON xp_events (day) WHERE reason = 'goal';

CREATE TABLE achievements (id TEXT PRIMARY KEY, unlocked_at INTEGER NOT NULL DEFAULT (unixepoch()));
