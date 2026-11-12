-- title: Blocking
-- engine: mssql
-- needs: VIEW SERVER STATE
WITH waits AS (
    SELECT r.session_id, r.blocking_session_id
    FROM sys.dm_exec_requests AS r
    WHERE r.blocking_session_id <> 0 AND r.blocking_session_id <> r.session_id
),
heads AS (
    SELECT DISTINCT w.blocking_session_id AS session_id
    FROM waits AS w
    WHERE NOT EXISTS (SELECT 1 FROM waits AS b WHERE b.session_id = w.blocking_session_id)
),
tree AS (
    SELECT
        h.session_id,
        CAST(NULL AS smallint) AS blocked_by,
        0 AS depth,
        CAST(RIGHT('00000' + CAST(h.session_id AS varchar(5)), 5) AS varchar(900)) AS sort_path
    FROM heads AS h
    UNION ALL
    SELECT
        w.session_id,
        w.blocking_session_id,
        t.depth + 1,
        CAST(t.sort_path + '/' + RIGHT('00000' + CAST(w.session_id AS varchar(5)), 5) AS varchar(900))
    FROM waits AS w
    JOIN tree AS t ON w.blocking_session_id = t.session_id
    WHERE t.depth < 32
)
SELECT
    REPLICATE(N'    ', t.depth) + CAST(t.session_id AS nvarchar(5)) AS [chain],
    t.session_id AS [session],
    t.blocked_by AS [blocked_by],
    s.login_name AS [login],
    s.host_name AS [host],
    s.program_name AS [program],
    DB_NAME(COALESCE(r.database_id, s.database_id)) AS [database],
    COALESCE(r.status, s.status) AS [status],
    r.wait_type AS [wait_type],
    r.wait_time AS [wait_ms],
    r.wait_resource AS [wait_resource],
    s.open_transaction_count AS [open_tx],
    COALESCE(
        SUBSTRING(
            q.text,
            r.statement_start_offset / 2 + 1,
            (CASE WHEN r.statement_end_offset = -1 THEN DATALENGTH(q.text) ELSE r.statement_end_offset END
                - r.statement_start_offset) / 2 + 1
        ),
        b.event_info
    ) AS [statement_text],
    CASE WHEN t.session_id = @@SPID THEN 1 ELSE 0 END AS [is_me]
FROM tree AS t
JOIN sys.dm_exec_sessions AS s ON s.session_id = t.session_id
LEFT JOIN sys.dm_exec_requests AS r ON r.session_id = t.session_id
OUTER APPLY sys.dm_exec_sql_text(r.sql_handle) AS q
OUTER APPLY sys.dm_exec_input_buffer(t.session_id, NULL) AS b
ORDER BY t.sort_path
OPTION (MAXRECURSION 32);
