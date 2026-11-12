-- title: Deadlocks
-- engine: mssql
-- needs: VIEW SERVER STATE
WITH reports AS (
    SELECT
        CAST(e.event_data AS xml) AS report,
        e.timestamp_utc AS timestamp_utc
    FROM sys.fn_xe_file_target_read_file('system_health*.xel', NULL, NULL, NULL) AS e
    WHERE e.object_name = 'xml_deadlock_report'
)
SELECT
    DATEADD(MINUTE, DATEDIFF(MINUTE, GETUTCDATE(), GETDATE()), r.timestamp_utc) AS [time],
    r.report.value('(event/data/value/deadlock/victim-list/victimProcess/@id)[1]', 'varchar(100)') AS [victim_process],
    r.report.value('(event/data/value/deadlock/process-list/process[@id = (../../victim-list/victimProcess/@id)[1]]/@loginname)[1]', 'nvarchar(128)') AS [victim_login],
    r.report.value('(event/data/value/deadlock/process-list/process[@id = (../../victim-list/victimProcess/@id)[1]]/inputbuf)[1]', 'nvarchar(max)') AS [victim_statement],
    r.report AS [deadlock_xml]
FROM reports AS r
WHERE r.timestamp_utc >= DATEADD(HOUR, -24, GETUTCDATE())
ORDER BY r.timestamp_utc DESC;
