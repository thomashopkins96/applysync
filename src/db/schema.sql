CREATE TABLE IF NOT EXISTS job_applications (
  id                              INTEGER PRIMARY KEY AUTOINCREMENT,
  thread_id                       TEXT UNIQUE,
  job_title                       TEXT,
  company                         TEXT,
  position_role                   TEXT,
  where_applied                   TEXT,
  date_applied                    TEXT,
  status                          TEXT NOT NULL DEFAULT 'Unknown',
  status_context                  TEXT,
  last_contact_date               TEXT,
  last_correspondence_summary     TEXT,
  contact_name                    TEXT,
  contact_email                   TEXT,
  follow_up_tasks                 TEXT,
  created_at                      TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
  updated_at                      TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
);

CREATE INDEX IF NOT EXISTS idx_job_applications_status ON job_applications(status);
CREATE INDEX IF NOT EXISTS idx_job_applications_company ON job_applications(company);
CREATE TABLE IF NOT EXISTS sync_state (
  id            INTEGER PRIMARY KEY CHECK (id = 1),
  last_sync_at  TEXT
);
INSERT OR IGNORE INTO sync_state (id) VALUES (1);
