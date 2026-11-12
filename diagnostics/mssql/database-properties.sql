-- title: Database properties
-- engine: mssql
-- needs: VIEW ANY DATABASE
SELECT
    d.name AS [database],
    d.compatibility_level AS [compatibility],
    d.recovery_model_desc AS [recovery_model],
    d.collation_name AS [collation],
    d.is_read_committed_snapshot_on AS [rcsi],
    d.snapshot_isolation_state_desc AS [snapshot_isolation],
    d.state_desc AS [state],
    CASE WHEN d.is_query_store_on = 1 THEN 'ON' ELSE 'OFF' END AS [query_store],
    (SELECT COUNT(*) FROM sys.master_files AS f WHERE f.database_id = d.database_id) AS [files],
    (SELECT STRING_AGG(
            f.name COLLATE DATABASE_DEFAULT + ' (' + f.type_desc COLLATE DATABASE_DEFAULT + ', ' + CAST(f.size / 128 AS varchar(20)) + ' MB, growth '
            + CASE WHEN f.is_percent_growth = 1 THEN CAST(f.growth AS varchar(20)) + ' %'
                   ELSE CAST(f.growth / 128 AS varchar(20)) + ' MB' END
            + CASE WHEN f.max_size = -1 THEN '' ELSE ', max ' + CAST(f.max_size / 128 AS varchar(20)) + ' MB' END
            + ')', '; ')
        FROM sys.master_files AS f WHERE f.database_id = d.database_id) AS [files_growth],
    COALESCE(CONVERT(varchar(19), b.last_full, 120), 'n/a') AS [last_full_backup],
    COALESCE(CAST(DATEDIFF(HOUR, b.last_full, GETDATE()) AS varchar(20)), 'n/a') AS [full_age_hours],
    COALESCE(CONVERT(varchar(19), b.last_diff, 120), 'n/a') AS [last_diff_backup],
    COALESCE(CAST(DATEDIFF(HOUR, b.last_diff, GETDATE()) AS varchar(20)), 'n/a') AS [diff_age_hours],
    COALESCE(CONVERT(varchar(19), b.last_log, 120), 'n/a') AS [last_log_backup],
    COALESCE(CAST(DATEDIFF(HOUR, b.last_log, GETDATE()) AS varchar(20)), 'n/a') AS [log_age_hours]
FROM sys.databases AS d
LEFT JOIN (
    SELECT
        database_name,
        MAX(CASE WHEN type = 'D' THEN backup_finish_date END) AS last_full,
        MAX(CASE WHEN type = 'I' THEN backup_finish_date END) AS last_diff,
        MAX(CASE WHEN type = 'L' THEN backup_finish_date END) AS last_log
    FROM msdb.dbo.backupset
    GROUP BY database_name
) AS b ON b.database_name = d.name
ORDER BY d.name;
