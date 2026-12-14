-- Phase 15: indexes added after high-volume query review.
-- Report totals filter by status and a date derived from the record timestamp;
-- expression indexes keep those range scans off the full table.
CREATE INDEX IF NOT EXISTS idx_invoices_report_date
  ON invoices(status, substr(COALESCE(posted_at, created_at), 1, 10));
CREATE INDEX IF NOT EXISTS idx_payments_report_date
  ON payments(status, substr(received_at, 1, 10));
CREATE INDEX IF NOT EXISTS idx_expenses_report_date
  ON expenses(status, substr(paid_at, 1, 10));

-- Global list screens show newest first with LIMIT 200 and no patient filter.
CREATE INDEX IF NOT EXISTS idx_invoices_created_at
  ON invoices(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_payments_received_at
  ON payments(received_at DESC);

-- Communication history lists across all patients by recency.
CREATE INDEX IF NOT EXISTS idx_communication_log_created_at
  ON communication_log(created_at DESC);

INSERT OR REPLACE INTO app_meta (key, value, updated_at) VALUES ('schema', '14', strftime('%Y-%m-%dT%H:%M:%fZ','now'));
