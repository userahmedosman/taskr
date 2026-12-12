DELETE FROM tasks;

ALTER TABLE tasks ADD COLUMN owner_id UUID NOT NULL;

CREATE INDEX tasks_owner_id_idx ON tasks(owner_id);