# Capstone projects

Briefs only — you write the code. Host-testable SQL/RDBMS **mental models**
(no live Postgres). Injection topics are **defense-only**.

| Project | Goal |
|---------|------|
| [join-executor](./join-executor/) | Nested-loop + hash join over toy relations with tests |
| [isolation-anomaly-lab](./isolation-anomaly-lab/) | Schedule histories → detect ANSI anomalies by level |
| [wal-redo-sim](./wal-redo-sim/) | Append WAL then mutate; crash + redo to consistent state |
| [migration-expand-contract](./migration-expand-contract/) | Expand nullable → backfill → constrain with version gate |
| [pool-timeout-lab](./pool-timeout-lab/) | Bounded pool + acquire timeout + metrics |
| [sql-inject-gate](./sql-inject-gate/) | Parameterize API + reject concat builders (defense) |
