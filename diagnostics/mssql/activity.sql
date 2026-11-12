-- title: Activity
-- engine: mssql
-- needs: VIEW SERVER STATE
-- delta-key: session
SELECT
    s.session_id AS [session],
    s.login_name AS [login],
    s.host_name AS [host],
    s.program_name AS [program],
    DB_NAME(COALESCE(r.database_id, s.database_id)) AS [database],
    COALESCE(r.status, s.status) AS [status],
    r.command AS [command],
    r.wait_type AS [wait_type],
    r.wait_time AS [wait_ms],
    NULLIF(r.blocking_session_id, 0) AS [blocked_by],
    COALESCE(r.cpu_time, s.cpu_time) AS [cpu],
    COALESCE(r.logical_reads, s.logical_reads) AS [reads],
    s.open_transaction_count AS [open_tx],
    SUBSTRING(
        t.text,
        r.statement_start_offset / 2 + 1,
        (CASE WHEN r.statement_end_offset = -1 THEN DATALENGTH(t.text) ELSE r.statement_end_offset END
            - r.statement_start_offset) / 2 + 1
    ) AS [statement_text],
    CASE WHEN s.session_id = @@SPID THEN 1 ELSE 0 END AS [is_me]
FROM sys.dm_exec_sessions AS s
LEFT JOIN sys.dm_exec_requests AS r ON r.session_id = s.session_id
OUTER APPLY sys.dm_exec_sql_text(r.sql_handle) AS t
WHERE s.is_user_process = 1
ORDER BY CASE WHEN r.blocking_session_id > 0 THEN 0 ELSE 1 END, s.session_id;
