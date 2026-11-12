-- title: Query Store top consumers
-- engine: mssql
-- needs: VIEW DATABASE STATE
WITH usage AS (
    SELECT
        rs.plan_id,
        SUM(rs.count_executions) AS executions,
        SUM(rs.avg_duration * rs.count_executions) AS total_duration_us,
        SUM(rs.avg_cpu_time * rs.count_executions) AS total_cpu_us,
        SUM(rs.avg_logical_io_reads * rs.count_executions) AS total_reads
    FROM sys.query_store_runtime_stats AS rs
    JOIN sys.query_store_runtime_stats_interval AS i
        ON i.runtime_stats_interval_id = rs.runtime_stats_interval_id
    WHERE i.start_time >= DATEADD(DAY, -1, SYSDATETIMEOFFSET())
    GROUP BY rs.plan_id
),
top_plans AS (
    SELECT TOP (50)
        q.query_id AS query_id,
        p.plan_id AS plan_id,
        u.executions AS executions,
        CAST(u.total_cpu_us / 1000.0 AS decimal(18, 2)) AS total_cpu_ms,
        CAST(u.total_cpu_us / 1000.0 / NULLIF(u.executions, 0) AS decimal(18, 2)) AS avg_cpu_ms,
        CAST(u.total_duration_us / 1000.0 / NULLIF(u.executions, 0) AS decimal(18, 2)) AS avg_duration_ms,
        CAST(u.total_reads / NULLIF(u.executions, 0) AS decimal(18, 2)) AS avg_reads,
        p.is_forced_plan AS forced,
        qt.query_sql_text AS statement
    FROM usage AS u
    JOIN sys.query_store_plan AS p ON p.plan_id = u.plan_id
    JOIN sys.query_store_query AS q ON q.query_id = p.query_id
    JOIN sys.query_store_query_text AS qt ON qt.query_text_id = q.query_text_id
    WHERE u.executions > 0
    ORDER BY u.total_cpu_us DESC
)
SELECT 'ok' AS [status], query_id AS [query_id], plan_id AS [plan_id], executions AS [executions],
    total_cpu_ms AS [total_cpu_ms], avg_cpu_ms AS [avg_cpu_ms], avg_duration_ms AS [avg_duration_ms],
    avg_reads AS [avg_reads], forced AS [forced], statement AS [statement]
FROM top_plans
UNION ALL
SELECT 'Query Store is off in ' + DB_NAME(), NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL
WHERE NOT EXISTS (SELECT 1 FROM sys.database_query_store_options WHERE actual_state > 0);
