-- title: Query Store regressed queries
-- engine: mssql
-- needs: VIEW DATABASE STATE
WITH windows AS (
    SELECT
        p.query_id,
        SUM(CASE WHEN i.start_time >= DATEADD(HOUR, -1, SYSDATETIMEOFFSET())
            THEN rs.count_executions ELSE 0 END) AS recent_executions,
        SUM(CASE WHEN i.start_time >= DATEADD(HOUR, -1, SYSDATETIMEOFFSET())
            THEN rs.avg_duration * rs.count_executions ELSE 0 END) AS recent_duration_us,
        SUM(CASE WHEN i.start_time < DATEADD(HOUR, -1, SYSDATETIMEOFFSET())
            THEN rs.count_executions ELSE 0 END) AS history_executions,
        SUM(CASE WHEN i.start_time < DATEADD(HOUR, -1, SYSDATETIMEOFFSET())
            THEN rs.avg_duration * rs.count_executions ELSE 0 END) AS history_duration_us
    FROM sys.query_store_runtime_stats AS rs
    JOIN sys.query_store_runtime_stats_interval AS i
        ON i.runtime_stats_interval_id = rs.runtime_stats_interval_id
    JOIN sys.query_store_plan AS p ON p.plan_id = rs.plan_id
    WHERE i.start_time >= DATEADD(DAY, -7, SYSDATETIMEOFFSET())
    GROUP BY p.query_id
),
regressed AS (
    SELECT TOP (50)
        w.query_id AS query_id,
        w.recent_executions AS recent_executions,
        w.history_executions AS history_executions,
        CAST(w.recent_duration_us / 1000.0 / NULLIF(w.recent_executions, 0) AS decimal(18, 2)) AS recent_avg_ms,
        CAST(w.history_duration_us / 1000.0 / NULLIF(w.history_executions, 0) AS decimal(18, 2)) AS history_avg_ms,
        CAST(w.recent_duration_us * 1.0 / NULLIF(w.recent_executions, 0)
            / NULLIF(w.history_duration_us / NULLIF(w.history_executions, 0), 0) AS decimal(18, 2)) AS ratio,
        qt.query_sql_text AS statement
    FROM windows AS w
    JOIN sys.query_store_query AS q ON q.query_id = w.query_id
    JOIN sys.query_store_query_text AS qt ON qt.query_text_id = q.query_text_id
    WHERE w.recent_executions > 0 AND w.history_executions > 0 AND w.history_duration_us > 0
        AND w.recent_duration_us * 1.0 / NULLIF(w.recent_executions, 0)
            > 1.5 * (w.history_duration_us / NULLIF(w.history_executions, 0))
    ORDER BY ratio DESC
)
SELECT 'ok' AS [status], query_id AS [query_id], recent_executions AS [recent_executions],
    history_executions AS [history_executions], recent_avg_ms AS [recent_avg_ms],
    history_avg_ms AS [history_avg_ms], ratio AS [ratio], statement AS [statement]
FROM regressed
UNION ALL
SELECT 'Query Store is off in ' + DB_NAME(), NULL, NULL, NULL, NULL, NULL, NULL, NULL
WHERE NOT EXISTS (SELECT 1 FROM sys.database_query_store_options WHERE actual_state > 0);
