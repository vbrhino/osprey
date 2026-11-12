//! Reads the messages `SET STATISTICS IO, TIME ON` makes the server send into a per-table summary.
//! Only the English wording is understood; a message in another language is left to the raw text.

/// What one statement read from one table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableIo {
    /// Table name as the server wrote it.
    pub table: String,
    /// Scan count.
    pub scans: u64,
    /// Logical reads, from the buffer cache.
    pub logical_reads: u64,
    /// Physical reads, from disk.
    pub physical_reads: u64,
    /// Read-ahead reads.
    pub read_ahead_reads: u64,
}

/// The tables a run read and the time it took, with totals.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StatsSummary {
    /// One row per table message, in the order the server sent them.
    pub tables: Vec<TableIo>,
    /// Sum of the CPU time of all statements, in milliseconds.
    pub cpu_ms: u64,
    /// Sum of the elapsed time of all statements, in milliseconds.
    pub elapsed_ms: u64,
}

impl StatsSummary {
    /// Sum of the logical reads of all tables.
    pub fn logical_reads(&self) -> u64 {
        self.tables.iter().map(|table| table.logical_reads).sum()
    }
    /// Sum of the physical reads of all tables.
    pub fn physical_reads(&self) -> u64 {
        self.tables.iter().map(|table| table.physical_reads).sum()
    }
    /// Sum of the scan counts of all tables.
    pub fn scans(&self) -> u64 {
        self.tables.iter().map(|table| table.scans).sum()
    }
}

/// The summary of `messages`, or `None` when none of them is an English statistics message.
pub fn parse_statistics(messages: &[String]) -> Option<StatsSummary> {
    let mut summary = StatsSummary::default();
    let mut found = false;
    for message in messages {
        if let Some(table) = table_io(message) {
            summary.tables.push(table);
            found = true;
        } else if let Some((cpu, elapsed)) = execution_times(message) {
            summary.cpu_ms += cpu;
            summary.elapsed_ms += elapsed;
            found = true;
        }
    }
    found.then_some(summary)
}

/// `Table 'Orders'. Scan count 1, logical reads 8, physical reads 0, ...`
fn table_io(message: &str) -> Option<TableIo> {
    let rest = message.trim().strip_prefix("Table '")?;
    let (table, counters) = rest.split_once("'. ")?;
    Some(TableIo {
        table: table.to_owned(),
        scans: counter(counters, "Scan count ")?,
        logical_reads: counter(counters, "logical reads ")?,
        physical_reads: counter(counters, "physical reads ").unwrap_or(0),
        read_ahead_reads: counter(counters, "read-ahead reads ").unwrap_or(0),
    })
}

/// The number that follows `label` in `text`.
fn counter(text: &str, label: &str) -> Option<u64> {
    let start = text.find(label)? + label.len();
    let rest = &text[start..];
    let end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    rest[..end].parse().ok()
}

/// `SQL Server Execution Times: CPU time = 0 ms, elapsed time = 1 ms.`
fn execution_times(message: &str) -> Option<(u64, u64)> {
    if !message.contains("SQL Server Execution Times") {
        return None;
    }
    Some((
        counter(message, "CPU time = ")?,
        counter(message, "elapsed time = ")?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(messages: &[&str]) -> Vec<String> {
        messages
            .iter()
            .map(|message| (*message).to_owned())
            .collect()
    }

    // A join of two tables must give one row per table and totals that add them up.
    #[test]
    fn two_table_join_gives_two_rows_and_totals() {
        let summary = parse_statistics(&lines(&[
            "SQL Server parse and compile time: \n   CPU time = 3 ms, elapsed time = 3 ms.",
            "Table 'Customers'. Scan count 1, logical reads 4, physical reads 1, page server reads 0, read-ahead reads 2, page server read-ahead reads 0, lob logical reads 0, lob physical reads 0, lob page server reads 0, lob read-ahead reads 0, lob page server read-ahead reads 0.",
            "Table 'Orders'. Scan count 2, logical reads 8, physical reads 0, page server reads 0, read-ahead reads 0, page server read-ahead reads 0, lob logical reads 0, lob physical reads 0, lob page server reads 0, lob read-ahead reads 0, lob page server read-ahead reads 0.",
            "\n SQL Server Execution Times:\n   CPU time = 15 ms,  elapsed time = 20 ms.",
        ]))
        .expect("English messages parse");
        assert_eq!(summary.tables.len(), 2);
        assert_eq!(summary.tables[0].table, "Customers");
        assert_eq!(summary.tables[0].read_ahead_reads, 2);
        assert_eq!(summary.tables[1].scans, 2);
        assert_eq!(summary.logical_reads(), 12);
        assert_eq!(summary.physical_reads(), 1);
        assert_eq!((summary.cpu_ms, summary.elapsed_ms), (15, 20));
    }

    // Several statements report one time block each; the totals must add them, and an older server
    // that leaves out the physical and read-ahead counters must still give a row.
    #[test]
    fn times_add_up_and_missing_counters_read_as_zero() {
        let summary = parse_statistics(&lines(&[
            "Table '#tmp'. Scan count 1, logical reads 3.",
            "SQL Server Execution Times: CPU time = 5 ms,  elapsed time = 7 ms.",
            "SQL Server Execution Times: CPU time = 2 ms,  elapsed time = 4 ms.",
            "Table 'half'. Physical reads only.",
        ]))
        .expect("English");
        assert_eq!(
            summary.tables.len(),
            1,
            "a table line without counters is no row"
        );
        assert_eq!(summary.tables[0].physical_reads, 0);
        assert_eq!((summary.cpu_ms, summary.elapsed_ms), (7, 11));
    }

    // A server in another language must leave the parser empty-handed so the raw text shows.
    #[test]
    fn non_english_messages_give_nothing() {
        let german = lines(&[
            "Tabelle 'Orders'. Scananzahl 1, logische Lesevorgänge 8, physische Lesevorgänge 0.",
            "\n SQL Server-Ausführungszeiten:\n   CPU-Zeit = 0 ms, verstrichene Zeit = 1 ms.",
        ]);
        assert_eq!(parse_statistics(&german), None);
    }

    // PRINT output between the statistics must not count as a table or add time.
    #[test]
    fn unrelated_messages_are_ignored() {
        let summary = parse_statistics(&lines(&[
            "hello",
            "Table 'T'. Scan count 1, logical reads 3, physical reads 0.",
        ]))
        .expect("one table");
        assert_eq!(summary.tables.len(), 1);
        assert_eq!(summary.cpu_ms, 0);
    }
}
