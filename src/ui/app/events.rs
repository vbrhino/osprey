//! The events the connections report: applied to the tree and to the tab that ran the query.

use crate::kv::protocol::{KeyCursor, KeyHeader};
use crate::pulsar::messages::{self, Message};
use crate::pulsar::schema::Schema;
use crate::pulsar::tree::TopicStats;
use crate::ui::tabs::GroupReaders;

use super::*;

impl App {
    /// Hands every AI answer that arrived since the last frame to the panel, which keeps following
    /// only the request it started.
    pub(super) fn drain_ai_events(&mut self) {
        while let Ok(event) = self.ai.events.try_recv() {
            self.ai_panel.apply(&event);
        }
    }

    /// Hands every event that arrived since the last frame to the link that sent it: the tree first,
    /// then the tab that ran its query and the state of its connection. Every link drains its own
    /// channel, so the rows of a query on one connection are read while another runs its own. A
    /// channel whose thread is gone ends its link after the events it still held.
    pub(super) fn drain_events(&mut self) {
        let mut arrived: Vec<(i64, Event)> = Vec::new();
        let mut stopped: Vec<i64> = Vec::new();
        for link in &self.links {
            loop {
                match link.events().try_recv() {
                    Ok(event) => arrived.push((link_id(link), event)),
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        stopped.push(link_id(link));
                        break;
                    }
                }
            }
        }
        for (profile_id, event) in arrived {
            self.apply_event(profile_id, event);
        }
        for profile_id in stopped {
            self.channel_closed(profile_id);
        }
        self.retire_run_on();
    }

    /// Answers one event of `profile_id`: nothing when its link closed earlier in the same frame.
    pub(super) fn apply_event(&mut self, profile_id: i64, event: Event) {
        if self.link_index(profile_id).is_none() {
            return;
        }
        let event = self.explain_failure(profile_id, event);
        let event = self.stopped_by_user(profile_id, event);
        let Some(event) = self.index_details.apply(profile_id, event) else {
            return;
        };
        // A connection that names itself is only ready to run once its session has taken that
        // answer, which happens below: the DB thread sends `Connected` and `ContextChanged` in one
        // go, so the run waiting for this connection is asked for after the session moved.
        let names_itself = matches!(&event, Event::Connected { .. } | Event::ContextChanged(_));
        let connected = matches!(&event, Event::Connected { .. });
        match event {
            // The tree answers the asks of its own nodes; the databases it lists carry the
            // confirm-before-write settings its menus show.
            Event::Explored {
                node: Node::Databases,
                ref items,
                ..
            } => {
                if self
                    .link_mut(profile_id)
                    .is_some_and(|link| link.tree.apply(&event))
                {
                    self.show_confirm_writes_of(profile_id, items);
                    return;
                }
            }
            Event::Explored { .. } | Event::ExploreFailed { .. } | Event::Contents { .. } => {
                if self
                    .link_mut(profile_id)
                    .is_some_and(|link| link.tree.apply(&event))
                {
                    return;
                }
            }
            // A catalog answer names the database it was read from, which need not be the one
            // queries run in now: a switch that came between the ask and the answer would
            // otherwise file these objects under the database the user switched to.
            Event::Catalog {
                ref database,
                objects,
            } => {
                self.file_catalog(profile_id, database, objects);
                return;
            }
            Event::Definition { request_id, text } => {
                if request_id == self.definition_id {
                    self.show_definition(profile_id, text);
                }
                return;
            }
            Event::DefinitionFailed {
                request_id,
                message,
            } => {
                if request_id == self.definition_id {
                    self.definition_error = Some(message);
                }
                return;
            }
            Event::Schema {
                request_id,
                objects,
            } => {
                self.schema_compare.file(request_id, Ok(objects));
                return;
            }
            Event::SchemaFailed {
                request_id,
                message,
            } => {
                self.schema_compare.file(request_id, Err(message));
                return;
            }
            Event::SearchHits {
                request_id,
                database,
                hits,
            } => {
                self.search_answered(profile_id, request_id, database, Ok(hits));
                return;
            }
            Event::SearchFailed {
                request_id,
                database,
                message,
            } => {
                self.search_answered(profile_id, request_id, database, Err(message));
                return;
            }
            Event::ScriptSubject {
                request_id,
                subject,
            } => {
                self.show_script(profile_id, request_id, Ok(*subject));
                return;
            }
            Event::ScriptSubjectFailed {
                request_id,
                message,
            } => {
                self.show_script(profile_id, request_id, Err(message));
                return;
            }
            Event::TableDetails {
                request_id,
                details,
            } => {
                self.file_details(request_id, Details::Ready(details));
                return;
            }
            Event::TableDetailsFailed {
                request_id,
                message,
            } => {
                self.file_details(request_id, Details::Failed(message));
                return;
            }
            // The guard's reading of a table: a tab that got none, or got a failure, runs its
            // queries unasked.
            Event::SlowFacts { request_id, facts } => {
                self.file_slow_facts(request_id, Some(*facts));
                return;
            }
            Event::SlowFactsFailed { request_id, .. } => {
                self.file_slow_facts(request_id, None);
                return;
            }
            // A result set belongs to the tab that ran the query: it opens there whichever tab the
            // user is looking at, and a tab the user closed drops it.
            Event::ResultStarted {
                query_id,
                set_index,
                ref columns,
            } => {
                self.begin_set(profile_id, query_id, set_index, columns);
                return;
            }
            Event::Rows {
                query_id,
                set_index,
                rows,
            } => {
                self.add_rows(profile_id, query_id, set_index, rows);
                return;
            }
            // How far a key is read belongs to the tab that read it: `Load more` continues from the
            // cursor this page left, and the status line divides what it shows by what the key holds.
            Event::KeyPage {
                query_id,
                entries,
                total,
                next,
            } => {
                self.file_key_page(profile_id, query_id, entries, total, next);
                return;
            }
            // What a key is belongs to the tab that read it: the row above its value shows these
            // figures and asks for no more of them.
            Event::KeyHeader { query_id, header } => {
                self.file_key_header(profile_id, query_id, header);
                return;
            }
            // Who reads one group of a stream belongs to the tab whose pill was clicked: the answer
            // of a group since replaced, or of a tab since closed, is dropped.
            Event::KeyConsumers {
                request_id,
                group,
                consumers,
            } => {
                self.file_readers(request_id, GroupReaders::Ready { group, consumers });
                return;
            }
            Event::KeyConsumersFailed {
                request_id,
                group,
                message,
            } => {
                self.file_readers(request_id, GroupReaders::Failed { group, message });
                return;
            }
            // The plans belong to the tab that asked for them: one of a query the user replaced
            // would take the results of the tab now on screen.
            Event::Plan { query_id, xml } => {
                self.show_plans(profile_id, query_id, xml);
                return;
            }
            // The run stays busy while it waits; the bar offers more rows or a stop.
            Event::Paused { query_id, rows } => {
                self.run_paused(profile_id, query_id, rows);
                return;
            }
            Event::Info { query_id, message } => {
                self.note(profile_id, query_id, TabMessage::Info(message));
                return;
            }
            Event::StatementDone { query_id, rows } => {
                self.note(profile_id, query_id, TabMessage::RowsAffected(rows));
                return;
            }
            Event::BatchError { query_id, message } => {
                self.note(profile_id, query_id, TabMessage::Error(message));
                return;
            }
            Event::Messages { query_id, lines } => {
                self.file_messages(profile_id, query_id, lines);
                return;
            }
            Event::ConnectFailed { ref message } => {
                self.connect_failed(profile_id, message.clone());
                return;
            }
            Event::Connected { .. } => {
                self.profile_error = None;
                self.connect_error.remove(&profile_id);
                if self.is_active(profile_id) {
                    self.use_error = None;
                    self.settings_error = None;
                    self.definition_error = None;
                }
                self.retire_run_state(profile_id);
                if let Some(link) = self.link_mut(profile_id) {
                    link.session_set = SessionSet::default();
                    link.tree.reset();
                }
                self.index_fields.forget(profile_id);
                self.index_details.forget(profile_id);
                self.request_databases(profile_id);
                self.save_typed_password(profile_id);
            }
            Event::Disconnected => {
                self.profile_error = None;
                self.close_link(profile_id);
                return;
            }
            Event::ContextChanged(ref key) => {
                // What the window shows belongs to the connection of the tab on screen: a
                // connection running in the background keeps its log, its stars and its failures to
                // itself, and takes the tree and the panel no further than its own link.
                let on_screen = self.is_active(profile_id);
                if on_screen {
                    self.use_error = None;
                }
                // The question names the database its script runs in, so it goes with the database
                // it was asked for; answering it after a switch would run the script somewhere the
                // user never agreed to.
                self.drop_question_of(profile_id);
                self.load_confirm_writes(profile_id, key);
                if on_screen {
                    let loaded = self.read_history(key);
                    self.set_history(loaded);
                }
                self.reload_favorites(profile_id, &key.server_name);
                self.reload_recents(profile_id, &key.server_name);
                self.request_catalog(profile_id, key);
            }
            Event::UseFailed {
                ref database,
                ref message,
            } => {
                // A catalog the DB thread could not read is reported as a database this connection
                // cannot read, so the ask goes back on the table.
                let was_pending = self.link(profile_id).is_some_and(|link| {
                    link.catalog_pending
                        .as_ref()
                        .is_some_and(|pending| pending.database == *database)
                });
                if was_pending && let Some(link) = self.link_mut(profile_id) {
                    link.catalog_pending = None;
                }
                if self.is_active(profile_id) {
                    self.use_error = Some(format!("cannot use {database}: {message}"));
                }
            }
            Event::QueryDone {
                query_id,
                elapsed,
                total_rows,
            } => {
                self.finish_tab(
                    profile_id,
                    query_id,
                    Status::Done {
                        rows: total_rows,
                        elapsed,
                    },
                );
            }
            Event::QueryFailed {
                query_id,
                ref message,
            } => {
                // A cancel drops the socket and opens a fresh server session: its options are gone.
                if let Some(link) = self.link_mut(profile_id)
                    && link.cancelling
                {
                    link.session_set = SessionSet::default();
                }
                // An error the driver reports without a batch error before it still reads in Messages.
                let error = TabMessage::Error(message.clone());
                if let Some(tab) = self.tabs.running(profile_id, query_id)
                    && !tab.messages.contains(&error)
                {
                    tab.messages.push(error);
                }
                self.finish_tab(profile_id, query_id, Status::Failed(message.clone()));
            }
            // A scan answer belongs to the key tree of its own connection.
            Event::KeysScanned { .. } | Event::ScanFailed { .. } => {
                if let Some(link) = self.link_mut(profile_id) {
                    link.tree.apply(&event);
                }
                return;
            }
            // A listing answer belongs to the index tree of its own connection.
            Event::EsListed { .. } | Event::EsListFailed { .. } => {
                self.index_fields.apply(profile_id, &event);
                if let Some(link) = self.link_mut(profile_id) {
                    link.tree.apply(&event);
                }
                return;
            }
            // A topic listing answer belongs to the topic tree of its own connection.
            Event::PulsarListed { .. } | Event::PulsarListFailed { .. } => {
                if let Some(link) = self.link_mut(profile_id) {
                    link.tree.apply(&event);
                }
                return;
            }
            // What a topic's figures are belongs to the tab that read them: the page above them
            // shows these and asks for no more of them.
            Event::PulsarStats { query_id, stats } => {
                self.file_topic_stats(profile_id, query_id, stats);
                return;
            }
            // A message of a topic walk belongs to the tab that read it, and is listed as it comes.
            Event::PulsarMessage { query_id, message } => {
                self.file_topic_message(profile_id, query_id, message);
                return;
            }
            // What a topic's schema is belongs to the page of that topic and to the connection that
            // heard it: the page reads its payloads with it, and the next page of the same topic gets
            // the answer without another call of the broker.
            Event::PulsarSchema { topic, schema } => {
                self.file_topic_schema(
                    profile_id,
                    &topic,
                    schema.map_or(Schema::Absent, Schema::Held),
                );
                return;
            }
            Event::PulsarSchemaFailed { topic, message } => {
                self.file_topic_schema(profile_id, &topic, Schema::Failed(message));
                return;
            }
            Event::Health(_) | Event::HealthFailed(_) => {
                self.apply_health(profile_id, event);
                return;
            }
        }
        if let Some(link) = self.link_mut(profile_id) {
            link.session.apply(event);
            if !link.session.is_running() {
                link.cancelling = false;
            }
        }
        if connected {
            self.restart_health(profile_id);
        }
        if names_itself {
            self.run_pending();
        }
    }

    /// Files the objects of one catalog answer under the database they were read from.
    pub(super) fn file_catalog(
        &mut self,
        profile_id: i64,
        database: &str,
        objects: Vec<CatalogObject>,
    ) {
        let key = self.link(profile_id).and_then(|link| {
            link.session.context.as_ref().map(|context| DbKey {
                server_name: context.server_name.clone(),
                database: database.to_owned(),
            })
        });
        if let Some(link) = self.link_mut(profile_id) {
            link.catalog_pending = None;
            if let Some(key) = key {
                link.catalog.insert(key, objects);
            }
        }
    }

    /// The tab still streaming `query_id` of `profile_id`, unless it gave up on that query itself.
    pub(super) fn streaming(&mut self, profile_id: i64, query_id: u64) -> Option<&mut Tab> {
        self.tabs
            .running(profile_id, query_id)
            .filter(|tab| matches!(tab.status, Status::Running { .. }))
    }

    /// Opens a result set of the running query in the tab that ran it.
    pub(super) fn begin_set(
        &mut self,
        profile_id: i64,
        query_id: u64,
        set_index: usize,
        columns: &[ColumnMeta],
    ) {
        if let Some(tab) = self.streaming(profile_id, query_id) {
            *set_at(tab, set_index) = ResultSet::new(columns.to_vec());
        }
    }

    /// Appends a chunk to the set of the tab that ran its query and counts its rows in that tab's
    /// status: a tab the user closed takes none, and a set whose cell text no longer fits fails the
    /// query in that tab, where the grid would otherwise read cells past the end of the arena.
    pub(super) fn add_rows(
        &mut self,
        profile_id: i64,
        query_id: u64,
        set_index: usize,
        rows: ResultSet,
    ) {
        // The chunk goes to the tab that ran the query; the session counts its rows by the rule of
        // its own reducer — the latest query, still running — taken from the chunk before it moves,
        // so a chunk whose tab the user closed is counted too and one of a query the session no
        // longer runs is counted nowhere.
        let counted = self
            .link(profile_id)
            .is_some_and(|link| query_id == link.session.query_id && link.session.is_running());
        let limit = self.append_limit;
        let received = rows.row_count() as u64;
        if let Some(tab) = self.streaming(profile_id, query_id) {
            // a later page of a stream can hold a field the page that opened the set never had
            let keyed = tab.key_tab().is_some();
            let set = set_at(tab, set_index);
            if set.columns().is_empty() {
                // A chunk that arrived without a `ResultStarted` brings its own columns, where
                // `append` would shift its offsets against a column count that is not its own.
                *set = rows;
            } else if let Err(CapacityError) = append_page(set, rows, limit, keyed) {
                let message = "result too large".to_owned();
                tab.status = Status::Failed(message.clone());
                if let Some(link) = self.link_mut(profile_id) {
                    link.session.status = Status::Failed(message);
                }
                self.tabs.finish(profile_id);
                return;
            }
            if let Status::Running { rows } = &mut tab.status {
                *rows += received;
            }
        }
        if counted
            && let Some(link) = self.link_mut(profile_id)
            && let Status::Running { rows: seen } = &mut link.session.status
        {
            *seen += received;
        }
    }

    /// Files the paging a page of a key tab left in the tab that read it; a tab that closed, or
    /// moved on to another query, takes none of it.
    pub(super) fn file_key_page(
        &mut self,
        profile_id: i64,
        query_id: u64,
        entries: u64,
        total: Option<u64>,
        next: Option<KeyCursor>,
    ) {
        let Some(tab) = self.tabs.running(profile_id, query_id) else {
            return;
        };
        let Some(key) = tab.key_tab_mut() else {
            return;
        };
        key.shown += entries;
        key.total = total;
        key.next = next;
    }

    /// Files the header of a key read in the tab that ran it, so the row above its value shows what
    /// the server said about the key.
    pub(super) fn file_key_header(&mut self, profile_id: i64, query_id: u64, header: KeyHeader) {
        if let Some(key) = self
            .tabs
            .running(profile_id, query_id)
            .and_then(Tab::key_tab_mut)
        {
            key.header = Some(header);
        }
    }

    /// Files the figures of a topic read in the tab that ran it, so the page above its sub-tabs
    /// shows what the broker said about the topic.
    pub(super) fn file_topic_stats(&mut self, profile_id: i64, query_id: u64, stats: TopicStats) {
        if let Some(topic) = self
            .tabs
            .running(profile_id, query_id)
            .and_then(Tab::topic_tab_mut)
        {
            topic.stats = Some(stats);
        }
    }

    /// Files one message of a topic walk in the tab that read it, in the order that read lists
    /// them: an answer of a read the tab replaced never reaches the page.
    pub(super) fn file_topic_message(&mut self, profile_id: i64, query_id: u64, message: Message) {
        if let Some(topic) = self
            .tabs
            .running(profile_id, query_id)
            .and_then(Tab::topic_tab_mut)
        {
            messages::file(&mut topic.messages, message, topic.ask);
        }
    }

    /// Files what a broker says of a topic's schema on the connection that heard it — the page of
    /// that topic shows it, and every later page of that topic gets it without another call — while
    /// a read that failed is dropped, so the next page of the topic asks the broker again.
    pub(super) fn file_topic_schema(&mut self, profile_id: i64, topic: &str, schema: Schema) {
        if let Some(link) = self.link_mut(profile_id) {
            match schema {
                Schema::Absent | Schema::Held(_) => {
                    link.topic_schemas.insert(topic.to_owned(), schema.clone());
                }
                Schema::Failed(_) => {
                    link.topic_schemas.remove(topic);
                }
                Schema::Waiting => {}
            }
        }
        if let Some(page) = self.tabs.topic_page(profile_id, topic) {
            page.schema = schema;
        }
    }

    /// Files the readers of a consumer group in the key tab that asked for them.
    pub(super) fn file_readers(&mut self, request_id: u64, readers: GroupReaders) {
        if let Some(key) = self.tabs.awaiting_readers(request_id) {
            key.readers = Some(Box::new(readers));
        }
    }

    /// Files a message of the running query in the tab that ran it.
    fn note(&mut self, profile_id: i64, query_id: u64, message: TabMessage) {
        if let Some(tab) = self.tabs.running(profile_id, query_id) {
            tab.messages.push(message);
        }
    }

    /// Ends the query of `profile_id` in the tab that ran it, whichever tab is on screen, and stops
    /// its events; a tab that gave up on the query itself keeps the failure it found.
    pub(super) fn finish_tab(&mut self, profile_id: i64, query_id: u64, status: Status) {
        if let Some(tab) = self.tabs.running(profile_id, query_id) {
            if matches!(tab.status, Status::Running { .. }) {
                tab.status = status;
            }
            self.tabs.finish(profile_id);
        }
    }

    /// Files the plans a query reported in the tab that asked for them: every showplan document
    /// through the parser, one entry per statement. The first document the parser refuses says so
    /// in the status line, and the plans that did parse stay on screen.
    pub(super) fn show_plans(&mut self, profile_id: i64, query_id: u64, xml: Vec<String>) {
        let active = self.tabs.active().id;
        let Some(tab) = self.tabs.running(profile_id, query_id) else {
            return;
        };
        let on_screen = tab.id == active;
        let mut parsed = Vec::new();
        let mut refused: Option<String> = None;
        for document in &xml {
            match parse_showplan(document) {
                Ok(plans) => parsed.extend(plans),
                Err(message) => {
                    if refused.is_none() {
                        refused = Some(format!("the plan is not readable: {message}"));
                    }
                }
            }
        }
        tab.plans = parsed;
        let id = tab.id;
        self.plan_files
            .keep(id, xml.into_iter().map(String::into_bytes).collect());
        if !on_screen {
            return;
        }
        self.plan_error = refused;
        if !tab.plans.is_empty() {
            self.tab = ResultsTab::Plan;
        }
    }
}

/// Appends `rows` to `set`, refusing a set whose cell text would pass `limit` bytes: the same
/// limit `append` itself checks, read here so a test can fail a query without filling 4 GiB.
pub(super) fn append_rows(
    set: &mut ResultSet,
    rows: ResultSet,
    limit: usize,
) -> Result<(), CapacityError> {
    if set.text_bytes() + rows.text_bytes() > limit {
        return Err(CapacityError);
    }
    set.append(rows)
}

/// Ships one page of a key read into the set on screen: over the same columns it goes straight in,
/// and over more of them the set grows to hold both without moving a cell out of its column.
pub(super) fn append_page(
    set: &mut ResultSet,
    rows: ResultSet,
    limit: usize,
    keyed: bool,
) -> Result<(), CapacityError> {
    if !keyed {
        return append_rows(set, rows, limit);
    }
    let Some(merged) = merge_columns(set, &rows) else {
        return append_rows(set, rows, limit);
    };
    if set.text_bytes() + rows.text_bytes() > limit {
        return Err(CapacityError);
    }
    *set = merged;
    Ok(())
}

/// `older` and `newer` in one set over the columns of both, matched by name: a later page of a
/// stream can hold a field the page that opened the set never had, and appending its cells under the
/// columns already on screen would slide every one of them into another column. None when both came
/// with the same columns, which is every other read.
pub(super) fn merge_columns(older: &ResultSet, newer: &ResultSet) -> Option<ResultSet> {
    if older.columns() == newer.columns() {
        return None;
    }
    let mut spec: Vec<ColumnMeta> = older.columns().to_vec();
    for column in newer.columns() {
        if !spec.iter().any(|held| held.name == column.name) {
            spec.push(column.clone());
        }
    }
    let mut merged = ResultSet::new(spec.clone());
    for set in [older, newer] {
        // where every column of this page lands in the merged set
        let places: Vec<usize> = set
            .columns()
            .iter()
            .map(|column| {
                spec.iter()
                    .position(|held| held.name == column.name)
                    .unwrap_or_default()
            })
            .collect();
        for row in 0..set.row_count() {
            let mut cells: Vec<Option<&str>> = vec![None; spec.len()];
            for (column, place) in places.iter().enumerate() {
                cells[*place] = set.cell(row, column);
            }
            for cell in cells {
                let _ = merged.push_cell(|out| {
                    cell.is_some_and(|cell| {
                        out.push_str(cell);
                        true
                    })
                });
            }
        }
    }
    Some(merged)
}

/// The set at `set_index` of `tab`, filling any gap before it with empty sets.
pub(super) fn set_at(tab: &mut Tab, set_index: usize) -> &mut ResultSet {
    if set_index >= tab.sets.len() {
        tab.sets
            .resize_with(set_index + 1, || Arc::new(ResultSet::default()));
    }
    Arc::make_mut(&mut tab.sets[set_index])
}
