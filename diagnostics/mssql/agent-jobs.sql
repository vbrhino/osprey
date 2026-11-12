-- title: Agent jobs
-- engine: mssql
-- needs: SQLAgentReaderRole in msdb
SELECT
    j.name AS [job],
    j.enabled AS [enabled],
    CASE h.run_status WHEN 0 THEN 'Failed' WHEN 1 THEN 'Succeeded' WHEN 2 THEN 'Retry'
        WHEN 3 THEN 'Cancelled' WHEN 4 THEN 'In progress' ELSE 'n/a' END AS [last_outcome],
    msdb.dbo.agent_datetime(h.run_date, h.run_time) AS [last_run],
    CASE WHEN h.run_duration IS NULL THEN NULL
        ELSE h.run_duration / 10000 * 3600 + h.run_duration / 100 % 100 * 60 + h.run_duration % 100
    END AS [last_duration_s],
    n.next_run AS [next_run],
    CASE WHEN a.start_execution_date IS NOT NULL AND a.stop_execution_date IS NULL
        THEN 1 ELSE 0 END AS [running_now],
    h.message AS [last_message]
FROM msdb.dbo.sysjobs AS j
LEFT JOIN msdb.dbo.sysjobhistory AS h
    ON h.job_id = j.job_id AND h.step_id = 0
    AND h.instance_id = (
        SELECT MAX(h2.instance_id) FROM msdb.dbo.sysjobhistory AS h2
        WHERE h2.job_id = j.job_id AND h2.step_id = 0)
LEFT JOIN (
    SELECT job_id, MIN(msdb.dbo.agent_datetime(next_run_date, next_run_time)) AS next_run
    FROM msdb.dbo.sysjobschedules
    WHERE next_run_date > 0
    GROUP BY job_id
) AS n ON n.job_id = j.job_id
LEFT JOIN msdb.dbo.sysjobactivity AS a
    ON a.job_id = j.job_id
    AND a.session_id = (SELECT MAX(session_id) FROM msdb.dbo.syssessions)
ORDER BY [running_now] DESC, j.name;
