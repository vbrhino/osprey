-- title: Locks
-- engine: mssql
-- needs: VIEW SERVER STATE
SELECT
    l.request_session_id AS [session],
    DB_NAME(l.resource_database_id) AS [database],
    l.resource_type AS [resource_type],
    o.name AS [object],
    i.name AS [index],
    l.request_mode AS [mode],
    l.request_status AS [status],
    COUNT(*) AS [locks],
    CASE WHEN l.request_session_id = @@SPID THEN 1 ELSE 0 END AS [is_me]
FROM sys.dm_tran_locks AS l
LEFT JOIN sys.partitions AS p
    ON l.resource_database_id = DB_ID()
    AND l.resource_type IN ('KEY', 'PAGE', 'RID', 'HOBT')
    AND p.hobt_id = l.resource_associated_entity_id
LEFT JOIN sys.objects AS o
    ON l.resource_database_id = DB_ID()
    AND o.object_id = CASE WHEN l.resource_type = 'OBJECT' THEN l.resource_associated_entity_id ELSE p.object_id END
LEFT JOIN sys.indexes AS i ON i.object_id = p.object_id AND i.index_id = p.index_id
GROUP BY
    l.request_session_id, l.resource_database_id, l.resource_type, o.name, i.name, l.request_mode, l.request_status
ORDER BY
    CASE WHEN l.request_status = 'WAIT' THEN 0 ELSE 1 END,
    l.request_session_id, [database], [object], [mode];
