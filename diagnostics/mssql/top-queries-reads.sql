-- title: Top queries by reads
-- engine: mssql
-- needs: VIEW SERVER STATE
-- delta-key: query_hash
WITH grouped AS (
    SELECT
        s.query_hash,
        SUM(s.execution_count) OVER (PARTITION BY s.query_hash) AS executions,
        SUM(s.total_worker_time) OVER (PARTITION BY s.query_hash) AS total_cpu_us,
        SUM(s.total_logical_reads) OVER (PARTITION BY s.query_hash) AS total_reads,
        SUM(s.total_elapsed_time) OVER (PARTITION BY s.query_hash) AS total_elapsed_us,
        MIN(s.creation_time) OVER (PARTITION BY s.query_hash) AS creation_time,
        MAX(s.last_execution_time) OVER (PARTITION BY s.query_hash) AS last_execution_time,
        s.sql_handle,
        s.statement_start_offset,
        s.statement_end_offset,
        ROW_NUMBER() OVER (PARTITION BY s.query_hash ORDER BY s.total_worker_time DESC) AS rn
    FROM sys.dm_exec_query_stats AS s
)
SELECT TOP (50)
    CONVERT(varchar(18), g.query_hash, 1) AS [query_hash],
    g.executions AS [executions],
    g.total_cpu_us / 1000 AS [total_cpu_ms],
    CAST(g.total_cpu_us / 1000.0 / g.executions AS decimal(18, 2)) AS [avg_cpu_ms],
    CAST(g.total_elapsed_us / 1000.0 / g.executions AS decimal(18, 2)) AS [avg_elapsed_ms],
    g.total_reads AS [total_reads],
    g.total_reads / g.executions AS [avg_reads],
    g.creation_time AS [creation_time],
    g.last_execution_time AS [last_execution_time],
    DB_NAME(t.dbid) AS [database],
    SUBSTRING(t.text, g.statement_start_offset / 2 + 1,
        (CASE WHEN g.statement_end_offset = -1 THEN DATALENGTH(t.text) ELSE g.statement_end_offset END
            - g.statement_start_offset) / 2 + 1) AS [statement]
FROM grouped AS g
OUTER APPLY sys.dm_exec_sql_text(g.sql_handle) AS t
WHERE g.rn = 1 AND g.executions > 0
ORDER BY g.total_reads DESC;
