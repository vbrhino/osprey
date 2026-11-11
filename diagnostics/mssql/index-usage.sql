-- title: Index usage
-- engine: mssql
-- needs: VIEW DATABASE STATE
SELECT
    SCHEMA_NAME(o.schema_id) AS [schema],
    o.name AS [table],
    COALESCE(i.name, 'HEAP') AS [index],
    i.type_desc AS [type],
    i.is_primary_key AS [primary_key],
    i.is_unique AS [is_unique],
    COALESCE(u.user_seeks, 0) AS [seeks],
    COALESCE(u.user_scans, 0) AS [scans],
    COALESCE(u.user_lookups, 0) AS [lookups],
    COALESCE(u.user_seeks, 0) + COALESCE(u.user_scans, 0) + COALESCE(u.user_lookups, 0) AS [reads],
    COALESCE(u.user_updates, 0) AS [updates],
    CASE WHEN u.last_user_seek > u.last_user_scan THEN u.last_user_seek ELSE COALESCE(u.last_user_scan, u.last_user_seek) END AS [last_read],
    CASE
        WHEN COALESCE(u.user_seeks, 0) + COALESCE(u.user_scans, 0) + COALESCE(u.user_lookups, 0) = 0
            AND COALESCE(u.user_updates, 0) > 0
            AND i.is_primary_key = 0 AND i.is_unique = 0 AND i.is_unique_constraint = 0
        THEN 1 ELSE 0
    END AS [unused]
FROM sys.indexes AS i
JOIN sys.objects AS o ON o.object_id = i.object_id AND o.type = 'U' AND o.is_ms_shipped = 0
LEFT JOIN sys.dm_db_index_usage_stats AS u
    ON u.database_id = DB_ID() AND u.object_id = i.object_id AND u.index_id = i.index_id
ORDER BY [unused] DESC, [updates] DESC, [schema], [table], [index];
