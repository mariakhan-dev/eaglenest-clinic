-- P0-2 proof schema: ordered second migration proves version sequencing.
ALTER TABLE visits ADD COLUMN status TEXT NOT NULL DEFAULT 'draft';
