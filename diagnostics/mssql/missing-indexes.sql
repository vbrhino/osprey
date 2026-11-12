-- title: Missing indexes
-- engine: mssql
-- needs: VIEW SERVER STATE
SELECT TOP (50)
    d.statement AS [table],
    CAST(s.avg_total_user_cost * s.avg_user_impact * (s.user_seeks + s.user_scans) AS decimal(18, 2)) AS [improvement],
    s.user_seeks AS [seeks],
    s.user_scans AS [scans],
    s.avg_user_impact AS [impact_pct],
    d.equality_columns AS [equality_columns],
    d.inequality_columns AS [inequality_columns],
    d.included_columns AS [included_columns],
    CONCAT(
        'CREATE INDEX [IX_missing_', d.index_handle, '] ON ', d.statement,
        ' (', d.equality_columns,
        CASE WHEN d.equality_columns IS NOT NULL AND d.inequality_columns IS NOT NULL THEN ', ' END,
        d.inequality_columns, ')',
        CASE WHEN d.included_columns IS NOT NULL THEN ' INCLUDE (' + d.included_columns + ')' END
    ) AS [create_index],
    (SELECT sqlserver_start_time FROM sys.dm_os_sys_info) AS [engine_started]
FROM sys.dm_db_missing_index_details AS d
JOIN sys.dm_db_missing_index_groups AS g ON g.index_handle = d.index_handle
JOIN sys.dm_db_missing_index_group_stats AS s ON s.group_handle = g.index_group_handle
ORDER BY s.avg_total_user_cost * s.avg_user_impact * (s.user_seeks + s.user_scans) DESC;
