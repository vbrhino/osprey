-- title: Open transactions
-- engine: mssql
-- needs: VIEW SERVER STATE
SELECT
    st.session_id AS [session],
    s.login_name AS [login],
    s.host_name AS [host],
    DB_NAME(dt.database_id) AS [database],
    at.transaction_begin_time AS [started],
    DATEDIFF(SECOND, at.transaction_begin_time, GETDATE()) AS [age_s],
    dt.database_transaction_log_bytes_used AS [log_bytes],
    CASE WHEN s.status = 'sleeping' THEN 1 ELSE 0 END AS [sleeping],
    q.text AS [last_statement],
    CASE WHEN st.session_id = @@SPID THEN 1 ELSE 0 END AS [is_me]
FROM sys.dm_tran_session_transactions AS st
JOIN sys.dm_tran_active_transactions AS at ON at.transaction_id = st.transaction_id
JOIN sys.dm_exec_sessions AS s ON s.session_id = st.session_id
LEFT JOIN sys.dm_tran_database_transactions AS dt ON dt.transaction_id = st.transaction_id
LEFT JOIN sys.dm_exec_connections AS c ON c.session_id = st.session_id
OUTER APPLY sys.dm_exec_sql_text(c.most_recent_sql_handle) AS q
WHERE s.is_user_process = 1
ORDER BY at.transaction_begin_time, st.session_id;

SELECT
    d.name AS [database],
    d.log_reuse_wait_desc AS [log_reuse_wait_desc]
FROM sys.databases AS d
ORDER BY d.name;
